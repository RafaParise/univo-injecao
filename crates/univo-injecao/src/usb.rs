//! Achar o cabo, pedir a permissão do USB e abrir, pelo próprio Android (JNI chamado do Rust; sem classe Java
//! nossa). O descritor aberto vai para o driver FTDI em Rust (`carro_kline::ftdi`).

use std::ffi::c_void;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use jni::objects::{GlobalRef, JObject, JValue};
use jni::JNIEnv;
use jni::JavaVM;

/// A conexão USB aberta precisa continuar viva (senão o Java fecha o descritor).
static CONEXAO: Mutex<Option<GlobalRef>> = Mutex::new(None);

/// O que se achou no USB.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cabo {
    Nenhum,
    /// Chip FTDI FT232R (o certo).
    Ftdi,
    /// Chip CH340 (cabo diferente do comprado): o driver deste app ainda não fala com ele.
    Ch340,
}

fn jerr(env: &mut JNIEnv, e: jni::errors::Error) -> String {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    format!("erro do Android: {e}")
}

/// Procura o cabo; se `abrir`, pede a permissão (o Android mostra a pergunta uma vez) e devolve o descritor.
/// `avisar` recebe frases para a tela ("toque em PERMITIR").
pub fn procurar(vm: *mut c_void, atividade: *mut c_void, abrir: bool, avisar: &dyn Fn(&str)) -> Result<(Cabo, Option<i32>), String> {
    // SAFETY: ponteiros vindos do android-activity (vm_as_ptr / activity_as_ptr), válidos enquanto o app vive
    let vm = unsafe { JavaVM::from_raw(vm as *mut jni::sys::JavaVM) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let act = unsafe { JObject::from_raw(atividade as jni::sys::jobject) };
    let r = procurar_em(&mut env, &act, abrir, avisar);
    r.map_err(|e| jerr(&mut env, e))?
}

fn procurar_em(env: &mut JNIEnv, act: &JObject, abrir: bool, avisar: &dyn Fn(&str)) -> jni::errors::Result<Result<(Cabo, Option<i32>), String>> {
    let nome = env.new_string("usb")?;
    let gerente = env.call_method(act, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&nome)])?.l()?;
    let mapa = env.call_method(&gerente, "getDeviceList", "()Ljava/util/HashMap;", &[])?.l()?;
    let valores = env.call_method(&mapa, "values", "()Ljava/util/Collection;", &[])?.l()?;
    let it = env.call_method(&valores, "iterator", "()Ljava/util/Iterator;", &[])?.l()?;
    let mut achado: Option<JObject> = None;
    let mut ch340 = false;
    while env.call_method(&it, "hasNext", "()Z", &[])?.z()? {
        let dev = env.call_method(&it, "next", "()Ljava/lang/Object;", &[])?.l()?;
        let vid = env.call_method(&dev, "getVendorId", "()I", &[])?.i()?;
        let pid = env.call_method(&dev, "getProductId", "()I", &[])?.i()?;
        match (vid, pid) {
            (0x0403, 0x6001) => {
                achado = Some(dev);
                break;
            }
            (0x1A86, 0x7523) => ch340 = true,
            _ => {}
        }
    }
    let Some(dev) = achado else {
        return Ok(Ok((if ch340 { Cabo::Ch340 } else { Cabo::Nenhum }, None)));
    };
    if !abrir {
        return Ok(Ok((Cabo::Ftdi, None)));
    }
    let tem = |env: &mut JNIEnv| -> jni::errors::Result<bool> {
        env.call_method(&gerente, "hasPermission", "(Landroid/hardware/usb/UsbDevice;)Z", &[JValue::Object(&dev)])?.z()
    };
    if !tem(env)? {
        avisar("Toque em PERMITIR na pergunta do Android (marque \"sempre\" para não perguntar de novo).");
        let acao = env.new_string("br.univo.injecao.PERMISSAO_USB")?;
        let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&acao)])?;
        let pacote = env.new_string("br.univo.injecao")?;
        env.call_method(&intent, "setPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&pacote)])?;
        const FLAG_IMMUTABLE: i32 = 0x0400_0000;
        let pi = env
            .call_static_method(
                "android/app/PendingIntent",
                "getBroadcast",
                "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;",
                &[JValue::Object(act), JValue::Int(0), JValue::Object(&intent), JValue::Int(FLAG_IMMUTABLE)],
            )?
            .l()?;
        env.call_method(
            &gerente,
            "requestPermission",
            "(Landroid/hardware/usb/UsbDevice;Landroid/app/PendingIntent;)V",
            &[JValue::Object(&dev), JValue::Object(&pi)],
        )?;
        let fim = Instant::now() + Duration::from_secs(60);
        while !tem(env)? {
            if Instant::now() > fim {
                return Ok(Err("A permissão do USB não foi dada. Toque em CONECTAR de novo e em PERMITIR.".into()));
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    }
    let con = env
        .call_method(&gerente, "openDevice", "(Landroid/hardware/usb/UsbDevice;)Landroid/hardware/usb/UsbDeviceConnection;", &[JValue::Object(&dev)])?
        .l()?;
    if con.is_null() {
        return Ok(Err("O Android não abriu o cabo. Tire e ponha o cabo no hub e tente de novo.".into()));
    }
    let fd = env.call_method(&con, "getFileDescriptor", "()I", &[])?.i()?;
    let global = env.new_global_ref(&con)?;
    *CONEXAO.lock().unwrap_or_else(|e| e.into_inner()) = Some(global);
    Ok(Ok((Cabo::Ftdi, Some(fd))))
}

/// Fecha a conexão USB (depois de encerrar a sessão com a central).
pub fn fechar(vm: *mut c_void) {
    let Some(con) = CONEXAO.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    // SAFETY: igual a `procurar`
    if let Ok(vm) = unsafe { JavaVM::from_raw(vm as *mut jni::sys::JavaVM) } {
        if let Ok(mut env) = vm.attach_current_thread() {
            let _ = env.call_method(con.as_obj(), "close", "()V", &[]);
            let _ = env.exception_clear();
        }
    }
}

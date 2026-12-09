//! Avisos falados (modo dirigindo: ninguém precisa olhar o celular). Usa a voz do próprio Android
//! (`android.speech.tts.TextToSpeech`) por JNI chamado do Rust, sem classe Java nossa.

use std::ffi::c_void;
use std::sync::Mutex;

use jni::objects::{GlobalRef, JObject, JValue};
use jni::JavaVM;

static VOZ: Mutex<Option<GlobalRef>> = Mutex::new(None);

fn com_env<T>(vm: *mut c_void, f: impl FnOnce(&mut jni::JNIEnv) -> jni::errors::Result<T>) -> Option<T> {
    // SAFETY: ponteiro do android-activity (vm_as_ptr), válido enquanto o app vive
    let vm = unsafe { JavaVM::from_raw(vm as *mut jni::sys::JavaVM) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let r = f(&mut env);
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    r.ok()
}

/// Prepara a voz (o Android liga o motor de voz em segundo plano; a 1ª fala pode sair 1–2 s depois).
pub fn preparar(vm: *mut c_void, atividade: *mut c_void) {
    let g = com_env(vm, |env| {
        // SAFETY: referência global da atividade dada pelo android-activity
        let act = unsafe { JObject::from_raw(atividade as jni::sys::jobject) };
        let nulo = JObject::null();
        let tts = env.new_object(
            "android/speech/tts/TextToSpeech",
            "(Landroid/content/Context;Landroid/speech/tts/TextToSpeech$OnInitListener;)V",
            &[JValue::Object(&act), JValue::Object(&nulo)],
        )?;
        env.new_global_ref(tts)
    });
    *VOZ.lock().unwrap_or_else(|e| e.into_inner()) = g;
}

/// Fala `texto` (entra na fila, não corta a fala anterior). Devolve o código do Android (0 = aceitou).
pub fn falar(vm: *mut c_void, texto: &str) -> Option<i32> {
    let tts = VOZ.lock().unwrap_or_else(|e| e.into_inner()).clone()?;
    com_env(vm, |env| {
        let t = env.new_string(texto)?;
        let id = env.new_string("univo")?;
        let nulo = JObject::null();
        const QUEUE_ADD: i32 = 1;
        env.call_method(
            tts.as_obj(),
            "speak",
            "(Ljava/lang/CharSequence;ILandroid/os/Bundle;Ljava/lang/String;)I",
            &[JValue::Object(&t), JValue::Int(QUEUE_ADD), JValue::Object(&nulo), JValue::Object(&id)],
        )?
        .i()
    })
}

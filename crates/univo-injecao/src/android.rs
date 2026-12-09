//! A NativeActivity do Univo Injeção: janela, toque e o laço de desenho. Sem Java: o Android abre
//! `android.app.NativeActivity` e ela chama `android_main` desta biblioteca.
//! Desenho em software (pixel art): o quadro inteiro é copiado para o buffer da janela, só quando algo muda.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use android_activity::input::{InputEvent, MotionAction};
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use ndk::hardware_buffer_format::HardwareBufferFormat;
use ndk::native_window::NativeWindow;

use std::io::Write;
use std::time::Instant;

use crate::diagnostico::{prevencao, relatorio, Ajustes, Historico, Trajeto};
use crate::roteiro::Roteiro;
use crate::cuidados::{Cuidados, Situacao};
use crate::tela::{desenhar, Acao, Botao, Conexao, Modelo, Pagina, ParaTeclado, Quadro};
use crate::trabalho::{self, Comando, Evento};

/// Hora de Brasília (UTC−3, sem horário de verão desde 2019) em "HH:MM".
fn hora() -> String {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) - 3 * 3600;
    format!("{:02}:{:02}", s.rem_euclid(86400) / 3600, s.rem_euclid(3600) / 60)
}

/// Área útil da janela (fora das barras do Android): (x, y, largura, altura).
fn area(app: &AndroidApp, janela: &NativeWindow) -> (usize, usize, usize, usize) {
    let (w, h) = (janela.width().max(1) as usize, janela.height().max(1) as usize);
    let r = app.content_rect();
    if r.right > r.left && r.bottom > r.top {
        let (x, y) = (r.left.max(0) as usize, r.top.max(0) as usize);
        (x, y, (r.right as usize).min(w) - x, (r.bottom as usize).min(h) - y)
    } else {
        (0, 0, w, h)
    }
}

/// Escala de desenho pela própria janela (o layout foi feito para 360 dp de altura): 720 px -> 2.
fn escala(alt: usize) -> usize {
    ((alt + 180) / 360).max(1)
}

fn pintar(app: &AndroidApp, janela: &NativeWindow, m: &Modelo, quadro: &mut Option<Quadro>) -> (Vec<Botao>, (usize, usize)) {
    let (ox, oy, w, h) = area(app, janela);
    let q = match quadro {
        Some(q) if q.larg == w && q.alt == h => q,
        _ => quadro.insert(Quadro::novo(w, h, escala(h))),
    };
    let botoes = desenhar(m, q);
    if let Ok(mut buf) = janela.lock(None) {
        let (bw, bh, stride) = (buf.width(), buf.height(), buf.stride());
        let base = buf.bits() as *mut u32;
        for y in 0..bh {
            for x in 0..bw {
                let p = if x >= ox && y >= oy && x - ox < q.larg && y - oy < q.alt { q.px[(y - oy) * q.larg + x - ox] } else { 0 };
                // RGBA_8888 na memória = R, G, B, A -> u32 little-endian 0xAABBGGRR
                let v = 0xFF00_0000 | (p & 0xFF) << 16 | (p & 0xFF00) | (p >> 16) & 0xFF;
                // SAFETY: y < altura e x < largura do buffer travado; a linha tem `stride` pixels
                unsafe { *base.add(y * stride + x) = v };
            }
        }
    }
    (botoes, (ox, oy))
}

/// Telemetria do carro no aparelho (pedido do Rafael: tudo alimenta as IAs, offline sempre): uma linha JSON por
/// leitura em `Android/data/br.univo.injecao/files/telemetria/AAAA-MM-DD.jsonl`, gravada em lote a cada 5 s.
/// O coletor do PC (univo-telemetria) leva ao banco quando o celular está ao alcance (cabo, Wi-Fi ou Tailscale).
struct Telemetria {
    pasta: Option<std::path::PathBuf>,
    fila: String,
    ultima: Instant,
    /// Médias do minuto para o spool do PC: chave -> (soma, quantidade).
    soma: std::collections::BTreeMap<&'static str, (f64, u32)>,
    minuto: i64,
}

impl Telemetria {
    fn anotar(&mut self, g: u8, v: &[crate::sessao::ValorCampo]) {
        let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let nums: Vec<String> = v.iter().map(|x| x.numero.map_or("null".into(), |n| format!("{n:.3}"))).collect();
        self.fila.push_str(&format!("{{\"t\":{t},\"g\":{g},\"v\":[{}]}}\n", nums.join(",")));
        if self.ultima.elapsed() > Duration::from_secs(5) {
            self.gravar();
        }
    }

    /// Junta uma amostra (a cada ciclo do painel) e, quando o minuto vira, grava as médias no spool que o coletor do
    /// PC lê (`files/spool/carro-AAAA-MM-DD.jsonl`, formato do univo-telemetria: ts, tipo, dispositivo, chave, v).
    fn amostra(&mut self, l: &crate::diagnostico::Leituras, l_h: f64) {
        use crate::diagnostico::Sensores;
        let agora = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        let min = agora / 60;
        if min != self.minuto && self.minuto != 0 {
            let mut linhas = String::new();
            for (k, (soma, n)) in &self.soma {
                if *n > 0 && soma.is_finite() {
                    linhas.push_str(&format!(
                        "{{\"ts\":{},\"tipo\":\"valor\",\"dispositivo\":\"a12\",\"chave\":\"{k}\",\"v\":{:.3}}}\n",
                        self.minuto * 60,
                        soma / f64::from(*n)
                    ));
                }
            }
            if let (Some(p), false) = (&self.pasta, linhas.is_empty()) {
                let dir = p.join("spool");
                let _ = std::fs::create_dir_all(&dir);
                let nome = format!("carro-{}.jsonl", data((self.minuto * 60 - 3 * 3600) / 86400));
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(nome)) {
                    let _ = f.write_all(linhas.as_bytes());
                }
            }
            self.soma.clear();
        }
        self.minuto = min;
        let mut por = |k: &'static str, v: Option<f64>| {
            if let Some(v) = v {
                let e = self.soma.entry(k).or_insert((0.0, 0));
                e.0 += v;
                e.1 += 1;
            }
        };
        por("carro.rpm", l.rpm());
        por("carro.agua_c", l.agua());
        por("carro.lambda_pct", l.lambda());
        por("carro.bateria_v", l.bateria());
        por("carro.coletor_mbar", l.coletor());
        por("carro.injecao_ms", l.injecao());
        por("carro.velocidade_kmh", l.velocidade());
        por("carro.consumo_lh", Some(l_h));
    }

    fn gravar(&mut self) {
        self.ultima = Instant::now();
        let Some(p) = &self.pasta else { return };
        if self.fila.is_empty() {
            return;
        }
        let dia = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64 - 3 * 3600).unwrap_or(0) / 86400;
        let dir = p.join("telemetria");
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(format!("{}.jsonl", data(dia)))) {
            let _ = f.write_all(self.fila.as_bytes());
        }
        self.fila.clear();
    }
}

/// Dia civil (dias desde 1970) em AAAA-MM-DD (algoritmo de Howard Hinnant, calendário gregoriano).
fn data(dias: i64) -> String {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Dia de hoje em Brasília (dias desde 1970).
fn hoje() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64 - 3 * 3600).unwrap_or(0).div_euclid(86400)
}

/// Situação dos cuidados para o spool do PC (as IAs leem no tel.db): `carro.cuidado.<item>_pct` (0–100+ do prazo
/// usado) e `carro.hodometro_km`. São dados que o Rafael informou (não simulados).
fn spool_cuidados(pasta: &Option<std::path::PathBuf>, c: &Cuidados) {
    let Some(p) = pasta else { return };
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) / 60 * 60;
    let linha = |chave: &str, v: f64| {
        format!("{{\"ts\":{ts},\"tipo\":\"valor\",\"dispositivo\":\"a12\",\"chave\":\"{chave}\",\"v\":{v:.3}}}\n")
    };
    let mut t = String::new();
    if let Some(o) = c.odometro {
        t.push_str(&linha("carro.hodometro_km", o));
    }
    for it in &c.itens {
        if let Situacao::Prazo(f, _) = c.situacao(it, hoje()) {
            t.push_str(&linha(&format!("carro.cuidado.{}_pct", it.id), f * 100.0));
        }
    }
    let dir = p.join("spool");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(format!("cuidados-{}.jsonl", data(hoje())))) {
        let _ = f.write_all(t.as_bytes());
    }
}

fn aplicar(m: &mut Modelo, e: Evento) {
    match e {
        Evento::Progresso(f, t) => m.conexao = Conexao::Acordando(f, t),
        Evento::Reconhecida { simulador, identificacao, baud } => {
            m.conexao = Conexao::Reconhecida { simulador, identificacao, baud };
            m.aviso = Some(if simulador {
                "Simulação ligada: os valores são de um Gol em marcha lenta, não do seu carro.".into()
            } else {
                "Carro reconhecido! Toque em PAINEL para ver os sensores.".into()
            });
        }
        Evento::Falhou(t) => {
            m.conexao = Conexao::Perdida(t);
            m.aviso = None;
        }
        Evento::Grupo(g, v) => {
            m.grupos.insert(g, v);
        }
        Evento::Varredura(f, t, r) => m.varredura = Some((f, t, r)),
        Evento::Falhas(f) => m.falhas = Some(f),
        Evento::Desconectado => {
            m.conexao = Conexao::SemCabo;
            m.grupos.clear();
            m.aviso = None;
            m.varredura = None;
        }
    }
}

/// Mensagens das linhas do USB para a tela.
enum Usb {
    Visto(Option<crate::usb::Cabo>),
    Aviso(String),
}

#[no_mangle]
fn android_main(app: AndroidApp) {
    let waker = app.create_waker();
    let w2 = waker.clone();
    let (tx, rx) = trabalho::iniciar(move || waker.wake());
    // mensagens do USB para a tela (cabo achado, permissão, erro)
    let (tx_usb, rx_usb) = std::sync::mpsc::channel::<Usb>();
    let (vm, atividade) = (app.vm_as_ptr() as usize, app.activity_as_ptr() as usize);
    {
        // vigia do cabo: a cada 2 s diz se o cabo está no hub (só procura; não abre)
        let (tx_usb, w) = (tx_usb.clone(), w2.clone());
        std::thread::spawn(move || {
            let mut antes = None;
            loop {
                let c = crate::usb::procurar(vm as *mut _, atividade as *mut _, false, &|_| {}).map(|r| r.0).ok();
                if c != antes {
                    antes = c.clone();
                    if tx_usb.send(Usb::Visto(c)).is_err() {
                        return;
                    }
                    w.wake();
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        });
    }
    let mut m = Modelo::novo();
    let mut janela: Option<NativeWindow> = None;
    let mut quadro: Option<Quadro> = None;
    let mut botoes: Vec<Botao> = Vec::new();
    let mut origem = (0usize, 0usize);
    let mut sujo = true;
    let mut sair = false;
    let mut aviso_desde: Option<(String, std::time::Instant)> = None;
    let inicio = Instant::now();
    let mut ultimo_g1: Option<Instant> = None;
    let mut historico = Historico::default();
    let mut ultima_prevencao = Instant::now();
    let mut falados: std::collections::BTreeMap<String, Instant> = Default::default();
    let mut tele = Telemetria {
        pasta: app.external_data_path(),
        fila: String::new(),
        ultima: Instant::now(),
        soma: Default::default(),
        minuto: 0,
    };
    crate::voz::preparar(vm as *mut _, atividade as *mut _);
    // ajustes guardados (calibração do consumo, tanque, voz)
    let arq_ajustes = app.internal_data_path().map(|p| p.join("ajustes.txt"));
    m.ajustes = arq_ajustes.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).map_or_else(Ajustes::default, |t| Ajustes::ler(&t));
    m.trajeto = Trajeto::novo(m.ajustes.fator);
    let arq_cuidados = app.internal_data_path().map(|p| p.join("cuidados.txt"));
    m.cuidados = arq_cuidados.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).map_or_else(Cuidados::default, |t| Cuidados::ler(&t));
    m.hoje = hoje();
    let pasta_ext = app.external_data_path();
    spool_cuidados(&pasta_ext, &m.cuidados);
    let salvar_cuidados = |c: &Cuidados| {
        if let Some(p) = &arq_cuidados {
            let _ = std::fs::write(p, c.texto());
        }
        spool_cuidados(&pasta_ext, c);
    };
    let salvar_ajustes = |a: &Ajustes| {
        if let Some(p) = &arq_ajustes {
            let _ = std::fs::write(p, a.texto());
        }
    };
    while !sair {
        let espera = if m.aviso.is_some() || matches!(m.conexao, Conexao::Reconhecida { .. }) {
            Duration::from_secs(1)
        } else {
            Duration::from_secs(20)
        };
        app.poll_events(Some(espera), |ev| {
            if let PollEvent::Main(me) = ev {
                match me {
                    MainEvent::InitWindow { .. } => {
                        janela = app.native_window();
                        if let Some(j) = &janela {
                            let _ = j.set_buffers_geometry(0, 0, Some(HardwareBufferFormat::R8G8B8A8_UNORM));
                        }
                        sujo = true;
                    }
                    MainEvent::TerminateWindow { .. } => janela = None,
                    MainEvent::WindowResized { .. }
                    | MainEvent::RedrawNeeded { .. }
                    | MainEvent::ConfigChanged { .. }
                    | MainEvent::ContentRectChanged { .. } => {
                        sujo = true
                    }
                    MainEvent::Destroy => sair = true,
                    _ => {}
                }
            }
        });
        let mut toque: Option<(usize, usize)> = None;
        if let Ok(mut it) = app.input_events_iter() {
            while it.next(|e| {
                if let InputEvent::MotionEvent(me) = e {
                    if me.action() == MotionAction::Up {
                        let p = me.pointer_at_index(0);
                        toque = Some((p.x().max(0.0) as usize, p.y().max(0.0) as usize));
                    }
                }
                InputStatus::Handled
            }) {}
        }
        if let Some((x, y)) = toque {
            let (x, y) = (x.saturating_sub(origem.0), y.saturating_sub(origem.1));
            if let Some(b) = botoes.iter().find(|b| b.contem(x, y)) {
                match b.acao {
                    Acao::Ir(p) => m.pagina = p,
                    Acao::Simular => {
                        m.aviso = None;
                        let _ = tx.send(Comando::Conectar(None));
                    }
                    Acao::Conectar => {
                        m.aviso = None;
                        let (tx_usb, tx, w) = (tx_usb.clone(), tx.clone(), w2.clone());
                        std::thread::spawn(move || {
                            let avisar = |t: &str| {
                                let _ = tx_usb.send(Usb::Aviso(t.to_owned()));
                                w.wake();
                            };
                            match crate::usb::procurar(vm as *mut _, atividade as *mut _, true, &avisar) {
                                Ok((_, Some(fd))) => {
                                    let _ = tx.send(Comando::Conectar(Some(fd)));
                                }
                                Ok((crate::usb::Cabo::Ch340, None)) => avisar("Este cabo tem o chip CH340, não o FTDI: ainda não funciona neste app."),
                                Ok((_, None)) => avisar("Cabo não achado. Ligue o cabo azul no hub e o hub no celular."),
                                Err(e) => avisar(&e),
                            }
                        });
                    }
                    Acao::Desconectar => {
                        let _ = tx.send(Comando::Desconectar);
                        crate::usb::fechar(vm as *mut _);
                    }
                    Acao::LerFalhas => {
                        m.falhas = None;
                        let _ = tx.send(Comando::LerFalhas);
                    }
                    Acao::TanqueCheio => {
                        m.teclado_para = ParaTeclado::LitrosDaBomba;
                        m.teclado = Some(String::new());
                    }
                    Acao::InformarOdometro => {
                        m.teclado_para = ParaTeclado::Odometro;
                        m.teclado = Some(String::new());
                    }
                    Acao::SelecionarItem(i) => m.item_sel = Some(i),
                    Acao::FeitoHoje => match m.item_sel {
                        None => m.aviso = Some("Toque primeiro no item que foi feito.".into()),
                        Some(_) if m.cuidados.odometro.is_none() => {
                            m.aviso = Some("Antes, informe o hodômetro do painel (KM DO PAINEL).".into());
                            m.teclado_para = ParaTeclado::Odometro;
                            m.teclado = Some(String::new());
                        }
                        Some(i) => {
                            let id = m.cuidados.itens[i].id;
                            let nome = m.cuidados.itens[i].nome;
                            m.cuidados.feito(id, hoje());
                            salvar_cuidados(&m.cuidados);
                            m.aviso = Some(format!("{nome}: anotado hoje com {:.0} km.", m.cuidados.odometro.unwrap_or(0.0)));
                        }
                    },
                    Acao::Tecla(t) => {
                        if let Some(dig) = m.teclado.as_mut() {
                            crate::tela::digitar(dig, t);
                        }
                    }
                    Acao::TecladoCancelar => m.teclado = None,
                    Acao::TecladoOk => {
                        let valor = m.teclado.take().as_deref().and_then(crate::tela::litros_digitados);
                        match m.teclado_para {
                            ParaTeclado::LitrosDaBomba => {
                                let msg = m.ajustes.tanque_cheio(valor);
                                m.trajeto.fator = m.ajustes.fator;
                                salvar_ajustes(&m.ajustes);
                                m.aviso = Some(msg);
                            }
                            ParaTeclado::Odometro => match valor.filter(|v| *v >= 1.0 && *v < 2_000_000.0) {
                                Some(km) => {
                                    m.cuidados.odometro = Some(km);
                                    salvar_cuidados(&m.cuidados);
                                    m.aviso = Some(format!("Hodômetro anotado: {km:.0} km. O app soma os km que a central medir."));
                                }
                                None => m.aviso = Some("Hodômetro não mudou (digite os km do painel).".into()),
                            },
                        }
                    }
                    Acao::TanqueCapacidade(d) => {
                        m.ajustes.tanque_l = (m.ajustes.tanque_l + f64::from(d)).clamp(20.0, 120.0);
                        salvar_ajustes(&m.ajustes);
                    }
                    Acao::AlternarVoz => {
                        m.ajustes.voz = !m.ajustes.voz;
                        salvar_ajustes(&m.ajustes);
                    }
                    Acao::TestarVoz => {
                        let r = crate::voz::falar(vm as *mut _, "Teste de voz do Univo Injeção. Se você ouviu, os avisos vão funcionar.");
                        m.aviso = Some(match r {
                            Some(0) => "Voz enviada ao Android (aceitou). Se não ouviu, confira o volume de mídia.".into(),
                            Some(c) => format!("O Android recusou a voz (código {c}): a voz do sistema pode estar desligada."),
                            None => "A voz do Android ainda não está pronta: toque de novo em 2 segundos.".into(),
                        });
                    }
                    Acao::ZerarTrajeto => {
                        m.trajeto = Trajeto::novo(m.trajeto.fator);
                        m.aviso = Some("Computador de bordo zerado: distância, consumo e médias do trajeto.".into());
                    }
                    Acao::LerTodos => {
                        m.varredura = Some((0, crate::trabalho::GRUPOS_TODOS.len(), Vec::new()));
                        let _ = tx.send(Comando::LerTodos);
                    }
                    Acao::RecomecarRoteiro => m.roteiro = Roteiro::default(),
                    Acao::PaginaSensores(d) => {
                        m.pagina_sensores = m.pagina_sensores.saturating_add_signed(d as isize);
                    }
                    Acao::SalvarRelatorio => {
                        let id = match &m.conexao {
                            Conexao::Reconhecida { identificacao, .. } => identificacao.clone(),
                            _ => Vec::new(),
                        };
                        let falhas = match &m.falhas {
                            Some(Ok(f)) => f.clone(),
                            _ => Vec::new(),
                        };
                        let texto = relatorio(&m.trajeto, &m.achados, &falhas, &id);
                        m.aviso = Some(match app.external_data_path() {
                            Some(p) => {
                                let dir = p.join("relatorios");
                                let _ = std::fs::create_dir_all(&dir);
                                let s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64 - 3 * 3600).unwrap_or(0);
                                let nome = format!("{}_{:02}{:02}.txt", data(s / 86400), s.rem_euclid(86400) / 3600, s.rem_euclid(3600) / 60);
                                match std::fs::write(dir.join(&nome), texto) {
                                    Ok(()) => format!("Relatório salvo: Android/data/br.univo.injecao/files/relatorios/{nome}"),
                                    Err(e) => format!("Não consegui salvar o relatório: {e}"),
                                }
                            }
                            None => "Sem pasta para salvar o relatório.".into(),
                        });
                    }
                }
                if b.acao == Acao::Ir(Pagina::Saude) && m.falhas.is_none() && matches!(m.conexao, Conexao::Reconhecida { .. }) {
                    let _ = tx.send(Comando::LerFalhas);
                }
                sujo = true;
            }
        }
        while let Ok(u) = rx_usb.try_recv() {
            match u {
                Usb::Aviso(t) => {
                    if t.contains("PERMITIR") {
                        m.conexao = Conexao::PedindoPermissao;
                    }
                    m.aviso = Some(t);
                }
                Usb::Visto(c) => {
                    let livre = matches!(m.conexao, Conexao::SemCabo | Conexao::CaboAchado);
                    if livre {
                        m.conexao = if c == Some(crate::usb::Cabo::Ftdi) { Conexao::CaboAchado } else { Conexao::SemCabo };
                    }
                    if c == Some(crate::usb::Cabo::Ch340) {
                        m.aviso = Some("Achei um cabo com chip CH340: este app só fala com o FTDI.".into());
                    }
                }
            }
            sujo = true;
        }
        while let Ok(e) = rx.try_recv() {
            if let Evento::Grupo(g, v) = &e {
                if m.conexao.grava_telemetria() {
                    tele.anotar(*g, v);
                }
            }
            let g1 = matches!(e, Evento::Grupo(1, _));
            aplicar(&mut m, e);
            if g1 {
                // um ciclo do painel: soma o trajeto, anda o roteiro e guarda o histórico
                let agora = Instant::now();
                let dt = ultimo_g1.map_or(0.0, |u| agora.duration_since(u).as_secs_f64());
                ultimo_g1 = Some(agora);
                let l = m.grupos.clone();
                let antes = m.trajeto.litros;
                m.trajeto.somar(dt, &l);
                if m.conexao.grava_telemetria() {
                    // só o carro de verdade gasta o tanque, roda o hodômetro e mede o uso (a simulação não)
                    m.ajustes.desde_cheio_l += (m.trajeto.litros - antes).max(0.0);
                    use crate::diagnostico::Sensores;
                    let km = l.velocidade().unwrap_or(0.0) * dt.clamp(0.0, 10.0) / 3600.0;
                    m.cuidados.rodar(km, dt.clamp(0.0, 10.0), l.rpm(), l.velocidade());
                }
                m.roteiro.avancar(dt, &l);
                historico.guardar(inicio.elapsed().as_secs_f64(), &l);
                if m.conexao.grava_telemetria() {
                    tele.amostra(&l, m.trajeto.l_h);
                }
            }
            sujo = true;
        }
        if ultima_prevencao.elapsed() > Duration::from_secs(5) {
            ultima_prevencao = Instant::now();
            m.achados = prevencao(&historico);
            // aviso falado: cada frase no máximo a cada 5 minutos
            for a in m.achados.iter().filter(|_| m.ajustes.voz) {
                let chave: String = a.frase.chars().take(24).collect();
                if falados.get(&chave).is_none_or(|t| t.elapsed() > Duration::from_secs(300)) {
                    crate::voz::falar(vm as *mut _, &a.frase);
                    falados.insert(chave, Instant::now());
                }
            }
            tele.gravar();
            if m.conexao.grava_telemetria() {
                salvar_ajustes(&m.ajustes);
                if let Some(p) = &arq_cuidados {
                    let _ = std::fs::write(p, m.cuidados.texto());
                }
            }
            m.hoje = hoje();
            sujo = true;
        }
        // o aviso some sozinho depois de 8 s
        match (&m.aviso, &aviso_desde) {
            (Some(a), Some((b, t))) if a == b => {
                if t.elapsed() > Duration::from_secs(8) {
                    m.aviso = None;
                    aviso_desde = None;
                    sujo = true;
                }
            }
            (Some(a), _) => aviso_desde = Some((a.clone(), std::time::Instant::now())),
            (None, _) => aviso_desde = None,
        }
        let h = hora();
        if h != m.hora {
            m.hora = h;
            sujo = true;
        }
        if sujo {
            if let Some(j) = &janela {
                (botoes, origem) = pintar(&app, j, &m, &mut quadro);
                sujo = false;
            }
        }
    }
    salvar_ajustes(&m.ajustes);
    salvar_cuidados(&m.cuidados);
    tele.gravar();
    let _ = tx.send(Comando::Sair);
}

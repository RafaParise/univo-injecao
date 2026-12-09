//! Sessão única com a central e respostas em JSON (para a ponte com o univo-core e o relatório), sempre com `"ok"`;
//! erro vem em português em `"erro"`. Uma sessão por vez (o cabo é um só). Roda no PC (testes) e no app Android.

use std::sync::Mutex;

use carro_dados::{campo, decodificar_falhas, decodificar_grupo, estado, Estado};
use carro_kline::simulador::CentralSimulada;
use carro_kline::Sessao;

/// A conexão aberta: central simulada ou o cabo KKL (driver FTDI em Rust sobre usbfs).
enum Conexao {
    Simulada(Sessao<CentralSimulada>),
    #[cfg(any(target_os = "linux", target_os = "android"))]
    Cabo(Sessao<carro_kline::ftdi::CaboFtdi<carro_kline::ftdi::usbfs::Usbfs>>),
}

macro_rules! na_sessao {
    ($c:expr, $s:ident => $corpo:expr) => {
        match $c {
            Conexao::Simulada($s) => $corpo,
            #[cfg(any(target_os = "linux", target_os = "android"))]
            Conexao::Cabo($s) => $corpo,
        }
    };
}

static SESSAO: Mutex<Option<Conexao>> = Mutex::new(None);

/// Texto JSON com aspas e escapes.
fn q(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn erro(msg: &str) -> String {
    format!("{{\"ok\":false,\"erro\":{}}}", q(msg))
}

fn num(v: f64) -> String {
    if v.is_finite() { format!("{v:.3}") } else { "null".into() }
}

/// Abre a sessão. `fd < 0` = central simulada (modo demonstração).
pub fn json_abrir(fd: i32) -> String {
    let mut g = SESSAO.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = g.take() {
        na_sessao!(c, s => { s.encerrar(); });
    }
    if fd >= 0 {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            use carro_kline::ftdi::{usbfs::Usbfs, CaboFtdi};
            let cabo = match Usbfs::de_descritor(fd).and_then(CaboFtdi::abrir) {
                Ok(c) => c,
                Err(e) => return erro(&format!("o cabo não respondeu ao app: {e}")),
            };
            // 3 rodadas (9600 e 10400 em cada): até ~20 s com a central dormindo
            return match Sessao::conectar(cabo, 0x01, 3) {
                Ok(s) => {
                    let id: Vec<String> = s.identificacao.iter().map(|t| q(t)).collect();
                    let r = format!("{{\"ok\":true,\"origem\":\"cabo\",\"baud\":{},\"identificacao\":[{}]}}", s.baud, id.join(","));
                    *g = Some(Conexao::Cabo(s));
                    r
                }
                Err(e) => erro(&e.to_string()),
            };
        }
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        return erro("cabo USB só no Android e no Linux");
    }
    match Sessao::conectar(CentralSimulada::nova().com_cenario(), 0x01, 1) {
        Ok(s) => {
            let id: Vec<String> = s.identificacao.iter().map(|t| q(t)).collect();
            let r = format!("{{\"ok\":true,\"origem\":\"simulador\",\"baud\":{},\"identificacao\":[{}]}}", s.baud, id.join(","));
            *g = Some(Conexao::Simulada(s));
            r
        }
        Err(e) => erro(&e.to_string()),
    }
}

pub fn texto_estado(e: Estado) -> &'static str {
    match e {
        Estado::Baixo => "baixo",
        Estado::Normal => "normal",
        Estado::Alto => "alto",
        Estado::SemFaixa => "sem_faixa",
    }
}

/// Um valor de um grupo, pronto para a tela.
#[derive(Debug, Clone, PartialEq)]
pub struct ValorCampo {
    pub campo: u8,
    pub nome: String,
    pub texto: String,
    pub numero: Option<f64>,
    pub unidade: &'static str,
    pub estado: Estado,
    pub faixa: Option<(f64, f64)>,
}

/// Lê um grupo (tipado, para a tela).
pub fn grupo(gr: u8) -> Result<Vec<ValorCampo>, String> {
    let mut g = SESSAO.lock().unwrap_or_else(|e| e.into_inner());
    let Some(c) = g.as_mut() else { return Err("sem conexão com a central".into()) };
    let dados = na_sessao!(c, s => s.ler_grupo(gr)).map_err(|e| e.to_string())?;
    Ok(decodificar_grupo(&dados)
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            let n = (i + 1) as u8;
            let cp = campo(gr, n);
            ValorCampo {
                campo: n,
                nome: cp.map_or_else(|| format!("Grupo {gr:03}, campo {n}"), |c| c.nome.to_owned()),
                estado: estado(cp, v.numero),
                faixa: cp.and_then(|c| c.faixa),
                texto: v.texto,
                numero: v.numero,
                unidade: v.unidade,
            }
        })
        .collect())
}

/// Lê um grupo e devolve os valores com nome, faixa e estado (JSON).
pub fn json_grupo(gr: i32) -> String {
    let Ok(gr) = u8::try_from(gr) else { return erro("grupo fora de 0 a 255") };
    let valores = match grupo(gr) {
        Ok(v) => v,
        Err(e) => return erro(&e),
    };
    let itens: Vec<String> = valores
        .iter()
        .map(|v| {
            let faixa = v.faixa.map_or("null".into(), |(a, b)| format!("[{},{}]", num(a), num(b)));
            format!(
                "{{\"campo\":{},\"nome\":{},\"texto\":{},\"numero\":{},\"unidade\":{},\"estado\":\"{}\",\"faixa\":{faixa}}}",
                v.campo,
                q(&v.nome),
                q(&v.texto),
                v.numero.map_or("null".into(), num),
                q(v.unidade),
                texto_estado(v.estado)
            )
        })
        .collect();
    format!("{{\"ok\":true,\"grupo\":{gr},\"valores\":[{}]}}", itens.join(","))
}

/// Lê as falhas gravadas na central.
pub fn json_falhas() -> String {
    let mut g = SESSAO.lock().unwrap_or_else(|e| e.into_inner());
    let Some(c) = g.as_mut() else { return erro("sem conexão com a central") };
    let dados = match na_sessao!(c, s => s.ler_falhas()) {
        Ok(d) => d,
        Err(e) => return erro(&e.to_string()),
    };
    let f: Vec<String> = decodificar_falhas(&dados)
        .into_iter()
        .map(|f| {
            format!(
                "{{\"vag\":{},\"sae\":{},\"tipo\":{},\"descricao\":{},\"verificar\":{}}}",
                f.vag,
                f.sae().map_or("null".into(), |s| q(&s)),
                q(&f.tipo_texto()),
                q(f.descricao().unwrap_or("Código fora da tabela (anote e pesquise)")),
                q(f.verificar().unwrap_or("—"))
            )
        })
        .collect();
    format!("{{\"ok\":true,\"falhas\":[{}]}}", f.join(","))
}

/// Falhas em frases prontas para a tela ("16555 (P0171) Mistura pobre demais — sinal baixo demais. Verificar: ...").
pub fn falhas_texto() -> Result<Vec<String>, String> {
    let mut g = SESSAO.lock().unwrap_or_else(|e| e.into_inner());
    let Some(c) = g.as_mut() else { return Err("sem conexão com a central".into()) };
    let dados = na_sessao!(c, s => s.ler_falhas()).map_err(|e| e.to_string())?;
    Ok(decodificar_falhas(&dados)
        .into_iter()
        .map(|f| {
            format!(
                "{}{} {} — {}. Verificar: {}",
                f.vag,
                f.sae().map_or(String::new(), |s| format!(" ({s})")),
                f.descricao().unwrap_or("código fora da tabela (anote)"),
                f.tipo_texto(),
                f.verificar().unwrap_or("—")
            )
        })
        .collect())
}

/// Testes que usam a sessão única não podem rodar ao mesmo tempo.
#[cfg(test)]
pub static TRAVA_TESTE: Mutex<()> = Mutex::new(());

pub fn json_manter() -> String {
    let mut g = SESSAO.lock().unwrap_or_else(|e| e.into_inner());
    let Some(c) = g.as_mut() else { return erro("sem conexão com a central") };
    match na_sessao!(c, s => s.manter()) {
        Ok(()) => "{\"ok\":true}".into(),
        Err(e) => erro(&e.to_string()),
    }
}

pub fn fechar() {
    let mut g = SESSAO.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = g.take() {
        na_sessao!(c, s => { s.encerrar(); });
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn simulador_de_ponta_a_ponta_em_json() {
        let _t = TRAVA_TESTE.lock().unwrap_or_else(|e| e.into_inner());
        let a = json_abrir(-1);
        assert!(a.contains("\"ok\":true") && a.contains("MARELLI 4SV"), "{a}");
        let g = json_grupo(1);
        // o cenário da simulação começa com o motor DESLIGADO (0 rpm, abaixo da faixa de marcha lenta)
        assert!(g.contains("\"nome\":\"Rotação\"") && g.contains("\"texto\":\"0 rpm\"") && g.contains("\"estado\":\"baixo\""), "{g}");
        assert!(json_falhas().contains("\"falhas\":[]"));
        assert!(json_manter().contains("\"ok\":true"));
        assert!(json_grupo(300).contains("\"ok\":false"));
        fechar();
        assert!(json_grupo(1).contains("sem conexão"));
        assert!(json_abrir(1_000_000).contains("\"ok\":false")); // descritor que não existe
    }

    #[test]
    fn json_escapa_aspas_e_controles() {
        assert_eq!(q("a\"b\\c\n\u{1}"), "\"a\\\"b\\\\c\\n\\u0001\"");
    }
}

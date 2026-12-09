//! Tela em pixel art desenhada à mão num quadro de pixels (igual no PC e no celular; os testes geram a imagem).
//! Cores e tamanhos vêm dos tokens (`replica/design/tokens.json`): preto, azul #0078D4, sem cantos, borda de 2 dp.
//! Fonte: font8x8 (domínio público), com os acentos do português (Latin-1).

use carro_dados::Estado;
use font8x8::{UnicodeFonts, BASIC_FONTS, LATIN_FONTS};

use crate::cuidados::{Cuidados, Situacao};
use crate::diagnostico::{Achado, Ajustes, Leituras, Sensores, Trajeto};
use crate::roteiro::{Etapa, Roteiro};
use crate::sessao::ValorCampo;

/// Cores (tokens.json), em 0xRRGGBB.
pub mod cor {
    pub const BG: u32 = 0x000000;
    pub const SURFACE: u32 = 0x0B0F14;
    pub const SURFACE2: u32 = 0x141A22;
    pub const BORDER: u32 = 0x56677F;
    pub const TEXT: u32 = 0xF2F4F7;
    pub const MUTED: u32 = 0x9AA6B6;
    pub const ACCENT: u32 = 0x0078D4;
    pub const ACCENT_TEXT: u32 = 0x4DA3FF;
    pub const ON_ACCENT: u32 = 0xFFFFFF;
    pub const BAIXO: u32 = 0x33C7FF;
    pub const BOM: u32 = 0x3DDC84;
    pub const RUIM: u32 = 0xFF5C5C;
    pub const ATENCAO: u32 = 0xFFC233;
}

/// Quadro de pixels (0xRRGGBB por pixel).
pub struct Quadro {
    pub larg: usize,
    pub alt: usize,
    pub px: Vec<u32>,
    /// pixels por dp (A12: 2)
    pub dp: usize,
}

impl Quadro {
    pub fn novo(larg: usize, alt: usize, dp: usize) -> Self {
        Quadro { larg, alt, px: vec![cor::BG; larg * alt], dp: dp.max(1) }
    }

    pub fn ret(&mut self, x: usize, y: usize, w: usize, h: usize, c: u32) {
        let (x2, y2) = ((x + w).min(self.larg), (y + h).min(self.alt));
        for yy in y.min(self.alt)..y2 {
            self.px[yy * self.larg + x.min(x2)..yy * self.larg + x2].fill(c);
        }
    }

    /// Moldura de `b` pixels.
    pub fn moldura(&mut self, x: usize, y: usize, w: usize, h: usize, b: usize, c: u32) {
        self.ret(x, y, w, b, c);
        self.ret(x, (y + h).saturating_sub(b), w, b, c);
        self.ret(x, y, b, h, c);
        self.ret((x + w).saturating_sub(b), y, b, h, c);
    }

    fn glifo(ch: char) -> [u8; 8] {
        // As maiúsculas acentuadas do font8x8 saem parecidas com minúsculas: monto a letra base um ponto
        // abaixo com o acento em uma linha em cima (Ç: o gancho embaixo).
        let acento = |base: char, marca: u8| {
            let g = BASIC_FONTS.get(base).unwrap_or([0; 8]);
            let mut r = [0u8; 8];
            r[0] = marca;
            r[1..].copy_from_slice(&g[..7]);
            r
        };
        match ch {
            'Á' | 'É' | 'Í' | 'Ó' | 'Ú' => return acento(Self::sem_acento(ch), 0x30),
            'À' => return acento('A', 0x0C),
            'Â' | 'Ê' | 'Ô' => return acento(Self::sem_acento(ch), 0x14),
            'Ã' | 'Õ' => return acento(Self::sem_acento(ch), 0x2A),
            'Ç' => {
                let mut g = BASIC_FONTS.get('C').unwrap_or([0; 8]);
                g[7] = 0x18;
                return g;
            }
            _ => {}
        }
        BASIC_FONTS
            .get(ch)
            .or_else(|| LATIN_FONTS.get(ch))
            .or_else(|| match ch {
                '—' | '–' => BASIC_FONTS.get('-'),
                '…' => BASIC_FONTS.get('.'),
                _ => BASIC_FONTS.get('?'),
            })
            .unwrap_or([0; 8])
    }

    fn sem_acento(ch: char) -> char {
        match ch {
            'Á' | 'À' | 'Â' | 'Ã' => 'A',
            'É' | 'Ê' => 'E',
            'Í' => 'I',
            'Ó' | 'Ô' | 'Õ' => 'O',
            'Ú' => 'U',
            'Ç' => 'C',
            c => c,
        }
    }

    /// Escreve `t` com escala `e` (cada ponto da fonte = e×e pixels). Devolve a largura usada.
    pub fn texto(&mut self, x: usize, y: usize, t: &str, e: usize, c: u32) -> usize {
        let mut cx = x;
        for ch in t.chars() {
            let g = Self::glifo(ch);
            for (linha, bits) in g.iter().enumerate() {
                for col in 0..8 {
                    if bits >> col & 1 == 1 {
                        self.ret(cx + col * e, y + linha * e, e, e, c);
                    }
                }
            }
            cx += 8 * e;
        }
        cx - x
    }

    pub fn largura_texto(t: &str, e: usize) -> usize {
        t.chars().count() * 8 * e
    }

    /// Texto cortado com "…" para caber em `max` pixels.
    pub fn texto_cabe(&mut self, x: usize, y: usize, t: &str, e: usize, c: u32, max: usize) {
        let cabem = max / (8 * e).max(1);
        if t.chars().count() <= cabem {
            self.texto(x, y, t, e, c);
        } else {
            let curto: String = t.chars().take(cabem.saturating_sub(1)).collect();
            self.texto(x, y, &(curto + "…"), e, c);
        }
    }

    /// Texto quebrado por palavras em até `linhas` linhas de `max` pixels. Devolve as linhas usadas.
    pub fn texto_quebrado(&mut self, x: usize, y: usize, t: &str, e: usize, c: u32, max: usize, linhas: usize) -> usize {
        let cabem = (max / (8 * e).max(1)).max(1);
        let mut l: Vec<String> = vec![String::new()];
        for p in t.split_whitespace() {
            let atual = l.last_mut().unwrap();
            if atual.is_empty() {
                atual.push_str(p);
            } else if atual.chars().count() + 1 + p.chars().count() <= cabem {
                atual.push(' ');
                atual.push_str(p);
            } else {
                l.push(p.to_owned());
            }
        }
        let n = l.len().min(linhas);
        for (i, s) in l.iter().take(n).enumerate() {
            let s = if i == n - 1 && l.len() > n { format!("{s}…") } else { s.clone() };
            self.texto_cabe(x, y + i * 10 * e, &s, e, c, max);
        }
        n
    }

    /// Barra de progresso de 0 a 1 em segmentos (pixel art).
    pub fn barra(&mut self, x: usize, y: usize, w: usize, h: usize, frac: f64, c: u32) {
        let seg = 6 * self.dp;
        let folga = self.dp;
        let n = w / (seg + folga);
        let acesos = (frac.clamp(0.0, 1.0) * n as f64).round() as usize;
        for i in 0..n {
            self.ret(x + i * (seg + folga), y, seg, h, if i < acesos { c } else { cor::SURFACE2 });
        }
    }
}

/// Bom / atenção / ruim (pedido do Rafael), com a direção quando sai da faixa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nota {
    Bom,
    AtencaoBaixo,
    AtencaoAlto,
    RuimBaixo,
    RuimAlto,
    SemFaixa,
}

/// Fora da faixa por até 25 % da largura dela = atenção; mais que isso = ruim.
pub fn nota(v: &ValorCampo) -> Nota {
    match (v.estado, v.faixa, v.numero) {
        (Estado::Normal, _, _) => Nota::Bom,
        (Estado::Baixo, Some((min, max)), Some(n)) => {
            if min - n > 0.25 * (max - min) { Nota::RuimBaixo } else { Nota::AtencaoBaixo }
        }
        (Estado::Alto, Some((min, max)), Some(n)) => {
            if n - max > 0.25 * (max - min) { Nota::RuimAlto } else { Nota::AtencaoAlto }
        }
        _ => Nota::SemFaixa,
    }
}

pub fn nota_texto(n: Nota) -> (&'static str, u32) {
    match n {
        Nota::Bom => ("BOM", cor::BOM),
        Nota::AtencaoBaixo => ("ATENÇÃO: BAIXO", cor::ATENCAO),
        Nota::AtencaoAlto => ("ATENÇÃO: ALTO", cor::ATENCAO),
        Nota::RuimBaixo => ("RUIM: BAIXO", cor::RUIM),
        Nota::RuimAlto => ("RUIM: ALTO", cor::RUIM),
        Nota::SemFaixa => ("", cor::MUTED),
    }
}

fn faixa_texto(v: &ValorCampo) -> String {
    match v.faixa {
        Some((a, b)) => format!("{} a {} {}", fmt(a), fmt(b), v.unidade),
        None => String::new(),
    }
}

fn fmt(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 { format!("{}", v as i64) } else { format!("{v:.1}") }
}

/// Situação da conexão (o topo e a tela Início mostram em palavras).
#[derive(Debug, Clone, PartialEq)]
pub enum Conexao {
    SemCabo,
    CaboAchado,
    PedindoPermissao,
    /// Acordando a central: fração do progresso e a etapa em palavras.
    Acordando(f64, String),
    /// Central reconhecida de fato (identificação lida).
    Reconhecida { simulador: bool, identificacao: Vec<String>, baud: u32 },
    Perdida(String),
}

impl Conexao {
    /// Só leitura do CARRO DE VERDADE vai para a telemetria, o spool do PC e as IAs: a simulação nunca (dado falso
    /// treinaria as IAs errado; achado de 09/12/2026).
    pub fn grava_telemetria(&self) -> bool {
        matches!(self, Conexao::Reconhecida { simulador: false, .. })
    }
}

/// Telas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pagina {
    Inicio,
    Painel,
    Roteiro,
    Sensores,
    Saude,
    Dirigir,
    Relatorio,
    Ajustes,
    Cuidados,
}

/// Para que o teclado numérico foi aberto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParaTeclado {
    LitrosDaBomba,
    Odometro,
}

/// Uma área tocável e o que ela faz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    Conectar,
    Simular,
    Desconectar,
    Ir(Pagina),
    LerFalhas,
    ZerarTrajeto,
    LerTodos,
    RecomecarRoteiro,
    PaginaSensores(i8),
    SalvarRelatorio,
    TanqueCheio,
    Tecla(char),
    TecladoOk,
    TecladoCancelar,
    AlternarVoz,
    TestarVoz,
    TanqueCapacidade(i8),
    SelecionarItem(usize),
    FeitoHoje,
    InformarOdometro,
}

#[derive(Debug, Clone, Copy)]
pub struct Botao {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
    pub acao: Acao,
}

impl Botao {
    pub fn contem(&self, x: usize, y: usize) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Tudo que a tela mostra.
pub struct Modelo {
    pub pagina: Pagina,
    pub conexao: Conexao,
    /// Últimos valores por grupo.
    pub grupos: std::collections::BTreeMap<u8, Vec<ValorCampo>>,
    pub falhas: Option<Result<Vec<String>, String>>,
    pub aviso: Option<String>,
    pub hora: String,
    pub trajeto: Trajeto,
    pub achados: Vec<Achado>,
    pub roteiro: Roteiro,
    /// Varredura de "reler todos": (feitos, total, recusados).
    pub varredura: Option<(usize, usize, Vec<u8>)>,
    pub pagina_sensores: usize,
    pub ajustes: Ajustes,
    /// Teclado numérico aberto (litros da bomba): o que já foi digitado.
    pub teclado: Option<String>,
    pub teclado_para: ParaTeclado,
    pub cuidados: Cuidados,
    pub item_sel: Option<usize>,
    /// Hoje em dias desde 1970 (horário de Brasília).
    pub hoje: i64,
}

impl Modelo {
    pub fn novo() -> Self {
        Modelo {
            pagina: Pagina::Inicio,
            conexao: Conexao::SemCabo,
            grupos: Default::default(),
            falhas: None,
            aviso: None,
            hora: String::new(),
            trajeto: Trajeto::novo(1.0),
            achados: Vec::new(),
            roteiro: Roteiro::default(),
            varredura: None,
            pagina_sensores: 0,
            ajustes: Ajustes::default(),
            teclado: None,
            teclado_para: ParaTeclado::LitrosDaBomba,
            cuidados: Cuidados::default(),
            item_sel: None,
            hoje: 0,
        }
    }

    fn valor(&self, g: u8, c: u8) -> Option<&ValorCampo> {
        self.grupos.get(&g)?.iter().find(|v| v.campo == c)
    }
}

/// Desenha a tela inteira e devolve os botões (para o toque).
pub fn desenhar(m: &Modelo, q: &mut Quadro) -> Vec<Botao> {
    q.px.fill(cor::BG);
    let d = q.dp;
    let mut botoes = Vec::new();
    topo(m, q);
    let (y0, mut y1) = (44 * d, q.alt - 60 * d);
    if m.aviso.is_some() {
        y1 -= 30 * d; // o aviso ocupa uma faixa própria, não cobre a tela
    }
    match m.pagina {
        Pagina::Inicio => inicio(m, q, y0, y1, &mut botoes),
        Pagina::Painel => painel(m, q, y0, y1, &mut botoes),
        Pagina::Saude => saude(m, q, y0, y1, &mut botoes),
        Pagina::Roteiro => pagina_roteiro(m, q, y0, y1, &mut botoes),
        Pagina::Sensores => sensores(m, q, y0, y1, &mut botoes),
        Pagina::Dirigir => dirigir(m, q, y0, y1),
        Pagina::Relatorio => pagina_relatorio(m, q, y0, y1, &mut botoes),
        Pagina::Ajustes => pagina_ajustes(m, q, y0, y1, &mut botoes),
        Pagina::Cuidados => pagina_cuidados(m, q, y0, y1, &mut botoes),
    }
    if let Some(dig) = &m.teclado {
        // o teclado cobre a tela: só os botões dele valem
        botoes.clear();
        let pergunta = match m.teclado_para {
            ParaTeclado::LitrosDaBomba => "Quantos litros a BOMBA marcou? (no 1º tanque cheio, toque OK sem número)",
            ParaTeclado::Odometro => "Quantos km o PAINEL do carro mostra agora? (o hodômetro total)",
        };
        teclado(q, dig, pergunta, &mut botoes);
        return botoes;
    }
    barra_baixo(m, q, &mut botoes);
    if let Some(a) = &m.aviso {
        let h = 28 * d;
        q.ret(0, y1 + 2 * d, q.larg, h, cor::SURFACE2);
        q.ret(0, y1 + 2 * d, 4 * d, h, cor::ATENCAO);
        q.texto_cabe(12 * d, y1 + 8 * d, a, 2, cor::TEXT, q.larg - 24 * d);
    }
    botoes
}

fn topo(m: &Modelo, q: &mut Quadro) {
    let d = q.dp;
    q.ret(0, 0, q.larg, 40 * d, cor::SURFACE);
    q.ret(0, 40 * d, q.larg, 2 * d, cor::BORDER);
    q.ret(12 * d, 12 * d, 16 * d, 16 * d, cor::ACCENT);
    q.texto(36 * d, 12 * d, "UNIVO INJEÇÃO", 2, cor::TEXT);
    let (txt, c) = match &m.conexao {
        Conexao::SemCabo => ("SEM CABO".to_owned(), cor::MUTED),
        Conexao::CaboAchado => ("CABO ACHADO: TOQUE EM CONECTAR".to_owned(), cor::ACCENT_TEXT),
        Conexao::PedindoPermissao => ("PERMITA O USB NA TELA".to_owned(), cor::ATENCAO),
        Conexao::Acordando(..) => ("CHAMANDO A CENTRAL…".to_owned(), cor::ATENCAO),
        Conexao::Reconhecida { simulador: true, .. } => ("SIMULAÇÃO (SEM CARRO)".to_owned(), cor::ACCENT_TEXT),
        Conexao::Reconhecida { .. } => ("CARRO RECONHECIDO".to_owned(), cor::BOM),
        Conexao::Perdida(_) => ("CONEXÃO PERDIDA".to_owned(), cor::RUIM),
    };
    let w = Quadro::largura_texto(&txt, 2) + 28 * d + Quadro::largura_texto(&m.hora, 2);
    let x = q.larg.saturating_sub(w + 12 * d);
    q.ret(x, 16 * d, 8 * d, 8 * d, c);
    q.texto(x + 14 * d, 12 * d, &txt, 2, c);
    q.texto(q.larg - 12 * d - Quadro::largura_texto(&m.hora, 2), 12 * d, &m.hora, 2, cor::MUTED);
}

/// Altura de uma luz: normal (com a dica) ou compacta (com aviso na tela, sem a dica).
fn alt_luz(compacta: bool) -> usize {
    if compacta { 44 } else { 58 }
}

#[allow(clippy::too_many_arguments)]
fn luz(q: &mut Quadro, x: usize, y: usize, w: usize, n: &str, titulo: &str, estado: &str, c: u32, dica: &str, compacta: bool) {
    let d = q.dp;
    let h = alt_luz(compacta) * d;
    q.ret(x, y, w, h, cor::SURFACE);
    q.moldura(x, y, w, h, 2 * d, if c == cor::MUTED { cor::BORDER } else { c });
    let lado = h - 18 * d;
    q.ret(x + 10 * d, y + 9 * d, lado, lado, c);
    q.texto(x + 10 * d + lado / 2 - 12, y + 9 * d + lado / 2 - 12, n, 3, cor::BG);
    q.texto(x + 60 * d, y + 6 * d, titulo, 2, cor::MUTED);
    q.texto_cabe(x + 60 * d, y + 18 * d, estado, 3, c, w - 72 * d);
    if !compacta {
        q.texto_cabe(x + 60 * d, y + 40 * d, dica, 2, cor::MUTED, w - 72 * d);
    }
}

fn botao(q: &mut Quadro, b: &mut Vec<Botao>, x: usize, y: usize, w: usize, t: &str, primario: bool, acao: Acao) {
    let d = q.dp;
    let h = 48 * d;
    if primario {
        q.ret(x, y, w, h, cor::ACCENT);
    } else {
        q.ret(x, y, w, h, cor::BG);
        q.moldura(x, y, w, h, 2 * d, cor::BORDER);
    }
    let tw = Quadro::largura_texto(t, 2);
    q.texto(x + w.saturating_sub(tw) / 2, y + 16 * d, t, 2, if primario { cor::ON_ACCENT } else { cor::ACCENT_TEXT });
    b.push(Botao { x, y, w, h, acao });
}

fn inicio(m: &Modelo, q: &mut Quadro, y0: usize, y1: usize, b: &mut Vec<Botao>) {
    let d = q.dp;
    let (x, w) = (12 * d, q.larg - 24 * d);
    let cp = m.aviso.is_some();
    let passo = (alt_luz(cp) + 6) * d;
    let (cabo, c1, dica1) = match &m.conexao {
        Conexao::SemCabo => ("Não achado", cor::MUTED, "Ligue o cabo azul na tomada embaixo do painel (lado do motorista) e no hub."),
        Conexao::Reconhecida { simulador: true, .. } => ("Não usado (simulação)", cor::MUTED, "A simulação não precisa de cabo."),
        Conexao::PedindoPermissao => ("Achado: toque em PERMITIR", cor::ATENCAO, "O Android pergunta uma vez se o app pode usar o cabo."),
        _ => ("Achado", cor::BOM, "Cabo KKL (chip FTDI) pronto."),
    };
    luz(q, x, y0 + 6 * d, w, "1", "CABO USB", cabo, c1, dica1, cp);
    let (carro, c2, dica2) = match &m.conexao {
        Conexao::Acordando(_, etapa) => (etapa.as_str(), cor::ATENCAO, "Leva de 2 a 15 segundos. Não desligue a chave."),
        Conexao::Reconhecida { simulador, baud, .. } => (
            if *simulador { "Carro de mentira (simulação)" } else { "Respondeu" },
            cor::BOM,
            if *baud == 10400 { "Velocidade da linha: 10400." } else { "Velocidade da linha: 9600." },
        ),
        Conexao::Perdida(e) => (e.as_str(), cor::RUIM, "Confira o cabo e se a chave está ligada; depois toque em CONECTAR."),
        _ => ("Esperando", cor::MUTED, "Gire a chave até acender o painel. Para conectar NÃO precisa ligar o motor."),
    };
    luz(q, x, y0 + 6 * d + passo, w, "2", "CARRO", carro, c2, dica2, cp);
    let (central, c3) = match &m.conexao {
        Conexao::Reconhecida { identificacao, .. } => (identificacao.join("  "), cor::BOM),
        _ => ("Ainda não reconhecida".to_owned(), cor::MUTED),
    };
    luz(q, x, y0 + 6 * d + 2 * passo, w, "3", "CENTRAL DA INJEÇÃO", &central, c3, "Reconhecida = o app leu o nome e o número da peça da central.", cp);
    if let Conexao::Acordando(frac, _) = m.conexao {
        q.barra(x, y0 + 6 * d + 3 * passo, w, 8 * d, frac, cor::ACCENT);
    }
    let by = y1 - 52 * d;
    let bw = (w - 12 * d) / 3;
    match m.conexao {
        Conexao::Reconhecida { .. } => {
            botao(q, b, x, by, bw, "VER O PAINEL", true, Acao::Ir(Pagina::Painel));
            botao(q, b, x + bw + 6 * d, by, bw, "VER AS FALHAS", false, Acao::Ir(Pagina::Saude));
            botao(q, b, x + 2 * (bw + 6 * d), by, bw, "DESCONECTAR", false, Acao::Desconectar);
        }
        Conexao::Acordando(..) => {}
        _ => {
            botao(q, b, x, by, bw * 2 + 6 * d, "CONECTAR AO CARRO", true, Acao::Conectar);
            botao(q, b, x + 2 * (bw + 6 * d), by, bw, "SIMULAÇÃO", false, Acao::Simular);
        }
    }
}

/// Uma casa de sensor: título, valor grande, nota em palavras e a faixa boa.
fn casa(q: &mut Quadro, x: usize, y: usize, w: usize, h: usize, titulo: &str, v: Option<&ValorCampo>) {
    let d = q.dp;
    let n = v.map(nota).unwrap_or(Nota::SemFaixa);
    let (nt, nc) = nota_texto(n);
    q.ret(x, y, w, h, cor::SURFACE);
    let borda = if matches!(n, Nota::Bom | Nota::SemFaixa) { cor::BORDER } else { nc };
    q.moldura(x, y, w, h, if borda == cor::BORDER { 2 * d } else { 4 * d }, borda);
    q.texto_cabe(x + 8 * d, y + 8 * d, &titulo.to_uppercase(), 2, cor::MUTED, w - 16 * d);
    match v {
        Some(v) => {
            let valor = v.texto.split(' ').next().unwrap_or("").to_owned();
            let ew = q.texto(x + 8 * d, y + 24 * d, &valor, 4, if n == Nota::Bom { cor::TEXT } else { nc });
            q.texto(x + 12 * d + ew, y + 40 * d, v.unidade, 2, cor::MUTED);
            q.texto_cabe(x + 8 * d, y + h - 46 * d, nt, 2, nc, w - 16 * d);
            if !faixa_texto(v).is_empty() {
                q.texto(x + 8 * d, y + h - 30 * d, "FAIXA BOA:", 1, cor::MUTED);
                q.texto_cabe(x + 8 * d, y + h - 22 * d, &faixa_texto(v), 2, cor::MUTED, w - 16 * d);
            }
        }
        None => {
            q.texto(x + 8 * d, y + 24 * d, "—", 4, cor::MUTED);
            q.texto(x + 8 * d, y + h - 22 * d, "sem leitura", 2, cor::MUTED);
        }
    }
}

fn painel(m: &Modelo, q: &mut Quadro, y0: usize, y1: usize, b: &mut Vec<Botao>) {
    let d = q.dp;
    let (x, w) = (12 * d, q.larg - 24 * d);
    let h = y1 - y0 - 8 * d;
    // conta-giros: 2/5 da largura
    let gw = w * 2 / 5;
    q.ret(x, y0 + 4 * d, gw, h, cor::SURFACE);
    q.moldura(x, y0 + 4 * d, gw, h, 2 * d, cor::BORDER);
    q.texto(x + 12 * d, y0 + 12 * d, "CONTA-GIROS", 2, cor::MUTED);
    let rpm = m.valor(1, 1);
    let rn = rpm.and_then(|v| v.numero).unwrap_or(0.0);
    let txt = rpm.map_or("—".to_owned(), |_| format!("{}", rn.round() as i64));
    let ew = q.texto(x + 12 * d, y0 + 30 * d, &txt, 8, cor::TEXT);
    q.texto(x + 16 * d + ew, y0 + 62 * d, "rpm", 2, cor::MUTED);
    q.barra(x + 12 * d, y0 + 84 * d, gw - 24 * d, 14 * d, rn / 6500.0, if rn > 6000.0 { cor::RUIM } else { cor::ACCENT });
    q.texto(x + 12 * d, y0 + 102 * d, "0", 2, cor::MUTED);
    q.texto(x + gw - 12 * d - Quadro::largura_texto("6500", 2), y0 + 102 * d, "6500", 2, cor::MUTED);
    let dica = match rpm.and_then(|v| v.numero) {
        None => "Conecte ao carro para ver.",
        Some(r) if r < 1.0 => "Motor desligado. Ligue o motor para medir a marcha lenta.",
        Some(r) if r < 1200.0 => "Marcha lenta. Bom: 800 a 900 rpm com o motor quente.",
        Some(_) => "Acelerado.",
    };
    q.texto_quebrado(x + 12 * d, y0 + 116 * d, dica, 2, cor::ATENCAO, gw - 24 * d, 2);
    let vel = m.valor(5, 3);
    q.texto(x + 12 * d, y0 + 144 * d, "VELOCÍMETRO", 2, cor::MUTED);
    let vt = vel.map_or("—".to_owned(), |v| v.texto.clone());
    q.texto(x + 12 * d, y0 + 158 * d, &vt, 3, cor::TEXT);
    let t = &m.trajeto;
    let cons = match carro_dados_l100(t, &m.grupos) {
        Some(l100) => format!("CONSUMO {l100:.1} L/100 km"),
        None => format!("CONSUMO {:.2} L/h", t.l_h),
    };
    q.texto(x + gw / 2, y0 + 144 * d, &cons, 2, cor::ACCENT_TEXT);
    q.texto(x + gw / 2, y0 + 162 * d, &format!("trajeto {:.1} km  {:.2} L", t.km, t.litros), 2, cor::MUTED);
    let aut = match m.ajustes.autonomia_km(t.media()) {
        Some(km) => format!("autonomia ~{km:.0} km{}", if m.ajustes.calibrado() { "" } else { " (estimada)" }),
        None => "autonomia: marque o TANQUE CHEIO em AJUSTES".into(),
    };
    q.texto_cabe(x + gw / 2, y0 + 178 * d, &aut, 1, cor::MUTED, gw / 2 - 12 * d);
    let bw = gw - 24 * d;
    botao(q, b, x + 12 * d, y0 + h - 50 * d, bw, "ZERAR TRAJETO", false, Acao::ZerarTrajeto);
    // 6 casas à direita (3×2)
    let cx = x + gw + 8 * d;
    let cw = (w - gw - 8 * d - 16 * d) / 3;
    let ch = (h - 8 * d) / 2;
    let casas: [(&str, u8, u8); 6] = [
        ("Água do motor", 1, 2),
        ("Bateria", 4, 2),
        ("Mistura (lambda)", 1, 3),
        ("Injeção", 2, 3),
        ("Coletor (vácuo)", 2, 4),
        ("Ar da admissão", 4, 4),
    ];
    for (i, (t, g, c)) in casas.iter().enumerate() {
        let (col, lin) = (i % 3, i / 3);
        casa(q, cx + col * (cw + 8 * d), y0 + 4 * d + lin * (ch + 8 * d), cw, ch, t, m.valor(*g, *c));
    }
}

/// L/100 km instantâneo (só andando).
fn carro_dados_l100(t: &Trajeto, l: &Leituras) -> Option<f64> {
    crate::diagnostico::litros_100km(t.l_h, l.velocidade().unwrap_or(0.0))
}

fn cor_nota(n: u8) -> (u32, &'static str) {
    match n {
        0 => (cor::BOM, "BOM"),
        1 => (cor::ATENCAO, "ATENÇÃO"),
        _ => (cor::RUIM, "RUIM"),
    }
}

fn pagina_roteiro(m: &Modelo, q: &mut Quadro, y0: usize, y1: usize, b: &mut Vec<Botao>) {
    let d = q.dp;
    let x = 12 * d;
    let lw = 150 * d;
    let r = &m.roteiro;
    let atual = Etapa::TODAS.iter().position(|&e| e == r.etapa).unwrap_or(0);
    for (i, e) in Etapa::TODAS.iter().enumerate() {
        let y = y0 + 6 * d + i * 30 * d;
        let (fundo, c) = if i == atual {
            (cor::ACCENT, cor::ON_ACCENT)
        } else if i < atual {
            (cor::SURFACE, cor::BOM)
        } else {
            (cor::SURFACE, cor::MUTED)
        };
        q.ret(x, y, lw, 26 * d, fundo);
        q.texto(x + 6 * d, y + 5 * d, e.titulo(), 2, c);
    }
    botao(q, b, x, y1 - 52 * d, lw, "RECOMEÇAR", false, Acao::RecomecarRoteiro);
    let cx = x + lw + 12 * d;
    let cw = q.larg - cx - 12 * d;
    if !matches!(m.conexao, Conexao::Reconhecida { .. }) {
        q.texto_quebrado(cx, y0 + 10 * d, "Primeiro conecte ao carro (INÍCIO > CONECTAR) ou use a SIMULAÇÃO.", 3, cor::ATENCAO, cw, 3);
        return;
    }
    let n = q.texto_quebrado(cx, y0 + 6 * d, r.etapa.instrucao(), 3, cor::TEXT, cw, 3);
    let mut y = y0 + 6 * d + n * 15 * d + 4 * d;
    if !r.falta.is_empty() && r.etapa != Etapa::Pronto {
        q.texto_cabe(cx, y, &r.falta, 2, cor::ATENCAO, cw);
        y += 14 * d;
    }
    q.barra(cx, y, cw, 10 * d, r.progresso(&m.grupos), cor::ACCENT);
    y += 18 * d;
    for md in r.medidas.iter().rev().take(((y1 - 60 * d).saturating_sub(y)) / (22 * d)).collect::<Vec<_>>().into_iter().rev() {
        let (c, t) = cor_nota(md.nota);
        let w1 = q.texto(cx, y, t, 2, c);
        q.texto_cabe(cx + w1 + 8 * d, y, &format!("{}: {} ({})", md.nome, md.valor, md.faixa), 2, cor::TEXT, cw - w1 - 8 * d);
        y += 22 * d;
    }
}

fn sensores(m: &Modelo, q: &mut Quadro, y0: usize, y1: usize, b: &mut Vec<Botao>) {
    let d = q.dp;
    let (x, w) = (12 * d, q.larg - 24 * d);
    let bw = w / 3;
    botao(q, b, x, y0 + 4 * d, bw, "RELER TODOS OS SENSORES", true, Acao::LerTodos);
    botao(q, b, x + bw + 8 * d, y0 + 4 * d, bw / 2 - 4 * d, "ANTERIOR", false, Acao::PaginaSensores(-1));
    botao(q, b, x + bw + bw / 2 + 12 * d, y0 + 4 * d, bw / 2 - 4 * d, "PRÓXIMA", false, Acao::PaginaSensores(1));
    let mut y = y0 + 58 * d;
    if let Some((feitos, total, recusados)) = &m.varredura {
        q.barra(x, y, w, 8 * d, *feitos as f64 / (*total).max(1) as f64, cor::ACCENT);
        let txt = if feitos < total {
            format!("Lendo {feitos} de {total} grupos…")
        } else {
            format!("{} grupos lidos; a central não tem {} deles (normal).", total - recusados.len(), recusados.len())
        };
        q.texto(x, y + 12 * d, &txt, 2, cor::MUTED);
        y += 30 * d;
    }
    let linhas: Vec<(&u8, &ValorCampo)> = m.grupos.iter().flat_map(|(g, vs)| vs.iter().map(move |v| (g, v))).collect();
    if linhas.is_empty() {
        q.texto(x, y, "Sem leituras. Conecte e toque em RELER TODOS OS SENSORES.", 2, cor::MUTED);
        return;
    }
    let por_coluna = ((y1 - y) / (20 * d)).max(1);
    let colunas = 2;
    let por_pagina = por_coluna * colunas;
    let paginas = linhas.len().div_ceil(por_pagina);
    let pg = m.pagina_sensores.min(paginas - 1);
    let cw = w / colunas;
    for (i, (g, v)) in linhas.iter().skip(pg * por_pagina).take(por_pagina).enumerate() {
        let (col, lin) = (i / por_coluna, i % por_coluna);
        let (lx, ly) = (x + col * cw, y + lin * 20 * d);
        let (nt, c) = nota_texto(nota(v));
        let txt = format!("{g:03} {}: {}", v.nome, v.texto);
        let tw = Quadro::largura_texto(nt, 2);
        q.texto_cabe(lx, ly, &txt, 2, if nt.is_empty() { cor::TEXT } else { c }, cw - tw - 16 * d);
        q.texto(lx + cw - tw - 8 * d, ly, nt, 2, c);
    }
    q.texto(q.larg - 140 * d, y0 + 20 * d, &format!("pág. {}/{}", pg + 1, paginas), 2, cor::MUTED);
}

fn dirigir(m: &Modelo, q: &mut Quadro, y0: usize, y1: usize) {
    let d = q.dp;
    let (x, w) = (12 * d, q.larg - 24 * d);
    let l = &m.grupos;
    let col = w / 3;
    let grande = |q: &mut Quadro, cx: usize, titulo: &str, valor: String, unid: &str, c: u32| {
        q.texto(cx, y0 + 8 * d, titulo, 2, cor::MUTED);
        let ew = q.texto(cx, y0 + 26 * d, &valor, 10, c);
        q.texto(cx + ew + 6 * d, y0 + 26 * d + 50 * d, unid, 3, cor::MUTED);
    };
    let vel = l.velocidade().map_or("—".into(), |v| format!("{v:.0}"));
    grande(q, x, "VELOCIDADE", vel, "km/h", cor::TEXT);
    let rpm = l.rpm().map_or("—".into(), |v| format!("{v:.0}"));
    grande(q, x + col, "ROTAÇÃO", rpm, "rpm", cor::TEXT);
    let ag = l.agua();
    let cag = match ag {
        Some(a) if a > 110.0 => cor::RUIM,
        Some(a) if a < 80.0 => cor::BAIXO,
        Some(_) => cor::BOM,
        None => cor::MUTED,
    };
    grande(q, x + 2 * col, "ÁGUA", ag.map_or("—".into(), |v| format!("{v:.0}")), "°C", cag);
    let y = y0 + 120 * d;
    let cons = match carro_dados_l100(&m.trajeto, l) {
        Some(v) => format!("{v:.1} L/100 km"),
        None => format!("{:.2} L/h", m.trajeto.l_h),
    };
    q.texto(x, y, "CONSUMO AGORA", 2, cor::MUTED);
    q.texto(x, y + 14 * d, &cons, 4, cor::ACCENT_TEXT);
    q.texto(x + col, y, "MÉDIA DO TRAJETO", 2, cor::MUTED);
    let med = m.trajeto.media().map_or("—".into(), |v| format!("{v:.1} L/100"));
    q.texto(x + col, y + 14 * d, &med, 4, cor::TEXT);
    q.texto(x + col, y + 48 * d, &m.ajustes.autonomia_km(m.trajeto.media()).map_or("autonomia: —".into(), |k| format!("autonomia ~{k:.0} km")), 2, cor::MUTED);
    q.texto(x + 2 * col, y, "BATERIA", 2, cor::MUTED);
    q.texto(x + 2 * col, y + 14 * d, &l.bateria().map_or("—".into(), |v| format!("{v:.1} V")), 4, cor::TEXT);
    let ya = y + 60 * d;
    match m.achados.first() {
        Some(a) => {
            let c = if a.gravidade == carro_dados::Estado::Alto { cor::RUIM } else { cor::ATENCAO };
            q.ret(x, ya, w, (y1 - ya).saturating_sub(6 * d), cor::SURFACE);
            q.moldura(x, ya, w, (y1 - ya).saturating_sub(6 * d), 4 * d, c);
            q.texto_quebrado(x + 12 * d, ya + 10 * d, &a.frase, 3, c, w - 24 * d, 2);
            q.texto_quebrado(x + 12 * d, ya + 44 * d, &format!("Verificar: {}", a.verificar), 2, cor::TEXT, w - 24 * d, 2);
        }
        None => {
            q.texto(x, ya + 10 * d, "Tudo normal. Não mexa no celular dirigindo: os avisos são falados.", 2, cor::BOM);
        }
    }
}

fn pagina_relatorio(m: &Modelo, q: &mut Quadro, y0: usize, y1: usize, b: &mut Vec<Botao>) {
    let d = q.dp;
    let (x, w) = (12 * d, q.larg - 24 * d);
    let id = match &m.conexao {
        Conexao::Reconhecida { identificacao, .. } => identificacao.clone(),
        _ => Vec::new(),
    };
    let falhas = match &m.falhas {
        Some(Ok(f)) => f.clone(),
        _ => Vec::new(),
    };
    let texto = crate::diagnostico::relatorio(&m.trajeto, &m.achados, &falhas, &id);
    let mut y = y0 + 6 * d;
    for linha in texto.lines() {
        if y + 20 * d > y1 - 56 * d {
            break;
        }
        let n = q.texto_quebrado(x, y, linha, 2, if linha.starts_with('-') { cor::ATENCAO } else { cor::TEXT }, w, 2);
        y += n * 20 * d + 2 * d;
    }
    botao(q, b, x, y1 - 52 * d, w / 2, "SALVAR O RELATÓRIO", true, Acao::SalvarRelatorio);
}

fn pagina_cuidados(m: &Modelo, q: &mut Quadro, y0: usize, y1: usize, b: &mut Vec<Botao>) {
    let d = q.dp;
    let (x, w) = (12 * d, q.larg - 24 * d);
    let c = &m.cuidados;
    let odo = c.odometro.map_or("Hodômetro: informe em KM DO PAINEL".into(), |o| format!("Hodômetro ~{o:.0} km"));
    let uso = if c.uso.horas_motor < 5.0 {
        "sem dados de uso ainda: óleo pela metade do prazo"
    } else if c.uso.severo() {
        "uso SEVERO (muita marcha lenta): óleo pela metade do prazo"
    } else {
        "uso normal"
    };
    q.texto_cabe(x, y0 + 6 * d, &format!("{odo} · {uso}"), 2, cor::MUTED, w);
    let lista = c.ordem(m.hoje);
    let lin = 19 * d;
    let topo = y0 + 22 * d;
    let cabem = ((y1 - 58 * d).saturating_sub(topo)) / lin;
    let col_w = w / 2;
    for (k, (i, sit)) in lista.iter().enumerate().take(cabem * 2) {
        let it = &c.itens[*i];
        let (cx, cy) = (x + (k / cabem) * col_w, topo + (k % cabem) * lin);
        let sel = m.item_sel == Some(*i);
        if sel {
            q.ret(cx, cy, col_w - 6 * d, lin - 2 * d, cor::SURFACE2);
            q.moldura(cx, cy, col_w - 6 * d, lin - 2 * d, 2 * d, cor::ACCENT);
        }
        let (cor_t, estado, frac) = match sit {
            Situacao::SemRegistro => (cor::MUTED, "quando foi feito?".to_owned(), 0.0),
            Situacao::Prazo(f, t) => (
                if *f >= 1.0 { cor::RUIM } else if *f >= 0.8 { cor::ATENCAO } else { cor::BOM },
                if *f >= 1.0 { format!("VENCIDO ({t})") } else { t.clone() },
                *f,
            ),
        };
        q.barra(cx + 4 * d, cy + 4 * d, 36 * d, 8 * d, frac.min(1.0), cor_t);
        q.texto_cabe(cx + 46 * d, cy + 3 * d, &format!("{}: {estado}", it.nome), 1, cor_t, col_w - 56 * d);
        q.texto_cabe(cx + 46 * d, cy + 11 * d, it.como, 1, cor::MUTED, col_w - 56 * d);
        b.push(Botao { x: cx, y: cy, w: col_w - 6 * d, h: lin - 2 * d, acao: Acao::SelecionarItem(*i) });
    }
    let bw = (w - 16 * d) / 3;
    let by = y1 - 52 * d;
    let nome = m.item_sel.map(|i| c.itens[i].nome).unwrap_or("toque num item");
    botao(q, b, x, by, bw, "FEITO HOJE", m.item_sel.is_some(), Acao::FeitoHoje);
    q.texto_quebrado(x + bw + 8 * d, by + 8 * d, nome, 2, cor::TEXT, bw, 2);
    botao(q, b, x + 2 * (bw + 8 * d), by, bw, "KM DO PAINEL", false, Acao::InformarOdometro);
}

fn pagina_ajustes(m: &Modelo, q: &mut Quadro, y0: usize, y1: usize, b: &mut Vec<Botao>) {
    let d = q.dp;
    let (x, w) = (12 * d, q.larg - 24 * d);
    let a = &m.ajustes;
    let mut y = y0 + 8 * d;
    q.texto(x, y, "COMBUSTÍVEL", 2, cor::MUTED);
    y += 16 * d;
    let cal = if a.calibrado() {
        format!("Consumo CALIBRADO ({} vez(es); fator {:.2}).", a.calibracoes, a.fator)
    } else {
        "Consumo ESTIMADO: para calibrar, toque em TANQUE CHEIO sempre que encher o tanque até o bico desarmar.".into()
    };
    let n = q.texto_quebrado(x, y, &cal, 2, if a.calibrado() { cor::BOM } else { cor::ATENCAO }, w, 2);
    y += n * 20 * d + 4 * d;
    let rest = a.restante_l().map_or("No tanque: desconhecido (marque um tanque cheio)".into(), |r| format!("No tanque: ~{r:.1} L de {:.0} L (contados {:.1} L desde o último cheio)", a.tanque_l, a.desde_cheio_l));
    q.texto_cabe(x, y, &rest, 2, cor::TEXT, w);
    y += 24 * d;
    let bw = (w - 24 * d) / 4;
    botao(q, b, x, y, bw, "TANQUE CHEIO", true, Acao::TanqueCheio);
    botao(q, b, x + bw + 8 * d, y, bw / 2 - 4 * d, "- 1 L", false, Acao::TanqueCapacidade(-1));
    botao(q, b, x + bw + bw / 2 + 12 * d, y, bw / 2 - 4 * d, "+ 1 L", false, Acao::TanqueCapacidade(1));
    q.texto(x + 2 * bw + 24 * d, y + 16 * d, &format!("tanque: {:.0} L", a.tanque_l), 2, cor::MUTED);
    y += 60 * d;
    q.texto(x, y, "AVISOS FALADOS (MODO DIRIGIR)", 2, cor::MUTED);
    y += 16 * d;
    botao(q, b, x, y, bw, if a.voz { "VOZ: LIGADA" } else { "VOZ: DESLIGADA" }, a.voz, Acao::AlternarVoz);
    botao(q, b, x + bw + 8 * d, y, bw, "TESTAR A VOZ", false, Acao::TestarVoz);
    let _ = y1;
}

/// Teclado numérico (litros da bomba) desenhado por cima da tela.
fn teclado(q: &mut Quadro, dig: &str, pergunta: &str, b: &mut Vec<Botao>) {
    let d = q.dp;
    q.ret(0, 0, q.larg, q.alt, cor::BG);
    let x = 12 * d;
    q.texto_quebrado(x, 10 * d, pergunta, 2, cor::TEXT, q.larg - 24 * d, 2);
    let vis = if dig.is_empty() { "—".to_owned() } else { dig.to_owned() };
    q.texto(x, 40 * d, &vis, 5, cor::ACCENT_TEXT);
    let teclas = ["1", "2", "3", "4", "5", "6", "7", "8", "9", ",", "0", "<"];
    let (bw, bh) = ((q.larg - 24 * d - 3 * 8 * d) / 4, 44 * d);
    for (i, t) in teclas.iter().enumerate() {
        let (c, l) = (i % 3, i / 3);
        let (bx, by) = (x + c * (bw + 8 * d), 84 * d + l * (bh + 6 * d));
        q.ret(bx, by, bw, bh, cor::SURFACE2);
        q.moldura(bx, by, bw, bh, 2 * d, cor::BORDER);
        q.texto(bx + bw / 2 - 12, by + bh / 2 - 12, t, 3, cor::TEXT);
        let ch = if *t == "<" { '<' } else { t.chars().next().unwrap_or('0') };
        b.push(Botao { x: bx, y: by, w: bw, h: bh, acao: Acao::Tecla(ch) });
    }
    let cx = x + 3 * (bw + 8 * d);
    for (i, (t, a, prim)) in [("OK", Acao::TecladoOk, true), ("CANCELAR", Acao::TecladoCancelar, false)].iter().enumerate() {
        let by = 84 * d + i * 2 * (bh + 6 * d);
        let h = 2 * bh + 6 * d;
        q.ret(cx, by, bw, h, if *prim { cor::ACCENT } else { cor::SURFACE });
        q.moldura(cx, by, bw, h, 2 * d, cor::BORDER);
        let tw = Quadro::largura_texto(t, 3);
        q.texto(cx + bw.saturating_sub(tw) / 2, by + h / 2 - 12, t, 3, if *prim { cor::ON_ACCENT } else { cor::ACCENT_TEXT });
        b.push(Botao { x: cx, y: by, w: bw, h, acao: *a });
    }
}

/// O teclado aplica uma tecla ao texto digitado (no máximo 5 caracteres, uma vírgula).
pub fn digitar(dig: &mut String, t: char) {
    match t {
        '<' => {
            dig.pop();
        }
        ',' if !dig.contains(',') && !dig.is_empty() => dig.push(','),
        c if c.is_ascii_digit() && dig.len() < 7 => dig.push(c),
        _ => {}
    }
}

/// Litros digitados ("33,5" -> 33.5); vazio = None.
pub fn litros_digitados(dig: &str) -> Option<f64> {
    dig.replace(',', ".").parse::<f64>().ok().filter(|x| *x > 0.0)
}

fn saude(m: &Modelo, q: &mut Quadro, y0: usize, y1: usize, b: &mut Vec<Botao>) {
    let d = q.dp;
    let (x, w) = (12 * d, q.larg - 24 * d);
    q.texto(x, y0 + 8 * d, "FALHAS GRAVADAS NA CENTRAL", 2, cor::TEXT);
    q.texto(x, y0 + 28 * d, "Só a chave ligada basta (motor pode ficar desligado).", 2, cor::MUTED);
    let mut y = y0 + 44 * d;
    match &m.falhas {
        None => {
            q.texto(x, y, "Toque em LER AS FALHAS.", 2, cor::MUTED);
        }
        Some(Err(e)) => q.texto_cabe(x, y, e, 2, cor::RUIM, w),
        Some(Ok(l)) if l.is_empty() => {
            q.texto(x, y, "Nenhuma falha gravada. BOM.", 3, cor::BOM);
        }
        Some(Ok(l)) => {
            for f in l {
                if y + 20 * d > y1 - 60 * d {
                    break;
                }
                q.texto_cabe(x, y, f, 2, cor::ATENCAO, w);
                y += 22 * d;
            }
        }
    }
    botao(q, b, x, y1 - 52 * d, w / 2, "LER AS FALHAS", true, Acao::LerFalhas);
}

fn barra_baixo(m: &Modelo, q: &mut Quadro, b: &mut Vec<Botao>) {
    let d = q.dp;
    let y = q.alt - 56 * d;
    q.ret(0, y - 2 * d, q.larg, 2 * d, cor::BORDER);
    let itens = [
        ("INÍCIO", Acao::Ir(Pagina::Inicio)),
        ("PAINEL", Acao::Ir(Pagina::Painel)),
        ("ROTEIRO", Acao::Ir(Pagina::Roteiro)),
        ("SENSORES", Acao::Ir(Pagina::Sensores)),
        ("SAÚDE", Acao::Ir(Pagina::Saude)),
        ("DIRIGIR", Acao::Ir(Pagina::Dirigir)),
        ("RELATÓRIO", Acao::Ir(Pagina::Relatorio)),
        ("CUIDADOS", Acao::Ir(Pagina::Cuidados)),
        ("AJUSTES", Acao::Ir(Pagina::Ajustes)),
    ];
    let w = q.larg / itens.len();
    for (i, (t, a)) in itens.iter().enumerate() {
        let ativo = matches!(a, Acao::Ir(p) if *p == m.pagina);
        let bx = i * w;
        q.ret(bx, y, w, 56 * d, if ativo { cor::ACCENT } else { cor::SURFACE });
        let tw = Quadro::largura_texto(t, 2);
        q.texto(bx + w.saturating_sub(tw) / 2, y + 20 * d, t, 2, if ativo { cor::ON_ACCENT } else { cor::TEXT });
        b.push(Botao { x: bx, y, w, h: 56 * d, acao: *a });
    }
}

#[cfg(test)]
mod testes {
    #[test]
    fn maiuscula_acentuada_e_a_letra_base_com_acento_em_cima() {
        let i = Quadro::glifo('Í');
        assert_ne!(i[0], 0);
        assert_eq!(&i[1..], &BASIC_FONTS.get('I').unwrap()[..7]);
        assert_eq!(Quadro::glifo('Ç')[7], 0x18);
        assert_ne!(Quadro::glifo('Ã'), Quadro::glifo('Á'));
    }

    use super::*;

    fn v(n: f64, faixa: (f64, f64)) -> ValorCampo {
        ValorCampo { campo: 1, nome: "x".into(), texto: format!("{n}"), numero: Some(n), unidade: "", estado: carro_dados::estado(Some(carro_dados::Campo { nome: "x", faixa: Some(faixa) }), Some(n)), faixa: Some(faixa) }
    }

    #[test]
    fn teclado_numerico() {
        let mut d = String::new();
        for t in ['3', '3', ',', ',', '5', '<', '7'] {
            digitar(&mut d, t);
        }
        assert_eq!(d, "33,7");
        assert_eq!(litros_digitados(&d), Some(33.7));
        assert_eq!(litros_digitados(""), None);
        let mut v = String::new();
        digitar(&mut v, ',');
        assert_eq!(v, "", "vírgula no começo não entra");
    }

    #[test]
    fn simulacao_nunca_vai_para_a_telemetria() {
        let sim = Conexao::Reconhecida { simulador: true, identificacao: vec![], baud: 9600 };
        let cabo = Conexao::Reconhecida { simulador: false, identificacao: vec![], baud: 9600 };
        assert!(!sim.grava_telemetria() && cabo.grava_telemetria());
        assert!(!Conexao::SemCabo.grava_telemetria());
    }

    #[test]
    fn nota_bom_atencao_ruim() {
        assert_eq!(nota(&v(95.0, (80.0, 110.0))), Nota::Bom);
        assert_eq!(nota(&v(75.0, (80.0, 110.0))), Nota::AtencaoBaixo);
        assert_eq!(nota(&v(60.0, (80.0, 110.0))), Nota::RuimBaixo);
        assert_eq!(nota(&v(118.0, (80.0, 110.0))), Nota::RuimAlto);
    }

    #[test]
    fn todas_as_letras_da_tela_existem_na_fonte() {
        for ch in "UNIVO INJEÇÃO ÁÉÍÓÚÂÊÔÃÕÇáéíóúâêôãõç°—…".chars() {
            assert!(BASIC_FONTS.get(ch).or_else(|| LATIN_FONTS.get(ch)).is_some() || "—…".contains(ch), "{ch}");
        }
    }

    #[test]
    fn botoes_da_inicio_e_toque() {
        let m = Modelo::novo();
        let mut q = Quadro::novo(1600, 720, 2);
        let b = desenhar(&m, &mut q);
        let con = b.iter().find(|b| b.acao == Acao::Conectar).unwrap();
        assert!(con.contem(con.x + 1, con.y + 1));
        assert!(b.iter().any(|b| b.acao == Acao::Simular));
        assert!(con.h >= 96, "alvo de toque >= 48 dp");
    }
}

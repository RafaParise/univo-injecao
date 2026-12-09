//! Valores medidos e falhas da central VW (KW1281), em português.
//!
//! Fórmulas: PESQUISA §4 (as mesmas do Caruspex `decode_measurement` e do kw1281test). Fórmula desconhecida não
//! ganha unidade inventada: mostra `a·256+b` e a fórmula em hexadecimal.
//! Falhas: códigos VAG de 5 dígitos; 16384 + n = SAE P0nnn (tabela `docs/falhas-4lv.md`).

/// Um valor lido de um grupo (um dos 4 trios `fórmula, a, b` do bloco 0xE7).
#[derive(Debug, Clone, PartialEq)]
pub struct Valor {
    pub formula: u8,
    /// Número já calculado; `None` para bits e fórmulas desconhecidas.
    pub numero: Option<f64>,
    pub unidade: &'static str,
    /// Texto para a tela ("850 rpm", "11111111", "fórmula 0x3F: 1234").
    pub texto: String,
}

fn num(formula: u8, n: f64, unidade: &'static str, casas: usize) -> Valor {
    let texto = if unidade.is_empty() { format!("{n:.casas$}") } else { format!("{n:.casas$} {unidade}") };
    Valor { formula, numero: Some(n), unidade, texto }
}

/// Decodifica um trio `(fórmula, a, b)`.
pub fn decodificar(formula: u8, a: u8, b: u8) -> Valor {
    let (fa, fb) = (f64::from(a), f64::from(b));
    match formula {
        0x00 => Valor { formula, numero: None, unidade: "", texto: String::new() },
        0x01 => num(formula, 0.2 * fa * fb, "rpm", 0),
        0x02 => num(formula, 0.002 * fa * fb, "%", 1),
        0x04 => {
            let v = (fb - 127.0).abs() * 0.01 * fa;
            let lado = if b >= 127 { "APMS" } else { "DPMS" };
            Valor { formula, numero: Some(v), unidade: "°", texto: format!("{v:.1} ° {lado}") }
        }
        0x05 => num(formula, fa * (fb - 100.0) * 0.1, "°C", 1),
        0x06 | 0x15 => num(formula, 0.001 * fa * fb, "V", 2),
        0x07 => num(formula, 0.01 * fa * fb, "km/h", 0),
        0x0F => num(formula, 0.01 * fa * fb, "ms", 2),
        0x12 => num(formula, 0.04 * fa * fb, "mbar", 0),
        0x14 => num(formula, fa * (fb - 128.0) / 128.0, "%", 1),
        0x16 => num(formula, 0.001 * fa * fb, "ms", 2),
        0x17 => num(formula, fb / 256.0 * fa, "%", 1),
        0x21 => {
            let v = if a == 0 { 100.0 * fb / 255.0 } else { 100.0 * fb / fa };
            num(formula, v, "%", 1)
        }
        0x10 | 0x25 => Valor { formula, numero: None, unidade: "", texto: format!("{b:08b}") },
        _ => Valor {
            formula,
            numero: None,
            unidade: "",
            texto: format!("fórmula 0x{formula:02X}: {}", u32::from(a) * 256 + u32::from(b)),
        },
    }
}

/// Os valores de um bloco 0xE7 (dados = trios). Sobra que não fecha um trio é ignorada.
pub fn decodificar_grupo(dados: &[u8]) -> Vec<Valor> {
    dados.chunks_exact(3).map(|t| decodificar(t[0], t[1], t[2])).collect()
}

/// Uma falha lida (bloco 0xFC: código alto, baixo, tipo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Falha {
    pub vag: u16,
    pub tipo: u8,
}

impl Falha {
    /// "P0171" quando o código VAG é da faixa 16384..=17407 (SAE P0000–P0999 e P1xxx do fabricante não entram).
    pub fn sae(&self) -> Option<String> {
        let n = self.vag.checked_sub(16384)?;
        (n <= 999).then(|| format!("P0{n:03}"))
    }

    /// O tipo da falha (bits baixos do 3º byte) e se é esporádica (bit 7), em português.
    pub fn tipo_texto(&self) -> String {
        let base = match self.tipo & 0x7F {
            0 => "sem detalhe",
            1 => "sinal alto demais",
            2 => "sinal baixo demais",
            3 => "sem sinal",
            4 => "interrupção ou curto",
            5 => "curto com o positivo",
            6 => "curto com o terra",
            7 => "sinal implausível",
            8 => "limite superior ultrapassado",
            9 => "limite inferior ultrapassado",
            10 => "fora da faixa",
            _ => "outro",
        };
        if self.tipo & 0x80 != 0 { format!("{base} (esporádica)") } else { base.to_owned() }
    }

    /// A descrição curta da tabela da 4LV (`docs/falhas-4lv.md`); `None` = código fora da tabela.
    pub fn descricao(&self) -> Option<&'static str> {
        FALHAS.iter().find(|(c, _, _)| *c == self.vag).map(|(_, d, _)| *d)
    }

    /// O que verificar (mesma tabela).
    pub fn verificar(&self) -> Option<&'static str> {
        FALHAS.iter().find(|(c, _, _)| *c == self.vag).map(|(_, _, v)| *v)
    }
}

/// Lê as falhas de um bloco 0xFC. `FF FF 88` = "nenhuma falha" e não entra na lista.
pub fn decodificar_falhas(dados: &[u8]) -> Vec<Falha> {
    dados
        .chunks_exact(3)
        .filter(|t| !(t[0] == 0xFF && t[1] == 0xFF))
        .map(|t| Falha { vag: u16::from(t[0]) << 8 | u16::from(t[1]), tipo: t[2] })
        .collect()
}

/// Tabela das falhas mais comuns (base 4LV, [Provável] para a 4SV; ampliar com a leitura real).
pub const FALHAS: &[(u16, &str, &str)] = &[
    (16496, "Sensor de temperatura do ar: sinal baixo", "sensor e fiação"),
    (16497, "Sensor de temperatura do ar: sinal alto", "sensor e fiação"),
    (16500, "Sensor de temperatura da água: implausível", "sensor"),
    (16501, "Sensor da água: sinal baixo", "termostato, sensor"),
    (16502, "Sensor da água: sinal alto", "sensor, fiação"),
    (16517, "Sonda lambda: resposta lenta", "sonda e regulação lambda"),
    (16518, "Sonda lambda: sem atividade", "sonda, aquecimento, fiação"),
    (16555, "Mistura pobre demais", "pressão de combustível, injetores, entrada falsa de ar, mangueiras de vácuo, sonda"),
    (16556, "Mistura rica demais", "pressão de combustível, injetores, canister N80, sonda"),
    (16684, "Falha de ignição detectada", "injetores, velas, cabos, bobina"),
    (16685, "Falha de ignição no cilindro 1", "vela e cabo"),
    (16686, "Falha de ignição no cilindro 2", "vela, cabo, bobina"),
    (16687, "Falha de ignição no cilindro 3", "vela, cabo, bobina"),
    (16688, "Falha de ignição no cilindro 4", "vela, cabo, bobina"),
    (16705, "Sensor de rotação: implausível", "sensor, roda fônica"),
    (16706, "Sensor de rotação: sem sinal", "sensor, fiação"),
    (16709, "Sensor de detonação: falha elétrica", "sensor, torque de aperto"),
    (16710, "Sensor de detonação: implausível", "sensor; grupo 028"),
];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn formulas_da_tabela() {
        assert_eq!(decodificar(0x01, 0x32, 0x55).texto, "850 rpm"); // 0,2·50·85
        assert_eq!(decodificar(0x05, 0x0A, 0xC8).texto, "100.0 °C"); // 10·(200−100)·0,1
        assert_eq!(decodificar(0x06, 0x64, 0x8C).texto, "14.00 V"); // 0,001·100·140
        assert_eq!(decodificar(0x12, 0x19, 0x0F).texto, "15 mbar");
        assert_eq!(decodificar(0x21, 0, 255).numero, Some(100.0));
        assert_eq!(decodificar(0x10, 0, 0xFF).texto, "11111111");
        assert_eq!(decodificar(0x04, 100, 132).texto, "5.0 ° APMS");
        assert!(decodificar(0x14, 1, 128).numero.unwrap().abs() < 1e-9);
    }

    #[test]
    fn formula_desconhecida_nao_inventa_unidade() {
        let v = decodificar(0x3F, 4, 210);
        assert_eq!((v.numero, v.unidade), (None, ""));
        assert_eq!(v.texto, "fórmula 0x3F: 1234");
    }

    #[test]
    fn grupo_com_quatro_trios() {
        let g = decodificar_grupo(&[0x01, 0x32, 0x55, 0x05, 0x0A, 0xC8, 0x02, 0x64, 0x32, 0x10, 0, 0xFF, 0x99]);
        assert_eq!(g.len(), 4);
        assert_eq!(g[2].texto, "10.0 %");
    }

    #[test]
    fn falhas_vag_sae_e_nenhuma() {
        assert!(decodificar_falhas(&[0xFF, 0xFF, 0x88]).is_empty());
        let f = decodificar_falhas(&[0x40, 0xAB, 0x82, 0x41, 0x2C, 0x07]);
        assert_eq!(f[0], Falha { vag: 16555, tipo: 0x82 });
        assert_eq!(f[0].sae().as_deref(), Some("P0171"));
        assert_eq!(f[0].tipo_texto(), "sinal baixo demais (esporádica)");
        assert_eq!(f[0].descricao(), Some("Mistura pobre demais"));
        assert_eq!(f[1].sae().as_deref(), Some("P0300"));
        assert_eq!(Falha { vag: 1234, tipo: 0 }.sae(), None);
    }
}

/// Nome de um campo de grupo e a faixa normal (motor quente, marcha lenta), da PESQUISA §6 (manual da 4LV;
/// [Provável] para a 4SV do Gol até a leitura real).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Campo {
    pub nome: &'static str,
    /// (mínimo, máximo) normal; `None` = sem faixa (bits, modos).
    pub faixa: Option<(f64, f64)>,
}

const fn c(nome: &'static str, faixa: Option<(f64, f64)>) -> Campo {
    Campo { nome, faixa }
}

/// Campos conhecidos de um grupo (1 a 4). Grupo ou campo fora da tabela: `None` (a tela mostra "grupo N, campo M").
pub fn campo(grupo: u8, n: u8) -> Option<Campo> {
    let rot = c("Rotação", Some((800.0, 900.0)));
    let agua = c("Temperatura da água", Some((80.0, 110.0)));
    let col = c("Pressão do coletor", Some((240.0, 420.0)));
    let t = match (grupo, n) {
        (1, 1) | (2, 1) | (3, 1) | (4, 1) | (5, 1) | (6, 1) | (10, 1) | (99, 1) => rot,
        (1, 2) | (4, 3) | (99, 2) => agua,
        (1, 3) | (99, 3) => c("Correção da mistura (lambda)", Some((-15.0, 15.0))),
        (1, 4) => c("Condições (8 bits)", None),
        (2, 2) | (6, 4) | (10, 3) => c("Carga do motor", Some((10.0, 20.0))),
        (2, 3) => c("Tempo de injeção", Some((2.0, 4.0))),
        (2, 4) | (3, 2) => col,
        (3, 3) | (10, 2) => c("Abertura da borboleta", Some((0.0, 11.0))),
        (3, 4) | (10, 4) => c("Avanço da ignição", Some((0.0, 10.0))),
        (4, 2) => c("Tensão da bateria", Some((12.0, 15.0))),
        (4, 4) | (6, 3) => c("Temperatura do ar", Some((-30.0, 120.0))),
        (5, 2) => c("Carga do motor", Some((10.0, 20.0))),
        (5, 3) => c("Velocidade", None),
        (5, 4) => c("Modo de funcionamento", None),
        (6, 2) => c("Correção de altitude", Some((-30.0, 5.0))),
        (99, 4) => c("Regulação lambda", None),
        _ => return None,
    };
    Some(t)
}

/// Onde um número cai na faixa normal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    Baixo,
    Normal,
    Alto,
    SemFaixa,
}

pub fn estado(campo: Option<Campo>, numero: Option<f64>) -> Estado {
    match (campo.and_then(|c| c.faixa), numero) {
        (Some((min, _)), Some(v)) if v < min => Estado::Baixo,
        (Some((_, max)), Some(v)) if v > max => Estado::Alto,
        (Some(_), Some(_)) => Estado::Normal,
        _ => Estado::SemFaixa,
    }
}

#[cfg(test)]
mod testes_campos {
    use super::*;

    #[test]
    fn faixas_do_grupo_001() {
        assert_eq!(campo(1, 1).unwrap().nome, "Rotação");
        assert_eq!(estado(campo(1, 2), Some(100.0)), Estado::Normal);
        assert_eq!(estado(campo(1, 2), Some(70.0)), Estado::Baixo);
        assert_eq!(estado(campo(4, 2), Some(15.5)), Estado::Alto);
        assert_eq!(estado(campo(1, 4), None), Estado::SemFaixa);
        assert_eq!(campo(200, 1), None);
    }
}

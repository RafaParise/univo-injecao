//! Roteiro guiado de diagnóstico (pedido do Rafael: "qualquer um pega e consegue fazer todos os testes"): cada etapa
//! diz o que fazer (chave ligada / motor ligado / acelerar), CONFERE na central se foi feito e mede com barra de
//! progresso. Faixas da PESQUISA §6 e §9; certezas no texto.

use crate::diagnostico::{Leituras, Sensores};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Etapa {
    ChaveLigada,
    LigarMotor,
    Aquecer,
    MarchaLentaQuente,
    Acelerar2000,
    Pronto,
}

impl Etapa {
    pub const TODAS: [Etapa; 6] =
        [Etapa::ChaveLigada, Etapa::LigarMotor, Etapa::Aquecer, Etapa::MarchaLentaQuente, Etapa::Acelerar2000, Etapa::Pronto];

    /// O que a pessoa faz (frase curta, imperativa).
    pub fn instrucao(self) -> &'static str {
        match self {
            Etapa::ChaveLigada => "Gire a chave até acender o painel. NÃO ligue o motor.",
            Etapa::LigarMotor => "Agora LIGUE o motor e não acelere.",
            Etapa::Aquecer => "Deixe o motor ligado parado até esquentar (água em 80 °C).",
            Etapa::MarchaLentaQuente => "Motor quente: deixe em marcha lenta por 30 segundos, sem acelerar.",
            Etapa::Acelerar2000 => "Com o carro PARADO e em ponto morto, acelere até 2000 rpm e segure 10 segundos.",
            Etapa::Pronto => "Pronto! Solte o acelerador. Veja o resultado abaixo e o RELATÓRIO.",
        }
    }

    pub fn titulo(self) -> &'static str {
        match self {
            Etapa::ChaveLigada => "1. Chave ligada",
            Etapa::LigarMotor => "2. Ligar o motor",
            Etapa::Aquecer => "3. Esquentar",
            Etapa::MarchaLentaQuente => "4. Marcha lenta",
            Etapa::Acelerar2000 => "5. 2000 rpm",
            Etapa::Pronto => "6. Resultado",
        }
    }

    /// Segundos com a condição certa para a etapa valer.
    fn alvo(self) -> f64 {
        match self {
            Etapa::ChaveLigada => 5.0,
            Etapa::LigarMotor => 10.0,
            Etapa::Aquecer => 0.0,
            Etapa::MarchaLentaQuente => 30.0,
            Etapa::Acelerar2000 => 10.0,
            Etapa::Pronto => 0.0,
        }
    }
}

/// Resultado de uma medida do roteiro: o que, o valor, a faixa boa e bom/atenção/ruim.
#[derive(Debug, Clone, PartialEq)]
pub struct Medida {
    pub nome: &'static str,
    pub valor: String,
    pub faixa: &'static str,
    /// 0 = bom, 1 = atenção, 2 = ruim
    pub nota: u8,
}

fn medir(nome: &'static str, v: Option<f64>, unid: &str, bom: (f64, f64), ruim: (f64, f64), faixa: &'static str) -> Medida {
    match v {
        None => Medida { nome, valor: "sem leitura".into(), faixa, nota: 1 },
        Some(x) => {
            let nota = if x >= bom.0 && x <= bom.1 {
                0
            } else if x < ruim.0 || x > ruim.1 {
                2
            } else {
                1
            };
            let valor = if unid == "V" { format!("{x:.1} {unid}") } else { format!("{x:.0} {unid}") };
            Medida { nome, valor, faixa, nota }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Roteiro {
    pub etapa: Etapa,
    /// Segundos seguidos com a condição certa nesta etapa.
    pub segundos_ok: f64,
    pub medidas: Vec<Medida>,
    /// O que falta, em palavras ("o motor ainda está desligado").
    pub falta: String,
}

impl Default for Roteiro {
    fn default() -> Self {
        Roteiro { etapa: Etapa::ChaveLigada, segundos_ok: 0.0, medidas: Vec::new(), falta: String::new() }
    }
}

impl Roteiro {
    /// Fração do progresso da etapa atual (0 a 1).
    pub fn progresso(&self, l: &Leituras) -> f64 {
        match self.etapa {
            Etapa::Aquecer => (l.agua().unwrap_or(0.0) / 80.0).clamp(0.0, 1.0),
            Etapa::Pronto => 1.0,
            e => (self.segundos_ok / e.alvo()).clamp(0.0, 1.0),
        }
    }

    /// Anda o roteiro com `dt` segundos e as leituras mais novas.
    pub fn avancar(&mut self, dt: f64, l: &Leituras) {
        let rpm = l.rpm();
        let (certo, falta) = match self.etapa {
            Etapa::ChaveLigada => match rpm {
                None => (false, "esperando a leitura da rotação"),
                Some(r) if r > 50.0 => (false, "o motor está LIGADO: desligue e deixe só a chave ligada"),
                Some(_) => (true, "motor desligado: certo"),
            },
            Etapa::LigarMotor => match rpm {
                Some(r) if r > 500.0 && r < 1500.0 => (true, "motor ligado em marcha lenta: certo"),
                Some(r) if r >= 1500.0 => (false, "solte o acelerador"),
                _ => (false, "o motor ainda está desligado"),
            },
            Etapa::Aquecer => (l.agua().unwrap_or(0.0) >= 80.0, "esquentando..."),
            Etapa::MarchaLentaQuente => match rpm {
                Some(r) if r > 500.0 && r < 1300.0 => (true, "marcha lenta: certo"),
                Some(r) if r >= 1300.0 => (false, "solte o acelerador"),
                _ => (false, "o motor desligou: ligue de novo"),
            },
            Etapa::Acelerar2000 => match rpm {
                Some(r) if (1800.0..=2300.0).contains(&r) => (true, "2000 rpm: segure"),
                Some(r) if r > 2300.0 => (false, "acelerou demais: fique perto de 2000"),
                _ => (false, "acelere até 2000 rpm"),
            },
            Etapa::Pronto => (true, ""),
        };
        self.falta = falta.into();
        self.segundos_ok = if certo { self.segundos_ok + dt.clamp(0.0, 5.0) } else { 0.0 };
        let feito = match self.etapa {
            Etapa::Aquecer => certo,
            Etapa::Pronto => false,
            e => self.segundos_ok >= e.alvo(),
        };
        if feito {
            self.registrar(l);
            self.etapa = Etapa::TODAS[(Etapa::TODAS.iter().position(|&e| e == self.etapa).unwrap_or(0) + 1).min(5)];
            self.segundos_ok = 0.0;
        }
    }

    /// Guarda as medidas da etapa que acabou (faixas: PESQUISA §6 e §9 [Provável para a 4SV]).
    fn registrar(&mut self, l: &Leituras) {
        let m = &mut self.medidas;
        match self.etapa {
            Etapa::ChaveLigada => {
                m.push(medir("Bateria com o motor desligado", l.bateria(), "V", (12.2, 12.9), (11.8, 13.2), "bom: 12,2 a 12,9 V"));
            }
            Etapa::LigarMotor => {
                m.push(medir("Carga do alternador (motor ligado)", l.bateria(), "V", (13.2, 14.6), (12.8, 15.0), "bom: 13,2 a 14,6 V"));
            }
            Etapa::Aquecer => {}
            Etapa::MarchaLentaQuente => {
                m.push(medir("Marcha lenta (motor quente)", l.rpm(), "rpm", (800.0, 900.0), (700.0, 1000.0), "bom: 800 a 900 rpm"));
                m.push(medir("Temperatura da água", l.agua(), "°C", (85.0, 105.0), (75.0, 110.0), "bom: 85 a 105 °C"));
                m.push(medir("Correção da mistura", l.lambda(), "%", (-10.0, 10.0), (-20.0, 20.0), "bom: -10 a +10 %"));
                m.push(medir("Vácuo do coletor", l.coletor(), "mbar", (240.0, 420.0), (200.0, 500.0), "bom: 240 a 420 mbar"));
                m.push(medir("Tempo de injeção", l.injecao(), "ms", (2.0, 4.0), (1.5, 5.0), "bom: 2 a 4 ms"));
            }
            Etapa::Acelerar2000 => {
                m.push(medir("Mistura a 2000 rpm", l.lambda(), "%", (-10.0, 10.0), (-20.0, 20.0), "bom: -10 a +10 %"));
                m.push(medir("Vácuo a 2000 rpm", l.coletor(), "mbar", (200.0, 400.0), (150.0, 500.0), "bom: 200 a 400 mbar"));
            }
            Etapa::Pronto => {}
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::sessao::ValorCampo;
    use carro_dados::Estado;

    fn l(rpm: f64, agua: f64) -> Leituras {
        let v = |campo: u8, n: f64| ValorCampo { campo, nome: String::new(), texto: String::new(), numero: Some(n), unidade: "", estado: Estado::SemFaixa, faixa: None };
        let mut x = Leituras::new();
        x.insert(1, vec![v(1, rpm), v(2, agua), v(3, 1.0)]);
        x.insert(2, vec![v(3, 3.0), v(4, 320.0)]);
        x.insert(4, vec![v(2, 12.6)]);
        x
    }

    #[test]
    fn roteiro_completo_e_confere_o_motor() {
        let mut r = Roteiro::default();
        r.avancar(1.0, &l(850.0, 30.0));
        assert!(r.falta.contains("LIGADO"), "motor ligado na etapa da chave deve ser apontado");
        for _ in 0..6 {
            r.avancar(1.0, &l(0.0, 30.0));
        }
        assert_eq!(r.etapa, Etapa::LigarMotor);
        assert_eq!(r.medidas[0].nota, 0); // 12,6 V parado = bom
        for _ in 0..11 {
            r.avancar(1.0, &l(850.0, 40.0));
        }
        assert_eq!(r.etapa, Etapa::Aquecer);
        assert!((r.progresso(&l(850.0, 40.0)) - 0.5).abs() < 1e-9);
        r.avancar(1.0, &l(850.0, 90.0));
        assert_eq!(r.etapa, Etapa::MarchaLentaQuente);
        for _ in 0..31 {
            r.avancar(1.0, &l(850.0, 92.0));
        }
        assert_eq!(r.etapa, Etapa::Acelerar2000);
        r.avancar(1.0, &l(3000.0, 92.0));
        assert!(r.falta.contains("demais"));
        for _ in 0..11 {
            r.avancar(1.0, &l(2000.0, 92.0));
        }
        assert_eq!(r.etapa, Etapa::Pronto);
        assert!(r.medidas.iter().any(|m| m.nome == "Marcha lenta (motor quente)" && m.nota == 0));
    }
}

//! Consumo, trajeto, prevenção e relatório: só contas sobre as leituras (testável no PC, sem cabo).
//!
//! Consumo sem MAF (o Gol 1.0 4SV mede a pressão do coletor, não o ar): cada bico abre uma vez a cada 2 voltas
//! (motor 4 tempos), então combustível/min = 4 bicos × (rpm/2) × tempo de injeção (min) × vazão do bico (cm³/min).
//! A vazão padrão (150 cm³/min) é um [Palpite] para o bico do 1.0 8V; o tanque cheio calibra (fator).

use std::collections::BTreeMap;

use carro_dados::Estado;

use crate::sessao::ValorCampo;

/// Vazão padrão do bico (cm³/min) até a calibração pelo tanque cheio.
pub const VAZAO_PADRAO: f64 = 150.0;
pub const BICOS: f64 = 4.0;

/// Litros por hora pelo tempo de injeção.
pub fn litros_hora(rpm: f64, injecao_ms: f64, vazao_cm3_min: f64) -> f64 {
    if rpm <= 0.0 || injecao_ms <= 0.0 {
        return 0.0;
    }
    let cm3_min = BICOS * (rpm / 2.0) * (injecao_ms / 60_000.0) * vazao_cm3_min;
    cm3_min * 60.0 / 1000.0
}

/// Litros por 100 km (só com o carro andando a mais de 5 km/h).
pub fn litros_100km(l_h: f64, kmh: f64) -> Option<f64> {
    (kmh > 5.0).then(|| l_h / kmh * 100.0)
}

/// Computador de bordo do trajeto (zera com "ZERAR TRAJETO").
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trajeto {
    pub segundos: f64,
    pub km: f64,
    pub litros: f64,
    pub rpm_max: f64,
    pub agua_max: Option<f64>,
    pub bateria_min: Option<f64>,
    pub lambda_min: Option<f64>,
    pub lambda_max: Option<f64>,
    /// L/h instantâneo da última conta.
    pub l_h: f64,
    /// Fator de calibração (litros da bomba / litros contados no último tanque cheio); 1 = sem calibração.
    pub fator: f64,
}

impl Trajeto {
    pub fn novo(fator: f64) -> Self {
        Trajeto { fator: if fator > 0.0 { fator } else { 1.0 }, ..Default::default() }
    }

    /// Soma `dt` segundos com as leituras mais novas.
    pub fn somar(&mut self, dt: f64, l: &Leituras) {
        if !(0.0..=10.0).contains(&dt) {
            return; // buraco grande (cabo caiu): não inventa
        }
        self.segundos += dt;
        let rpm = l.rpm().unwrap_or(0.0);
        self.l_h = litros_hora(rpm, l.injecao().unwrap_or(0.0), VAZAO_PADRAO) * self.fator;
        self.litros += self.l_h * dt / 3600.0;
        self.km += l.velocidade().unwrap_or(0.0) * dt / 3600.0;
        self.rpm_max = self.rpm_max.max(rpm);
        let mm = |a: &mut Option<f64>, v: Option<f64>, maior: bool| {
            if let Some(v) = v {
                *a = Some(match *a {
                    None => v,
                    Some(x) if maior => x.max(v),
                    Some(x) => x.min(v),
                });
            }
        };
        mm(&mut self.agua_max, l.agua(), true);
        mm(&mut self.bateria_min, l.bateria(), false);
        mm(&mut self.lambda_min, l.lambda(), false);
        mm(&mut self.lambda_max, l.lambda(), true);
    }

    /// Média do trajeto em L/100 km (só depois de 1 km).
    pub fn media(&self) -> Option<f64> {
        (self.km >= 1.0).then(|| self.litros / self.km * 100.0)
    }
}

/// As leituras mais novas, por grupo (o modelo da tela guarda isto).
pub type Leituras = BTreeMap<u8, Vec<ValorCampo>>;

/// Atalhos para os sensores do painel.
pub trait Sensores {
    fn num(&self, g: u8, c: u8) -> Option<f64>;
    fn rpm(&self) -> Option<f64> {
        self.num(1, 1)
    }
    fn agua(&self) -> Option<f64> {
        self.num(1, 2)
    }
    fn lambda(&self) -> Option<f64> {
        self.num(1, 3)
    }
    fn injecao(&self) -> Option<f64> {
        self.num(2, 3)
    }
    fn coletor(&self) -> Option<f64> {
        self.num(2, 4)
    }
    fn bateria(&self) -> Option<f64> {
        self.num(4, 2)
    }
    fn velocidade(&self) -> Option<f64> {
        self.num(5, 3)
    }
    fn borboleta(&self) -> Option<f64> {
        self.num(3, 3)
    }
}

impl Sensores for Leituras {
    fn num(&self, g: u8, c: u8) -> Option<f64> {
        self.get(&g)?.iter().find(|v| v.campo == c)?.numero
    }
}

/// Um achado de prevenção, em português, com o que verificar e a certeza.
#[derive(Debug, Clone, PartialEq)]
pub struct Achado {
    pub gravidade: Estado,
    pub frase: String,
    pub verificar: &'static str,
    /// "Certo", "Provável" ou "Palpite".
    pub certeza: &'static str,
}

/// Histórico curto para ver tendência (o painel guarda ~10 min).
#[derive(Debug, Clone, Default)]
pub struct Historico {
    /// (segundos desde o início da sessão, leituras) — amostra a cada leitura de grupo 1.
    pub amostras: Vec<(f64, Option<f64>, Option<f64>, Option<f64>, Option<f64>, Option<f64>)>,
}

impl Historico {
    /// Guarda (t, rpm, água, lambda, bateria, coletor); no máximo 4000 amostras.
    pub fn guardar(&mut self, t: f64, l: &Leituras) {
        self.amostras.push((t, l.rpm(), l.agua(), l.lambda(), l.bateria(), l.coletor()));
        if self.amostras.len() > 4000 {
            self.amostras.drain(..1000);
        }
    }
}

fn media(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
}

/// Regras de prevenção (BLUEPRINT §7, faixas da PESQUISA §6). Olham a tendência, não um valor solto.
pub fn prevencao(h: &Historico) -> Vec<Achado> {
    let mut a = Vec::new();
    let ult: Vec<_> = h.amostras.iter().rev().take(120).collect();
    if ult.len() < 10 {
        return a;
    }
    let ligado = |s: &&&(f64, Option<f64>, Option<f64>, Option<f64>, Option<f64>, Option<f64>)| s.1.unwrap_or(0.0) > 500.0;
    let marcha_lenta: Vec<_> = ult.iter().filter(ligado).filter(|s| s.1.unwrap_or(0.0) < 1100.0).collect();
    let lambdas: Vec<f64> = ult.iter().filter(ligado).filter_map(|s| s.3).collect();
    if let Some(m) = media(&lambdas) {
        if m > 10.0 {
            a.push(Achado {
                gravidade: if m > 20.0 { Estado::Alto } else { Estado::Baixo },
                frase: format!("Mistura POBRE: a central está pondo {m:.0} % a mais de combustível"),
                verificar: "entrada falsa de ar, mangueiras de vácuo, pressão da bomba de combustível, bicos",
                certeza: "Provável",
            });
        } else if m < -10.0 {
            a.push(Achado {
                gravidade: if m < -20.0 { Estado::Alto } else { Estado::Baixo },
                frase: format!("Mistura RICA: a central está tirando {:.0} % do combustível", -m),
                verificar: "bico pingando, válvula do cânister (N80), pressão de combustível alta, sonda",
                certeza: "Provável",
            });
        }
    }
    let aguas: Vec<f64> = ult.iter().filter_map(|s| s.2).collect();
    if let Some(&maxa) = aguas.iter().max_by(|x, y| x.total_cmp(y)) {
        if maxa > 110.0 {
            a.push(Achado {
                gravidade: Estado::Alto,
                frase: format!("Motor QUENTE demais: {maxa:.0} °C (o normal é até 105–110 °C)"),
                verificar: "PARE em lugar seguro; nível da água, ventoinha, válvula termostática, bomba d'água",
                certeza: "Certo",
            });
        }
    }
    let primeira = h.amostras.first().map(|s| s.0).unwrap_or(0.0);
    let agora = h.amostras.last().map(|s| s.0).unwrap_or(0.0);
    if agora - primeira > 15.0 * 60.0 && aguas.iter().all(|&x| x < 80.0) && !aguas.is_empty() {
        a.push(Achado {
            gravidade: Estado::Baixo,
            frase: "O motor não passou de 80 °C em 15 minutos ligado".into(),
            verificar: "válvula termostática presa aberta ou sensor de temperatura",
            certeza: "Provável",
        });
    }
    let bat: Vec<f64> = ult.iter().filter(ligado).filter_map(|s| s.4).collect();
    if let Some(m) = media(&bat) {
        if m < 12.8 {
            a.push(Achado {
                gravidade: if m < 12.0 { Estado::Alto } else { Estado::Baixo },
                frase: format!("Bateria/carga FRACA com o motor ligado: {m:.1} V (o normal é 13,2 a 14,6 V)"),
                verificar: "alternador, correia do alternador, bornes e bateria",
                certeza: "Provável",
            });
        } else if m > 15.0 {
            a.push(Achado {
                gravidade: Estado::Alto,
                frase: format!("Tensão ALTA: {m:.1} V"),
                verificar: "regulador de tensão do alternador",
                certeza: "Provável",
            });
        }
    }
    let rpms: Vec<f64> = marcha_lenta.iter().filter_map(|s| s.1).collect();
    if rpms.len() >= 10 {
        let m = media(&rpms).unwrap_or(0.0);
        let dp = (rpms.iter().map(|r| (r - m).powi(2)).sum::<f64>() / rpms.len() as f64).sqrt();
        if dp > 60.0 {
            a.push(Achado {
                gravidade: Estado::Baixo,
                frase: format!("Marcha lenta INSTÁVEL (varia ±{dp:.0} rpm)"),
                verificar: "borboleta suja (limpar e fazer o ajuste básico), velas, cabos, entrada de ar",
                certeza: "Provável",
            });
        }
        let col: Vec<f64> = marcha_lenta.iter().filter_map(|s| s.5).collect();
        if let Some(c) = media(&col) {
            if c > 420.0 {
                a.push(Achado {
                    gravidade: Estado::Baixo,
                    frase: format!("Vácuo BAIXO na marcha lenta: coletor em {c:.0} mbar (normal 240–420)"),
                    verificar: "entrada falsa de ar, ponto da ignição, compressão",
                    certeza: "Provável",
                });
            }
        }
    }
    a
}

/// Relatório em texto (para a tela, o arquivo e as IAs): números reais do trajeto, achados e falhas.
pub fn relatorio(t: &Trajeto, achados: &[Achado], falhas: &[String], identificacao: &[String]) -> String {
    let mut r = String::new();
    r.push_str("RELATÓRIO DO CARRO — Gol 2003 1.0 8V (Marelli 4SV)\n");
    if !identificacao.is_empty() {
        r.push_str(&format!("Central: {}\n", identificacao.join(" / ")));
    }
    let min = t.segundos / 60.0;
    r.push_str(&format!("Trajeto: {:.1} km em {:.0} min; combustível {:.2} L", t.km, min, t.litros));
    match t.media() {
        Some(m) => r.push_str(&format!("; média {m:.1} L/100 km ({:.1} km/L)", 100.0 / m.max(0.1))),
        None => r.push_str("; média só depois de 1 km"),
    }
    r.push_str(if (t.fator - 1.0).abs() < 1e-9 { " [estimado: calibre no tanque cheio]\n" } else { " [calibrado]\n" });
    if t.rpm_max > 0.0 {
        r.push_str(&format!("Rotação máxima {:.0} rpm", t.rpm_max));
    }
    if let Some(a) = t.agua_max {
        r.push_str(&format!(" · água máxima {a:.0} °C"));
    }
    if let Some(b) = t.bateria_min {
        r.push_str(&format!(" · bateria mínima {b:.1} V"));
    }
    if let (Some(l1), Some(l2)) = (t.lambda_min, t.lambda_max) {
        r.push_str(&format!(" · mistura de {l1:+.0} a {l2:+.0} %"));
    }
    r.push('\n');
    if achados.is_empty() {
        r.push_str("Prevenção: nada fora do normal até agora.\n");
    } else {
        r.push_str("Prevenção:\n");
        for a in achados {
            r.push_str(&format!("- {} [{}]. Verificar: {}\n", a.frase, a.certeza, a.verificar));
        }
    }
    if falhas.is_empty() {
        r.push_str("Falhas gravadas: nenhuma (ou ainda não lidas).\n");
    } else {
        r.push_str("Falhas gravadas:\n");
        for f in falhas {
            r.push_str(&format!("- {f}\n"));
        }
    }
    r
}

#[cfg(test)]
mod testes {
    use super::*;

    fn leituras(rpm: f64, agua: f64, lambda: f64, ti: f64, bat: f64, kmh: f64, col: f64) -> Leituras {
        let v = |campo: u8, n: f64| ValorCampo {
            campo,
            nome: String::new(),
            texto: String::new(),
            numero: Some(n),
            unidade: "",
            estado: Estado::SemFaixa,
            faixa: None,
        };
        let mut l = Leituras::new();
        l.insert(1, vec![v(1, rpm), v(2, agua), v(3, lambda)]);
        l.insert(2, vec![v(1, rpm), v(3, ti), v(4, col)]);
        l.insert(4, vec![v(1, rpm), v(2, bat)]);
        l.insert(5, vec![v(1, rpm), v(3, kmh)]);
        l
    }

    #[test]
    fn consumo_de_marcha_lenta_e_estrada() {
        let lh = litros_hora(850.0, 3.0, VAZAO_PADRAO);
        assert!((0.6..0.9).contains(&lh), "{lh}"); // 0,77 L/h: normal de um 1.0 parado [Provável]
        assert_eq!(litros_hora(0.0, 3.0, 150.0), 0.0);
        assert_eq!(litros_100km(5.0, 3.0), None);
        assert!((litros_100km(6.0, 100.0).unwrap() - 6.0).abs() < 1e-9);
    }

    #[test]
    fn trajeto_soma_e_zera_buracos() {
        let mut t = Trajeto::novo(1.0);
        let l = leituras(2500.0, 92.0, 2.0, 4.0, 14.0, 60.0, 300.0);
        for _ in 0..3600 {
            t.somar(1.0, &l);
        }
        assert!((t.km - 60.0).abs() < 1e-6);
        assert!(t.litros > 0.0 && t.media().is_some());
        let antes = t.km;
        t.somar(120.0, &l); // cabo caiu 2 min: não soma
        assert_eq!(t.km, antes);
        assert_eq!(t.agua_max, Some(92.0));
    }

    #[test]
    fn prevencao_acha_mistura_pobre_bateria_fraca_e_quente() {
        let mut h = Historico::default();
        for i in 0..60 {
            h.guardar(i as f64, &leituras(850.0, 115.0, 18.0, 3.0, 12.3, 0.0, 300.0));
        }
        let a = prevencao(&h);
        assert!(a.iter().any(|x| x.frase.contains("POBRE")), "{a:?}");
        assert!(a.iter().any(|x| x.frase.contains("FRACA")));
        assert!(a.iter().any(|x| x.frase.contains("QUENTE") && x.certeza == "Certo"));
    }

    #[test]
    fn carro_saudavel_nao_gera_achado() {
        let mut h = Historico::default();
        for i in 0..60 {
            h.guardar(i as f64, &leituras(850.0, 95.0, 1.0, 3.0, 14.1, 0.0, 320.0));
        }
        assert!(prevencao(&h).is_empty());
    }

    #[test]
    fn relatorio_tem_os_numeros() {
        let mut t = Trajeto::novo(1.0);
        t.somar(1.0, &leituras(850.0, 95.0, 1.0, 3.0, 14.1, 0.0, 320.0));
        let r = relatorio(&t, &[], &[], &["MARELLI 4SV".into()]);
        assert!(r.contains("MARELLI 4SV") && r.contains("estimado") && r.contains("nada fora do normal"));
    }
}

/// Ajustes guardados no aparelho (`files/ajustes.txt`, "chave=valor" por linha).
#[derive(Debug, Clone, PartialEq)]
pub struct Ajustes {
    /// Fator do consumo (litros da bomba / litros contados); 1 = sem calibração.
    pub fator: f64,
    /// Capacidade do tanque (Gol G3: 51 L [Provável: ficha da VW]; o Rafael corrige em Ajustes).
    pub tanque_l: f64,
    /// Litros contados pelo app (só com o CARRO de verdade) desde o último tanque cheio.
    pub desde_cheio_l: f64,
    /// Já houve um tanque cheio marcado (sem isso não se sabe quanto tem no tanque).
    pub cheio_conhecido: bool,
    /// Avisos falados ligados.
    pub voz: bool,
    /// Quantas calibrações já foram feitas.
    pub calibracoes: u32,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { fator: 1.0, tanque_l: 51.0, desde_cheio_l: 0.0, cheio_conhecido: false, voz: true, calibracoes: 0 }
    }
}

impl Ajustes {
    pub fn ler(texto: &str) -> Self {
        let mut a = Ajustes::default();
        for linha in texto.lines() {
            let Some((k, v)) = linha.split_once('=') else { continue };
            let n = v.trim().parse::<f64>().ok().filter(|x| x.is_finite());
            match (k.trim(), n) {
                ("fator", Some(x)) if (0.3..=3.0).contains(&x) => a.fator = x,
                ("tanque_l", Some(x)) if (20.0..=120.0).contains(&x) => a.tanque_l = x,
                ("desde_cheio_l", Some(x)) if (0.0..=200.0).contains(&x) => a.desde_cheio_l = x,
                ("cheio_conhecido", Some(x)) => a.cheio_conhecido = x != 0.0,
                ("voz", Some(x)) => a.voz = x != 0.0,
                ("calibracoes", Some(x)) if x >= 0.0 => a.calibracoes = x as u32,
                _ => {}
            }
        }
        a
    }

    pub fn texto(&self) -> String {
        format!(
            "fator={:.4}\ntanque_l={:.1}\ndesde_cheio_l={:.3}\ncheio_conhecido={}\nvoz={}\ncalibracoes={}\n",
            self.fator,
            self.tanque_l,
            self.desde_cheio_l,
            u8::from(self.cheio_conhecido),
            u8::from(self.voz),
            self.calibracoes
        )
    }

    /// "Enchi o tanque": `bomba` = litros que a bomba marcou (None no 1º tanque cheio). Devolve a frase para a tela.
    /// O fator novo = fator atual × bomba / contados (os contados já tinham o fator atual); só calibra com ≥ 5 L
    /// contados (menos que isso o erro da bomba manda mais que o motor) e limita a 0,5–2,0.
    pub fn tanque_cheio(&mut self, bomba: Option<f64>) -> String {
        let msg = match bomba {
            Some(b) if b > 0.0 && self.cheio_conhecido && self.desde_cheio_l >= 5.0 => {
                let novo = (self.fator * b / self.desde_cheio_l).clamp(0.5, 2.0);
                let erro = (self.desde_cheio_l * novo / self.fator - b).abs();
                self.fator = novo;
                self.calibracoes += 1;
                format!("Consumo calibrado: o app contou {:.1} L, a bomba {:.1} L (fator {:.2}; diferença agora {:.1} L).", self.desde_cheio_l, b, novo, erro)
            }
            Some(_) if !self.cheio_conhecido => "Tanque cheio marcado. Na PRÓXIMA vez que encher, digite os litros da bomba para calibrar.".into(),
            Some(_) => format!("Só {:.1} L contados desde o último tanque cheio: rode mais antes de calibrar. Tanque cheio marcado.", self.desde_cheio_l),
            None => "Tanque cheio marcado (sem calibrar).".into(),
        };
        self.cheio_conhecido = true;
        self.desde_cheio_l = 0.0;
        msg
    }

    /// Litros que ainda devem estar no tanque (só depois de um tanque cheio marcado).
    pub fn restante_l(&self) -> Option<f64> {
        self.cheio_conhecido.then(|| (self.tanque_l - self.desde_cheio_l).max(0.0))
    }

    /// Autonomia em km pela média do trajeto (ou 8 L/100 km [Palpite para o Gol 1.0] sem média ainda).
    pub fn autonomia_km(&self, media_l100: Option<f64>) -> Option<f64> {
        let m = media_l100.filter(|m| (3.0..30.0).contains(m)).unwrap_or(8.0);
        self.restante_l().map(|r| r / m * 100.0)
    }

    /// Calibrado de verdade (tanque cheio com litros da bomba).
    pub fn calibrado(&self) -> bool {
        self.calibracoes > 0
    }
}

#[cfg(test)]
mod testes_ajustes {
    use super::*;

    #[test]
    fn calibra_pelo_tanque_cheio() {
        let mut a = Ajustes::default();
        assert!(a.tanque_cheio(Some(40.0)).contains("PRÓXIMA"));
        a.desde_cheio_l = 30.0; // o app contou 30 L, a bomba encheu 33 L
        let m = a.tanque_cheio(Some(33.0));
        assert!(m.contains("calibrado"), "{m}");
        assert!((a.fator - 1.1).abs() < 1e-9 && a.calibrado() && a.desde_cheio_l == 0.0);
        a.desde_cheio_l = 2.0;
        assert!(a.tanque_cheio(Some(3.0)).contains("rode mais"));
        assert!((a.fator - 1.1).abs() < 1e-9);
    }

    #[test]
    fn fator_absurdo_e_limitado_e_arquivo_ida_e_volta() {
        let mut a = Ajustes { cheio_conhecido: true, desde_cheio_l: 10.0, ..Default::default() };
        a.tanque_cheio(Some(80.0));
        assert_eq!(a.fator, 2.0);
        let b = Ajustes::ler(&a.texto());
        assert_eq!(a, b);
        assert_eq!(Ajustes::ler("fator=99\nlixo\ntanque_l=abc"), Ajustes::default());
    }

    #[test]
    fn autonomia_so_depois_do_tanque_cheio() {
        let mut a = Ajustes::default();
        assert_eq!(a.autonomia_km(Some(8.0)), None);
        a.tanque_cheio(None);
        a.desde_cheio_l = 11.0;
        assert_eq!(a.restante_l(), Some(40.0));
        assert!((a.autonomia_km(Some(8.0)).unwrap() - 500.0).abs() < 1e-9);
    }
}

#[cfg(test)]
mod testes_prevencao_mais {
    use super::*;
    use crate::sessao::ValorCampo;

    fn l(rpm: f64, agua: f64, col: f64) -> Leituras {
        let v = |campo: u8, n: f64| ValorCampo { campo, nome: String::new(), texto: String::new(), numero: Some(n), unidade: "", estado: Estado::SemFaixa, faixa: None };
        let mut x = Leituras::new();
        x.insert(1, vec![v(1, rpm), v(2, agua), v(3, 0.0)]);
        x.insert(2, vec![v(4, col)]);
        x.insert(4, vec![v(2, 14.0)]);
        x
    }

    #[test]
    fn motor_que_nao_esquenta_em_15_minutos() {
        let mut h = Historico::default();
        for i in 0..200 {
            h.guardar(i as f64 * 5.0, &l(850.0, 70.0, 320.0));
        }
        assert!(prevencao(&h).iter().any(|a| a.frase.contains("não passou de 80")));
    }

    #[test]
    fn marcha_lenta_instavel_e_vacuo_baixo() {
        let mut h = Historico::default();
        for i in 0..60 {
            let rpm = if i % 2 == 0 { 700.0 } else { 1000.0 };
            h.guardar(i as f64, &l(rpm, 95.0, 480.0));
        }
        let a = prevencao(&h);
        assert!(a.iter().any(|x| x.frase.contains("INSTÁVEL")), "{a:?}");
        assert!(a.iter().any(|x| x.frase.contains("Vácuo BAIXO")));
    }
}

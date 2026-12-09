//! Cuidados do carro (pedido do Rafael, 09/12/2026): óleo, câmbio, pneus, arrefecimento, freio, correia, filtros...
//! O app lembra pelo que vencer primeiro: quilômetros (o odômetro do painel que ele informa + os km que a central
//! mede com o carro ligado) ou tempo. A telemetria decide o "uso severo" (muita marcha lenta = trânsito), que encurta
//! o óleo. Prazos padrão: o manual do Gol G3 não foi achado; valores de referência marcados [Provável]/[Palpite] e
//! EDITÁVEIS (o Rafael confere no manual/concessionária). Guardado em `files/cuidados.txt`.

/// Um item de manutenção.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: &'static str,
    pub nome: &'static str,
    /// Intervalo em km (0 = só por tempo).
    pub km: f64,
    /// Intervalo em meses (0 = só por km).
    pub meses: f64,
    /// O que fazer, em palavras.
    pub como: &'static str,
    /// Certeza do prazo padrão.
    pub certeza: &'static str,
    /// Último feito: odômetro e dia (dias desde 1970).
    pub ultimo_km: Option<f64>,
    pub ultimo_dia: Option<i64>,
}

const fn item(id: &'static str, nome: &'static str, km: f64, meses: f64, como: &'static str, certeza: &'static str) -> Item {
    Item { id, nome, km, meses, como, certeza, ultimo_km: None, ultimo_dia: None }
}

/// Os itens e prazos de referência (Gol 1.0 8V EA111, gasolina).
pub fn padrao() -> Vec<Item> {
    vec![
        item("oleo_motor", "Óleo do motor + filtro", 10_000.0, 12.0, "trocar óleo e filtro; ver o nível toda semana", "Provável"),
        item("oleo_cambio", "Óleo do câmbio", 60_000.0, 60.0, "conferir o nível e trocar", "Palpite"),
        item("arrefecimento", "Fluido de arrefecimento", 40_000.0, 24.0, "trocar o aditivo; ver o nível com o motor frio toda semana", "Palpite"),
        item("fluido_freio", "Fluido de freio", 0.0, 24.0, "trocar (ele absorve umidade com o tempo)", "Provável"),
        item("correia_dentada", "Correia dentada + tensor + bomba d'água", 60_000.0, 48.0, "trocar o kit junto com a correia do alternador", "Provável"),
        item("filtro_ar", "Filtro de ar", 15_000.0, 12.0, "trocar", "Provável"),
        item("filtro_combustivel", "Filtro de combustível", 10_000.0, 12.0, "trocar", "Provável"),
        item("velas", "Velas de ignição", 30_000.0, 0.0, "trocar (e ver os cabos)", "Provável"),
        item("calibragem", "Calibragem dos pneus", 0.0, 0.5, "calibrar com os pneus frios (inclusive o estepe)", "Provável"),
        item("rodizio", "Rodízio, alinhamento e balanceamento", 10_000.0, 12.0, "fazer rodízio, alinhar e balancear", "Provável"),
        item("pneus", "Pneus (troca)", 40_000.0, 60.0, "trocar se o sulco chegar ao TWI (1,6 mm) ou aos 5 anos", "Provável"),
        item("freios", "Pastilhas e discos de freio", 20_000.0, 12.0, "conferir a espessura e trocar se preciso", "Provável"),
        item("bateria", "Bateria", 0.0, 36.0, "testar; trocar se fraca (o app avisa pela tensão)", "Provável"),
        item("palhetas", "Palhetas do limpador", 0.0, 12.0, "trocar", "Provável"),
    ]
}

/// Uso medido pela telemetria (só com o carro de verdade).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Uso {
    pub horas_motor: f64,
    pub horas_marcha_lenta: f64,
}

impl Uso {
    /// Trânsito pesado: mais de 30 % do tempo em marcha lenta (com pelo menos 5 h medidas). Sem dados ainda:
    /// considera severo (o mais seguro para o óleo na cidade).
    pub fn severo(&self) -> bool {
        self.horas_motor < 5.0 || self.horas_marcha_lenta / self.horas_motor > 0.3
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cuidados {
    /// Odômetro do painel (km) informado + o que a central mediu depois.
    pub odometro: Option<f64>,
    pub itens: Vec<Item>,
    pub uso: Uso,
}

impl Default for Cuidados {
    fn default() -> Self {
        Cuidados { odometro: None, itens: padrao(), uso: Uso::default() }
    }
}

/// Situação de um item.
#[derive(Debug, Clone, PartialEq)]
pub enum Situacao {
    /// Nunca informado: falta dizer quando foi feito.
    SemRegistro,
    /// Fração do prazo usada (0 a 1+) e o que falta em palavras.
    Prazo(f64, String),
}

impl Cuidados {
    /// Intervalo efetivo (km, meses): o óleo encurta pela metade no uso severo.
    pub fn intervalo(&self, it: &Item) -> (f64, f64) {
        if it.id == "oleo_motor" && self.uso.severo() {
            (it.km / 2.0, it.meses / 2.0)
        } else {
            (it.km, it.meses)
        }
    }

    pub fn situacao(&self, it: &Item, hoje: i64) -> Situacao {
        if it.ultimo_km.is_none() && it.ultimo_dia.is_none() {
            return Situacao::SemRegistro;
        }
        let (ikm, imeses) = self.intervalo(it);
        let mut frac: f64 = 0.0;
        let mut partes = Vec::new();
        if ikm > 0.0 {
            if let (Some(u), Some(o)) = (it.ultimo_km, self.odometro) {
                let feito = (o - u).max(0.0);
                frac = frac.max(feito / ikm);
                let resta = ikm - feito;
                partes.push(if resta >= 0.0 { format!("faltam {resta:.0} km") } else { format!("passou {:.0} km", -resta) });
            }
        }
        if imeses > 0.0 {
            if let Some(d) = it.ultimo_dia {
                let dias_int = imeses * 30.44;
                let passados = (hoje - d).max(0) as f64;
                frac = frac.max(passados / dias_int);
                let resta = dias_int - passados;
                partes.push(if resta >= 0.0 { format!("faltam {resta:.0} dias") } else { format!("passou {:.0} dias", -resta) });
            }
        }
        Situacao::Prazo(frac, partes.join(" · "))
    }

    /// "Feito hoje": guarda o odômetro atual e o dia.
    pub fn feito(&mut self, id: &str, hoje: i64) -> bool {
        let o = self.odometro;
        match self.itens.iter_mut().find(|i| i.id == id) {
            Some(it) => {
                it.ultimo_km = o;
                it.ultimo_dia = Some(hoje);
                true
            }
            None => false,
        }
    }

    /// Soma km medidos pela central (carro de verdade) e o tempo de motor/marcha lenta.
    pub fn rodar(&mut self, km: f64, dt_s: f64, rpm: Option<f64>, kmh: Option<f64>) {
        if let Some(o) = self.odometro.as_mut() {
            *o += km.max(0.0);
        }
        if rpm.unwrap_or(0.0) > 500.0 {
            self.uso.horas_motor += dt_s / 3600.0;
            if kmh.unwrap_or(0.0) < 3.0 {
                self.uso.horas_marcha_lenta += dt_s / 3600.0;
            }
        }
    }

    /// Os mais urgentes primeiro (sem registro por último).
    pub fn ordem(&self, hoje: i64) -> Vec<(usize, Situacao)> {
        let mut v: Vec<(usize, Situacao)> = self.itens.iter().enumerate().map(|(i, it)| (i, self.situacao(it, hoje))).collect();
        v.sort_by(|a, b| {
            let f = |s: &Situacao| match s {
                Situacao::Prazo(f, _) => *f,
                Situacao::SemRegistro => -1.0,
            };
            f(&b.1).total_cmp(&f(&a.1))
        });
        v
    }

    pub fn texto(&self) -> String {
        let mut t = format!(
            "odometro={}\nhoras_motor={:.4}\nhoras_lenta={:.4}\n",
            self.odometro.map_or("-".into(), |o| format!("{o:.1}")),
            self.uso.horas_motor,
            self.uso.horas_marcha_lenta
        );
        for it in &self.itens {
            t.push_str(&format!(
                "{}={};{};{};{}\n",
                it.id,
                it.ultimo_km.map_or("-".into(), |k| format!("{k:.0}")),
                it.ultimo_dia.map_or("-".into(), |d| d.to_string()),
                it.km,
                it.meses
            ));
        }
        t
    }

    pub fn ler(texto: &str) -> Self {
        let mut c = Cuidados::default();
        for linha in texto.lines() {
            let Some((k, v)) = linha.split_once('=') else { continue };
            match k {
                "odometro" => c.odometro = v.parse().ok().filter(|x: &f64| (0.0..2_000_000.0).contains(x)),
                "horas_motor" => c.uso.horas_motor = v.parse().unwrap_or(0.0),
                "horas_lenta" => c.uso.horas_marcha_lenta = v.parse().unwrap_or(0.0),
                id => {
                    if let Some(it) = c.itens.iter_mut().find(|i| i.id == id) {
                        let p: Vec<&str> = v.split(';').collect();
                        if p.len() == 4 {
                            it.ultimo_km = p[0].parse().ok();
                            it.ultimo_dia = p[1].parse().ok();
                            if let Ok(x) = p[2].parse::<f64>() {
                                if (0.0..1_000_000.0).contains(&x) {
                                    it.km = x;
                                }
                            }
                            if let Ok(x) = p[3].parse::<f64>() {
                                if (0.0..240.0).contains(&x) {
                                    it.meses = x;
                                }
                            }
                        }
                    }
                }
            }
        }
        c
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn oleo_vence_por_km_ou_tempo_e_encurta_no_uso_severo() {
        let mut c = Cuidados { odometro: Some(100_000.0), ..Default::default() };
        c.uso = Uso { horas_motor: 100.0, horas_marcha_lenta: 10.0 }; // estrada: normal
        assert!(c.feito("oleo_motor", 20_000));
        c.odometro = Some(108_000.0);
        let it = c.itens[0].clone();
        match c.situacao(&it, 20_030) {
            Situacao::Prazo(f, t) => {
                assert!((f - 0.8).abs() < 1e-9, "{f}");
                assert!(t.contains("faltam 2000 km"), "{t}");
            }
            s => panic!("{s:?}"),
        }
        c.uso = Uso { horas_motor: 100.0, horas_marcha_lenta: 50.0 }; // trânsito: severo -> 5000 km
        assert!(matches!(c.situacao(&it, 20_030), Situacao::Prazo(f, _) if f > 1.5));
        // por tempo: 12 meses sem rodar
        c.uso = Uso { horas_motor: 100.0, horas_marcha_lenta: 10.0 };
        c.odometro = Some(100_100.0);
        assert!(matches!(c.situacao(&it, 20_400), Situacao::Prazo(f, _) if f > 1.0));
    }

    #[test]
    fn sem_registro_e_ordem_por_urgencia() {
        let mut c = Cuidados { odometro: Some(50_000.0), ..Default::default() };
        let hoje = 20_000;
        c.feito("filtro_ar", hoje - 400);
        c.feito("velas", hoje);
        let o = c.ordem(hoje);
        assert_eq!(c.itens[o[0].0].id, "filtro_ar");
        assert!(matches!(o.last().unwrap().1, Situacao::SemRegistro));
    }

    #[test]
    fn rodar_soma_odometro_e_marcha_lenta_e_arquivo_ida_e_volta() {
        let mut c = Cuidados { odometro: Some(1000.0), ..Default::default() };
        c.rodar(0.5, 3600.0, Some(850.0), Some(0.0));
        assert_eq!(c.odometro, Some(1000.5));
        assert!((c.uso.horas_marcha_lenta - 1.0).abs() < 1e-9);
        c.feito("pneus", 19_000);
        c.itens[0].km = 7500.0;
        let d = Cuidados::ler(&c.texto());
        assert_eq!(d.odometro, Some(1000.5));
        assert_eq!(d.itens[0].km, 7500.0);
        assert_eq!(d.itens.iter().find(|i| i.id == "pneus").unwrap().ultimo_dia, Some(19_000));
    }
}

//! Central Marelli 4SV simulada byte a byte (testes e modo demonstração do app, sem o carro).
//!
//! Faz o que a central faz na linha K: decodifica o endereço a 5 baud pelo tempo das quebras, responde 0x55 e os
//! bytes-chave na velocidade certa, devolve o eco de tudo que o app escreve (cabo de um fio), confirma cada byte
//! com o complemento e responde identificação, grupos e falhas. O relógio é virtual: nada espera de verdade.
//! Os valores são de um Gol 1.0 em marcha lenta, motor quente (PESQUISA §6), não de um carro real.

use std::collections::VecDeque;
use std::time::Duration;

use crate::{titulo, Linha};

/// Defeitos que o simulador sabe imitar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Defeito {
    /// Ignição desligada ou cabo fora: nada responde.
    Desligada,
    /// Responde com bytes-chave de KWP2000.
    Kwp2000,
    /// Confirma os bytes do 1º pedido do app com o complemento errado.
    ComplementoErrado,
    /// O cabo devolve o eco trocado.
    EcoErrado,
}

enum Fase {
    Dormindo,
    EsperandoComplementoChave,
    Transmitindo { bloco: Vec<u8>, pos: usize },
    Recebendo { buf: Vec<u8> },
    Encerrada,
}

pub struct CentralSimulada {
    relogio: Duration,
    baud_certo: u32,
    baud: u32,
    quebras: Vec<(Duration, bool)>,
    entrada: VecDeque<u8>,
    fase: Fase,
    contador: u8,
    fila: VecDeque<Vec<u8>>,
    falhas: Vec<(u16, u8)>,
    defeito: Option<Defeito>,
    pedidos: usize,
    /// Cenário com o tempo do relógio de parede (modo demonstração do app); `None` = valores fixos (testes).
    cenario: Option<std::time::Instant>,
}

const ID: [&str; 4] = ["030906032E  ", "MARELLI 4SV ", "1.0 8V EA111", " SIMULADA   "];

impl CentralSimulada {
    pub fn nova() -> Self {
        CentralSimulada {
            relogio: Duration::ZERO,
            baud_certo: 9600,
            baud: 0,
            quebras: Vec::new(),
            entrada: VecDeque::new(),
            fase: Fase::Dormindo,
            contador: 0,
            fila: VecDeque::new(),
            falhas: Vec::new(),
            defeito: None,
            pedidos: 0,
            cenario: None,
        }
    }

    pub fn com_baud(mut self, baud: u32) -> Self {
        self.baud_certo = baud;
        self
    }

    pub fn com_falhas(mut self, falhas: &[(u16, u8)]) -> Self {
        self.falhas = falhas.to_vec();
        self
    }

    /// Demonstração com tempo real: 0–15 s motor desligado; 15–75 s ligado esquentando (água 30 → 95 °C);
    /// 75–120 s marcha lenta quente; 120–140 s a 2000 rpm; depois marcha lenta. Serve para treinar o roteiro guiado.
    pub fn com_cenario(mut self) -> Self {
        self.cenario = Some(std::time::Instant::now());
        self
    }

    pub fn com_defeito(mut self, d: Defeito) -> Self {
        self.defeito = Some(d);
        self
    }

    /// O app mandou o fim da comunicação (0x06).
    pub fn encerrada(&self) -> bool {
        matches!(self.fase, Fase::Encerrada)
    }

    /// Nível da linha num instante: `true` = alto (sem quebra).
    fn nivel(&self, t: Duration) -> bool {
        self.quebras.iter().rev().find(|(q, _)| *q <= t).map_or(true, |&(_, ligada)| !ligada)
    }

    /// Lê o endereço pelos meios dos bits a 5 baud, a partir da 1ª quebra (bit de início).
    fn endereco_5_baud(&self) -> Option<u8> {
        let inicio = self.quebras.iter().find(|(_, ligada)| *ligada)?.0;
        let meio = |i: u32| inicio + Duration::from_millis(200) * i + Duration::from_millis(100);
        if self.nivel(meio(0)) {
            return None;
        }
        let mut end = 0u8;
        for i in 0..7 {
            if self.nivel(meio(i + 1)) {
                end |= 1 << i;
            }
        }
        let paridade = self.nivel(meio(8));
        ((end.count_ones() + u32::from(paridade)) % 2 == 1).then_some(end)
    }

    fn bloco(&mut self, titulo: u8, dados: &[u8]) -> Vec<u8> {
        self.contador = self.contador.wrapping_add(1);
        let mut b = vec![(dados.len() + 3) as u8, self.contador, titulo];
        b.extend_from_slice(dados);
        b.push(0x03);
        b
    }

    fn transmitir_proximo(&mut self) {
        let dados = self.fila.pop_front();
        let bloco = match dados {
            Some(b) => self.bloco(b[0], &b[1..]),
            None => self.bloco(titulo::ACK, &[]),
        };
        self.entrada.push_back(bloco[0]);
        self.fase = Fase::Transmitindo { bloco, pos: 0 };
    }

    /// (rpm, água °C, bateria V, coletor mbar, injeção ms) do cenário no instante `t` segundos.
    fn estado_cenario(t: f64) -> (f64, f64, f64, f64, f64) {
        match t {
            t if t < 15.0 => (0.0, 30.0, 12.6, 1000.0, 0.0),
            t if t < 75.0 => (1000.0 - (t - 15.0) * 2.0, 30.0 + (t - 15.0) * 65.0 / 60.0, 14.1, 360.0, 3.6),
            t if t < 120.0 => (850.0, 95.0, 14.0, 320.0, 3.0),
            t if t < 140.0 => (2000.0, 96.0, 14.2, 280.0, 2.5),
            _ => (850.0, 96.0, 14.0, 320.0, 3.0),
        }
    }

    fn grupo(&self, n: u8) -> Option<[u8; 12]> {
        let (rpm, agua, bat, col, inj) = match self.cenario {
            Some(t0) => Self::estado_cenario(t0.elapsed().as_secs_f64()),
            None => (850.0, 100.0, 14.0, 320.0, 3.0),
        };
        let b = |v: f64| v.round().clamp(0.0, 255.0) as u8;
        // fórmulas: rpm 0,2·50·b; água 10·(b−100)·0,1; V 0,001·100·b; mbar 0,04·100·b; ms 0,01·10·b
        let (r, a, v, c, i) = (b(rpm / 10.0), b(agua + 100.0), b(bat * 10.0), b(col / 4.0), b(inj * 10.0));
        Some(match n {
            // rotação · água · lambda 0 % · bits
            1 => [0x01, 0x32, r, 0x05, 0x0A, a, 0x14, 0x01, 0x80, 0x10, 0x00, 0xFF],
            // rotação · carga 15 % · injeção · coletor
            2 => [0x01, 0x32, r, 0x21, 0x00, 0x26, 0x0F, 0x0A, i, 0x12, 0x64, c],
            // rotação · bateria · água · ar 40 °C
            4 => [0x01, 0x32, r, 0x06, 0x64, v, 0x05, 0x0A, a, 0x05, 0x0A, 0x8C],
            // rotação · carga · velocidade 0 km/h (parado) · modo
            5 => [0x01, 0x32, r, 0x21, 0x00, 0x26, 0x07, 0x64, 0x00, 0x25, 0x00, 0x01],
            _ => return None,
        })
    }

    fn processar_pedido(&mut self, corpo: &[u8]) {
        // corpo = contador, título, dados..., 0x03
        self.pedidos += 1;
        if corpo.last() != Some(&0x03) || corpo[0] != self.contador.wrapping_add(1) {
            self.fase = Fase::Encerrada; // pedido torto: a central se cala
            return;
        }
        self.contador = corpo[0];
        let dados = &corpo[2..corpo.len() - 1];
        match corpo[1] {
            titulo::ACK => {}
            titulo::FIM => {
                self.fase = Fase::Encerrada;
                return;
            }
            titulo::LER_GRUPO => match dados.first().and_then(|&g| self.grupo(g)) {
                Some(g) => self.fila.push_back([&[titulo::GRUPO][..], &g].concat()),
                None => self.fila.push_back(vec![titulo::NAK]),
            },
            titulo::LER_FALHAS => {
                let mut trios: Vec<u8> = self
                    .falhas
                    .iter()
                    .flat_map(|&(c, t)| [(c >> 8) as u8, c as u8, t])
                    .collect();
                if trios.is_empty() {
                    trios = vec![0xFF, 0xFF, 0x88];
                }
                // até 4 falhas por bloco
                for parte in trios.chunks(12) {
                    self.fila.push_back([&[titulo::FALHAS][..], parte].concat());
                }
            }
            _ => self.fila.push_back(vec![titulo::NAK]),
        }
        self.transmitir_proximo();
    }

    /// O que a central faz com um byte que o app escreveu (depois do eco).
    fn receber(&mut self, b: u8) {
        match std::mem::replace(&mut self.fase, Fase::Encerrada) {
            Fase::Dormindo => self.fase = Fase::Dormindo,
            Fase::Encerrada => {}
            Fase::EsperandoComplementoChave => {
                if b == !0x8A {
                    for t in ID {
                        self.fila.push_back([&[titulo::TEXTO][..], t.as_bytes()].concat());
                    }
                    self.transmitir_proximo();
                }
            }
            Fase::Transmitindo { bloco, pos } => {
                if b != !bloco[pos] {
                    return; // confirmação errada: a central para
                }
                let pos = pos + 1;
                self.entrada.push_back(bloco[pos]);
                self.fase = if pos == bloco.len() - 1 {
                    Fase::Recebendo { buf: Vec::new() }
                } else {
                    Fase::Transmitindo { bloco, pos }
                };
            }
            Fase::Recebendo { mut buf } => {
                buf.push(b);
                let total = usize::from(buf[0]) + 1;
                if buf.len() < total {
                    let erro = self.defeito == Some(Defeito::ComplementoErrado) && self.pedidos >= 5;
                    self.entrada.push_back(if erro { b } else { !b });
                    self.fase = Fase::Recebendo { buf };
                } else {
                    self.processar_pedido(&buf[1..]);
                }
            }
        }
    }
}

impl Linha for CentralSimulada {
    fn velocidade(&mut self, baud: u32) -> std::io::Result<()> {
        self.baud = baud;
        if matches!(self.fase, Fase::Dormindo)
            && self.defeito != Some(Defeito::Desligada)
            && self.endereco_5_baud() == Some(0x01)
        {
            self.quebras.clear();
            if baud == self.baud_certo {
                let chave = if self.defeito == Some(Defeito::Kwp2000) { [0xEF, 0x8F] } else { [0x01, 0x8A] };
                self.entrada.extend([0x55, chave[0], chave[1]]);
                self.fase = Fase::EsperandoComplementoChave;
            } else {
                self.entrada.push_back(0x2A); // 0x55 lido na velocidade errada vira lixo
            }
        } else {
            self.quebras.clear();
        }
        Ok(())
    }

    fn quebra(&mut self, ligada: bool) -> std::io::Result<()> {
        self.quebras.push((self.relogio, ligada));
        Ok(())
    }

    fn escrever(&mut self, byte: u8) -> std::io::Result<()> {
        let eco = if self.defeito == Some(Defeito::EcoErrado) { byte ^ 0x01 } else { byte };
        self.entrada.push_back(eco);
        self.relogio += Duration::from_millis(1);
        self.receber(byte);
        Ok(())
    }

    fn ler(&mut self, prazo: Duration) -> std::io::Result<Option<u8>> {
        match self.entrada.pop_front() {
            Some(b) => {
                self.relogio += Duration::from_millis(1);
                Ok(Some(b))
            }
            None => {
                self.relogio += prazo;
                Ok(None)
            }
        }
    }

    fn limpar(&mut self) -> std::io::Result<()> {
        Ok(()) // o simulador não gera lixo de break
    }

    fn agora(&self) -> Duration {
        self.relogio
    }

    fn esperar(&mut self, quanto: Duration) {
        self.relogio += quanto;
    }
}

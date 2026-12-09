//! Linha K e KW1281 (VW) para a central Marelli 4SV do Gol 2003, pelo cabo KKL 409.1 (FTDI).
//!
//! Só LEITURA neste núcleo (F1): identificação, falhas, grupos de valores medidos, manter a sessão e encerrar.
//! Escrita (apagar falhas, ajuste básico, atuadores) entra na F4, sempre com o "sim" do Rafael; codificação, EEPROM,
//! login e imobilizador NUNCA (CLAUDE.md, regras 1 e 2): este crate nem tem esses títulos.
//!
//! Protocolo: PESQUISA §4 (kw1281test `BlockTitle.cs`, OldBoard `Kwp1281.kt`, Caruspex `kwp1281.rs`).
//! O cabo KKL é de UM fio: todo byte enviado volta como eco e é conferido.

pub mod ftdi;
pub mod simulador;

use std::fmt;
use std::time::Duration;

/// O cabo (ou a central simulada). Tempo próprio para o simulador não precisar esperar de verdade.
pub trait Linha {
    /// Troca a velocidade da serial (9600 ou 10400 para a central do motor).
    fn velocidade(&mut self, baud: u32) -> std::io::Result<()>;
    /// `true` = linha K em nível baixo (break). Usado só no acordar a 5 baud.
    fn quebra(&mut self, ligada: bool) -> std::io::Result<()>;
    fn escrever(&mut self, byte: u8) -> std::io::Result<()>;
    /// Um byte, ou `None` se o prazo acabou.
    fn ler(&mut self, prazo: Duration) -> std::io::Result<Option<u8>>;
    /// Descarta o que estiver esperando na entrada (lixo do break).
    fn limpar(&mut self) -> std::io::Result<()>;
    /// Tempo desde que a linha abriu (relógio que só anda para frente).
    fn agora(&self) -> Duration;
    fn esperar(&mut self, quanto: Duration);
}

/// Títulos dos blocos que este núcleo conhece (os de escrita proibida não existem aqui).
pub mod titulo {
    pub const LER_FALHAS: u8 = 0x07;
    pub const FIM: u8 = 0x06;
    pub const ACK: u8 = 0x09;
    pub const NAK: u8 = 0x0A;
    pub const LER_GRUPO: u8 = 0x29;
    pub const TEXTO: u8 = 0xF6;
    pub const FALHAS: u8 = 0xFC;
    pub const GRUPO: u8 = 0xE7;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Erro {
    /// A central não respondeu no prazo (ignição desligada, cabo solto, endereço errado).
    SemResposta(&'static str),
    /// O eco do cabo não bateu: cabo com defeito ou outro aparelho na linha.
    Eco { enviado: u8, voltou: u8 },
    /// A central não confirmou o byte com o complemento.
    Complemento { enviado: u8, voltou: u8 },
    /// Bloco mal formado (fim diferente de 0x03, contador fora de ordem...).
    Bloco(String),
    /// A central respondeu com bytes-chave de KWP2000 (ainda não suportado no app: usar o Caruspex no PC).
    Kwp2000 { chave: (u8, u8) },
    /// Bytes-chave desconhecidos (registrar e estudar).
    ChaveDesconhecida { chave: (u8, u8) },
    /// A central recusou o pedido (NAK).
    Recusado,
    Io(String),
}

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Erro::SemResposta(onde) => write!(f, "a central não respondeu ({onde}); confira a ignição ligada e o cabo"),
            Erro::Eco { enviado, voltou } => write!(f, "eco do cabo errado: enviei {enviado:02X}, voltou {voltou:02X}"),
            Erro::Complemento { enviado, voltou } => {
                write!(f, "a central não confirmou {enviado:02X} (voltou {voltou:02X})")
            }
            Erro::Bloco(m) => write!(f, "bloco inválido: {m}"),
            Erro::Kwp2000 { chave } => write!(f, "a central fala KWP2000 (chave {:02X} {:02X})", chave.0, chave.1),
            Erro::ChaveDesconhecida { chave } => write!(f, "bytes-chave desconhecidos {:02X} {:02X}", chave.0, chave.1),
            Erro::Recusado => write!(f, "a central recusou o pedido"),
            Erro::Io(m) => write!(f, "erro no cabo: {m}"),
        }
    }
}

impl std::error::Error for Erro {}

impl From<std::io::Error> for Erro {
    fn from(e: std::io::Error) -> Self {
        Erro::Io(e.to_string())
    }
}

pub type Resultado<T> = Result<T, Erro>;

/// Um bloco recebido: título e dados (sem tamanho, contador e o 0x03 do fim).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bloco {
    pub titulo: u8,
    pub dados: Vec<u8>,
}

/// Direção de um byte no registro técnico.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direcao {
    Enviado,
    Recebido,
}

/// Prazos (PESQUISA §4; os da norma ISO 9141 que o KW1281 usa).
pub mod prazo {
    use std::time::Duration;
    pub const BIT_5_BAUD: Duration = Duration::from_millis(200);
    /// Linha em repouso antes de acordar.
    pub const REPOUSO: Duration = Duration::from_millis(300);
    /// Do fim do endereço até o 0x55 (W1 ≤ 300 ms) com folga para o stop bit.
    pub const SINCRONISMO: Duration = Duration::from_millis(800);
    pub const ENTRE_BYTES: Duration = Duration::from_millis(100);
    /// Antes de devolver o complemento do 2º byte-chave (W4 = 25 a 50 ms).
    pub const W4: Duration = Duration::from_millis(30);
    pub const BLOCO: Duration = Duration::from_millis(1100);
    /// Entre uma tentativa de acordar e outra (OldBoard: a central "descansa").
    pub const DESCANSO: Duration = Duration::from_millis(2600);
}

/// Velocidades tentadas para a central do motor (OldBoard: 9600 e depois 10400).
pub const VELOCIDADES: [u32; 2] = [9600, 10400];

/// Os 10 bits do endereço a 5 baud: início (0), 7 bits de dados do menos para o mais significativo, paridade
/// ímpar e fim (1). `true` = nível alto.
pub fn bits_5_baud(endereco: u8) -> [bool; 10] {
    let mut b = [false; 10];
    for (i, bit) in b.iter_mut().enumerate().skip(1).take(7) {
        *bit = endereco >> (i - 1) & 1 == 1;
    }
    b[8] = (endereco & 0x7F).count_ones() % 2 == 0; // paridade ímpar
    b[9] = true;
    b
}

/// O que os bytes-chave (sem o bit de paridade) dizem do protocolo (regra do Caruspex `protocol_from_key_bytes`).
pub fn protocolo_da_chave(k1: u8, k2: u8) -> Resultado<()> {
    let (a, b) = (k1 & 0x7F, k2 & 0x7F);
    if (a, b) == (0x01, 0x0A) {
        Ok(())
    } else if matches!(a, 0x6B | 0x0F | 0x6D | 0x6E) || b == 0x0F {
        Err(Erro::Kwp2000 { chave: (k1, k2) })
    } else {
        Err(Erro::ChaveDesconhecida { chave: (k1, k2) })
    }
}

/// Sessão KW1281 aberta com uma central.
pub struct Sessao<L: Linha> {
    linha: L,
    contador: u8,
    /// Velocidade que funcionou.
    pub baud: u32,
    /// Textos da identificação (blocos 0xF6), na ordem.
    pub identificacao: Vec<String>,
    /// Bytes crus com o tempo (modo técnico e sessão gravada). Desligado: `None`.
    pub registro: Option<Vec<(Duration, Direcao, u8)>>,
}

impl<L: Linha> Sessao<L> {
    /// Acorda a central no `endereco` (0x01 = motor) tentando as velocidades e até `rodadas` vezes cada.
    pub fn conectar(linha: L, endereco: u8, rodadas: usize) -> Resultado<Self> {
        let mut s = Sessao { linha, contador: 0, baud: 0, identificacao: Vec::new(), registro: Some(Vec::new()) };
        let mut ultimo = Erro::SemResposta("acordar");
        for rodada in 0..rodadas.max(1) {
            for (i, &baud) in VELOCIDADES.iter().enumerate() {
                if rodada + i > 0 {
                    s.linha.esperar(prazo::DESCANSO);
                }
                match s.acordar(endereco, baud) {
                    Ok(()) => {
                        s.baud = baud;
                        s.receber_ate_ack()?.into_iter().for_each(|b| {
                            if b.titulo == titulo::TEXTO {
                                s.identificacao.push(texto(&b.dados));
                            }
                        });
                        return Ok(s);
                    }
                    // protocolo diferente ou cabo com eco errado não melhoram tentando de novo (e a causa real não
                    // pode virar "não respondeu")
                    Err(e @ (Erro::Kwp2000 { .. } | Erro::ChaveDesconhecida { .. } | Erro::Eco { .. })) => return Err(e),
                    Err(e) => ultimo = e,
                }
            }
        }
        Err(ultimo)
    }

    fn acordar(&mut self, endereco: u8, baud: u32) -> Resultado<()> {
        self.linha.quebra(false)?;
        self.linha.esperar(prazo::REPOUSO);
        let inicio = self.linha.agora();
        for (i, &alto) in bits_5_baud(endereco).iter().enumerate() {
            // tempo marcado desde o início: o erro de um bit não se acumula no seguinte
            let alvo = inicio + prazo::BIT_5_BAUD * i as u32;
            let agora = self.linha.agora();
            if alvo > agora {
                self.linha.esperar(alvo - agora);
            }
            self.linha.quebra(!alto)?;
        }
        // durante o bit de fim a serial já muda de velocidade: o 0x55 chega logo depois
        self.linha.velocidade(baud)?;
        self.linha.limpar()?;
        let sinc = self.ler(prazo::SINCRONISMO, "sincronismo 0x55")?;
        if sinc != 0x55 {
            return Err(Erro::SemResposta("sincronismo 0x55 (velocidade errada?)"));
        }
        let k1 = self.ler(prazo::ENTRE_BYTES * 3, "1º byte-chave")?;
        let k2 = self.ler(prazo::ENTRE_BYTES * 3, "2º byte-chave")?;
        protocolo_da_chave(k1, k2)?;
        self.linha.esperar(prazo::W4);
        self.enviar_byte(!k2)?;
        self.contador = 0;
        Ok(())
    }

    fn anotar(&mut self, d: Direcao, b: u8) {
        let t = self.linha.agora();
        if let Some(r) = self.registro.as_mut() {
            r.push((t, d, b));
        }
    }

    fn ler(&mut self, prazo: Duration, onde: &'static str) -> Resultado<u8> {
        let b = self.linha.ler(prazo)?.ok_or(Erro::SemResposta(onde))?;
        self.anotar(Direcao::Recebido, b);
        Ok(b)
    }

    /// Escreve e confere o eco do cabo de um fio.
    fn enviar_byte(&mut self, b: u8) -> Resultado<()> {
        self.linha.escrever(b)?;
        self.anotar(Direcao::Enviado, b);
        let eco = self.linha.ler(prazo::ENTRE_BYTES)?.ok_or(Erro::SemResposta("eco do cabo"))?;
        if eco != b {
            return Err(Erro::Eco { enviado: b, voltou: eco });
        }
        Ok(())
    }

    fn proximo_contador(&mut self) -> u8 {
        self.contador = self.contador.wrapping_add(1);
        self.contador
    }

    /// Envia um bloco: cada byte (menos o 0x03 do fim) é confirmado pela central com o complemento.
    fn enviar_bloco(&mut self, titulo: u8, dados: &[u8]) -> Resultado<()> {
        let cont = self.proximo_contador();
        let mut bytes = Vec::with_capacity(dados.len() + 4);
        bytes.push((dados.len() + 3) as u8);
        bytes.push(cont);
        bytes.push(titulo);
        bytes.extend_from_slice(dados);
        for &b in &bytes {
            self.enviar_byte(b)?;
            let c = self.ler(prazo::ENTRE_BYTES, "complemento da central")?;
            if c != !b {
                return Err(Erro::Complemento { enviado: b, voltou: c });
            }
        }
        self.enviar_byte(0x03)
    }

    /// Recebe um bloco confirmando cada byte com o complemento.
    fn receber_bloco(&mut self) -> Resultado<Bloco> {
        let tam = self.ler(prazo::BLOCO, "início do bloco")?;
        if tam < 3 {
            return Err(Erro::Bloco(format!("tamanho {tam}")));
        }
        self.enviar_byte(!tam)?;
        let mut corpo = Vec::with_capacity(tam as usize);
        for i in 1..=tam {
            let b = self.ler(prazo::ENTRE_BYTES, "meio do bloco")?;
            corpo.push(b);
            if i < tam {
                self.enviar_byte(!b)?;
            }
        }
        if corpo.last() != Some(&0x03) {
            return Err(Erro::Bloco("não termina em 0x03".into()));
        }
        let esperado = self.contador.wrapping_add(1);
        if corpo[0] != esperado {
            return Err(Erro::Bloco(format!("contador {} (esperava {esperado})", corpo[0])));
        }
        self.contador = corpo[0];
        Ok(Bloco { titulo: corpo[1], dados: corpo[2..corpo.len() - 1].to_vec() })
    }

    /// Recebe blocos confirmando cada um com ACK até a central mandar ACK (a vez volta para o app).
    fn receber_ate_ack(&mut self) -> Resultado<Vec<Bloco>> {
        let mut blocos = Vec::new();
        loop {
            let b = self.receber_bloco()?;
            match b.titulo {
                titulo::ACK => return Ok(blocos),
                titulo::NAK => return Err(Erro::Recusado),
                _ => {
                    blocos.push(b);
                    self.enviar_bloco(titulo::ACK, &[])?;
                }
            }
        }
    }

    /// Mantém a sessão viva (mandar a cada ≤ 500 ms sem outro pedido; sem isso a central encerra).
    pub fn manter(&mut self) -> Resultado<()> {
        self.enviar_bloco(titulo::ACK, &[])?;
        self.receber_ate_ack().map(|_| ())
    }

    /// Dados dos 4 trios do grupo (decodificar com `carro_dados::decodificar_grupo`).
    pub fn ler_grupo(&mut self, grupo: u8) -> Resultado<Vec<u8>> {
        self.enviar_bloco(titulo::LER_GRUPO, &[grupo])?;
        let blocos = self.receber_ate_ack()?;
        blocos
            .into_iter()
            .find(|b| b.titulo == titulo::GRUPO)
            .map(|b| b.dados)
            .ok_or_else(|| Erro::Bloco(format!("o grupo {grupo:03} não veio")))
    }

    /// Trios de falhas de todos os blocos 0xFC (decodificar com `carro_dados::decodificar_falhas`).
    pub fn ler_falhas(&mut self) -> Resultado<Vec<u8>> {
        self.enviar_bloco(titulo::LER_FALHAS, &[])?;
        Ok(self
            .receber_ate_ack()?
            .into_iter()
            .filter(|b| b.titulo == titulo::FALHAS)
            .flat_map(|b| b.dados)
            .collect())
    }

    /// Encerra a comunicação (a central não responde ao 0x06) e devolve a linha.
    pub fn encerrar(mut self) -> L {
        let _ = self.enviar_bloco(titulo::FIM, &[]);
        self.linha
    }
}

/// Texto ASCII de um bloco 0xF6 (só imprimíveis; o resto vira espaço), sem espaços nas pontas.
fn texto(dados: &[u8]) -> String {
    dados
        .iter()
        .map(|&b| if (0x20..0x7F).contains(&b) { b as char } else { ' ' })
        .collect::<String>()
        .trim()
        .to_owned()
}

#[cfg(test)]
mod testes {
    use super::simulador::{CentralSimulada, Defeito};
    use super::*;

    #[test]
    fn endereco_01_a_5_baud() {
        // 0x01: dados 1000000, um bit 1 -> paridade ímpar já fechada -> bit de paridade 0
        assert_eq!(bits_5_baud(0x01), [false, true, false, false, false, false, false, false, false, true]);
        assert!(bits_5_baud(0x00)[8]);
    }

    #[test]
    fn chave_kw1281_kwp2000_e_desconhecida() {
        assert_eq!(protocolo_da_chave(0x01, 0x8A), Ok(()));
        assert!(matches!(protocolo_da_chave(0xEF, 0x8F), Err(Erro::Kwp2000 { .. })));
        assert!(matches!(protocolo_da_chave(0x12, 0x34), Err(Erro::ChaveDesconhecida { .. })));
    }

    #[test]
    fn sessao_inteira_com_a_central_simulada() {
        let mut s = Sessao::conectar(CentralSimulada::nova(), 0x01, 2).expect("conectar");
        assert_eq!(s.baud, 9600);
        assert_eq!(s.identificacao[0], "030906032E");
        assert!(s.identificacao.iter().any(|t| t.contains("4SV")));
        let g1 = s.ler_grupo(1).unwrap();
        assert_eq!(g1.len(), 12);
        assert_eq!(g1[..3], [0x01, 0x32, 0x55]); // 850 rpm
        assert_eq!(s.ler_falhas().unwrap(), [0xFF, 0xFF, 0x88]); // cru: "nenhuma falha" (carro-dados filtra)
        s.manter().unwrap();
        let linha = s.encerrar();
        assert!(linha.encerrada());
    }

    #[test]
    fn acha_a_velocidade_10400() {
        let s = Sessao::conectar(CentralSimulada::nova().com_baud(10400), 0x01, 1).unwrap();
        assert_eq!(s.baud, 10400);
    }

    #[test]
    fn falhas_em_dois_blocos() {
        let c = CentralSimulada::nova().com_falhas(&[(16555, 0x82), (16684, 0x07), (16501, 0x02), (16706, 0x03), (16518, 0x23)]);
        let mut s = Sessao::conectar(c, 0x01, 1).unwrap();
        let f = s.ler_falhas().unwrap();
        assert_eq!(f.len(), 15);
        assert_eq!(f[..3], [0x40, 0xAB, 0x82]);
    }

    #[test]
    fn central_desligada_nao_responde() {
        let e = Sessao::conectar(CentralSimulada::nova().com_defeito(Defeito::Desligada), 0x01, 1).err().unwrap();
        assert_eq!(e, Erro::SemResposta("sincronismo 0x55"));
    }

    #[test]
    fn endereco_errado_nao_acorda() {
        assert!(Sessao::conectar(CentralSimulada::nova(), 0x02, 1).is_err());
    }

    #[test]
    fn kwp2000_para_de_tentar() {
        let c = CentralSimulada::nova().com_defeito(Defeito::Kwp2000);
        assert!(matches!(Sessao::conectar(c, 0x01, 3), Err(Erro::Kwp2000 { .. })));
    }

    #[test]
    fn complemento_errado_vira_erro() {
        let mut s = Sessao::conectar(CentralSimulada::nova().com_defeito(Defeito::ComplementoErrado), 0x01, 1).unwrap();
        assert!(matches!(s.ler_grupo(1), Err(Erro::Complemento { .. })));
    }

    #[test]
    fn eco_errado_vira_erro() {
        let e = Sessao::conectar(CentralSimulada::nova().com_defeito(Defeito::EcoErrado), 0x01, 1).err().unwrap();
        assert!(matches!(e, Erro::Eco { .. }));
    }

    #[test]
    fn grupo_inexistente_e_recusado() {
        let mut s = Sessao::conectar(CentralSimulada::nova(), 0x01, 1).unwrap();
        assert_eq!(s.ler_grupo(250), Err(Erro::Recusado));
    }

    #[test]
    fn registro_tecnico_guarda_os_bytes() {
        let s = Sessao::conectar(CentralSimulada::nova(), 0x01, 1).unwrap();
        let r = s.registro.as_ref().unwrap();
        assert_eq!(r[0].2, 0x55);
        assert!(r.iter().any(|&(_, d, b)| d == Direcao::Enviado && b == 0x75));
    }
}

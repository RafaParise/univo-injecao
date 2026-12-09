//! Driver do chip FTDI FT232R do cabo KKL, feito do zero em Rust (o "CD de instalação" do cabo só traz drivers de
//! Windows; no Android quem fala com o chip é o próprio app). Fontes públicas: FTDI AN232B-05 (divisor da
//! velocidade) e o protocolo de controle "SIO" documentado pela FTDI e pelos drivers abertos (só os fatos: números
//! dos pedidos e bits; nenhum código copiado).
//!
//! O chip recebe pedidos de controle (tipo 0x40) e troca dados por dois pontos "bulk": 0x02 (saída) e 0x81
//! (entrada). Cada pacote de entrada começa com 2 bytes de estado do modem, que não são dados.

use std::collections::VecDeque;
use std::io;
use std::time::{Duration, Instant};

use crate::Linha;

/// Acesso USB cru (no Android: o descritor do `UsbDeviceConnection` com ioctl usbfs; nos testes: um chip falso).
pub trait UsbBruto {
    fn controle(&mut self, pedido: u8, valor: u16, indice: u16) -> io::Result<()>;
    /// Lê um pacote da entrada (até `buf.len()` bytes); 0 = nada no prazo.
    fn ler_bulk(&mut self, buf: &mut [u8], prazo: Duration) -> io::Result<usize>;
    fn escrever_bulk(&mut self, dados: &[u8], prazo: Duration) -> io::Result<usize>;
}

/// Pedidos de controle do FT232R.
pub mod pedido {
    pub const RESET: u8 = 0x00;
    pub const MODEM: u8 = 0x01;
    pub const FLUXO: u8 = 0x02;
    pub const VELOCIDADE: u8 = 0x03;
    pub const DADOS: u8 = 0x04;
    pub const LATENCIA: u8 = 0x09;
}

/// 8 bits, sem paridade, 1 stop; bit 14 = quebra (linha em nível baixo).
pub const DADOS_8N1: u16 = 0x0008;
pub const QUEBRA: u16 = 1 << 14;

/// Divisor da velocidade do FT232R (relógio de 3 MHz, frações de 1/8; AN232B-05). Devolve (valor, índice) do pedido.
pub fn divisor(baud: u32) -> (u16, u16) {
    let oitavos = ((3_000_000u64 * 8 + u64::from(baud) / 2) / u64::from(baud.max(1))) as u32;
    let (inteiro, frac) = (oitavos >> 3, oitavos & 7);
    // código das frações no chip: 0, 1/8, 2/8, 3/8, 4/8, 5/8, 6/8, 7/8
    const CODIGO: [u32; 8] = [0, 3, 2, 4, 1, 5, 6, 7];
    let codificado = match (inteiro, frac) {
        (0, _) | (1, 0) => 0, // 3 Mbaud (divisor 1,0 = código 0)
        (1, 4) => 1,          // 2 Mbaud (divisor 1,5 = código 1, caso especial do chip)
        _ => inteiro.min(0x3FFF) | CODIGO[frac as usize] << 14,
    };
    ((codificado & 0xFFFF) as u16, (codificado >> 16) as u16)
}

/// Velocidade que o chip consegue de fato para o divisor (para mostrar o erro no modo técnico).
pub fn baud_real(baud: u32) -> f64 {
    let oitavos = ((3_000_000u64 * 8 + u64::from(baud) / 2) / u64::from(baud.max(1))) as f64;
    3_000_000.0 * 8.0 / oitavos
}

/// O cabo KKL visto como linha K.
pub struct CaboFtdi<U: UsbBruto> {
    usb: U,
    entrada: VecDeque<u8>,
    inicio: Instant,
    quebra: bool,
}

const PACOTE: usize = 64;

impl<U: UsbBruto> CaboFtdi<U> {
    /// Prepara o chip: zera, limpa as filas, sem controle de fluxo, DTR ligado e RTS desligado (o que os
    /// programas abertos de KW1281 usam com cabo KKL [Provável]), latência de 1 ms, 9600 8N1.
    pub fn abrir(mut usb: U) -> io::Result<Self> {
        usb.controle(pedido::RESET, 0, 0)?;
        usb.controle(pedido::RESET, 1, 0)?; // limpa a entrada
        usb.controle(pedido::RESET, 2, 0)?; // limpa a saída
        usb.controle(pedido::FLUXO, 0, 0)?;
        usb.controle(pedido::MODEM, 0x0101, 0)?; // DTR = 1
        usb.controle(pedido::MODEM, 0x0200, 0)?; // RTS = 0
        usb.controle(pedido::LATENCIA, 1, 0)?;
        usb.controle(pedido::DADOS, DADOS_8N1, 0)?;
        let (v, i) = divisor(9600);
        usb.controle(pedido::VELOCIDADE, v, i)?;
        Ok(CaboFtdi { usb, entrada: VecDeque::new(), inicio: Instant::now(), quebra: false })
    }

    /// Lê um pacote do chip e guarda os dados (sem os 2 bytes de estado de cada pacote de 64).
    fn puxar(&mut self, prazo: Duration) -> io::Result<bool> {
        let mut buf = [0u8; 512];
        let n = self.usb.ler_bulk(&mut buf, prazo)?;
        let mut achou = false;
        for pacote in buf[..n].chunks(PACOTE) {
            if pacote.len() > 2 {
                self.entrada.extend(&pacote[2..]);
                achou = true;
            }
        }
        Ok(achou)
    }
}

impl<U: UsbBruto> Linha for CaboFtdi<U> {
    fn velocidade(&mut self, baud: u32) -> io::Result<()> {
        let (v, i) = divisor(baud);
        self.usb.controle(pedido::VELOCIDADE, v, i)
    }

    fn quebra(&mut self, ligada: bool) -> io::Result<()> {
        self.quebra = ligada;
        self.usb.controle(pedido::DADOS, DADOS_8N1 | if ligada { QUEBRA } else { 0 }, 0)
    }

    fn escrever(&mut self, byte: u8) -> io::Result<()> {
        let n = self.usb.escrever_bulk(&[byte], Duration::from_millis(100))?;
        if n == 1 { Ok(()) } else { Err(io::Error::new(io::ErrorKind::TimedOut, "o cabo não aceitou o byte")) }
    }

    fn ler(&mut self, prazo: Duration) -> io::Result<Option<u8>> {
        let fim = Instant::now() + prazo;
        loop {
            if let Some(b) = self.entrada.pop_front() {
                return Ok(Some(b));
            }
            let agora = Instant::now();
            if agora >= fim {
                return Ok(None);
            }
            // o chip manda um pacote só de estado a cada 1 ms (latência) quando não há dado: ler em pedaços curtos
            self.puxar((fim - agora).min(Duration::from_millis(20)))?;
        }
    }

    fn limpar(&mut self) -> io::Result<()> {
        self.entrada.clear();
        self.usb.controle(pedido::RESET, 1, 0)?;
        // o que já estava no caminho USB
        while self.puxar(Duration::from_millis(2))? {
            self.entrada.clear();
        }
        Ok(())
    }

    fn agora(&self) -> Duration {
        self.inicio.elapsed()
    }

    fn esperar(&mut self, quanto: Duration) {
        std::thread::sleep(quanto);
    }
}

/// usbfs (Linux e Android): o descritor de um dispositivo USB aberto (`/dev/bus/usb/...` ou o do
/// `UsbDeviceConnection.getFileDescriptor()`), com os ioctl do kernel.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub mod usbfs {
    use super::UsbBruto;
    use std::io;
    use std::os::fd::RawFd;
    use std::time::Duration;

    #[repr(C)]
    struct Controle {
        tipo: u8,
        pedido: u8,
        valor: u16,
        indice: u16,
        tamanho: u16,
        prazo_ms: u32,
        dados: *mut libc::c_void,
    }

    #[repr(C)]
    struct Bulk {
        ponto: libc::c_uint,
        tamanho: libc::c_uint,
        prazo_ms: libc::c_uint,
        dados: *mut libc::c_void,
    }

    // _IOWR('U', 0, struct usbdevfs_ctrltransfer) e _IOWR('U', 2, struct usbdevfs_bulktransfer): 24 bytes em 64 bits
    const USBDEVFS_CONTROL: u32 = 0xC018_5500;
    const USBDEVFS_BULK: u32 = 0xC018_5502;
    const USBDEVFS_CLAIMINTERFACE: u32 = 0x8004_550F;
    const SAIDA: u32 = 0x02;
    const ENTRADA: u32 = 0x81;

    pub struct Usbfs {
        fd: RawFd,
    }

    fn ioctl(fd: RawFd, req: u32, arg: *mut libc::c_void) -> io::Result<i32> {
        // SAFETY: `arg` aponta para a estrutura certa do pedido e vive durante a chamada
        let r = unsafe { libc::ioctl(fd, req as _, arg) };
        if r < 0 { Err(io::Error::last_os_error()) } else { Ok(r) }
    }

    impl Usbfs {
        /// Usa um descritor já aberto (não fecha ao sair: o dono é quem abriu) e toma a interface 0.
        pub fn de_descritor(fd: RawFd) -> io::Result<Self> {
            let mut interface: libc::c_uint = 0;
            // no Android o Java/JNI já pode ter tomado: "ocupado" pelo próprio app não é erro
            match ioctl(fd, USBDEVFS_CLAIMINTERFACE, &mut interface as *mut _ as *mut libc::c_void) {
                Ok(_) => {}
                Err(e) if e.raw_os_error() == Some(libc::EBUSY) => {}
                Err(e) => return Err(e),
            }
            Ok(Usbfs { fd })
        }
    }

    impl UsbBruto for Usbfs {
        fn controle(&mut self, pedido: u8, valor: u16, indice: u16) -> io::Result<()> {
            let mut c = Controle {
                tipo: 0x40,
                pedido,
                valor,
                indice,
                tamanho: 0,
                prazo_ms: 500,
                dados: std::ptr::null_mut(),
            };
            ioctl(self.fd, USBDEVFS_CONTROL, &mut c as *mut _ as *mut libc::c_void).map(|_| ())
        }

        fn ler_bulk(&mut self, buf: &mut [u8], prazo: Duration) -> io::Result<usize> {
            let mut b = Bulk {
                ponto: ENTRADA,
                tamanho: buf.len() as libc::c_uint,
                prazo_ms: prazo.as_millis().clamp(1, 60_000) as libc::c_uint,
                dados: buf.as_mut_ptr() as *mut libc::c_void,
            };
            match ioctl(self.fd, USBDEVFS_BULK, &mut b as *mut _ as *mut libc::c_void) {
                Ok(n) => Ok(n as usize),
                Err(e) if e.raw_os_error() == Some(libc::ETIMEDOUT) => Ok(0),
                Err(e) => Err(e),
            }
        }

        fn escrever_bulk(&mut self, dados: &[u8], prazo: Duration) -> io::Result<usize> {
            let mut b = Bulk {
                ponto: SAIDA,
                tamanho: dados.len() as libc::c_uint,
                prazo_ms: prazo.as_millis().clamp(1, 60_000) as libc::c_uint,
                dados: dados.as_ptr() as *mut libc::c_void,
            };
            ioctl(self.fd, USBDEVFS_BULK, &mut b as *mut _ as *mut libc::c_void).map(|n| n as usize)
        }
    }

    #[cfg(test)]
    mod testes {
        #[test]
        fn estruturas_do_kernel_tem_24_bytes() {
            assert_eq!(std::mem::size_of::<super::Controle>(), 24);
            assert_eq!(std::mem::size_of::<super::Bulk>(), 24);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn divisores_conhecidos() {
        assert_eq!(divisor(9600), (0x4138, 0)); // valor publicado para 9600 no FT232
        assert_eq!(divisor(10400), (0x4120, 0)); // 288,5 -> 10398,6 baud
        assert!((baud_real(10400) - 10398.6).abs() < 0.1);
        assert_eq!(divisor(115200), (0x001A, 0)); // 26
        assert_eq!(divisor(3_000_000), (0, 0));
        assert_eq!(divisor(2_000_000), (1, 0));
    }

    /// Chip falso: devolve o que foi escrito (eco do cabo de um fio) em pacotes com 2 bytes de estado.
    #[derive(Default)]
    struct ChipFalso {
        controles: Vec<(u8, u16, u16)>,
        fila: VecDeque<u8>,
    }

    impl UsbBruto for ChipFalso {
        fn controle(&mut self, p: u8, v: u16, i: u16) -> io::Result<()> {
            self.controles.push((p, v, i));
            Ok(())
        }
        fn ler_bulk(&mut self, buf: &mut [u8], _prazo: Duration) -> io::Result<usize> {
            buf[0] = 0x01;
            buf[1] = 0x60; // estado do modem
            let mut n = 2;
            while n < 64 && n < buf.len() {
                match self.fila.pop_front() {
                    Some(b) => {
                        buf[n] = b;
                        n += 1;
                    }
                    None => break,
                }
            }
            Ok(n)
        }
        fn escrever_bulk(&mut self, d: &[u8], _prazo: Duration) -> io::Result<usize> {
            self.fila.extend(d);
            Ok(d.len())
        }
    }

    #[test]
    fn abre_configura_e_tira_os_bytes_de_estado() {
        let mut c = CaboFtdi::abrir(ChipFalso::default()).unwrap();
        assert!(c.usb.controles.contains(&(pedido::LATENCIA, 1, 0)));
        assert!(c.usb.controles.contains(&(pedido::VELOCIDADE, 0x4138, 0)));
        c.escrever(0x55).unwrap();
        assert_eq!(c.ler(Duration::from_millis(50)).unwrap(), Some(0x55));
        assert_eq!(c.ler(Duration::from_millis(5)).unwrap(), None);
    }

    #[test]
    fn quebra_liga_e_desliga_o_bit_14() {
        let mut c = CaboFtdi::abrir(ChipFalso::default()).unwrap();
        c.quebra(true).unwrap();
        c.quebra(false).unwrap();
        let ultimos: Vec<_> = c.usb.controles.iter().rev().take(2).copied().collect();
        assert_eq!(ultimos, [(pedido::DADOS, 0x0008, 0), (pedido::DADOS, 0x4008, 0)]);
    }
}

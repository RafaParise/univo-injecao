//! Univo Injeção: leitor da central da injeção do Gol 2003 1.0 8V (Marelli 4SV) pelo cabo KKL, 100% Rust.
//! `sessao`: conexão única e JSON (ponte e relatório). `tela`: pixel art desenhado num quadro de pixels (testável no
//! PC). `android`: a NativeActivity (janela, toque, permissão USB).

pub mod sessao;
pub mod fonte;
pub mod tela;
pub mod trabalho;
pub mod diagnostico;
pub mod roteiro;
pub mod cuidados;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
mod usb;
#[cfg(target_os = "android")]
mod voz;

/// Para o exemplo de fotos (o crate carro-dados não é reexportado).
#[doc(hidden)]
pub fn carro_dados_estado_baixo() -> carro_dados::Estado {
    carro_dados::Estado::Baixo
}

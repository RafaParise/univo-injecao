//! A linha de trabalho que conversa com a central, fora da linha da tela (a tela nunca trava esperando o cabo).
//! A tela manda `Comando`; o trabalho devolve `Evento`. Lê os grupos do painel em rodízio e mantém a sessão viva.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::Duration;

use crate::sessao::{self, ValorCampo};

/// Grupos do painel, em rodízio (rotação/água/lambda, injeção/coletor, bateria/ar, velocidade).
pub const GRUPOS_PAINEL: [u8; 4] = [1, 2, 4, 5];

/// "Reler todos os sensores": os grupos da 4LV/4SV que a PESQUISA §6 lista (a central recusa os que não tem).
pub const GRUPOS_TODOS: [u8; 22] = [1, 2, 3, 4, 5, 6, 10, 14, 15, 16, 22, 23, 28, 30, 32, 33, 50, 54, 60, 62, 70, 99];

#[derive(Debug)]
pub enum Comando {
    /// Abre a sessão: `None` = simulação; `Some(fd)` = cabo USB (próxima etapa).
    Conectar(Option<i32>),
    Desconectar,
    /// Lê todos os grupos uma vez (com progresso) e volta ao rodízio do painel.
    LerTodos,
    LerFalhas,
    Sair,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Evento {
    Progresso(f64, String),
    Reconhecida { simulador: bool, identificacao: Vec<String>, baud: u32 },
    Falhou(String),
    Grupo(u8, Vec<ValorCampo>),
    /// Varredura: (feitos, total, grupos que a central recusou).
    Varredura(usize, usize, Vec<u8>),
    Falhas(Result<Vec<String>, String>),
    Desconectado,
}

/// Começa a linha de trabalho. O `acordar` é chamado a cada evento (a tela redesenha).
pub fn iniciar(acordar: impl Fn() + Send + 'static) -> (Sender<Comando>, Receiver<Evento>) {
    let (tx_c, rx_c) = channel::<Comando>();
    let (tx_e, rx_e) = channel::<Evento>();
    thread::spawn(move || {
        let env = |e: Evento| {
            let _ = tx_e.send(e);
            acordar();
        };
        let mut conectado = false;
        let mut vez = 0usize;
        loop {
            // com sessão: um grupo a cada ~150 ms (isso mantém a central acordada); sem sessão: espera comando
            let espera = if conectado { Duration::from_millis(150) } else { Duration::from_secs(3600) };
            match rx_c.recv_timeout(espera) {
                Ok(Comando::Conectar(fd)) => {
                    env(Evento::Progresso(0.1, "Chamando a central…".into()));
                    let r = sessao::json_abrir(fd.unwrap_or(-1));
                    match ler_abertura(&r) {
                        Ok((baud, identificacao)) => {
                            env(Evento::Progresso(1.0, "Central respondeu".into()));
                            env(Evento::Reconhecida { simulador: fd.is_none(), identificacao, baud });
                            conectado = true;
                        }
                        Err(e) => {
                            env(Evento::Falhou(e));
                            conectado = false;
                        }
                    }
                }
                Ok(Comando::Desconectar) => {
                    sessao::fechar();
                    conectado = false;
                    env(Evento::Desconectado);
                }
                Ok(Comando::LerTodos) => {
                    if !conectado {
                        env(Evento::Falhou("Conecte ao carro primeiro.".into()));
                        continue;
                    }
                    let mut recusados = Vec::new();
                    let n = GRUPOS_TODOS.len();
                    for (i, &g) in GRUPOS_TODOS.iter().enumerate() {
                        match sessao::grupo(g) {
                            Ok(v) => env(Evento::Grupo(g, v)),
                            Err(e) if e.contains("recusou") => recusados.push(g),
                            Err(e) => {
                                sessao::fechar();
                                conectado = false;
                                env(Evento::Falhou(e));
                                break;
                            }
                        }
                        env(Evento::Varredura(i + 1, n, recusados.clone()));
                    }
                }
                Ok(Comando::LerFalhas) => {
                    let r = if conectado { sessao::falhas_texto() } else { Err("Conecte ao carro primeiro.".into()) };
                    env(Evento::Falhas(r));
                }
                Ok(Comando::Sair) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    sessao::fechar();
                    return;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if conectado {
                        let g = GRUPOS_PAINEL[vez % GRUPOS_PAINEL.len()];
                        vez += 1;
                        match sessao::grupo(g) {
                            Ok(v) => env(Evento::Grupo(g, v)),
                            // grupo que a central recusa não derruba a sessão; outro erro derruba
                            Err(e) if e.contains("recusou") => {}
                            Err(e) => {
                                sessao::fechar();
                                conectado = false;
                                env(Evento::Falhou(e));
                            }
                        }
                    }
                }
            }
        }
    });
    (tx_c, rx_e)
}

/// Tira baud e identificação do JSON de `json_abrir` (o formato é nosso; leitura simples, sem biblioteca).
fn ler_abertura(r: &str) -> Result<(u32, Vec<String>), String> {
    if !r.contains("\"ok\":true") {
        let e = r.split("\"erro\":\"").nth(1).and_then(|s| s.split('"').next()).unwrap_or("erro desconhecido");
        return Err(e.to_owned());
    }
    let baud = r.split("\"baud\":").nth(1).and_then(|s| s.split(',').next()).and_then(|s| s.parse().ok()).unwrap_or(0);
    let lista = r.split("\"identificacao\":[").nth(1).and_then(|s| s.split(']').next()).unwrap_or("");
    let id = lista.split("\",\"").map(|s| s.trim_matches('"').to_owned()).filter(|s| !s.is_empty()).collect();
    Ok((baud, id))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn simulacao_conecta_le_o_painel_e_as_falhas() {
        let _t = crate::sessao::TRAVA_TESTE.lock().unwrap_or_else(|e| e.into_inner());
        let (tx, rx) = iniciar(|| {});
        tx.send(Comando::Conectar(None)).unwrap();
        let mut reconhecida = false;
        let mut grupos = std::collections::BTreeSet::new();
        while let Ok(e) = rx.recv_timeout(Duration::from_secs(5)) {
            match e {
                Evento::Reconhecida { identificacao, simulador, .. } => {
                    assert!(simulador && identificacao.iter().any(|t| t.contains("4SV")));
                    reconhecida = true;
                }
                Evento::Grupo(g, v) => {
                    assert!(!v.is_empty());
                    grupos.insert(g);
                    if grupos.len() >= 3 {
                        break;
                    }
                }
                Evento::Falhou(e) => panic!("{e}"),
                _ => {}
            }
        }
        assert!(reconhecida && grupos.contains(&1) && grupos.contains(&2) && grupos.contains(&4));
        tx.send(Comando::LerFalhas).unwrap();
        loop {
            if let Evento::Falhas(f) = rx.recv_timeout(Duration::from_secs(5)).unwrap() {
                assert_eq!(f, Ok(vec![]));
                break;
            }
        }
        tx.send(Comando::Sair).unwrap();
    }

    #[test]
    fn erro_da_abertura_vira_texto() {
        assert_eq!(ler_abertura("{\"ok\":false,\"erro\":\"sem cabo\"}"), Err("sem cabo".into()));
        assert_eq!(ler_abertura("{\"ok\":true,\"origem\":\"simulador\",\"baud\":9600,\"identificacao\":[\"A\",\"B C\"]}"), Ok((9600, vec!["A".into(), "B C".into()])));
    }
}

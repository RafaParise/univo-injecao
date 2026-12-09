//! Gera as fotos das telas no PC (PPM em replica/clone-screens/), sem celular: `cargo run --example foto`.
use std::io::Write;
use univo_injecao::sessao;
use univo_injecao::tela::{desenhar, Conexao, Modelo, Pagina, Quadro};

fn salvar(q: &Quadro, nome: &str) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../replica/clone-screens");
    std::fs::create_dir_all(dir).unwrap();
    let mut f = std::fs::File::create(format!("{dir}/{nome}.ppm")).unwrap();
    write!(f, "P6\n{} {}\n255\n", q.larg, q.alt).unwrap();
    let bytes: Vec<u8> = q.px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
    f.write_all(&bytes).unwrap();
}

fn main() {
    let mut m = Modelo::novo();
    m.hora = "23:50".into();
    let mut q = Quadro::novo(1600, 720, 2);
    desenhar(&m, &mut q);
    salvar(&q, "S01-inicio-sem-cabo");
    m.aviso = Some("Cabo não achado. Ligue o cabo azul no hub e o hub no celular.".into());
    desenhar(&m, &mut q);
    salvar(&q, "S01-inicio-aviso");
    m.aviso = None;
    m.conexao = Conexao::Acordando(0.4, "Chamando a central (9600)…".into());
    desenhar(&m, &mut q);
    salvar(&q, "S01-inicio-acordando");
    let a = sessao::json_abrir(-1);
    assert!(a.contains("\"ok\":true"));
    m.conexao = Conexao::Reconhecida { simulador: true, identificacao: vec!["030906032E".into(), "MARELLI 4SV".into(), "1.0 8V EA111".into()], baud: 9600 };
    desenhar(&m, &mut q);
    salvar(&q, "S01-inicio-reconhecida");
    for g in [1u8, 2, 4] {
        m.grupos.insert(g, sessao::grupo(g).unwrap());
    }
    m.pagina = Pagina::Saude;
    m.falhas = Some(Ok(vec![]));
    desenhar(&m, &mut q);
    salvar(&q, "S03-saude");
    for g in univo_injecao::trabalho::GRUPOS_TODOS {
        if let Ok(v) = sessao::grupo(g) {
            m.grupos.insert(g, v);
        }
    }
    for _ in 0..30 {
        let l = m.grupos.clone();
        m.trajeto.somar(1.0, &l);
        m.roteiro.avancar(1.0, &l);
    }
    m.pagina = Pagina::Painel;
    desenhar(&m, &mut q);
    salvar(&q, "S02-painel");
    m.pagina = Pagina::Roteiro;
    desenhar(&m, &mut q);
    salvar(&q, "S07-roteiro");
    m.varredura = Some((22, 22, vec![6, 10, 14, 15, 16, 22, 23, 28, 30, 32, 33, 50, 54, 60, 62, 70, 99]));
    m.pagina = Pagina::Sensores;
    desenhar(&m, &mut q);
    salvar(&q, "S08-sensores");
    m.achados = vec![univo_injecao::diagnostico::Achado {
        gravidade: univo_injecao::carro_dados_estado_baixo(),
        frase: "Mistura POBRE: a central está pondo 14 % a mais de combustível".into(),
        verificar: "entrada falsa de ar, mangueiras de vácuo, pressão da bomba de combustível, bicos",
        certeza: "Provável",
    }];
    m.pagina = Pagina::Dirigir;
    desenhar(&m, &mut q);
    salvar(&q, "S09-dirigir");
    m.pagina = Pagina::Relatorio;
    desenhar(&m, &mut q);
    salvar(&q, "S10-relatorio");
    sessao::fechar();
}

//! A conversa com os outros apps: chegar de um nó do simulador (pelo `product` do modelo),
//! atender um `--utsim-pedido` e responder ao fechar, e os argumentos para a Qualidade.

use std::path::Path;

use utsim_produto_app::integracao::{Chegada, argumentos_qualidade};
use utsim_produto_app::{App, Tela};
use utsim_produto_core::simulacao::{self, Config};

/// Um projeto com o exemplo da bicicleta e o modelo gerado em outra pasta.
fn preparar(dir: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let mut app = App::new(Some(dir.join("cfg.json")));
    let pasta = dir.join("Bicicleta");
    assert!(app.criar(&pasta, "Bicicleta"));
    let p = app.projeto.as_mut().unwrap();
    utsim_produto_app::exemplo::bicicleta(p);
    app.gravar_se_mudou();
    let modelos = dir.join("modelos");
    std::fs::create_dir_all(&modelos).unwrap();
    let ron = modelos.join("bike.ron");
    simulacao::exportar(
        app.projeto.as_ref().unwrap(),
        &Config::default(),
        &ron,
        Some(&pasta),
    )
    .unwrap();
    (pasta, ron)
}

#[test]
fn do_no_do_simulador_ao_roteiro() {
    let dir = tempfile::tempdir().unwrap();
    let (pasta, ron) = preparar(dir.path());
    let c = Chegada::de_args([
        format!("--utsim-abrir={}", ron.display()),
        "--utsim-no".to_string(),
        "Solda".to_string(),
    ]);
    assert!(c.erro.is_none(), "{:?}", c.erro);
    assert_eq!(
        std::fs::canonicalize(c.pasta.as_ref().unwrap()).unwrap(),
        std::fs::canonicalize(&pasta).unwrap()
    );
    let mut app = App::new(Some(dir.path().join("cfg2.json")));
    app.atender(&c);
    assert_eq!(app.tela, Tela::Roteiros);
    let p = app.projeto.as_ref().unwrap();
    let quadro = p
        .itens
        .iter()
        .find(|i| p.roteiro(i.id).iter().any(|o| o.recurso == "Solda"));
    assert_eq!(app.roteiros.item, quadro.map(|i| i.id));
}

#[test]
fn pedido_atendido_e_respondido() {
    let dir = tempfile::tempdir().unwrap();
    let (_pasta, ron) = preparar(dir.path());
    let mut pedido = utsim_troca::Pedido::novo("utsim 0.1", utsim_troca::acao::EDITAR_NO);
    pedido.contexto.modelo = Some(ron.clone());
    pedido.contexto.no = Some("Montagem".into());
    pedido.resposta = Some(dir.path().join("troca").join("x.utsim-resposta.json"));
    let caminho = pedido.gravar(&dir.path().join("troca")).unwrap();
    let c = Chegada::de_args(utsim_troca::Pedido::argumentos(&caminho));
    let mut app = App::new(Some(dir.path().join("cfg3.json")));
    app.atender(&c);
    assert_eq!(app.tela, Tela::Roteiros);
    assert_eq!(app.responder(), Some(Ok(())));
    let r = utsim_troca::Resposta::ler(&pedido).unwrap().unwrap();
    assert_eq!(r.estado, utsim_troca::Estado::Concluido);
    assert_eq!(r.origem.app, "produto");

    // Um nó que nenhum roteiro usa: a resposta diz o erro.
    let mut p2 = utsim_troca::Pedido::novo("utsim 0.1", utsim_troca::acao::EDITAR_NO);
    p2.contexto.modelo = Some(ron);
    p2.contexto.no = Some("Fila Solda".into());
    p2.resposta = Some(dir.path().join("troca").join("y.utsim-resposta.json"));
    let c2 = Chegada::de_args(utsim_troca::Pedido::argumentos(
        &p2.gravar(&dir.path().join("troca")).unwrap(),
    ));
    let mut app = App::new(Some(dir.path().join("cfg4.json")));
    app.atender(&c2);
    app.responder().unwrap().unwrap();
    let r = utsim_troca::Resposta::ler(&p2).unwrap().unwrap();
    assert_eq!(r.estado, utsim_troca::Estado::Erro);
    assert!(r.mensagem.is_some());
}

#[test]
fn modelo_sem_projeto_avisa() {
    let dir = tempfile::tempdir().unwrap();
    let ron = dir.path().join("solto.ron");
    std::fs::write(
        &ron,
        r#"Model(name: "m", run: (stop_time: 10.0), objects: [])"#,
    )
    .unwrap();
    let c = Chegada::de_args([format!("--utsim-abrir={}", ron.display())]);
    assert!(c.pasta.is_none());
    assert!(c.erro.is_some());
}

#[test]
fn argumentos_da_qualidade_vao_inteiros() {
    let a = argumentos_qualidade(
        &[],
        Path::new("C:/Modelos/linha de montagem.ron"),
        "Solda 2",
    );
    assert_eq!(
        a,
        [
            "--utsim-abrir=C:/Modelos/linha de montagem.ron",
            "--utsim-no=Solda 2"
        ]
    );
}

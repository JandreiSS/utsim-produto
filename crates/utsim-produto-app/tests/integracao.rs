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

#[test]
fn cpk_volta_da_qualidade() {
    let dir = tempfile::tempdir().unwrap();
    let (pasta, ron) = preparar(dir.path());
    let mut app = App::new(Some(dir.path().join("cfg5.json")));
    assert!(app.abrir(&pasta));
    let p = app.projeto.as_ref().unwrap();
    let c = p
        .caracteristicas
        .iter()
        .find(|c| c.operacao.is_some())
        .unwrap()
        .clone();
    // O pedido que o botão Qualidade grava (sem abrir o app, que não está instalado aqui).
    let mut ped = utsim_produto_app::integracao::pedido_capacidade(&ron, "Solda", &c, &pasta);
    ped.gravar(&app.pasta_troca()).unwrap();
    assert_eq!(ped.entrada.colunas, vec![c.nome.clone()]);

    // Fechado e aberto de novo, o app ainda espera a resposta.
    let mut app = App::new(Some(dir.path().join("cfg5.json")));
    assert!(app.abrir(&pasta));
    assert_eq!(app.aguardando.len(), 1);
    assert_eq!(app.aguardando[0].1, c.id);

    // A Qualidade responde ao fechar, no formato do estudo.
    let mut r = utsim_troca::Resposta::nova(
        &ped,
        utsim_troca::Estado::Concluido,
        utsim_troca::Origem {
            app: "qualidade".into(),
            versao: "0".into(),
            quem: "Ana".into(),
            quando: "2026-11-16".into(),
        },
    );
    r.resultado = Some(utsim_troca::Resultado {
        ferramenta: "capacidade".into(),
        formato: 1,
        dados: serde_json::json!({ "aplicacoes": [{
            "titulo": format!("Capacidade de {}", c.nome),
            "ferramenta": "capacidade",
            "indicadores": [
                { "nome": "Cp", "valor": "1,50", "nota": "" },
                { "nome": "Cpk", "valor": "0,87", "nota": "" }
            ]
        }]}),
    });
    r.gravar(ped.resposta.as_ref().unwrap()).unwrap();
    app.ler_outros(None);
    assert!(app.aguardando.is_empty());
    let c2 = app
        .projeto
        .as_ref()
        .unwrap()
        .caracteristicas
        .iter()
        .find(|x| x.id == c.id)
        .unwrap();
    let e = c2.ultimo_estudo().unwrap();
    assert_eq!(e.cpk, Some(0.87));
    assert_eq!(e.no.as_deref(), Some("Solda"));
    // Os arquivos da troca foram lidos e saem.
    assert!(!ped.resposta.as_ref().unwrap().exists());
    // O estudo fica no projeto (no diário) e não deixa o modelo para trás.
    app.gravar_se_mudou();
    let lido = utsim_produto_core::diario::Compartilhado::abrir(&pasta)
        .unwrap()
        .1;
    assert_eq!(
        lido.caracteristicas,
        app.projeto.as_ref().unwrap().caracteristicas
    );
}

#[test]
fn capacidade_simulada_atualiza_todas_pelo_nome() {
    let dir = tempfile::tempdir().unwrap();
    let (pasta, ron) = preparar(dir.path());
    let mut app = App::new(Some(dir.path().join("cfg6.json")));
    assert!(app.abrir(&pasta));
    let p = app.projeto.as_ref().unwrap();
    assert!(p.caracteristicas.len() >= 2);
    let c0 = p.caracteristicas[0].clone();
    let c1 = p.caracteristicas[1].clone();
    let mut ped = utsim_produto_app::integracao::pedido_capacidade(&ron, "Solda", &c0, &pasta);
    ped.gravar(&app.pasta_troca()).unwrap();
    app.aguardando.push((ped.clone(), c0.id));

    // A resposta da Qualidade (`capacidade_simulada`): todas as características do modelo,
    // com número, null e erro.
    let mut r = utsim_troca::Resposta::nova(
        &ped,
        utsim_troca::Estado::Concluido,
        utsim_troca::Origem {
            app: "qualidade".into(),
            versao: "0".into(),
            quem: "Ana".into(),
            quando: "2026-11-17T10:20:00Z".into(),
        },
    );
    r.resultado = Some(utsim_troca::Resultado {
        ferramenta: "capacidade_simulada".into(),
        formato: 1,
        dados: serde_json::json!({ "modelo": "bike.ron", "replicacoes": 5, "caracteristicas": [
            { "nome": c0.nome, "objeto": "Solda", "n": 480, "lie": c0.lie, "lse": c0.lse,
              "media": 1050.1, "desvio": 0.4, "cp": 1.66, "cpk": 1.58, "cpk_lo": 1.5,
              "cpk_hi": 1.66, "pp": 1.62, "ppk": 1.55, "ppm": 0.1, "erro": null },
            { "nome": c1.nome, "objeto": "Solda", "n": 480, "lie": null, "lse": null,
              "media": 3.0, "desvio": 0.1, "cp": 0.9, "cpk": 0.85, "cpk_lo": null,
              "cpk_hi": null, "pp": null, "ppk": 0.8, "ppm": 5000.0, "erro": null },
            { "nome": "outra_do_modelo", "objeto": "Serra", "n": 0, "cp": null, "cpk": null,
              "erro": "sem LIE nem LSE" }
        ]}),
    });
    r.gravar(ped.resposta.as_ref().unwrap()).unwrap();
    app.ler_outros(None);
    assert!(app.aguardando.is_empty());
    let p = app.projeto.as_ref().unwrap();
    let e0 = p.caracteristicas[0].ultimo_estudo().unwrap();
    assert_eq!(e0.cpk, Some(1.58));
    assert_eq!(e0.pp, Some(1.62));
    assert_eq!(e0.ppk, Some(1.55));
    assert_eq!(e0.n, Some(480));
    assert_eq!(e0.no.as_deref(), Some("Solda"));
    assert_eq!(e0.data, "2026-11-17");
    assert_eq!(
        p.caracteristicas[1].ultimo_estudo().unwrap().cpk,
        Some(0.85)
    );
    assert!(app.mensagem.contains("1,58") || app.mensagem.contains("1.58"));
}

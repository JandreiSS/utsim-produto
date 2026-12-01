//! O caminho de quem usa: o "Próximo" da barra de baixo, a simulação com o resultado logo
//! abaixo da linha e os acabamentos (vírgula decimal, dois relatórios no mesmo segundo).

use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2, epaint::ClippedShape,
};
use utsim_idiomas::Idioma;
use utsim_produto_app::app::Proximo;
use utsim_produto_app::texto::{TEXTOS, tx};
use utsim_produto_app::{App, Tela, ferramentas};
use utsim_produto_core::requisitos::Especificacao;
use utsim_produto_core::{Ferramenta, TipoRequisito};

fn novo_app(dir: &std::path::Path) -> App {
    utsim_idiomas::definir_nesta_thread(Some(Idioma::PtBr));
    let mut app = App::new(Some(dir.join("cfg").join("produto.json")));
    app.config.autor = "Ana".into();
    app
}

fn quadro(app: &mut App, ctx: &egui::Context, eventos: Vec<Event>) -> Vec<ClippedShape> {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 900.0))),
        events: eventos,
        ..RawInput::default()
    };
    let mut saida = ctx.run_ui(entrada, |ui| app.draw(ui));
    saida.textures_delta.clear();
    saida.shapes
}

fn textos_em(s: &Shape, saida: &mut Vec<(String, Pos2)>) {
    match s {
        Shape::Text(t) => saida.push((
            t.galley.text().to_string(),
            t.galley.rect.translate(t.pos.to_vec2()).center(),
        )),
        Shape::Vec(v) => v.iter().for_each(|s| textos_em(s, saida)),
        _ => {}
    }
}

fn textos(app: &mut App, ctx: &egui::Context) -> Vec<(String, Pos2)> {
    quadro(app, ctx, Vec::new());
    let formas = quadro(app, ctx, Vec::new());
    let mut v = Vec::new();
    for f in &formas {
        textos_em(&f.shape, &mut v);
    }
    v
}

fn onde(app: &mut App, ctx: &egui::Context, texto: &str) -> Option<Pos2> {
    textos(app, ctx)
        .into_iter()
        .rev()
        .find(|(t, _)| t.starts_with(texto))
        .map(|(_, p)| p)
}

fn clicar_em(app: &mut App, ctx: &egui::Context, texto: &str) -> bool {
    let Some(p) = onde(app, ctx, texto) else {
        return false;
    };
    quadro(app, ctx, vec![Event::PointerMoved(p)]);
    for pressed in [true, false] {
        quadro(
            app,
            ctx,
            vec![Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    quadro(app, ctx, vec![Event::PointerGone]);
    true
}

/// O texto do botão "Próximo" para a tela.
fn proximo(t: Tela) -> String {
    utsim_produto_app::texto::fx(
        "app-proximo",
        &[("tela", ferramentas::nome_tela(t).to_string().into())],
    )
}

#[test]
fn o_proximo_leva_pelo_caminho_do_projeto() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    // No Início não há próximo passo.
    assert_eq!(app.proximo_passo(), Proximo::Nada);
    app.tela = Tela::Visao;
    // Da visão geral à última tela do caminho, clicando no botão da barra de baixo.
    for esperada in [
        Tela::Requisitos,
        Tela::Qfd,
        Tela::Estrutura,
        Tela::Roteiros,
        Tela::Caracteristicas,
        Tela::Fmea,
        Tela::Simulacao,
        Tela::Fases,
    ] {
        assert_eq!(app.proximo_passo(), Proximo::Tela(esperada));
        assert!(
            clicar_em(&mut app, &ctx, &proximo(esperada)),
            "o botão para {esperada:?}"
        );
        assert_eq!(app.tela, esperada);
    }
    assert_eq!(app.proximo_passo(), Proximo::Nada);
    // As telas do meio levam ao passo seguinte do caminho.
    for (de, para) in [
        (Tela::Rastreabilidade, Tela::Qfd),
        (Tela::Mudancas, Tela::Qfd),
        (Tela::Variantes, Tela::Roteiros),
    ] {
        app.tela = de;
        assert_eq!(app.proximo_passo(), Proximo::Tela(para));
    }
    // Um aviso comprido não empurra o botão para fora: ele continua à direita.
    app.tela = Tela::Requisitos;
    app.avisar("x".repeat(600));
    let p = onde(&mut app, &ctx, &proximo(Tela::Qfd)).expect("o botão continua lá");
    assert!(p.x > 1200.0 && p.x < 1440.0, "{p:?}");
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn no_estudo_o_caminho_termina_em_levar_para_um_projeto() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    app.novo_estudo(Ferramenta::Roteiros, true);
    assert_eq!(app.proximo_passo(), Proximo::Tela(Tela::Caracteristicas));
    assert!(clicar_em(&mut app, &ctx, &proximo(Tela::Caracteristicas)));
    assert_eq!(app.tela, Tela::Caracteristicas);
    // Fim das telas do estudo: o passo seguinte é levar para um projeto.
    assert_eq!(app.proximo_passo(), Proximo::Levar);
    assert!(clicar_em(
        &mut app,
        &ctx,
        &format!("{} →", tx("lev-titulo"))
    ));
    assert!(app.levar);
    app.levar = false;
    // A estrutura de um estudo de roteiros volta aos roteiros.
    app.tela = Tela::Estrutura;
    assert_eq!(app.proximo_passo(), Proximo::Tela(Tela::Roteiros));
    // Toda tela de todo estudo tem um próximo que existe no estudo, ou o levar.
    for f in Ferramenta::TODAS {
        app.novo_estudo(f, false);
        for &t in ferramentas::telas(f) {
            app.tela = t;
            match app.proximo_passo() {
                Proximo::Tela(p) => assert!(ferramentas::tem_tela(Some(f), p), "{f:?} {t:?}"),
                Proximo::Levar => {}
                Proximo::Nada => panic!("{f:?} {t:?} sem próximo passo"),
            }
        }
        // E o caminho não anda em círculo: chega ao levar em poucas telas.
        app.tela = ferramentas::telas(f)[0];
        let mut passos = 0;
        while let Proximo::Tela(p) = app.proximo_passo() {
            app.tela = p;
            passos += 1;
            assert!(passos < 8, "{f:?} anda em círculo");
        }
    }
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn a_simulacao_mostra_o_resultado_antes_da_tabela_da_linha() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    app.novo_estudo(Ferramenta::Simulacao, true);
    {
        let p = app.projeto.as_mut().unwrap();
        let cfg = p.simulacao.clone().unwrap_or_default();
        p.resultado = Some(p.simular(&cfg).unwrap());
    }
    let y = |app: &mut App, chave: &'static str| {
        onde(app, &ctx, tx(chave))
            .unwrap_or_else(|| panic!("falta {chave}"))
            .y
    };
    let simular = y(&mut app, "sim-simular");
    let resultado = y(&mut app, "sim-resultado");
    let gargalo = y(&mut app, "sim-kpi_gargalo");
    let linha = y(&mut app, "sim-linha");
    let gerar = y(&mut app, "sim-gerar_titulo");
    // O botão e o resultado ficam à vista numa janela de 900 pontos de altura.
    assert!(
        simular < resultado && resultado < gargalo,
        "{simular} {resultado} {gargalo}"
    );
    assert!(
        gargalo < 700.0,
        "os indicadores à vista sem rolar: {gargalo}"
    );
    assert!(
        gargalo < linha && linha < gerar,
        "{gargalo} {linha} {gerar}"
    );
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn acabamentos() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    // A rastreabilidade escreve os limites com a vírgula da língua, e o alvo sozinho.
    {
        let p = app.projeto.as_mut().unwrap();
        let r = p.novo_requisito(TipoRequisito::Tecnico, "Cordão de solda");
        let (a, b) = (p.novo_id(), p.novo_id());
        let r = p.requisito_mut(r).unwrap();
        r.especificacoes.push(Especificacao {
            id: a,
            descricao: "Largura".into(),
            lie: Some(2.5),
            lse: Some(3.5),
            unidade: "mm".into(),
            ..Default::default()
        });
        r.especificacoes.push(Especificacao {
            id: b,
            descricao: "Passo".into(),
            alvo: Some(12.5),
            unidade: "mm".into(),
            ..Default::default()
        });
    }
    app.tela = Tela::Rastreabilidade;
    let vistos: Vec<String> = textos(&mut app, &ctx).into_iter().map(|(t, _)| t).collect();
    assert!(
        vistos.iter().any(|t| t.contains("[2,5 – 3,5] mm")),
        "{vistos:?}"
    );
    assert!(vistos.iter().any(|t| t.contains("= 12,5 mm")), "{vistos:?}");
    // Dois relatórios do mesmo portão no mesmo segundo: dois arquivos, nenhum erro.
    assert!(app.criar(&dir.path().join("Bike"), "Bike"));
    let a = app.relatorio_portao(0).expect("o primeiro");
    let b = app
        .relatorio_portao(0)
        .expect("o segundo, no mesmo segundo");
    assert!(!app.erro, "{}", app.mensagem);
    assert_ne!(a, b);
    assert!(a.is_file() && b.is_file() && b.with_extension("pdf").is_file());
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn o_caminho_desenha_nas_cinco_linguas() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
        utsim_produto_app::exemplo::bicicleta(app.projeto.as_mut().unwrap());
        app.tela = Tela::Visao;
        // O projeto inteiro, pelo botão "Próximo".
        while let Proximo::Tela(t) = app.proximo_passo() {
            quadro(&mut app, &ctx, Vec::new());
            app.tela = t;
        }
        quadro(&mut app, &ctx, Vec::new());
        // Cada estudo, até o "Levar para um projeto".
        for f in Ferramenta::TODAS {
            app.novo_estudo(f, true);
            loop {
                quadro(&mut app, &ctx, Vec::new());
                match app.proximo_passo() {
                    Proximo::Tela(t) => app.tela = t,
                    _ => break,
                }
            }
        }
    }
    utsim_idiomas::definir_nesta_thread(None);
    assert!(TEXTOS.faltas().is_empty(), "{:?}", TEXTOS.faltas());
}

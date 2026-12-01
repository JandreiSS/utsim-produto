//! A linha não serial pela janela: o exemplo com desvios, o desenho da rede, as estações em
//! paralelo e os desvios editados nos roteiros, a simulação com refugo e os relatórios.

use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2, epaint::ClippedShape,
};
use utsim_idiomas::Idioma;
use utsim_produto_app::texto::{TEXTOS, fx, tx};
use utsim_produto_app::{App, Tela};
use utsim_produto_core::{Ferramenta, estudo};

fn novo_app(dir: &std::path::Path) -> App {
    utsim_idiomas::definir_nesta_thread(Some(Idioma::PtBr));
    let mut app = App::new(Some(dir.join("cfg").join("produto.json")));
    app.config.autor = "Ana".into();
    app
}

fn quadro(app: &mut App, ctx: &egui::Context, eventos: Vec<Event>) -> Vec<ClippedShape> {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 2400.0))),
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

fn tem(app: &mut App, ctx: &egui::Context, texto: &str) -> bool {
    textos(app, ctx).iter().any(|(t, _)| t.contains(texto))
}

/// Clica no texto que começa assim (o primeiro de cima para baixo).
fn clicar_em(app: &mut App, ctx: &egui::Context, texto: &str) -> bool {
    let Some((_, p)) = textos(app, ctx)
        .into_iter()
        .filter(|(t, _)| t.starts_with(texto))
        .min_by(|a, b| a.1.y.total_cmp(&b.1.y))
    else {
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

fn pct(chave: &str, pct: &str, recurso: &str) -> String {
    fx(
        chave,
        &[
            ("pct", pct.to_string().into()),
            ("recurso", recurso.to_string().into()),
        ],
    )
}

#[test]
fn o_exemplo_com_desvios_desenha_a_rede_e_simula_com_refugo() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    app.novo_estudo(Ferramenta::Simulacao, false);
    assert_eq!(app.tela, Tela::Simulacao);
    // Sem linha, a tela oferece os dois exemplos; o segundo é a linha não serial.
    assert!(clicar_em(&mut app, &ctx, tx("sim-exemplo_rede")));
    let p = app.projeto.as_ref().unwrap();
    let rede = p.rede().unwrap();
    assert!(!rede.em_serie() && rede.tem_refugo());
    assert!(rede.linha.avisos.is_empty(), "{:?}", rede.linha.avisos);
    assert_eq!(rede.linha.fluxos.len(), 2);
    // Só a variante com braço passa pela injetora.
    let injetora = rede
        .linha
        .recursos
        .iter()
        .find(|r| r.nome == tx("exr-rec_injetora"))
        .unwrap();
    assert!(injetora.tempos[0].is_none() && injetora.tempos[1].is_some());
    // O desenho: as duas soldas em paralelo, quem desvia, o que volta e o que sai.
    for t in [
        tx("sim-paralelo").to_string(),
        tx("exr-rec_solda2").to_string(),
        tx("exr-com_braco").to_string(),
        pct("sim-volta", "8", tx("ex-rec_montagem")),
        pct("sim-refugo_pct", "2", ""),
        tx("sim-rede_ajuda").to_string(),
    ] {
        assert!(tem(&mut app, &ctx, &t), "falta no desenho: {t}");
    }
    // A tabela diz com quem a segunda solda divide a fila.
    assert!(tem(
        &mut app,
        &ctx,
        &pct("sim-paralela_de", "", tx("ex-rec_solda"))
    ));
    // Simulando: o resultado traz o refugo, e as soldas em paralelo mostram a fila uma vez.
    {
        let p = app.projeto.as_mut().unwrap();
        let cfg = p.simulacao.clone().unwrap();
        assert_eq!(cfg.intervalo, 8.0);
        p.resultado = Some(p.simular(&cfg).unwrap());
    }
    let r = app.projeto.as_ref().unwrap().resultado.clone().unwrap();
    assert!(r.refugados > 0.0 && !r.saturada(), "{r:?}");
    let parte = r.refugados / r.chegaram;
    assert!((0.012..0.035).contains(&parte), "{parte}");
    for t in ["sim-kpi_refugo", "sim-mesma_fila", "sim-medido"] {
        assert!(tem(&mut app, &ctx, tx(t)), "{t}");
    }
    // O estudo salvo guarda as estações em paralelo e os desvios.
    let arquivo = estudo::arquivo_em(dir.path(), "Cadeira");
    assert!(app.salvar_estudo_em(&arquivo, "Cadeira"));
    let lido = estudo::abrir(&arquivo).unwrap();
    assert!(lido.operacoes.iter().any(|o| o.paralelas.len() == 1));
    assert!(
        lido.operacoes
            .iter()
            .any(|o| o.retrabalho == 0.08 && o.refugo == 0.02 && o.volta_para.is_some())
    );
    // Os relatórios: os roteiros dizem o paralelo e os desvios; a simulação, o refugo.
    app.tela = Tela::Roteiros;
    let h = app.relatorio_da_tela().expect("o relatório dos roteiros");
    let html = std::fs::read_to_string(&h).unwrap();
    assert!(html.contains(tx("exr-rec_solda2")), "a solda em paralelo");
    assert!(html.contains(tx("rot-retrabalho")) && html.contains(tx("rot-refugo")));
    app.tela = Tela::Simulacao;
    let h = app.relatorio_da_tela().expect("o relatório da simulação");
    let html = std::fs::read_to_string(&h).unwrap();
    assert!(html.contains(tx("sim-kpi_refugo")));
    assert!(!html.contains("sim-") && !html.contains("rot-"));
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn os_roteiros_editam_as_estacoes_em_paralelo_e_os_desvios() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    // Uma operação comum: a seção fica recolhida, e abre com um clique no título.
    app.novo_estudo(Ferramenta::Roteiros, false);
    assert!(clicar_em(&mut app, &ctx, tx("rot-criar_item")));
    assert_eq!(app.projeto.as_ref().unwrap().operacoes.len(), 1);
    assert!(!tem(&mut app, &ctx, tx("rot-retrabalho")));
    assert!(clicar_em(&mut app, &ctx, tx("rot-rede")));
    assert!(tem(&mut app, &ctx, tx("rot-retrabalho")));
    // "+ Estação em paralelo" acrescenta um posto com o tempo da operação.
    assert!(clicar_em(
        &mut app,
        &ctx,
        &format!("+ {}", tx("rot-nova_paralela"))
    ));
    let o = &app.projeto.as_ref().unwrap().operacoes[0];
    assert_eq!(o.paralelas.len(), 1);
    assert_eq!(o.paralelas[0].tempo, o.tempo);
    // Sem retrabalho, a tela não pergunta para onde ele volta.
    assert!(!tem(&mut app, &ctx, tx("rot-volta_para")));
    {
        let p = app.projeto.as_mut().unwrap();
        let item = p.itens[0].id;
        p.operacoes[0].recurso = "Solda".into();
        p.operacoes[0].paralelas[0].recurso = "Solda 2".into();
        let insp = p.nova_operacao(
            item,
            "Inspecionar",
            "Inspeção",
            utsim_core::Dist::Const(1.0),
        );
        p.operacoes
            .iter_mut()
            .find(|o| o.id == insp)
            .unwrap()
            .retrabalho = 0.1;
    }
    // Com retrabalho na segunda operação, a lista oferece a primeira como destino.
    assert!(tem(&mut app, &ctx, tx("rot-volta_para")));
    assert!(tem(&mut app, &ctx, tx("rot-volta_esta")));
    // A linha desenhada mostra o grupo em paralelo e a volta.
    app.tela = Tela::Simulacao;
    assert!(tem(&mut app, &ctx, tx("sim-paralelo")));
    assert!(tem(&mut app, &ctx, &pct("sim-volta", "10", "Inspeção")));
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn a_linha_nao_serial_desenha_nas_cinco_linguas() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
        app.novo_estudo(Ferramenta::Simulacao, false);
        // O estado vazio com os dois exemplos, e depois a cadeira.
        quadro(&mut app, &ctx, Vec::new());
        utsim_produto_app::exemplo::cadeira(app.projeto.as_mut().unwrap());
        {
            let p = app.projeto.as_mut().unwrap();
            // Um desvio que passa de 95 %: o aviso aparece na tela, na língua.
            p.operacoes[0].retrabalho = 0.9;
            p.operacoes[0].refugo = 0.3;
            let cfg = utsim_produto_core::simulacao::Config {
                intervalo: 500.0,
                duracao: 5000.0,
                ..Default::default()
            };
            p.simulacao = Some(cfg.clone());
            p.resultado = Some(p.simular(&cfg).unwrap());
        }
        for t in [Tela::Simulacao, Tela::Roteiros, Tela::Estrutura] {
            app.tela = t;
            let itens: Vec<_> = app
                .projeto
                .as_ref()
                .unwrap()
                .itens
                .iter()
                .map(|x| x.id)
                .collect();
            for item in itens {
                app.roteiros.item = Some(item);
                quadro(&mut app, &ctx, Vec::new());
                quadro(&mut app, &ctx, Vec::new());
            }
        }
        let arquivo = estudo::arquivo_em(dir.path(), &format!("rede_{}", i.codigo()));
        assert!(app.salvar_estudo_em(&arquivo, "Cadeira"));
        for t in [Tela::Roteiros, Tela::Simulacao] {
            app.tela = t;
            assert!(app.relatorio_da_tela().is_some(), "{i:?} {t:?}");
        }
    }
    utsim_idiomas::definir_nesta_thread(None);
    assert!(TEXTOS.faltas().is_empty(), "{:?}", TEXTOS.faltas());
}

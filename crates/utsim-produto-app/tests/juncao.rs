//! A montagem em paralelo pela janela: a escolha na tela da simulação, o desenho da junção,
//! a simulação com as quantidades da estrutura e os relatórios, nas cinco línguas.

use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2, epaint::ClippedShape,
};
use utsim_core::Dist;
use utsim_idiomas::Idioma;
use utsim_produto_app::texto::{TEXTOS, fx, tx};
use utsim_produto_app::{App, Tela};
use utsim_produto_core::simulacao::Config;
use utsim_produto_core::{Ferramenta, TipoItem, estudo};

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

fn ligada(app: &App) -> bool {
    app.projeto.as_ref().unwrap().montagem_em_paralelo()
}

#[test]
fn a_montagem_em_paralelo_se_escolhe_na_tela_e_o_desenho_mostra_a_juncao() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    app.novo_estudo(Ferramenta::Simulacao, false);
    utsim_produto_app::exemplo::cadeira(app.projeto.as_mut().unwrap());
    // A cadeira com braço recebe a estrutura e dois braços: há o que juntar, e a tela
    // pergunta como os componentes são feitos. Começa como sempre foi: um depois do outro.
    assert!(tem(&mut app, &ctx, tx("sim-montagem")));
    assert!(!ligada(&app));
    assert!(tem(&mut app, &ctx, tx("sim-rede_ajuda")));
    assert!(!tem(&mut app, &ctx, tx("sim-juncao_ajuda")));

    assert!(clicar_em(&mut app, &ctx, tx("sim-montagem_paralelo")));
    assert!(ligada(&app), "a escolha fica no estudo");
    let rede = app.projeto.as_ref().unwrap().rede().unwrap();
    assert!(rede.tem_juncao());
    assert!(rede.linha.avisos.is_empty(), "{:?}", rede.linha.avisos);
    // A variante sem braço continua numa linha só; a com braço tem o trecho da cadeira, o
    // da estrutura e o do braço, dois por cadeira.
    let com_braco: Vec<(String, usize)> = rede
        .trechos
        .iter()
        .filter(|t| t.fluxo == 1)
        .map(|t| (t.nome.clone(), t.quantidade))
        .collect();
    assert_eq!(com_braco.len(), 3, "{com_braco:?}");
    assert_eq!(com_braco[2].1, 2);
    assert_eq!(rede.trechos.iter().filter(|t| t.fluxo == 0).count(), 1);
    // O desenho: o que se junta antes da montagem, a quantidade na seta e a explicação.
    let itens = format!("{} + 2 × {}", com_braco[1].0, com_braco[2].0);
    for t in [
        fx("sim-junta", &[("itens", itens.into())]),
        "× 2".to_string(),
        tx("sim-juncao_ajuda").to_string(),
        tx("sim-paralelo").to_string(),
    ] {
        assert!(tem(&mut app, &ctx, &t), "falta no desenho: {t}");
    }

    // Simulando com a junção: os braços passam duas vezes por cadeira com braço (um terço
    // das cadeiras), e o que chega sai montado ou vai para o refugo da inspeção.
    {
        let p = app.projeto.as_mut().unwrap();
        let cfg = Config {
            duracao: 30_000.0,
            replicacoes: 2,
            ..p.simulacao.clone().unwrap()
        };
        assert!(cfg.juncao);
        p.simulacao = Some(cfg.clone());
        p.resultado = Some(p.simular(&cfg).unwrap());
    }
    let r = app.projeto.as_ref().unwrap().resultado.clone().unwrap();
    let injetora = r
        .recursos
        .iter()
        .find(|x| x.nome == tx("exr-rec_injetora"))
        .unwrap();
    let parte = injetora.atendidos / r.chegaram;
    assert!((0.58..0.76).contains(&parte), "2 × 1/3: {parte}");
    assert!((r.produzidos + r.refugados) > 0.98 * r.chegaram, "{r:?}");
    assert!(tem(&mut app, &ctx, tx("sim-resultado")));
    assert!(tem(&mut app, &ctx, tx("sim-medido")));

    // De volta para "um depois do outro": a linha de antes, e o resultado fica para trás.
    assert!(clicar_em(&mut app, &ctx, tx("sim-montagem_serie")));
    assert!(!ligada(&app));
    assert!(!app.projeto.as_ref().unwrap().rede().unwrap().tem_juncao());
    assert!(app.projeto.as_ref().unwrap().corrida_desatualizada());
    assert!(tem(&mut app, &ctx, tx("sim-rede_ajuda")));
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn sem_o_que_juntar_a_tela_nao_pergunta() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    app.novo_estudo(Ferramenta::Simulacao, false);
    {
        // Um produto com um componente só, uma unidade: é a mesma peça do começo ao fim.
        let p = app.projeto.as_mut().unwrap();
        let mesa = p.novo_item("Mesa", TipoItem::Produto);
        let tampo = p.novo_item("Tampo", TipoItem::Peca);
        p.adicionar_componente(mesa, tampo, 1.0).unwrap();
        p.nova_operacao(tampo, "Lixar", "Lixadeira", Dist::Const(4.0));
        p.nova_operacao(mesa, "Montar", "Montagem", Dist::Const(3.0));
    }
    assert!(tem(&mut app, &ctx, "Lixadeira"));
    assert!(!tem(&mut app, &ctx, tx("sim-montagem")));
    // Com dois tampos por mesa, já há o que juntar.
    app.projeto.as_mut().unwrap().itens[0].componentes[0].quantidade = 2.0;
    assert!(tem(&mut app, &ctx, tx("sim-montagem")));
    assert!(clicar_em(&mut app, &ctx, tx("sim-montagem_paralelo")));
    assert!(ligada(&app));
    assert!(tem(&mut app, &ctx, "× 2"));
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn a_juncao_desenha_e_sai_no_relatorio_nas_cinco_linguas() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
        app.novo_estudo(Ferramenta::Simulacao, false);
        utsim_produto_app::exemplo::cadeira(app.projeto.as_mut().unwrap());
        {
            let p = app.projeto.as_mut().unwrap();
            // Refugo na pintura da estrutura (reposta, na variante com braço), uma
            // quantidade quebrada e um retrabalho que voltaria para outro trecho: os avisos
            // aparecem na tela, na língua.
            let pintar = p.operacoes[2].id;
            p.operacoes[2].refugo = 0.1;
            let ultima = p.operacoes.len() - 1;
            p.operacoes[ultima].volta_para = Some(pintar);
            let cadeira = p.itens[0].id;
            let variante = p
                .variantes
                .iter_mut()
                .find(|v| v.produto == cadeira && !v.extras.is_empty())
                .unwrap();
            variante.extras[0].quantidade = 2.4;
            let cfg = Config {
                intervalo: 60.0,
                duracao: 20_000.0,
                replicacoes: 2,
                juncao: true,
                ..Default::default()
            };
            p.simulacao = Some(cfg.clone());
            let rede = p.rede().unwrap();
            let chaves: Vec<&str> = rede.linha.avisos.iter().map(|a| a.chave).collect();
            assert!(chaves.contains(&"quantidade_inteira"), "{chaves:?}");
            assert!(chaves.contains(&"volta_outro_trecho"), "{chaves:?}");
            p.resultado = Some(p.simular(&cfg).unwrap());
            assert!(p.resultado.as_ref().unwrap().pecas_refugadas > 0.0);
        }
        app.tela = Tela::Simulacao;
        for t in [
            tx("sim-juncao_ajuda"),
            tx("sim-kpi_repostas"),
            tx("sim-montagem_paralelo"),
        ] {
            assert!(tem(&mut app, &ctx, t), "{i:?}: falta {t}");
        }
        let arquivo = estudo::arquivo_em(dir.path(), &format!("juncao_{}", i.codigo()));
        assert!(app.salvar_estudo_em(&arquivo, "Cadeira"));
        for t in [Tela::Roteiros, Tela::Simulacao] {
            app.tela = t;
            assert!(app.relatorio_da_tela().is_some(), "{i:?} {t:?}");
        }
        // O estudo volta do arquivo com a montagem em paralelo ligada.
        let lido = estudo::abrir(&arquivo).unwrap();
        assert!(lido.montagem_em_paralelo());
    }
    utsim_idiomas::definir_nesta_thread(None);
    assert!(TEXTOS.faltas().is_empty(), "{:?}", TEXTOS.faltas());
}

#[test]
fn o_modelo_ligado_com_a_juncao_e_atualizado_pelo_botao() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    app.novo_estudo(Ferramenta::Simulacao, false);
    utsim_produto_app::exemplo::cadeira(app.projeto.as_mut().unwrap());
    let ron = dir.path().join("cadeira.ron");
    {
        let p = app.projeto.as_mut().unwrap();
        let cfg = Config {
            juncao: true,
            ..p.simulacao.clone().unwrap()
        };
        p.simulacao = Some(cfg.clone());
        utsim_produto_core::simulacao::exportar(p, &cfg, &ron, None).unwrap();
        p.modelo = Some(ron.display().to_string());
        p.modelo_resumo = Some(p.resumo_simulacao());
        // A injetora fica mais lenta: o modelo ligado fica para trás.
        let injetar = p
            .operacoes
            .iter_mut()
            .find(|o| o.recurso == tx("exr-rec_injetora"))
            .unwrap();
        injetar.tempo = Dist::Const(6.5);
        assert!(p.modelo_desatualizado());
    }
    app.tela = Tela::Simulacao;
    assert!(tem(&mut app, &ctx, tx("sim-para_tras_pilula")));
    assert!(clicar_em(&mut app, &ctx, tx("sim-atualizar_ligado")));
    let p = app.projeto.as_ref().unwrap();
    assert!(!p.modelo_desatualizado());
    // Os tempos foram para o modelo com a junção, sem aviso de junção diferente.
    let texto = std::fs::read_to_string(&ron).unwrap();
    let m = utsim_model::Model::parse_in(&texto, Some(dir.path())).unwrap();
    let injetora = m
        .objects
        .iter()
        .find(|o| o.name == tx("exr-rec_injetora"))
        .unwrap();
    let utsim_model::ObjectKind::Processor { process, .. } = &injetora.kind else {
        panic!("a injetora não é processador");
    };
    assert_eq!(process, &Dist::Const(6.5));
    assert!(m.objects.iter().any(|o| o.name.starts_with("Juntar")));
    assert!(!tem(&mut app, &ctx, "junção do modelo"));
    assert!(!tem(&mut app, &ctx, "não tem a montagem em paralelo"));
    utsim_idiomas::definir_nesta_thread(None);
}

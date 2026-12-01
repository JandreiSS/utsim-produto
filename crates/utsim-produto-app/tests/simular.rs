//! A simulação feita na janela ("Simular agora") e o relatório de cada ferramenta, em HTML e
//! PDF. Os cliques chegam como eventos do egui, no lugar onde o texto do botão foi desenhado.

use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2, epaint::ClippedShape,
};
use utsim_core::Dist;
use utsim_idiomas::Idioma;
use utsim_produto_app::texto::{TEXTOS, tx};
use utsim_produto_app::{App, Tela, ferramentas};
use utsim_produto_core::{Ferramenta, estudo};

fn novo_app(dir: &std::path::Path) -> App {
    utsim_idiomas::definir_nesta_thread(Some(Idioma::PtBr));
    let mut app = App::new(Some(dir.join("cfg").join("produto.json")));
    app.config.autor = "Ana".into();
    app
}

fn quadro(app: &mut App, ctx: &egui::Context, eventos: Vec<Event>) -> Vec<ClippedShape> {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1500.0, 1400.0))),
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

fn clicar_em(app: &mut App, ctx: &egui::Context, texto: &str) -> bool {
    let Some((_, p)) = textos(app, ctx).into_iter().rev().find(|(t, _)| t == texto) else {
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

/// Desenha até a corrida terminar (ela roda noutra thread).
fn esperar_a_corrida(app: &mut App, ctx: &egui::Context) {
    let inicio = std::time::Instant::now();
    while app.simulacao.simulando() {
        assert!(
            inicio.elapsed() < std::time::Duration::from_secs(120),
            "a corrida não terminou"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
        quadro(app, ctx, Vec::new());
    }
}

#[test]
fn simular_agora_roda_a_linha_e_mostra_o_resultado() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    app.novo_estudo(Ferramenta::Simulacao, true);
    assert_eq!(app.tela, Tela::Simulacao);
    // Antes de simular: a carga estimada, e nenhum resultado.
    assert!(app.projeto.as_ref().unwrap().resultado.is_none());
    assert!(!tem(&mut app, &ctx, tx("sim-resultado")));
    assert!(clicar_em(&mut app, &ctx, tx("sim-simular")));
    assert!(app.simulacao.simulando());
    esperar_a_corrida(&mut app, &ctx);
    // O resultado fica no estudo: saiu gente, e o gargalo é o recurso mais ocupado.
    let r = app.projeto.as_ref().unwrap().resultado.clone().unwrap();
    assert!(!app.erro, "{}", app.mensagem);
    assert_eq!(r.replicacoes, 5);
    assert!(r.produzidos > 2000.0, "{r:?}");
    assert_eq!(r.recursos.len(), 4);
    // A estimativa pela média dos tempos apontava a solda (60 %). A simulação conta também
    // o setup da montagem a cada troca de variante, que a estimativa não vê: o gargalo
    // medido é a montagem.
    let gargalo = r.gargalo().unwrap();
    assert_eq!(gargalo.nome, tx("ex-rec_montagem"), "{:?}", r.recursos);
    assert!((0.5..0.98).contains(&gargalo.ocupacao), "{:?}", r.recursos);
    let solda = r
        .recursos
        .iter()
        .find(|x| x.nome == tx("ex-rec_solda"))
        .unwrap();
    assert!((0.55..0.65).contains(&solda.ocupacao), "{:?}", r.recursos);
    assert!(!r.saturada());
    // A tela mostra os indicadores e a tabela dos recursos.
    for t in [
        "sim-resultado",
        "sim-kpi_saida",
        "sim-kpi_atravessamento",
        "sim-kpi_gargalo",
        "sim-col_espera",
        "sim-medido",
    ] {
        assert!(tem(&mut app, &ctx, tx(t)), "{t}");
    }
    assert!(!tem(&mut app, &ctx, tx("sim-res_para_tras")));
    // É trabalho por salvar, como qualquer mudança, e o Ctrl+Z tira o resultado.
    assert!(app.nao_salvo());
    // Mudou um tempo do roteiro: o resultado fica para trás, e a tela diz.
    app.projeto.as_mut().unwrap().operacoes[0].tempo = Dist::Const(2.5);
    assert!(tem(&mut app, &ctx, tx("sim-res_para_tras")));
    assert!(!tem(&mut app, &ctx, tx("sim-medido")));
    // Uma linha que não dá conta: simular de novo mostra o aviso com o gargalo.
    {
        let p = app.projeto.as_mut().unwrap();
        let mut cfg = p.simulacao.clone().unwrap_or_default();
        cfg.intervalo = 4.0;
        cfg.duracao = 4000.0;
        p.simulacao = Some(cfg);
    }
    assert!(clicar_em(&mut app, &ctx, tx("sim-simular")));
    esperar_a_corrida(&mut app, &ctx);
    let r = app.projeto.as_ref().unwrap().resultado.clone().unwrap();
    assert!(r.saturada(), "{r:?}");
    let vistos = textos(&mut app, &ctx);
    assert!(
        vistos
            .iter()
            .any(|(t, _)| t.contains(&r.gargalo().unwrap().nome) && t.len() > 80),
        "o aviso da linha saturada"
    );
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn cada_ferramenta_grava_o_seu_relatorio() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    // Sem salvar não há onde gravar: o aviso diz o que fazer.
    app.novo_estudo(Ferramenta::Qfd, true);
    assert!(app.relatorio_da_tela().is_none());
    assert!(app.erro);
    assert_eq!(app.mensagem, tx("app-relatorio_salve"));

    for f in Ferramenta::TODAS {
        app.novo_estudo(f, true);
        if f == Ferramenta::Simulacao {
            let p = app.projeto.as_mut().unwrap();
            let cfg = p.simulacao.clone().unwrap_or_default();
            p.resultado = Some(p.simular(&cfg).unwrap());
        }
        let arquivo = estudo::arquivo_em(dir.path(), &format!("estudo {f:?}"));
        assert!(app.salvar_estudo_em(&arquivo, "Bicicleta <urbana>"));
        // O botão fica na barra de estado, em qualquer tela da ferramenta.
        assert!(clicar_em(&mut app, &ctx, tx("app-relatorio")), "{f:?}");
        let h = app.ultimo_relatorio.clone().expect("gravou");
        assert!(!app.erro, "{}", app.mensagem);
        assert!(h.starts_with(dir.path().join("relatorios")), "{h:?}");
        let html = std::fs::read_to_string(&h).unwrap();
        let pdf = std::fs::read(h.with_extension("pdf")).unwrap();
        assert!(pdf.starts_with(b"%PDF") && pdf.len() > 1500, "{f:?}");
        // O título é o da ferramenta, o nome sai escapado e nenhuma chave ficou sem texto.
        assert!(html.contains(ferramentas::nome(f)), "{f:?}");
        assert!(html.contains("Bicicleta &lt;urbana&gt;"), "{f:?}");
        for chave in [
            "rel-", "sim-", "qfd-", "req-", "ras-", "est-", "rot-", "car-", "fas-",
        ] {
            assert!(!html.contains(chave), "{f:?}: chave {chave} sem texto");
        }
        let esperado: Vec<&str> = match f {
            Ferramenta::Requisitos => vec!["RC-001", tx("ras-titulo"), tx("ex-req_massa")],
            Ferramenta::Qfd => vec![tx("qfd-ex_n1"), tx("qfd-ex_t1"), tx("qfd-importancia")],
            Ferramenta::Fases => vec![tx("fase-ideia"), tx("ex-entrega_pesquisa")],
            Ferramenta::Estrutura => vec![tx("ex-quadro"), tx("rel-explosao"), tx("ex-aro29")],
            Ferramenta::Roteiros => {
                vec![tx("ex-op_solda"), tx("dist-triangular"), tx("ex-car_solda")]
            }
            Ferramenta::Simulacao => {
                vec![
                    tx("ex-rec_solda"),
                    tx("sim-kpi_gargalo"),
                    tx("sim-col_espera"),
                ]
            }
            Ferramenta::Fmea => vec![tx("ex-fmea_m1"), tx("fmea-ap_alta"), tx("ex-fmea_a3")],
        };
        for t in esperado {
            assert!(html.contains(t), "{f:?}: falta {t}");
        }
        // Com o relatório gravado, a barra oferece mostrar o arquivo.
        assert!(tem(&mut app, &ctx, tx("ab-mostrar_no_explorador")));
    }
    // Sem simulação feita, o relatório da linha diz como fazer uma.
    app.novo_estudo(Ferramenta::Simulacao, true);
    let arquivo = estudo::arquivo_em(dir.path(), "sem corrida");
    assert!(app.salvar_estudo_em(&arquivo, "Linha"));
    // (No mesmo segundo do anterior: o arquivo ganha um número e nada é passado por cima.)
    let antes = std::fs::read_dir(dir.path().join("relatorios"))
        .unwrap()
        .count();
    let h = app.relatorio_da_tela().unwrap();
    assert!(
        std::fs::read_to_string(&h)
            .unwrap()
            .contains(tx("rel-sem_corrida"))
    );
    let depois = std::fs::read_dir(dir.path().join("relatorios"))
        .unwrap()
        .count();
    assert_eq!(depois, antes + 2, "um HTML e um PDF novos");
    // A visão geral e o Início não têm relatório próprio: o botão nem aparece.
    app.novo_em_branco();
    assert!(!tem(&mut app, &ctx, tx("app-relatorio")));
    assert!(app.relatorio_da_tela().is_none());
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn simulacao_e_relatorios_nas_cinco_linguas() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
        let pasta = dir.path().join(format!("p_{}", i.codigo()));
        assert!(app.criar(&pasta, "Bicicleta"));
        {
            let p = app.projeto.as_mut().unwrap();
            utsim_produto_app::exemplo::bicicleta(p);
            p.casa_para_requisitos();
            // Uma corrida que satura (o aviso aparece) e depois uma mudança (para trás).
            let cfg = utsim_produto_core::simulacao::Config {
                intervalo: 4.0,
                duracao: 3000.0,
                ..Default::default()
            };
            p.simulacao = Some(cfg.clone());
            p.resultado = Some(p.simular(&cfg).unwrap());
            assert!(p.resultado.as_ref().unwrap().saturada());
        }
        app.tela = Tela::Simulacao;
        quadro(&mut app, &ctx, Vec::new());
        // O relatório de cada ferramenta, do projeto inteiro.
        for t in [
            Tela::Requisitos,
            Tela::Qfd,
            Tela::Fases,
            Tela::Estrutura,
            Tela::Roteiros,
            Tela::Simulacao,
        ] {
            app.tela = t;
            let h = app.relatorio_da_tela().expect("gravou");
            assert!(h.starts_with(pasta.join("relatorios")));
            quadro(&mut app, &ctx, Vec::new());
        }
        app.projeto.as_mut().unwrap().operacoes[0].tempo = Dist::Const(9.0);
        app.tela = Tela::Simulacao;
        quadro(&mut app, &ctx, Vec::new());
        assert!(app.relatorio_da_tela().is_none() || !app.erro);
    }
    utsim_idiomas::definir_nesta_thread(None);
    assert!(TEXTOS.faltas().is_empty(), "{:?}", TEXTOS.faltas());
}

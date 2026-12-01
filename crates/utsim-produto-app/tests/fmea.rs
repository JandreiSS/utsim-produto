//! A FMEA pela janela: sozinha, num estudo, e dentro de um projeto, onde conversa com a
//! estrutura, os roteiros, as características e o checklist do portão.

use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2, epaint::ClippedShape,
};
use utsim_ferramentas::ap::Ap;
use utsim_idiomas::Idioma;
use utsim_produto_app::app::Proximo;
use utsim_produto_app::texto::{TEXTOS, tx};
use utsim_produto_app::{App, Tela, ferramentas};
use utsim_produto_core::evidencia::Regra;
use utsim_produto_core::fmea::TipoFmea;
use utsim_produto_core::{Classe, Ferramenta, estudo};

fn novo_app(dir: &std::path::Path) -> App {
    utsim_idiomas::definir_nesta_thread(Some(Idioma::PtBr));
    let mut app = App::new(Some(dir.join("cfg").join("produto.json")));
    app.config.autor = "Ana".into();
    app
}

fn quadro(app: &mut App, ctx: &egui::Context, eventos: Vec<Event>) -> Vec<ClippedShape> {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1500.0, 1500.0))),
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

/// Clica no texto que começa assim (o último, se aparece mais de uma vez).
fn clicar_em(app: &mut App, ctx: &egui::Context, texto: &str) -> bool {
    let Some((_, p)) = textos(app, ctx)
        .into_iter()
        .rev()
        .find(|(t, _)| t.starts_with(texto))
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

#[test]
fn a_fmea_abre_sozinha_num_estudo() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    // O Início tem o cartão da sétima ferramenta.
    assert!(tem(&mut app, &ctx, ferramentas::texto(Ferramenta::Fmea)));
    app.novo_estudo(Ferramenta::Fmea, false);
    assert_eq!(app.tela, Tela::Fmea);
    // A barra lateral só tem a FMEA; nada de requisitos, estrutura ou diário.
    for fora in ["app-requisitos", "app-estrutura", "app-diario", "app-visao"] {
        assert!(!tem(&mut app, &ctx, tx(fora)), "{fora}");
    }
    // Em branco: a tela diz o que é e oferece a primeira linha e o exemplo.
    assert!(tem(&mut app, &ctx, tx("fmea-vazio_titulo")));
    // Num estudo não há estrutura de onde trazer nem o que ligar.
    assert!(!tem(&mut app, &ctx, tx("fmea-trazer_itens")));
    assert!(clicar_em(&mut app, &ctx, tx("app-ver_exemplo")));
    let p = app.projeto.as_ref().unwrap();
    assert_eq!(p.fmea.len(), 4);
    assert!(p.itens.is_empty() && p.requisitos.is_empty(), "só a FMEA");
    // A lista vem na ordem de agir: as de prioridade alta primeiro.
    let ordem = p.fmea_ordenada(TipoFmea::Projeto);
    assert_eq!(p.linha_fmea(ordem[0]).unwrap().ap(), Some(Ap::High));
    // A tela mostra os passos, a prioridade e o NPR da linha escolhida (10 × 3 × 5).
    for t in ["fmea-passo_falha", "fmea-passo_depois", "fmea-ap_alta"] {
        assert!(tem(&mut app, &ctx, tx(t)), "{t}");
    }
    assert!(tem(&mut app, &ctx, "150"));
    // (O título da seção sai em maiúsculas.)
    let ligacoes = tx("fmea-ligacoes").to_uppercase();
    assert!(!tem(&mut app, &ctx, &ligacoes), "nada a ligar num estudo");
    assert!(!tem(&mut app, &ctx, tx("fmea-criar_car")));
    // Uma linha nova, pelo botão, fica escolhida para preencher.
    assert!(clicar_em(&mut app, &ctx, &format!("+ {}", tx("fmea-nova"))));
    let p = app.projeto.as_ref().unwrap();
    assert_eq!(p.fmea.len(), 5);
    assert_eq!(app.fmea.sel, p.fmea.last().map(|l| l.id));
    assert!(tem(&mut app, &ctx, tx("fmea-falta_nota")));
    // A de processo fica na outra aba.
    assert!(clicar_em(&mut app, &ctx, tx("fmea-tipo_processo")));
    assert_eq!(app.fmea.tipo, TipoFmea::Processo);
    // A linha da solda mostra o antes (8 × 6 × 6) e o depois da ação (ocorrência 2).
    assert!(tem(&mut app, &ctx, "288"));
    assert!(tem(&mut app, &ctx, "96"));
    // O estudo é salvo num arquivo só e reabre com as linhas.
    let arquivo = estudo::arquivo_em(dir.path(), "FMEA da bike");
    assert!(app.salvar_estudo_em(&arquivo, "FMEA da bike"));
    let lido = estudo::abrir(&arquivo).unwrap();
    assert_eq!(lido.ferramenta, Some(Ferramenta::Fmea));
    assert_eq!(lido.fmea.len(), 5);
    // No fim das telas do estudo, o próximo passo é levar para um projeto.
    assert_eq!(app.proximo_passo(), Proximo::Levar);
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn no_projeto_a_fmea_conversa_com_as_outras_ferramentas() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    utsim_produto_app::exemplo::bicicleta(app.projeto.as_mut().unwrap());
    app.tela = Tela::Fmea;
    {
        // O exemplo do projeto já vem com as linhas ligadas ao item, à operação, ao
        // requisito e à característica.
        let p = app.projeto.as_ref().unwrap();
        assert_eq!(p.fmea.len(), 4);
        let solda = p.fmea.iter().find(|l| l.operacao.is_some()).unwrap();
        assert!(p.operacao(solda.operacao.unwrap()).is_some());
        assert!(p.fmea.iter().any(|l| l.requisito.is_some()));
        assert!(p.fmea.iter().any(|l| l.caracteristica.is_some()));
    }
    // Num projeto há o que ligar, e o caminho passa pela FMEA.
    assert!(tem(&mut app, &ctx, &tx("fmea-ligacoes").to_uppercase()));
    app.tela = Tela::Caracteristicas;
    assert_eq!(app.proximo_passo(), Proximo::Tela(Tela::Fmea));
    app.tela = Tela::Visao;
    assert!(tem(&mut app, &ctx, tx("vis-fmea")));
    app.tela = Tela::Fmea;

    // "Trazer os itens da estrutura": uma linha para cada item fabricado que não tinha (as
    // duas rodas; a bicicleta e o quadro já tinham).
    let antes = app.projeto.as_ref().unwrap().fmea.len();
    assert!(clicar_em(&mut app, &ctx, tx("fmea-trazer_itens")));
    assert_eq!(app.projeto.as_ref().unwrap().fmea.len(), antes + 2);
    assert!(!app.erro && app.mensagem.contains('2'), "{}", app.mensagem);
    // De novo não há o que trazer: o botão fica apagado e o clique não faz nada.
    clicar_em(&mut app, &ctx, tx("fmea-trazer_itens"));
    assert_eq!(app.projeto.as_ref().unwrap().fmea.len(), antes + 2);

    // A linha do freio tem severidade 9 e nenhuma característica: a tela avisa e o botão
    // cria a característica crítica.
    let freio = app
        .projeto
        .as_ref()
        .unwrap()
        .fmea
        .iter()
        .find(|l| l.s == Some(9))
        .map(|l| l.id)
        .unwrap();
    app.fmea.sel = Some(freio);
    assert!(tem(&mut app, &ctx, tx("fmea-critica_sem_controle")));
    let caracteristicas = app.projeto.as_ref().unwrap().caracteristicas.len();
    assert!(clicar_em(&mut app, &ctx, tx("fmea-criar_car")));
    let p = app.projeto.as_ref().unwrap();
    assert_eq!(p.caracteristicas.len(), caracteristicas + 1);
    let c = p.caracteristicas.last().unwrap();
    assert_eq!(c.classe, Classe::Critica);
    assert_eq!(c.nome, tx("ex-fmea_m2"));
    assert_eq!(p.linha_fmea(freio).unwrap().caracteristica, Some(c.id));
    assert_eq!(app.mensagem, tx("fmea-car_criada"));
    assert!(!tem(&mut app, &ctx, tx("fmea-critica_sem_controle")));

    // O checklist do APQP confere a FMEA: a de projeto ainda tem linhas por resolver.
    let apqp = utsim_produto_app::app::fases_apqp();
    assert_eq!(apqp.fases[1].checklist[0].regra, Some(Regra::FmeaProjeto));
    assert_eq!(apqp.fases[2].checklist[1].regra, Some(Regra::FmeaProcesso));
    app.projeto.as_mut().unwrap().fases = apqp;
    let e = app.projeto.as_ref().unwrap().evidencia(Regra::FmeaProjeto);
    assert!(e.total == 4 && e.feito < e.total, "{e:?}");
    app.tela = Tela::Fases;
    app.fases.sel = Some(1);
    assert!(tem(&mut app, &ctx, tx("regra-fmea_projeto")));

    // Um estudo de FMEA entra no projeto, e o aviso conta as linhas.
    let pasta = dir.path().join("Bike");
    assert!(app.salvar_em(&pasta, "Bike"));
    let linhas = app.projeto.as_ref().unwrap().fmea.len();
    app.novo_estudo(Ferramenta::Fmea, true);
    assert!(app.levar_para(&pasta));
    assert_eq!(app.tela, Tela::Fmea);
    assert_eq!(app.projeto.as_ref().unwrap().fmea.len(), linhas + 4);
    assert!(
        app.mensagem.contains(&format!("{}: 4", tx("app-fmea"))),
        "{}",
        app.mensagem
    );
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn a_fmea_desenha_nas_cinco_linguas() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
        // No projeto, com as ligações; num estudo, em branco e com o exemplo.
        utsim_produto_app::exemplo::bicicleta(app.projeto.as_mut().unwrap());
        for estudo in [None, Some(false), Some(true)] {
            if let Some(exemplo) = estudo {
                app.novo_estudo(Ferramenta::Fmea, exemplo);
            }
            app.tela = Tela::Fmea;
            for tipo in TipoFmea::TODOS {
                app.fmea.tipo = tipo;
                app.fmea.sel = None;
                quadro(&mut app, &ctx, Vec::new());
                let ids = app.projeto.as_ref().unwrap().fmea_ordenada(tipo);
                for id in ids {
                    app.fmea.sel = Some(id);
                    quadro(&mut app, &ctx, Vec::new());
                }
                // Uma linha em branco, ainda sem nota.
                let id = app.projeto.as_mut().unwrap().nova_linha_fmea(tipo);
                app.fmea.sel = Some(id);
                quadro(&mut app, &ctx, Vec::new());
            }
        }
        app.tela = Tela::Inicio;
        quadro(&mut app, &ctx, Vec::new());
    }
    utsim_idiomas::definir_nesta_thread(None);
    assert!(TEXTOS.faltas().is_empty(), "{:?}", TEXTOS.faltas());
}

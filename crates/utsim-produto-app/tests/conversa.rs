//! O estudo que vai para um projeto e as ferramentas conversando dentro dele, pela janela:
//! "Levar para um projeto", "Trazer um estudo", a casa da qualidade que leva aos requisitos,
//! a especificação que cria a característica e a evidência do projeto no checklist do portão.

use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2, epaint::ClippedShape,
};
use utsim_idiomas::Idioma;
use utsim_produto_app::texto::{TEXTOS, tx};
use utsim_produto_app::{App, Tela};
use utsim_produto_core::diario::Compartilhado;
use utsim_produto_core::evidencia::Regra;
use utsim_produto_core::requisitos::{Especificacao, EstadoRequisito};
use utsim_produto_core::{Ferramenta, TipoRequisito, estudo};

fn novo_app(dir: &std::path::Path) -> App {
    utsim_idiomas::definir_nesta_thread(Some(Idioma::PtBr));
    let mut app = App::new(Some(dir.join("cfg").join("produto.json")));
    app.config.autor = "Ana".into();
    app
}

fn no_disco(pasta: &std::path::Path) -> utsim_produto_core::Projeto {
    Compartilhado::abrir(pasta).unwrap().1
}

fn quadro(app: &mut App, ctx: &egui::Context, eventos: Vec<Event>) -> Vec<ClippedShape> {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1500.0, 1000.0))),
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
    textos(app, ctx).iter().any(|(t, _)| t == texto)
}

/// Clica no texto (o último, se aparece mais de uma vez). Devolve se achou.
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
fn o_estudo_entra_num_projeto_que_existe() {
    let dir = tempfile::tempdir().unwrap();
    // Um projeto já com um requisito, numa pasta.
    let mut app = novo_app(dir.path());
    let pasta = dir.path().join("Bicicleta");
    assert!(app.criar(&pasta, "Bicicleta"));
    app.projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Cliente, "Barata");
    app.gravar_se_mudou();

    // Um estudo da casa da qualidade, salvo no arquivo dele.
    app.novo_estudo(Ferramenta::Qfd, true);
    let arquivo = estudo::arquivo_em(dir.path(), "Casa da bike");
    assert!(app.salvar_estudo_em(&arquivo, "Casa da bike"));
    let (nec, tec) = {
        let q = &app.projeto.as_ref().unwrap().qfd;
        (q.necessidades.len(), q.tecnicas.len())
    };
    assert!(nec > 0 && tec > 0);

    // "Juntar a um projeto que existe": abre o projeto com a casa dentro, na tela da casa.
    assert!(app.levar_para(&pasta));
    assert_eq!(app.foco(), None);
    assert_eq!(app.pasta.as_deref(), Some(pasta.as_path()));
    assert_eq!(app.tela, Tela::Qfd);
    assert!(app.mensagem.contains("Bicicleta"), "{}", app.mensagem);
    assert!(
        app.mensagem.contains(&format!("{nec} × {tec}")),
        "{}",
        app.mensagem
    );
    let p = app.projeto.as_ref().unwrap();
    assert_eq!(p.qfd.necessidades.len(), nec);
    assert_eq!(p.requisitos.len(), 1, "o que já estava continua");
    // Foi para a pasta, e o arquivo do estudo continua como estava.
    app.gravar_se_mudou();
    assert_eq!(no_disco(&pasta).qfd.tecnicas.len(), tec);
    let e = estudo::abrir(&arquivo).unwrap();
    assert_eq!(e.ferramenta, Some(Ferramenta::Qfd));
    assert_eq!(e.qfd.necessidades.len(), nec);

    // O caminho inverso, de dentro do projeto: "Trazer um estudo…". Ctrl+Z desfaz.
    assert!(app.trazer_estudo(&arquivo));
    assert_eq!(
        app.projeto.as_ref().unwrap().qfd.necessidades.len(),
        2 * nec
    );
    assert!(app.desfazer());
    assert_eq!(app.projeto.as_ref().unwrap().qfd.necessidades.len(), nec);
    // Um arquivo que não é estudo dá erro com o nome dele, e nada muda.
    let ruim = dir.path().join("ruim.json");
    std::fs::write(&ruim, "{").unwrap();
    assert!(!app.trazer_estudo(&ruim));
    assert!(app.erro && app.mensagem.contains("ruim.json"));
    // Numa pasta que não é projeto, o estudo continua aberto como estava.
    app.novo_estudo(Ferramenta::Estrutura, true);
    assert!(!app.levar_para(&dir.path().join("nada")));
    assert_eq!(app.foco(), Some(Ferramenta::Estrutura));
    assert!(app.erro);
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn o_estudo_vira_um_projeto() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    app.novo_estudo(Ferramenta::Requisitos, true);
    let n = app.projeto.as_ref().unwrap().requisitos.len();
    // O pé da barra tem o botão, que abre a janela com os dois caminhos.
    assert!(clicar_em(&mut app, &ctx, tx("lev-botao")));
    assert!(app.levar);
    assert!(tem(&mut app, &ctx, tx("lev-juntar")));
    assert!(clicar_em(&mut app, &ctx, tx("lev-virar")));
    // Virou projeto: todas as telas, as fases padrão, e o Salvar pede a pasta.
    assert!(!app.levar);
    assert_eq!(app.foco(), None);
    assert_eq!(app.tela, Tela::Visao);
    assert!(app.novo.is_some(), "o Salvar abre para escolher a pasta");
    assert!(app.nao_salvo());
    let p = app.projeto.as_ref().unwrap();
    assert_eq!(p.requisitos.len(), n);
    assert_eq!(p.fases.fases.len(), 5);
    app.novo = None;
    for t in ["app-qfd", "app-fases", "app-diario", "app-visao"] {
        assert!(tem(&mut app, &ctx, tx(t)), "{t} voltou à barra");
    }
    // Salvo, é uma pasta de projeto como qualquer outra.
    let destino = dir.path().join("Bike");
    assert!(app.salvar_em(&destino, "Bike"));
    let lido = no_disco(&destino);
    assert_eq!(lido.ferramenta, None);
    assert_eq!(lido.requisitos.len(), n);
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn a_casa_leva_aos_requisitos_e_o_titulo_vale_nos_dois_lados() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    app.tela = Tela::Qfd;
    {
        let q = &mut app.projeto.as_mut().unwrap().qfd;
        q.adicionar_necessidade("Leve", 5, None);
        q.adicionar_tecnica("Massa");
        q.tecnicas[0].alvo = "≤ 12".into();
        for _ in 0..3 {
            q.ciclar_relacao(0, 0);
        }
    }
    // O botão diz quantas coisas da casa ainda não estão nos requisitos.
    assert!(clicar_em(&mut app, &ctx, tx("qfd-levar")));
    let p = app.projeto.as_ref().unwrap();
    assert_eq!(p.requisitos.len(), 2);
    assert!(!app.erro && app.mensagem.contains('1'), "{}", app.mensagem);
    let (cliente, tecnico) = (
        p.qfd.necessidades[0].requisito.unwrap(),
        p.qfd.tecnicas[0].requisito.unwrap(),
    );
    assert_eq!(p.requisito(tecnico).unwrap().pai, Some(cliente));
    assert_eq!(
        p.requisito(tecnico).unwrap().especificacoes[0].lse,
        Some(12.0)
    );
    // Mudou o título nos Requisitos: a casa mostra o novo.
    app.projeto
        .as_mut()
        .unwrap()
        .requisito_mut(cliente)
        .unwrap()
        .titulo = "Leve para carregar".into();
    quadro(&mut app, &ctx, Vec::new());
    assert_eq!(
        app.projeto.as_ref().unwrap().qfd.necessidades[0].texto,
        "Leve para carregar"
    );
    // O requisito mostra o que a casa diz dele.
    app.requisitos.sel = Some(tecnico);
    app.tela = Tela::Requisitos;
    assert!(
        textos(&mut app, &ctx)
            .iter()
            .any(|(t, _)| t.contains("100") && t.contains('1')),
        "importância 100 %, posição 1"
    );
    // Num estudo só da casa não há requisitos: o botão não aparece.
    app.novo_estudo(Ferramenta::Qfd, true);
    assert!(!tem(&mut app, &ctx, tx("qfd-levar")));
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn a_especificacao_cria_a_caracteristica_pela_tela() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    let (r, s) = {
        let p = app.projeto.as_mut().unwrap();
        let r = p.novo_requisito(TipoRequisito::Qualidade, "Quadro na tolerância");
        let s = p.novo_id();
        p.requisito_mut(r)
            .unwrap()
            .especificacoes
            .push(Especificacao {
                id: s,
                descricao: "Comprimento".into(),
                lie: Some(498.0),
                lse: Some(502.0),
                unidade: "mm".into(),
                ..Default::default()
            });
        (r, s)
    };
    app.requisitos.sel = Some(r);
    app.tela = Tela::Requisitos;
    assert!(clicar_em(&mut app, &ctx, tx("req-criar_car")));
    let p = app.projeto.as_ref().unwrap();
    assert_eq!(p.caracteristicas.len(), 1);
    assert_eq!(p.caracteristicas[0].nominal, 500.0);
    assert_eq!(app.mensagem, tx("req-car_criada"));
    // Iguais: nem "Criar" nem "Igualar".
    assert!(!tem(&mut app, &ctx, tx("req-igualar")));
    // O limite muda no requisito: aparece "Igualar", e o clique leva o limite novo.
    app.projeto
        .as_mut()
        .unwrap()
        .requisito_mut(r)
        .unwrap()
        .especificacoes[0]
        .lse = Some(501.0);
    assert!(clicar_em(&mut app, &ctx, tx("req-igualar")));
    assert_eq!(
        app.projeto.as_ref().unwrap().caracteristicas[0].lse,
        Some(501.0)
    );
    // A característica diz de que requisito veio, e a rastreabilidade mostra a característica.
    app.tela = Tela::Caracteristicas;
    assert!(tem(&mut app, &ctx, "RQ-001"));
    app.tela = Tela::Rastreabilidade;
    assert!(tem(&mut app, &ctx, tx("ras-caracteristica")));
    let _ = s;
    // Num estudo só de requisitos não há características: a coluna some.
    app.novo_estudo(Ferramenta::Requisitos, true);
    app.requisitos.sel = app
        .projeto
        .as_ref()
        .unwrap()
        .requisitos
        .iter()
        .find(|r| !r.especificacoes.is_empty())
        .map(|r| r.id);
    assert!(!tem(&mut app, &ctx, tx("req-spec_caracteristica")));
    assert!(!tem(&mut app, &ctx, tx("req-criar_car")));
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn o_checklist_do_portao_mostra_a_evidencia_do_projeto() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    // A fase Conceito do modelo padrão já vem com "Requisitos do cliente aprovados" ligado.
    let p = app.projeto.as_ref().unwrap();
    assert_eq!(
        p.fases.fases[1].checklist[0].regra,
        Some(Regra::RequisitosCliente)
    );
    app.tela = Tela::Fases;
    app.fases.sel = Some(1);
    let nome = tx("regra-requisitos_cliente");
    let linha = |app: &mut App| {
        textos(app, &ctx)
            .into_iter()
            .map(|(t, _)| t)
            .find(|t| t.starts_with(nome) && t.len() > nome.len())
    };
    // Projeto vazio: ainda não há o que conferir.
    assert!(linha(&mut app).is_some_and(|t| !t.contains('0')));
    // Dois requisitos do cliente, um aprovado: "1 de 2".
    {
        let p = app.projeto.as_mut().unwrap();
        let a = p.novo_requisito(TipoRequisito::Cliente, "Leve");
        p.novo_requisito(TipoRequisito::Cliente, "Barata");
        p.requisito_mut(a).unwrap().estado = EstadoRequisito::Aprovado;
    }
    let t = linha(&mut app).unwrap();
    assert!(t.contains('1') && t.contains('2'), "{t}");
    // O atalho leva à ferramenta que resolve.
    assert!(clicar_em(&mut app, &ctx, tx("vis-abrir")));
    assert_eq!(app.tela, Tela::Requisitos);
    // Marcado sem o projeto confirmar: o portão avisa (a linha aparece duas vezes).
    {
        let m = &mut app.projeto.as_mut().unwrap().fases;
        for c in &mut m.fases[0].checklist {
            c.ok = true;
        }
        m.decidir(utsim_produto_core::Decisao::Seguir, "Ana", "2026-11-30", "")
            .unwrap();
        m.fases[1].checklist[0].ok = true;
    }
    app.tela = Tela::Fases;
    app.fases.sel = Some(1);
    let vezes = textos(&mut app, &ctx)
        .iter()
        .filter(|(t, _)| t.starts_with(nome) && t.len() > nome.len())
        .count();
    assert_eq!(vezes, 2, "ao lado do item e no portão");
    // Num estudo só de fases não há projeto para conferir: nada de evidência.
    app.novo_estudo(Ferramenta::Fases, false);
    app.fases.sel = Some(1);
    assert!(linha(&mut app).is_none());
    assert!(!tem(&mut app, &ctx, tx("fas-evidencia")));
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn as_conversas_desenham_nas_cinco_linguas() {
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
            p.qfd.adicionar_necessidade("Barata", 2, None);
            p.casa_para_requisitos();
            // Uma característica com limites diferentes dos da especificação que a criou.
            p.caracteristicas[0].lse = Some(1.0);
        }
        // Cada fase com a evidência dos itens; cada requisito com a casa e as especificações.
        app.tela = Tela::Fases;
        for k in 0..5 {
            app.fases.sel = Some(k);
            quadro(&mut app, &ctx, Vec::new());
        }
        app.tela = Tela::Requisitos;
        let ids: Vec<_> = app
            .projeto
            .as_ref()
            .unwrap()
            .requisitos
            .iter()
            .map(|r| r.id)
            .collect();
        for id in ids {
            app.requisitos.sel = Some(id);
            quadro(&mut app, &ctx, Vec::new());
        }
        for t in [
            Tela::Qfd,
            Tela::Rastreabilidade,
            Tela::Caracteristicas,
            Tela::Visao,
        ] {
            app.tela = t;
            quadro(&mut app, &ctx, Vec::new());
            quadro(&mut app, &ctx, Vec::new());
        }
        // Os avisos de levar e trazer, e a janela de um estudo.
        let arquivo = estudo::arquivo_em(dir.path(), &format!("e_{}", i.codigo()));
        app.novo_estudo(Ferramenta::Fases, true);
        assert!(app.salvar_estudo_em(&arquivo, "Fases"));
        app.levar = true;
        quadro(&mut app, &ctx, Vec::new());
        app.levar = false;
        assert!(app.levar_para(&pasta));
        assert!(!app.mensagem.contains("lev-"), "{}", app.mensagem);
        assert!(app.trazer_estudo(&arquivo));
        app.novo_estudo(Ferramenta::Qfd, false);
        assert!(app.virar_projeto());
        quadro(&mut app, &ctx, Vec::new());
    }
    utsim_idiomas::definir_nesta_thread(None);
    assert!(TEXTOS.faltas().is_empty(), "{:?}", TEXTOS.faltas());
}

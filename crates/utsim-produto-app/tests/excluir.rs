//! Excluir pela janela, como a pessoa faz: o botão vermelho no topo do editor, a confirmação,
//! a tecla Delete e o Ctrl+Z que traz de volta. Os cliques chegam como eventos do egui, no
//! lugar onde o texto do botão foi desenhado.

use eframe::egui::{
    self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2,
    epaint::ClippedShape,
};
use utsim_produto_app::texto::tx;
use utsim_produto_app::{App, Tela};
use utsim_produto_core::diario::Compartilhado;

fn quadro(app: &mut App, ctx: &egui::Context, eventos: Vec<Event>) -> Vec<ClippedShape> {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 900.0))),
        events: eventos,
        ..RawInput::default()
    };
    let mut saida = ctx.run_ui(entrada, |ui| app.draw(ui));
    saida.textures_delta.clear();
    saida.shapes
}

fn achar_em(s: &Shape, texto: &str, achados: &mut Vec<Pos2>) {
    match s {
        Shape::Text(t) if t.galley.text() == texto => {
            achados.push(t.galley.rect.translate(t.pos.to_vec2()).center());
        }
        Shape::Vec(v) => v.iter().for_each(|s| achar_em(s, texto, achados)),
        _ => {}
    }
}

/// Onde o texto foi desenhado (o último, se aparece mais de uma vez).
fn achar(app: &mut App, ctx: &egui::Context, texto: &str) -> Option<Pos2> {
    let formas = quadro(app, ctx, Vec::new());
    let mut achados = Vec::new();
    for f in &formas {
        achar_em(&f.shape, texto, &mut achados);
    }
    achados.pop()
}

fn clicar(app: &mut App, ctx: &egui::Context, p: Pos2) {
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
}

fn tecla(app: &mut App, ctx: &egui::Context, key: Key, modifiers: Modifiers) {
    let ev = |pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    };
    quadro(app, ctx, vec![ev(true), ev(false)]);
    quadro(app, ctx, Vec::new());
}

fn clicar_texto(app: &mut App, ctx: &egui::Context, texto: &str) {
    let p = achar(app, ctx, texto).unwrap_or_else(|| panic!("não achei {texto:?} na tela"));
    clicar(app, ctx, p);
}

fn no_disco(pasta: &std::path::Path) -> utsim_produto_core::Projeto {
    Compartilhado::abrir(pasta).unwrap().1
}

fn aberto(dir: &std::path::Path) -> (App, egui::Context, std::path::PathBuf) {
    utsim_idiomas::definir_nesta_thread(Some(utsim_idiomas::Idioma::PtBr));
    let ctx = egui::Context::default();
    let mut app = App::new(Some(dir.join("cfg").join("produto.json")));
    app.config.autor = "Ana".into();
    let pasta = dir.join("p");
    assert!(app.criar(&pasta, "Bicicleta"));
    utsim_produto_app::exemplo::bicicleta(app.projeto.as_mut().unwrap());
    app.gravar_se_mudou();
    (app, ctx, pasta)
}

#[test]
fn excluir_requisito_pelo_botao_e_desfazer() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, ctx, pasta) = aberto(dir.path());
    let p = app.projeto.as_mut().unwrap();
    let total = p.requisitos.len();
    let alvo = p.requisitos[0].id;
    let filhos: Vec<_> = p.filhos(Some(alvo));
    // Uma necessidade da casa da qualidade ligada a ele.
    p.qfd.adicionar_necessidade("Leve", 3, Some(alvo));
    app.gravar_se_mudou();
    app.tela = Tela::Requisitos;
    app.requisitos.sel = Some(alvo);
    quadro(&mut app, &ctx, Vec::new());

    // O botão está à vista no topo do editor; o primeiro clique só pergunta.
    clicar_texto(&mut app, &ctx, tx("req-excluir"));
    assert!(achar(&mut app, &ctx, tx("req-confirmar_excluir")).is_some());
    assert_eq!(app.projeto.as_ref().unwrap().requisitos.len(), total);
    // O segundo confirma.
    clicar_texto(&mut app, &ctx, tx("req-excluir"));
    let p = app.projeto.as_ref().unwrap();
    assert_eq!(p.requisitos.len(), total - 1);
    assert!(p.requisito(alvo).is_none());
    for f in &filhos {
        assert_eq!(
            p.requisito(*f).unwrap().pai,
            None,
            "os filhos sobem para o topo"
        );
    }
    assert!(p.qfd.necessidades.iter().all(|n| n.requisito != Some(alvo)));
    assert!(app.mensagem.contains("Ctrl+Z"), "{}", app.mensagem);
    app.gravar_se_mudou();
    assert!(no_disco(&pasta).requisito(alvo).is_none());

    // Ctrl+Z traz de volta, também no disco; Ctrl+Y exclui de novo.
    tecla(&mut app, &ctx, Key::Z, Modifiers::COMMAND);
    assert!(app.projeto.as_ref().unwrap().requisito(alvo).is_some());
    assert!(no_disco(&pasta).requisito(alvo).is_some());
    tecla(&mut app, &ctx, Key::Y, Modifiers::COMMAND);
    assert!(app.projeto.as_ref().unwrap().requisito(alvo).is_none());
    assert!(no_disco(&pasta).requisito(alvo).is_none());
    // E o botão Desfazer da barra de baixo faz o mesmo.
    clicar_texto(&mut app, &ctx, tx("app-desfazer"));
    assert!(app.projeto.as_ref().unwrap().requisito(alvo).is_some());
}

#[test]
fn tecla_delete_pede_confirmacao_e_esc_cancela() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, ctx, _pasta) = aberto(dir.path());
    let alvo = app.projeto.as_ref().unwrap().requisitos[1].id;
    app.tela = Tela::Requisitos;
    app.requisitos.sel = Some(alvo);
    quadro(&mut app, &ctx, Vec::new());
    tecla(&mut app, &ctx, Key::Delete, Modifiers::NONE);
    assert!(achar(&mut app, &ctx, tx("req-confirmar_excluir")).is_some());
    tecla(&mut app, &ctx, Key::Escape, Modifiers::NONE);
    assert!(achar(&mut app, &ctx, tx("req-confirmar_excluir")).is_none());
    assert!(app.projeto.as_ref().unwrap().requisito(alvo).is_some());
    tecla(&mut app, &ctx, Key::Delete, Modifiers::NONE);
    clicar_texto(&mut app, &ctx, tx("req-excluir"));
    assert!(app.projeto.as_ref().unwrap().requisito(alvo).is_none());
}

#[test]
fn excluir_item_da_estrutura_e_desfazer() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, ctx, pasta) = aberto(dir.path());
    let p = app.projeto.as_ref().unwrap();
    // Um item que não é o produto (o primeiro), com pais na lista.
    let alvo = p.itens[1].id;
    app.tela = Tela::Estrutura;
    app.estrutura.sel = Some(alvo);
    quadro(&mut app, &ctx, Vec::new());
    clicar_texto(&mut app, &ctx, tx("est-excluir"));
    clicar_texto(&mut app, &ctx, tx("est-excluir"));
    let p = app.projeto.as_ref().unwrap();
    assert!(p.item(alvo).is_none());
    assert!(
        p.itens
            .iter()
            .all(|i| i.componentes.iter().all(|c| c.item != alvo))
    );
    app.gravar_se_mudou();
    assert!(no_disco(&pasta).item(alvo).is_none());
    tecla(&mut app, &ctx, Key::Z, Modifiers::COMMAND);
    assert!(no_disco(&pasta).item(alvo).is_some());
}

/// Num campo de texto, o Ctrl+Z é do campo: o projeto não volta.
#[test]
fn ctrl_z_no_campo_de_texto_nao_desfaz_o_projeto() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, ctx, _pasta) = aberto(dir.path());
    let alvo = app.projeto.as_ref().unwrap().requisitos[0].id;
    app.projeto.as_mut().unwrap().remover_requisito(alvo);
    app.gravar_se_mudou();
    app.tela = Tela::Requisitos;
    quadro(&mut app, &ctx, Vec::new());
    // Foco no campo do requisito novo.
    clicar_texto(&mut app, &ctx, tx("req-novo_dica"));
    assert!(ctx.memory(|m| m.focused().is_some()));
    tecla(&mut app, &ctx, Key::Z, Modifiers::COMMAND);
    assert!(app.projeto.as_ref().unwrap().requisito(alvo).is_none());
}

/// O refazer atende pelos dois atalhos de costume, e o Ctrl+R grava uma revisão.
#[test]
fn ctrl_shift_z_refaz_e_ctrl_r_grava_revisao() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, ctx, pasta) = aberto(dir.path());
    let alvo = app.projeto.as_ref().unwrap().requisitos[0].id;
    app.projeto.as_mut().unwrap().remover_requisito(alvo);
    app.gravar_se_mudou();
    app.tela = Tela::Requisitos;
    quadro(&mut app, &ctx, Vec::new());
    tecla(&mut app, &ctx, Key::Z, Modifiers::COMMAND);
    assert!(app.projeto.as_ref().unwrap().requisito(alvo).is_some());
    tecla(
        &mut app,
        &ctx,
        Key::Z,
        Modifiers::COMMAND | Modifiers::SHIFT,
    );
    assert!(app.projeto.as_ref().unwrap().requisito(alvo).is_none());
    assert!(no_disco(&pasta).requisito(alvo).is_none());
    // As dicas dos botões citam os atalhos que valem.
    assert!(tx("app-refazer_ajuda").contains("Ctrl+Y"));
    assert!(tx("app-refazer_ajuda").contains("Ctrl+Shift+Z"));

    assert!(utsim_produto_core::pasta::revisoes(&pasta).is_empty());
    tecla(&mut app, &ctx, Key::R, Modifiers::COMMAND);
    assert_eq!(utsim_produto_core::pasta::revisoes(&pasta), vec![1]);
    assert!(tx("app-gravar_revisao_ajuda").contains("Ctrl+R"));
}

/// Excluir uma operação do roteiro: o botão no topo da operação, com confirmação.
#[test]
fn excluir_operacao_pelo_botao() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, ctx, _pasta) = aberto(dir.path());
    let p = app.projeto.as_ref().unwrap();
    let op = p.operacoes[0].clone();
    let total = p.operacoes.len();
    app.tela = Tela::Roteiros;
    app.roteiros.item = Some(op.item);
    quadro(&mut app, &ctx, Vec::new());
    clicar_texto(&mut app, &ctx, tx("rot-excluir"));
    assert!(achar(&mut app, &ctx, tx("rot-confirmar_excluir")).is_some());
    assert_eq!(app.projeto.as_ref().unwrap().operacoes.len(), total);
    clicar_texto(&mut app, &ctx, tx("rot-excluir"));
    assert_eq!(app.projeto.as_ref().unwrap().operacoes.len(), total - 1);
}

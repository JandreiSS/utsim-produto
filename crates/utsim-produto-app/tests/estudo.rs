//! Cada ferramenta sozinha: abre do Início num estudo em branco (ou com o exemplo), mostra só
//! as telas dela, é salva num arquivo só e reabre de lá. Os cliques chegam como eventos do
//! egui, no lugar onde o texto do botão foi desenhado.

use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2, epaint::ClippedShape,
};
use utsim_idiomas::Idioma;
use utsim_produto_app::app::Depois;
use utsim_produto_app::ferramentas;
use utsim_produto_app::texto::{TEXTOS, tx};
use utsim_produto_app::{App, Tela};
use utsim_produto_core::{Ferramenta, TipoRequisito, estudo};
use utsim_ui_tema::documento::Resposta;

fn novo_app(dir: &std::path::Path) -> App {
    utsim_idiomas::definir_nesta_thread(Some(Idioma::PtBr));
    let mut app = App::new(Some(dir.join("cfg").join("produto.json")));
    app.config.autor = "Ana".into();
    app
}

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

/// Tudo o que a janela escreveu, com o lugar de cada texto.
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

#[test]
fn o_inicio_mostra_as_ferramentas_e_o_cartao_abre_o_estudo() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    // O app abre no Início, com um cartão por ferramenta.
    assert_eq!(app.tela, Tela::Inicio);
    let vistos = textos(&mut app, &ctx);
    for f in Ferramenta::TODAS {
        assert!(
            vistos.iter().any(|(t, _)| t == ferramentas::nome(f)),
            "falta o cartão de {f:?}"
        );
    }
    // "Exemplo" no cartão da casa da qualidade: o botão que fica logo abaixo do nome dela.
    // (O nome também está na barra lateral, à esquerda: o do cartão é o mais à direita.)
    let (_, casa) = vistos
        .iter()
        .filter(|(t, _)| t == ferramentas::nome(Ferramenta::Qfd))
        .max_by(|a, b| a.1.x.total_cmp(&b.1.x))
        .cloned()
        .unwrap();
    let (_, botao) = vistos
        .iter()
        .filter(|(t, p)| t == tx("ini-exemplo") && p.y > casa.y)
        .min_by(|a, b| {
            let d = |p: &Pos2| (p.x - casa.x).abs() + (p.y - casa.y).abs();
            d(&a.1).total_cmp(&d(&b.1))
        })
        .cloned()
        .unwrap();
    clicar(&mut app, &ctx, botao);
    // O cartão pergunta o nome antes de abrir; o exemplo já sugere o dele.
    let n = app.nome_estudo.clone().expect("a janela do nome");
    assert_eq!((n.ferramenta, n.exemplo), (Ferramenta::Qfd, true));
    assert_eq!(n.nome, tx("ex-bicicleta"));
    assert_eq!(app.foco(), None, "o estudo ainda não abriu");
    app.nome_estudo.as_mut().unwrap().nome = "  Garrafa térmica ".into();
    let (_, comecar) = textos(&mut app, &ctx)
        .into_iter()
        .find(|(t, _)| t == tx("ini-comecar"))
        .expect("o botão Começar");
    clicar(&mut app, &ctx, comecar);
    assert!(app.nome_estudo.is_none());
    assert_eq!(app.foco(), Some(Ferramenta::Qfd));
    assert_eq!(app.tela, Tela::Qfd);
    let p = app.projeto.as_ref().unwrap();
    assert_eq!(
        p.nome, "Garrafa térmica",
        "o nome dado vale por cima do exemplo"
    );
    assert!(
        tem(&mut app, &ctx, "Garrafa térmica"),
        "o nome aparece na barra"
    );
    let p = app.projeto.as_ref().unwrap();
    assert!(!p.qfd.necessidades.is_empty(), "o exemplo veio");
    assert!(p.requisitos.is_empty() && p.itens.is_empty(), "só a casa");
    // O exemplo recém-aberto não é trabalho por salvar.
    assert!(!app.nao_salvo());
    // A barra lateral mostra só a ferramenta: as outras telas não aparecem.
    assert!(tem(&mut app, &ctx, tx("app-qfd")));
    for fora in [
        "app-requisitos",
        "app-fases",
        "app-estrutura",
        "app-diario",
        "app-visao",
    ] {
        assert!(!tem(&mut app, &ctx, tx(fora)), "{fora} não é da casa");
    }
    // Ir para uma tela que não é do estudo não leva a lugar nenhum.
    app.ir(Tela::Requisitos);
    assert_eq!(app.tela, Tela::Qfd);
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn o_estudo_grava_um_arquivo_so_e_reabre() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    app.novo_estudo(Ferramenta::Requisitos, false);
    assert_eq!(app.tela, Tela::Requisitos);
    assert!(!app.nao_salvo() && !app.tem_lugar());
    let p = app.projeto.as_mut().unwrap();
    assert!(
        p.fases.fases.is_empty(),
        "o estudo de requisitos não tem fases"
    );
    let a = p.novo_requisito(TipoRequisito::Cliente, "Leve");
    assert!(app.nao_salvo());

    // Salvar sem arquivo pergunta o nome e a pasta; o destino é um arquivo.
    app.salvar();
    assert!(app.novo.is_some());
    app.novo = None;
    let arquivo = estudo::arquivo_em(dir.path(), "Requisitos da bike");
    assert!(estudo::e_estudo(&arquivo));
    assert!(app.salvar_estudo_em(&arquivo, "Requisitos da bike"));
    assert_eq!(app.arquivo.as_deref(), Some(arquivo.as_path()));
    assert!(app.pasta.is_none() && app.compartilhado.is_none());
    assert!(!app.nao_salvo());
    // É um arquivo só: nada de pasta de projeto, diário ou revisões ao lado.
    let ao_lado: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n != "cfg")
        .collect();
    assert_eq!(ao_lado, vec!["Requisitos da bike.estudo.json".to_string()]);
    let lido = estudo::abrir(&arquivo).unwrap();
    assert_eq!(lido.ferramenta, Some(Ferramenta::Requisitos));
    assert_eq!(lido.nome, "Requisitos da bike");
    assert!(lido.requisito(a).is_some());

    // Daqui em diante grava sozinho, e o desfazer também vai para o arquivo.
    app.projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Tecnico, "Massa < 12 kg");
    app.gravar_se_mudou();
    assert_eq!(estudo::abrir(&arquivo).unwrap().requisitos.len(), 2);
    assert!(app.desfazer());
    assert_eq!(estudo::abrir(&arquivo).unwrap().requisitos.len(), 1);

    // Salvar em cima de um arquivo que já existe não passa por cima.
    let mut outro = novo_app(dir.path());
    outro.novo_estudo(Ferramenta::Requisitos, false);
    outro
        .projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Cliente, "Barata");
    assert!(!outro.salvar_estudo_em(&arquivo, "Outra"));
    assert!(outro.erro && outro.arquivo.is_none() && outro.nao_salvo());
    assert_eq!(estudo::abrir(&arquivo).unwrap().nome, "Requisitos da bike");

    // Reabrir pelos recentes: volta na tela da ferramenta, com o que foi salvo.
    let mut de_novo = novo_app(dir.path());
    assert_eq!(de_novo.config.recentes.len(), 1);
    assert!(de_novo.abrir_estudo(&arquivo));
    assert_eq!(de_novo.foco(), Some(Ferramenta::Requisitos));
    assert_eq!(de_novo.tela, Tela::Requisitos);
    assert_eq!(de_novo.projeto.as_ref().unwrap().requisitos.len(), 1);
    assert!(!de_novo.nao_salvo());
    // Um arquivo que não é um estudo dá erro que diz o quê, e nada muda.
    let ruim = dir.path().join("ruim.estudo.json");
    std::fs::write(&ruim, "não é json").unwrap();
    assert!(!de_novo.abrir_estudo(&ruim));
    assert!(de_novo.erro && de_novo.mensagem.contains("ruim.estudo.json"));
    assert_eq!(de_novo.arquivo.as_deref(), Some(arquivo.as_path()));
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn trocar_de_estudo_com_trabalho_nao_salvo_pergunta() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    // Do projeto em branco para um estudo: nada a perguntar.
    app.pedir(Depois::Estudo(Ferramenta::Estrutura, false, String::new()));
    assert!(!app.guarda.perguntando());
    assert_eq!(app.foco(), Some(Ferramenta::Estrutura));
    assert_eq!(app.tela, Tela::Estrutura);
    app.projeto
        .as_mut()
        .unwrap()
        .novo_item("Bicicleta", utsim_produto_core::TipoItem::Produto);
    // Com trabalho no estudo, abrir outro pergunta; "Cancelar" deixa tudo como está.
    app.pedir(Depois::Estudo(Ferramenta::Qfd, true, "Casa".into()));
    assert!(app.guarda.perguntando());
    app.responder_nao_salvo(Resposta::Cancelar);
    assert_eq!(app.foco(), Some(Ferramenta::Estrutura));
    assert_eq!(app.projeto.as_ref().unwrap().itens.len(), 1);
    // "Não salvar" segue para o outro estudo.
    app.pedir(Depois::Estudo(Ferramenta::Qfd, true, "Casa".into()));
    app.responder_nao_salvo(Resposta::NaoSalvar);
    assert_eq!(app.foco(), Some(Ferramenta::Qfd));
    assert_eq!(app.projeto.as_ref().unwrap().nome, "Casa");
    assert!(app.projeto.as_ref().unwrap().itens.is_empty());
    // "Novo projeto" volta ao projeto inteiro, com todas as telas.
    app.pedir(Depois::Novo);
    assert_eq!(app.foco(), None);
    assert_eq!(app.tela, Tela::Visao);
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn cada_exemplo_traz_so_o_que_e_da_ferramenta() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    for f in Ferramenta::TODAS {
        app.novo_estudo(f, true);
        let p = app.projeto.as_ref().unwrap();
        let tem = (
            !p.requisitos.is_empty(),
            !p.qfd.necessidades.is_empty(),
            !p.fases.fases.is_empty(),
            !p.itens.is_empty(),
            !p.operacoes.is_empty(),
        );
        let esperado = match f {
            Ferramenta::Requisitos => (true, false, false, false, false),
            Ferramenta::Qfd => (false, true, false, false, false),
            Ferramenta::Fases => (false, false, true, false, false),
            Ferramenta::Estrutura => (false, false, false, true, false),
            Ferramenta::Roteiros | Ferramenta::Simulacao => (false, false, false, true, true),
            Ferramenta::Fmea => (false, false, false, false, false),
        };
        // A FMEA só vem no estudo dela, e sem ligação com o que ficou de fora.
        assert_eq!(!p.fmea.is_empty(), f == Ferramenta::Fmea, "{f:?}");
        assert!(p.fmea.iter().all(|l| {
            l.item.is_none()
                && l.operacao.is_none()
                && l.requisito.is_none()
                && l.caracteristica.is_none()
        }));
        assert_eq!(tem, esperado, "{f:?}");
        // Nenhuma ligação aponta para o que ficou de fora do estudo.
        for e in p.requisitos.iter().flat_map(|r| &r.especificacoes) {
            assert!(e.item.is_none() && e.caracteristica.is_none());
        }
        assert!(p.qfd.necessidades.iter().all(|n| n.requisito.is_none()));
        // Um id novo não repete os do exemplo.
        let mut p = p.clone();
        let novo = p.novo_id();
        assert!(p.itens.iter().all(|i| i.id != novo));
        assert!(p.requisitos.iter().all(|r| r.id != novo));
        // O estudo da linha já dá para simular.
        if f == Ferramenta::Simulacao {
            assert!(p.linha().is_ok());
        }
    }
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn os_estudos_desenham_nas_cinco_linguas() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
        app.tela = Tela::Inicio;
        quadro(&mut app, &ctx, Vec::new());
        for f in Ferramenta::TODAS {
            for exemplo in [false, true] {
                app.novo_estudo(f, exemplo);
                for &t in ferramentas::telas(f) {
                    app.tela = t;
                    quadro(&mut app, &ctx, Vec::new());
                    quadro(&mut app, &ctx, Vec::new());
                }
            }
        }
        // A janela Salvar de um estudo.
        app.salvar();
        quadro(&mut app, &ctx, Vec::new());
        app.novo = None;
        // A janela do nome, em branco e com o exemplo.
        for exemplo in [false, true] {
            app.perguntar_nome_do_estudo(Ferramenta::Fases, exemplo);
            quadro(&mut app, &ctx, Vec::new());
            quadro(&mut app, &ctx, Vec::new());
        }
        app.nome_estudo = None;
    }
    utsim_idiomas::definir_nesta_thread(None);
    assert!(TEXTOS.faltas().is_empty(), "{:?}", TEXTOS.faltas());
}

#[test]
fn telas_vazias_tem_o_proximo_passo() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    // Roteiros sem item: o primeiro item nasce ali, já com uma operação.
    app.novo_estudo(Ferramenta::Roteiros, false);
    let vistos = textos(&mut app, &ctx);
    let (_, botao) = vistos
        .iter()
        .find(|(t, _)| t == tx("rot-criar_item"))
        .cloned()
        .expect("o botão de criar o primeiro item");
    clicar(&mut app, &ctx, botao);
    let p = app.projeto.as_ref().unwrap();
    assert_eq!((p.itens.len(), p.operacoes.len()), (1, 1));
    // Características sem nenhuma: o botão cria a primeira.
    app.tela = Tela::Caracteristicas;
    let vistos = textos(&mut app, &ctx);
    let (_, botao) = vistos
        .iter()
        .find(|(t, _)| t == tx("car-nova"))
        .cloned()
        .expect("o botão da primeira característica");
    clicar(&mut app, &ctx, botao);
    assert_eq!(app.projeto.as_ref().unwrap().caracteristicas.len(), 1);
    // A simulação sem linha oferece o exemplo e, com ele, mostra a linha.
    app.novo_estudo(Ferramenta::Simulacao, false);
    assert_eq!(app.tela, Tela::Simulacao);
    let vistos = textos(&mut app, &ctx);
    let (_, botao) = vistos
        .iter()
        .find(|(t, _)| t == tx("app-ver_exemplo"))
        .cloned()
        .expect("o botão do exemplo");
    clicar(&mut app, &ctx, botao);
    assert!(app.projeto.as_ref().unwrap().linha().is_ok());
    assert!(tem(&mut app, &ctx, tx("sim-linha")));
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn o_nome_do_estudo_e_perguntado_no_comeco() {
    use eframe::egui::Key;
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    let tecla = |key: Key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    // Em branco, o campo vem vazio, já com o cursor: é só digitar e dar Enter.
    app.perguntar_nome_do_estudo(Ferramenta::Requisitos, false);
    assert_eq!(app.nome_estudo.as_ref().unwrap().nome, "");
    quadro(&mut app, &ctx, Vec::new());
    quadro(&mut app, &ctx, Vec::new());
    quadro(
        &mut app,
        &ctx,
        vec![Event::Text("Cadeira de escritório".into())],
    );
    assert_eq!(
        app.nome_estudo.as_ref().unwrap().nome,
        "Cadeira de escritório",
        "o campo já estava com o cursor"
    );
    quadro(&mut app, &ctx, vec![tecla(Key::Enter)]);
    quadro(&mut app, &ctx, Vec::new());
    assert!(app.nome_estudo.is_none());
    assert_eq!(app.foco(), Some(Ferramenta::Requisitos));
    assert_eq!(app.projeto.as_ref().unwrap().nome, "Cadeira de escritório");
    // O estudo recém-nomeado ainda não é trabalho por salvar.
    assert!(!app.nao_salvo());
    // O Salvar já vem com o nome dado no começo.
    app.salvar();
    assert_eq!(app.novo.as_ref().unwrap().nome, "Cadeira de escritório");
    app.novo = None;

    // Esc cancela: nada muda.
    app.tela = Tela::Inicio;
    app.perguntar_nome_do_estudo(Ferramenta::Qfd, true);
    quadro(&mut app, &ctx, Vec::new());
    quadro(&mut app, &ctx, vec![tecla(Key::Escape)]);
    assert!(app.nome_estudo.is_none());
    assert_eq!(app.foco(), Some(Ferramenta::Requisitos));

    // Dá para começar sem nome: fica "Sem nome" até o Salvar, que sugere o da ferramenta.
    app.perguntar_nome_do_estudo(Ferramenta::Fases, false);
    app.confirmar_nome_do_estudo();
    assert_eq!(app.foco(), Some(Ferramenta::Fases));
    assert_eq!(app.projeto.as_ref().unwrap().nome, "");
    app.salvar();
    assert_eq!(
        app.novo.as_ref().unwrap().nome,
        ferramentas::nome(Ferramenta::Fases)
    );
    app.novo = None;

    // Com trabalho por salvar no estudo aberto, confirmar o nome ainda pergunta antes.
    app.projeto.as_mut().unwrap().fases.fases[0].nome = "Descoberta".into();
    app.perguntar_nome_do_estudo(Ferramenta::Estrutura, false);
    app.nome_estudo.as_mut().unwrap().nome = "Mesa".into();
    app.confirmar_nome_do_estudo();
    assert!(app.guarda.perguntando());
    assert_eq!(app.foco(), Some(Ferramenta::Fases));
    app.responder_nao_salvo(Resposta::NaoSalvar);
    assert_eq!(app.foco(), Some(Ferramenta::Estrutura));
    assert_eq!(app.projeto.as_ref().unwrap().nome, "Mesa");
    utsim_idiomas::definir_nesta_thread(None);
}

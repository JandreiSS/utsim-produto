//! Começar sem pasta e salvar depois, a pergunta do "não salvo", o "Salvar como", a chave do
//! salvamento automático e os campos do requisito que mudam com o tipo.

use eframe::egui::{self, Pos2, RawInput, Rect, Shape, Vec2};
use utsim_produto_app::app::Depois;
use utsim_produto_app::texto::tx;
use utsim_produto_app::{App, Tela};
use utsim_produto_core::TipoRequisito;
use utsim_produto_core::diario::Compartilhado;
use utsim_ui_tema::documento::Resposta;

fn novo_app(dir: &std::path::Path) -> App {
    utsim_idiomas::definir_nesta_thread(Some(utsim_idiomas::Idioma::PtBr));
    let mut app = App::new(Some(dir.join("cfg").join("produto.json")));
    app.config.autor = "Ana".into();
    app
}

fn no_disco(pasta: &std::path::Path) -> utsim_produto_core::Projeto {
    Compartilhado::abrir(pasta).unwrap().1
}

fn textos_em(s: &Shape, saida: &mut Vec<String>) {
    match s {
        Shape::Text(t) => saida.push(t.galley.text().to_string()),
        Shape::Vec(v) => v.iter().for_each(|s| textos_em(s, saida)),
        _ => {}
    }
}

/// Todos os textos desenhados num quadro.
fn textos(app: &mut App, ctx: &egui::Context) -> Vec<String> {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 1000.0))),
        ..RawInput::default()
    };
    let mut saida = ctx.run_ui(entrada, |ui| app.draw(ui));
    saida.textures_delta.clear();
    let mut v = Vec::new();
    for f in &saida.shapes {
        textos_em(&f.shape, &mut v);
    }
    v
}

#[test]
fn comeca_em_branco_e_salva_depois() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    // Abre direto num projeto em branco, sem pasta: nada a salvar ainda.
    assert!(app.projeto.is_some() && app.pasta.is_none());
    // No Início, que mostra as ferramentas; "Continuar" leva à visão geral do projeto.
    assert_eq!(app.tela, Tela::Inicio);
    assert_eq!(app.tela_inicial(), Tela::Visao);
    assert!(!app.nao_salvo());

    // Montar sem pasta: o desfazer já funciona e nada vai para o disco.
    let p = app.projeto.as_mut().unwrap();
    let a = p.novo_requisito(TipoRequisito::Cliente, "Leve");
    assert!(app.nao_salvo());
    app.gravar_se_mudou();
    assert!(app.nao_salvo());
    assert!(app.desfazer());
    assert!(app.projeto.as_ref().unwrap().requisito(a).is_none());
    assert!(app.refazer());
    assert!(app.projeto.as_ref().unwrap().requisito(a).is_some());

    // Salvar sem pasta abre a janela do nome e da pasta.
    app.tela = Tela::Requisitos;
    app.salvar();
    assert!(app.novo.is_some());
    app.novo = None;
    let destino = dir.path().join("Bicicleta");
    assert!(app.salvar_em(&destino, "Bicicleta"));
    assert_eq!(app.pasta.as_deref(), Some(destino.as_path()));
    assert!(!app.nao_salvo());
    assert_eq!(app.tela, Tela::Requisitos, "salvar não muda de tela");
    let lido = no_disco(&destino);
    assert_eq!(lido.nome, "Bicicleta");
    assert!(lido.requisito(a).is_some());
    assert_eq!(app.config.recentes.len(), 1);

    // Daqui em diante grava sozinho, como antes; e o que foi feito antes de salvar ainda
    // se desfaz.
    app.projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Tecnico, "Massa < 12 kg");
    app.gravar_se_mudou();
    assert_eq!(no_disco(&destino).requisitos.len(), 2);
    assert!(app.desfazer());
    assert_eq!(no_disco(&destino).requisitos.len(), 1);

    // Salvar numa pasta que já tem projeto não passa por cima.
    let mut outro = novo_app(dir.path());
    outro
        .projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Cliente, "Barata");
    assert!(!outro.salvar_em(&destino, "Outra"));
    assert!(outro.erro && outro.pasta.is_none() && outro.nao_salvo());
    assert_eq!(no_disco(&destino).nome, "Bicicleta");
}

#[test]
fn novo_ou_abrir_com_trabalho_nao_salvo_pergunta() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    // Em branco, "novo" não pergunta nada.
    app.pedir(Depois::Novo);
    assert!(!app.guarda.perguntando());

    let a = app
        .projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Cliente, "Leve");
    // Cancelar: o trabalho continua na tela.
    app.pedir(Depois::Novo);
    assert!(app.guarda.perguntando());
    app.responder_nao_salvo(Resposta::Cancelar);
    assert!(!app.guarda.perguntando());
    assert!(app.projeto.as_ref().unwrap().requisito(a).is_some());

    // Salvar: abre a janela de salvar; salvo, o "novo" que esperava acontece.
    app.pedir(Depois::Novo);
    app.responder_nao_salvo(Resposta::Salvar);
    assert!(app.novo.is_some() && app.guarda.perguntando());
    let destino = dir.path().join("Leve");
    assert!(!app.salvar_e_seguir(&destino, "Leve"));
    assert!(no_disco(&destino).requisito(a).is_some());
    assert!(app.pasta.is_none() && !app.nao_salvo());
    assert!(app.projeto.as_ref().unwrap().requisitos.is_empty());

    // Não salvar: abre o outro projeto e o rascunho se perde, como pedido.
    app.projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Cliente, "Rascunho");
    app.pedir(Depois::Abrir(destino.clone()));
    assert!(app.guarda.perguntando());
    app.responder_nao_salvo(Resposta::NaoSalvar);
    assert_eq!(app.pasta.as_deref(), Some(destino.as_path()));
    assert_eq!(app.projeto.as_ref().unwrap().requisitos.len(), 1);

    // Com pasta e o salvamento automático ligado, nada fica por salvar.
    assert!(!app.guarda.fechar_pedido(app.nao_salvo()));

    // Fechar a janela com rascunho: segura; salvando, é para fechar.
    let mut app = novo_app(dir.path());
    app.projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Cliente, "Outro");
    assert!(app.guarda.fechar_pedido(app.nao_salvo()));
    app.responder_nao_salvo(Resposta::Salvar);
    assert!(app.salvar_e_seguir(&dir.path().join("Outro"), "Outro"));
}

#[test]
fn salvar_como_leva_relatorios_e_assinaturas() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let a = dir.path().join("A");
    assert!(app.criar(&a, "Bicicleta"));
    utsim_produto_app::exemplo::bicicleta(app.projeto.as_mut().unwrap());
    app.gravar_se_mudou();
    app.gravar_revisao();
    let rel = a.join(utsim_produto_app::relatorio::RELATORIOS);
    std::fs::create_dir_all(&rel).unwrap();
    std::fs::write(rel.join("portao.html"), "x").unwrap();

    let b = dir.path().join("B");
    assert!(app.salvar_em(&b, "Bicicleta 2"));
    assert_eq!(app.pasta.as_deref(), Some(b.as_path()));
    assert!(
        b.join(utsim_produto_app::relatorio::RELATORIOS)
            .join("portao.html")
            .is_file()
    );
    assert_eq!(utsim_produto_core::pasta::revisoes(&b), vec![1]);
    let (em_a, em_b) = (no_disco(&a), no_disco(&b));
    assert_eq!(em_a.nome, "Bicicleta", "a pasta antiga fica como estava");
    assert_eq!(em_b.nome, "Bicicleta 2");
    assert_eq!(em_b.requisitos, em_a.requisitos);
    // As mudanças seguintes vão para a pasta nova.
    app.projeto.as_mut().unwrap().requisitos.clear();
    app.gravar_se_mudou();
    assert!(no_disco(&b).requisitos.is_empty());
    assert!(!no_disco(&a).requisitos.is_empty());
}

/// Cada tipo de requisito mostra os campos que fazem sentido para ele.
#[test]
fn campos_do_requisito_por_tipo() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    let p = app.projeto.as_mut().unwrap();
    let cliente = p.novo_requisito(TipoRequisito::Cliente, "Leve");
    let tecnico = p.novo_requisito(TipoRequisito::Tecnico, "Massa < 12 kg");
    let norma = p.novo_requisito(TipoRequisito::Regulatorio, "Refletores");
    app.tela = Tela::Requisitos;
    let tem = |v: &[String], chave: &'static str| v.iter().any(|t| t == tx(chave));

    app.requisitos.sel = Some(cliente);
    textos(&mut app, &ctx);
    let v = textos(&mut app, &ctx);
    assert!(tem(&v, "req-fonte_cliente"), "{v:?}");
    assert!(tem(&v, "req-campo_como_saber"));
    assert!(tem(&v, "tipo-cliente_ajuda"));
    assert!(!tem(&v, "req-campo_atende") && !tem(&v, "req-fonte_norma"));
    // Sem números por padrão: a seção está recolhida, e o cabeçalho diz que é opcional.
    assert!(!tem(&v, "req-sem_spec"));
    assert!(
        v.iter()
            .any(|t| t.starts_with(tx("req-especificacoes_opcional")))
    );

    app.requisitos.sel = Some(tecnico);
    textos(&mut app, &ctx);
    let v = textos(&mut app, &ctx);
    assert!(tem(&v, "req-campo_atende"), "{v:?}");
    assert!(!tem(&v, "req-fonte_cliente") && !tem(&v, "req-fonte_norma"));
    // Técnico pede número: a seção das especificações abre sozinha.
    assert!(tem(&v, "req-sem_spec"));

    app.requisitos.sel = Some(norma);
    textos(&mut app, &ctx);
    let v = textos(&mut app, &ctx);
    assert!(tem(&v, "req-fonte_norma"), "{v:?}");
    // Norma pede evidência: as verificações abrem sozinhas.
    assert!(tem(&v, "req-sem_verif"));
    assert!(!tem(&v, "req-campo_atende") && !tem(&v, "req-fonte_cliente"));
    // "Fonte", o campo sem dono, não aparece em tipo nenhum.
    assert!(!tem(&v, "req-campo_fonte"));
}

/// A visão geral leva a cada passo, e a barra de cima tem a chave e avisa do não salvo.
#[test]
fn visao_geral_mostra_os_passos() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    let tema = utsim_ui_tema::texto::tx;
    // O app abre no Início; "Continuar" leva à visão geral.
    app.tela = app.tela_inicial();
    let v = textos(&mut app, &ctx);
    for chave in ["vis-passos", "vis-requisitos", "vis-fases", "vis-comecar"] {
        assert!(v.iter().any(|t| t == tx(chave)), "{chave}: {v:?}");
    }
    for chave in [
        "documento-automatico",
        "documento-salvar",
        "documento-nao_salvo",
    ] {
        assert!(v.iter().any(|t| t == tema(chave)), "{chave}: {v:?}");
    }
    utsim_produto_app::exemplo::bicicleta(app.projeto.as_mut().unwrap());
    let v = textos(&mut app, &ctx);
    assert!(v.iter().any(|t| t == tx("vis-abrir")));
    // Salvo e com a chave ligada, a barra diz "Salvo".
    assert!(app.salvar_em(&dir.path().join("Bici"), "Bici"));
    let v = textos(&mut app, &ctx);
    assert!(v.iter().any(|t| t == tema("documento-salvo")), "{v:?}");
    assert!(!v.iter().any(|t| t == tema("documento-nao_salvo")));
}

/// A chave "Salvamento automático": desligada, grava só no Salvar e a pergunta volta ao
/// fechar; a escolha fica guardada para o projeto.
#[test]
fn salvamento_automatico_desligado_grava_so_no_salvar() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    // Nunca salvo: ligar a chave abre o Salvar.
    assert!(!app.automatico);
    app.definir_automatico(true);
    assert!(app.novo.is_some() && !app.automatico);
    app.novo = None;
    let pasta = dir.path().join("Bici");
    assert!(app.salvar_em(&pasta, "Bici"));
    assert!(
        app.automatico,
        "ligado é o padrão depois do primeiro Salvar"
    );

    app.definir_automatico(false);
    let a = app
        .projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Cliente, "Leve");
    assert!(app.nao_salvo());
    app.gravar_se_mudou();
    assert!(
        no_disco(&pasta).requisito(a).is_none(),
        "desligado não grava sozinho"
    );
    assert!(app.nao_salvo());
    // Fechar agora pergunta; o desfazer continua valendo.
    assert!(app.guarda.fechar_pedido(app.nao_salvo()));
    app.responder_nao_salvo(Resposta::Cancelar);
    assert!(app.desfazer());
    assert!(app.refazer());
    // Ctrl+S grava.
    app.salvar();
    assert!(no_disco(&pasta).requisito(a).is_some());
    assert!(!app.nao_salvo());
    assert!(!app.guarda.fechar_pedido(app.nao_salvo()));

    // A escolha é do projeto: outro app, abrindo a mesma pasta, vem desligado.
    let mut outro = App::new(Some(dir.path().join("cfg").join("produto.json")));
    assert!(outro.abrir(&pasta));
    assert!(!outro.automatico);
    // Mudar, pedir para fechar e responder Salvar: grava e é para fechar.
    let b = outro
        .projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Cliente, "Barata");
    assert!(outro.guarda.fechar_pedido(outro.nao_salvo()));
    outro.responder_nao_salvo(Resposta::Salvar);
    assert!(no_disco(&pasta).requisito(b).is_some());
    assert!(!outro.guarda.perguntando());
    // Ligar de novo grava o que estiver esperando e volta a gravar sozinho.
    let c = outro
        .projeto
        .as_mut()
        .unwrap()
        .novo_requisito(TipoRequisito::Cliente, "Bonita");
    outro.definir_automatico(true);
    assert!(no_disco(&pasta).requisito(c).is_some());
    let mut terceiro = App::new(Some(dir.path().join("cfg").join("produto.json")));
    assert!(terceiro.abrir(&pasta));
    assert!(terceiro.automatico);
}

/// A tela das fases mostra o caminho do portão em quatro passos, com as datas recolhidas.
#[test]
fn fases_mostram_o_caminho_do_portao() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = novo_app(dir.path());
    let ctx = egui::Context::default();
    app.tela = Tela::Fases;
    textos(&mut app, &ctx);
    let v = textos(&mut app, &ctx);
    for chave in [
        "fas-passo_entregas",
        "fas-passo_checklist",
        "fas-passo_aprovadores",
        "fas-passo_decidir",
        "req-mais_detalhes",
        "rel-botao",
    ] {
        assert!(v.iter().any(|t| t == tx(chave)), "{chave}: {v:?}");
    }
    // As datas, trocar o modelo e excluir a fase ficam recolhidos em "Mais detalhes".
    for chave in ["fas-inicio", "fas-trocar_modelo", "fas-remover_fase"] {
        assert!(!v.iter().any(|t| t == tx(chave)), "{chave} à vista");
    }
    // Numa fase que ainda não começou, o portão diz que abre depois.
    app.fases.sel = Some(2);
    let v = textos(&mut app, &ctx);
    assert!(v.iter().any(|t| t == tx("fas-portao_futuro")), "{v:?}");
    assert!(!v.iter().any(|t| t == tx("fas-passo_decidir")));
}

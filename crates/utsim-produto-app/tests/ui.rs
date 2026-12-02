//! A janela sem tela: cada tela desenha nas cinco línguas com um projeto de exemplo, toda
//! chave pedida existe, o projeto é gravado sozinho e a abertura pinta. Com
//! `UTSIM_CAPTURAS=<pasta>` os PNG ficam lá para conferência.

use eframe::egui::{self, vec2};
use utsim_idiomas::Idioma;
use utsim_produto_app::texto::{TEXTOS, tx};
use utsim_produto_app::{App, Tela};
use utsim_produto_core::assinaturas::{self, Aprovacao, Papel};
use utsim_produto_core::diario::Compartilhado;
use utsim_produto_core::fases::{Aprovador, Decisao};
use utsim_produto_core::pasta;
use utsim_produto_core::simulacao::{self, Config};
use utsim_ui_tema::captura::{Captura, Imagem};

const TELAS: [Tela; 14] = [
    Tela::Requisitos,
    Tela::Rastreabilidade,
    Tela::Mudancas,
    Tela::Qfd,
    Tela::Fases,
    Tela::Estrutura,
    Tela::Variantes,
    Tela::Roteiros,
    Tela::Caracteristicas,
    Tela::Fmea,
    Tela::Simulacao,
    Tela::Diario,
    Tela::Inicio,
    Tela::Visao,
];

/// O projeto como está na pasta (a base mais o diário).
fn ler(pasta_p: &std::path::Path) -> utsim_produto_core::Projeto {
    Compartilhado::abrir(pasta_p).unwrap().1
}

fn agora_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

fn quadros(app: &mut App, ctx: &egui::Context, n: usize) {
    for _ in 0..n {
        let mut saida = ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui));
        saida.textures_delta.clear();
    }
}

/// O exemplo da bicicleta, um pedido de mudança e as seleções para as capturas.
fn preencher(app: &mut App) {
    let p = app.projeto.as_mut().unwrap();
    utsim_produto_app::exemplo::bicicleta(p);
    let t = p.requisitos[1].id;
    p.novo_pedido_mudanca("Mudar a massa", "Ana", "2026-11-13");
    p.mudancas[0].requisitos.push(t);
    app.requisitos.sel = Some(t);
    app.estrutura.sel = Some(p.itens[0].id);
}

#[test]
fn todas_as_telas_nas_cinco_linguas() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    let mut nomes = Vec::new();
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
        quadros(&mut app, &ctx, 2);
        app.config.autor = "Ana".into();
        let pasta_p = dir.path().join(format!("p_{}", i.codigo()));
        assert!(app.criar(&pasta_p, "Bicicleta"));
        preencher(&mut app);
        for t in TELAS {
            app.tela = t;
            quadros(&mut app, &ctx, 2);
        }
        // As fases padrão vêm na língua de agora.
        nomes.push(
            app.projeto.as_ref().unwrap().fases.fases[0]
                .objetivo
                .clone(),
        );
        app.gravar_se_mudou();
        let lido = ler(&pasta_p);
        assert_eq!(Some(&lido), app.projeto.as_ref());
    }
    utsim_idiomas::definir_nesta_thread(None);
    nomes.dedup();
    assert_eq!(nomes.len(), Idioma::TODOS.len(), "{nomes:?}");
    assert!(TEXTOS.faltas().is_empty(), "{:?}", TEXTOS.faltas());
}

#[test]
fn revisao_e_portao() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(Some(dir.path().join("cfg.json")));
    let pasta_p = dir.path().join("Bike");
    assert!(app.criar(&pasta_p, "Bike"));
    app.gravar_revisao();
    assert_eq!(app.projeto.as_ref().unwrap().revisao, 1);
    assert_eq!(pasta::revisoes(&pasta_p), vec![1]);
    let p = app.projeto.as_mut().unwrap();
    for c in &mut p.fases.fases[0].checklist {
        c.ok = true;
    }
    p.fases
        .decidir(Decisao::Seguir, "Ana", "2026-11-13", "")
        .unwrap();
    app.gravar_se_mudou();
    assert_eq!(ler(&pasta_p).fases.atual, 1);
    assert_eq!(ler(&pasta_p).revisao, 1);
    // Reabrir pelos recentes.
    let mut outro = App::new(Some(dir.path().join("cfg.json")));
    assert_eq!(outro.config.recentes.len(), 1);
    assert!(outro.abrir(&pasta_p));
    assert_eq!(outro.tela, Tela::Visao);
}

fn conferir(img: &Imagem, nome: &str) {
    let mut cores = std::collections::BTreeSet::new();
    for y in (0..img.height).step_by(7) {
        for x in (0..img.width).step_by(7) {
            cores.insert(img.pixel(x, y));
        }
    }
    assert!(cores.len() > 12, "{nome}: a tela quase não pintou nada");
    if let Some(d) = std::env::var_os("UTSIM_CAPTURAS") {
        let d = std::path::PathBuf::from(d);
        std::fs::create_dir_all(&d).unwrap();
        img.salvar_png(&d.join(format!("{nome}.png"))).unwrap();
    }
}

#[test]
fn capturas() {
    utsim_idiomas::definir_nesta_thread(Some(Idioma::PtBr));
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(Some(dir.path().join("cfg.json")));
    let ctx = egui::Context::default();
    utsim_ui_tema::install(&ctx);
    utsim_ui_tema::usar_cor_do_app(&ctx, utsim_produto_app::COR_APP);
    let mut cap = Captura::new(ctx, vec2(1440.0, 900.0));
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_abertura_primeira_vez");
    // O Início e as telas vazias, antes de haver qualquer coisa.
    for (t, nome) in [
        (Tela::Inicio, "produto_inicio"),
        (Tela::Roteiros, "produto_roteiros_vazio"),
        (Tela::Caracteristicas, "produto_caracteristicas_vazio"),
        (Tela::Simulacao, "produto_simulacao_vazio"),
    ] {
        app.tela = t;
        let img = cap.imagem(3, |ui| app.draw(ui));
        conferir(&img, nome);
    }
    // Cada ferramenta sozinha, num estudo com o exemplo (e os roteiros em branco).
    use utsim_produto_core::Ferramenta as F;
    for (f, nome) in [
        (F::Requisitos, "produto_estudo_requisitos"),
        (F::Qfd, "produto_estudo_qfd"),
        (F::Fases, "produto_estudo_fases"),
        (F::Estrutura, "produto_estudo_estrutura"),
        (F::Roteiros, "produto_estudo_roteiros"),
        (F::Simulacao, "produto_estudo_simulacao"),
        (F::Fmea, "produto_estudo_fmea"),
    ] {
        app.novo_estudo(f, true);
        let img = cap.imagem(3, |ui| app.draw(ui));
        conferir(&img, nome);
    }
    // A linha simulada aqui mesmo: o resultado na tela e os relatórios gravados.
    app.novo_estudo(F::Simulacao, true);
    {
        let p = app.projeto.as_mut().unwrap();
        let cfg = p.simulacao.clone().unwrap_or_default();
        p.resultado = Some(p.simular(&cfg).unwrap());
    }
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_simulacao_resultado");
    assert!(app.salvar_estudo_em(
        &utsim_produto_core::estudo::arquivo_em(dir.path(), "Linha"),
        "Bicicleta urbana"
    ));
    let h = app.relatorio_da_tela().expect("o relatório da simulação");
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_relatorio_gravado");
    if let Some(d) = std::env::var_os("UTSIM_CAPTURAS") {
        let d = std::path::PathBuf::from(d);
        std::fs::copy(&h, d.join("produto_relatorio_simulacao.html")).unwrap();
        std::fs::copy(
            h.with_extension("pdf"),
            d.join("produto_relatorio_simulacao.pdf"),
        )
        .unwrap();
        // E o da casa da qualidade, para conferir a matriz no papel.
        app.novo_estudo(F::Qfd, true);
        assert!(app.salvar_estudo_em(
            &utsim_produto_core::estudo::arquivo_em(dir.path(), "Casa"),
            "Bicicleta urbana"
        ));
        let h = app.relatorio_da_tela().expect("o relatório da casa");
        std::fs::copy(&h, d.join("produto_relatorio_casa.html")).unwrap();
        std::fs::copy(
            h.with_extension("pdf"),
            d.join("produto_relatorio_casa.pdf"),
        )
        .unwrap();
    }
    // Uma linha que não dá conta da chegada.
    app.novo_estudo(F::Simulacao, true);
    {
        let p = app.projeto.as_mut().unwrap();
        let cfg = utsim_produto_core::simulacao::Config {
            intervalo: 5.0,
            ..Default::default()
        };
        p.simulacao = Some(cfg.clone());
        p.resultado = Some(p.simular(&cfg).unwrap());
    }
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_simulacao_saturada");
    // A linha não serial: o exemplo da cadeira, antes e depois de simular, e os roteiros
    // com a estação em paralelo e os desvios.
    app.novo_estudo(F::Simulacao, false);
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_simulacao_vazio_exemplos");
    utsim_produto_app::exemplo::cadeira(app.projeto.as_mut().unwrap());
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_rede");
    {
        let p = app.projeto.as_mut().unwrap();
        let cfg = p.simulacao.clone().unwrap_or_default();
        p.resultado = Some(p.simular(&cfg).unwrap());
    }
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_rede_resultado");
    app.tela = Tela::Roteiros;
    app.roteiros.item = app.projeto.as_ref().unwrap().itens.get(1).map(|i| i.id);
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_rede_roteiros");
    app.roteiros.item = app.projeto.as_ref().unwrap().itens.first().map(|i| i.id);
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_rede_roteiros_desvio");
    // A montagem em paralelo: a cadeira com a junção, antes e depois de simular, e uma mesa
    // com uma submontagem (a base recebe quatro pés e uma travessa) e refugo com reposição.
    app.tela = Tela::Simulacao;
    {
        let p = app.projeto.as_mut().unwrap();
        let mut cfg = p.simulacao.clone().unwrap_or_default();
        cfg.juncao = true;
        p.simulacao = Some(cfg);
        p.resultado = None;
    }
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_juncao");
    {
        let p = app.projeto.as_mut().unwrap();
        let cfg = p.simulacao.clone().unwrap_or_default();
        p.resultado = Some(p.simular(&cfg).unwrap());
    }
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_juncao_resultado");
    app.novo_estudo(F::Simulacao, false);
    {
        use utsim_core::Dist;
        use utsim_produto_core::TipoItem;
        let p = app.projeto.as_mut().unwrap();
        p.nome = "Mesa".into();
        let mesa = p.novo_item("Mesa", TipoItem::Produto);
        let tampo = p.novo_item("Tampo", TipoItem::Peca);
        let base = p.novo_item("Base", TipoItem::Montagem);
        let pe = p.novo_item("Pé", TipoItem::Peca);
        let travessa = p.novo_item("Travessa", TipoItem::Peca);
        p.adicionar_componente(mesa, tampo, 1.0).unwrap();
        p.adicionar_componente(mesa, base, 1.0).unwrap();
        p.adicionar_componente(base, pe, 4.0).unwrap();
        p.adicionar_componente(base, travessa, 1.0).unwrap();
        p.nova_operacao(tampo, "Lixar", "Lixadeira", Dist::Const(6.0));
        p.nova_operacao(tampo, "Envernizar", "Cabine", Dist::Const(4.0));
        p.nova_operacao(pe, "Tornear", "Torno", Dist::Const(2.0));
        p.nova_operacao(travessa, "Cortar", "Serra", Dist::Const(3.0));
        let soldar = p.nova_operacao(base, "Soldar base", "Solda", Dist::Const(5.0));
        p.nova_operacao(base, "Pintar base", "Cabine", Dist::Const(3.0));
        p.nova_operacao(mesa, "Montar", "Montagem", Dist::Const(4.0));
        p.operacoes
            .iter_mut()
            .find(|o| o.id == soldar)
            .unwrap()
            .refugo = 0.1;
        let cfg = utsim_produto_core::simulacao::Config {
            intervalo: 14.0,
            juncao: true,
            ..Default::default()
        };
        p.simulacao = Some(cfg.clone());
        p.resultado = Some(p.simular(&cfg).unwrap());
    }
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_juncao_mesa");
    app.novo_estudo(F::Roteiros, false);
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_estudo_roteiros_em_branco");
    // A janela do nome de um estudo novo, aberta por um cartão do Início.
    app.novo_em_branco();
    app.tela = Tela::Inicio;
    app.perguntar_nome_do_estudo(F::Qfd, false);
    let img = cap.imagem(4, |ui| app.draw(ui));
    conferir(&img, "produto_estudo_nome");
    app.nome_estudo = None;
    app.novo_estudo(F::Roteiros, false);
    // A janela Salvar, depois de assentar (ela acerta o tamanho nos primeiros quadros).
    app.salvar();
    let img = cap.imagem(12, |ui| app.draw(ui));
    conferir(&img, "produto_estudo_salvar");
    app.novo = None;
    app.novo_em_branco();
    app.salvar();
    let img = cap.imagem(12, |ui| app.draw(ui));
    conferir(&img, "produto_salvar_projeto");
    app.novo = None;
    app.novo_em_branco();
    app.config.autor = "Ana".into();
    assert!(app.criar(&dir.path().join("Bicicleta"), "Bicicleta"));
    preencher(&mut app);
    // Estudos de capacidade que voltaram da Qualidade, e um esperando.
    let p = app.projeto.as_mut().unwrap();
    for (k, (cp, cpk)) in [(1.62, 1.41), (1.20, 1.08)].into_iter().enumerate() {
        if let Some(c) = p.caracteristicas.get_mut(k) {
            c.capacidade.push(utsim_produto_core::EstudoCapacidade {
                data: "2026-11-16".into(),
                cp: Some(cp),
                cpk: Some(cpk),
                ..Default::default()
            });
        }
    }
    if let Some(c) = p.caracteristicas.get(2) {
        let id = c.id;
        app.aguardando.push((
            utsim_troca::Pedido::novo("produto 0", utsim_troca::acao::EDITAR_NO),
            id,
        ));
    }
    for (t, nome) in [
        (Tela::Visao, "produto_visao"),
        (Tela::Requisitos, "produto_requisitos"),
        (Tela::Fases, "produto_fases"),
        (Tela::Estrutura, "produto_estrutura"),
        (Tela::Simulacao, "produto_simulacao"),
        (Tela::Qfd, "produto_qfd"),
        (Tela::Rastreabilidade, "produto_rastreabilidade"),
        (Tela::Roteiros, "produto_roteiros"),
        (Tela::Variantes, "produto_variantes"),
        (Tela::Caracteristicas, "produto_caracteristicas"),
        (Tela::Fmea, "produto_fmea"),
    ] {
        app.tela = t;
        let img = cap.imagem(3, |ui| app.draw(ui));
        conferir(&img, nome);
    }

    // As ferramentas conversando: a casa já nos requisitos, a fase com a evidência do
    // projeto e a janela de levar um estudo para um projeto.
    {
        let p = app.projeto.as_mut().unwrap();
        p.casa_para_requisitos();
        p.fases.fases[1].checklist[0].ok = true;
    }
    app.fases.sel = Some(1);
    app.tela = Tela::Fases;
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_fases_evidencia");
    app.fases.sel = None;
    app.requisitos.sel = app
        .projeto
        .as_ref()
        .unwrap()
        .requisitos
        .iter()
        .find(|r| r.especificacoes.iter().any(|e| e.caracteristica.is_none()))
        .map(|r| r.id);
    app.tela = Tela::Requisitos;
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_requisitos_caracteristica");
    app.tela = Tela::Rastreabilidade;
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_rastreabilidade_cpk");
    app.tela = Tela::Qfd;
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_qfd_requisitos");
    app.requisitos.sel = Some(app.projeto.as_ref().unwrap().requisitos[1].id);
    app.gravar_se_mudou();
    let projeto_aberto = app.pasta.clone().unwrap();
    app.novo_estudo(F::Qfd, true);
    app.levar = true;
    let img = cap.imagem(4, |ui| app.draw(ui));
    conferir(&img, "produto_estudo_levar");
    app.levar = false;
    assert!(app.abrir(&projeto_aberto));

    // Duas pessoas: o Beto grava no mesmo projeto pelo computador dele; a Ana vê chegar,
    // aprova a fase e assina.
    app.gravar_se_mudou();
    let pasta_b = dir.path().join("Bicicleta");
    let (mut beto, mut pb) = Compartilhado::abrir(&pasta_b).unwrap();
    pb.requisitos[0].texto.push_str(" Revisto pelo Beto.");
    pb.qfd.necessidades[0].peso = 4;
    let chave_beto = utsim_diario::Chave::de_semente([7; 32]);
    assert!(
        beto.gravar(&chave_beto, "Beto", &pb, agora_ms() + 1000)
            .unwrap()
    );
    app.ler_outros(None);
    let p = app.projeto.as_mut().unwrap();
    assert!(p.requisitos[0].texto.ends_with("Revisto pelo Beto."));
    p.fases.fases[0].aprovadores = vec![
        Aprovador {
            nome: "Ana".into(),
            aprovou: Some(true),
            data: "2026-11-16".into(),
        },
        Aprovador {
            nome: "Beto".into(),
            aprovou: Some(true),
            data: "2026-11-16".into(),
        },
        Aprovador {
            nome: "Carla".into(),
            aprovou: None,
            data: String::new(),
        },
    ];
    let f = &p.fases.fases[0];
    let mut a = Aprovacao {
        projeto: p.nome.clone(),
        fase: 0,
        nome_fase: f.nome.clone(),
        pessoa: "Ana".into(),
        papel: Papel::Aprovador { aprovou: true },
        data: "2026-11-16".into(),
        conteudo: assinaturas::resumo_fase(f),
    };
    app.gravar_se_mudou();
    app.assinar(&a);
    a.pessoa = "Beto".into();
    assinaturas::assinar(&pasta_b, &chave_beto, &a, agora_ms() + 2000).unwrap();
    app.ler_outros(None);
    assert_eq!(app.selos.len(), 2);
    app.fases.sel = Some(0);
    app.tela = Tela::Fases;
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_fases_assinadas");
    app.tela = Tela::Diario;
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_diario");

    // O modelo ligado fica para trás quando um roteiro muda.
    let ron = dir.path().join("bicicleta.ron");
    let p = app.projeto.as_mut().unwrap();
    simulacao::exportar(p, &Config::default(), &ron, Some(&pasta_b)).unwrap();
    p.modelo = Some(ron.display().to_string());
    p.modelo_resumo = Some(p.resumo_simulacao());
    assert!(!p.modelo_desatualizado());
    let c = &mut p.caracteristicas[0];
    c.lse = c.lse.map(|x| x + 0.5);
    assert!(p.modelo_desatualizado());
    app.tela = Tela::Simulacao;
    let img = cap.imagem(3, |ui| app.draw(ui));
    conferir(&img, "produto_simulacao_para_tras");

    assert!(!tx("app-requisitos").is_empty());
    utsim_idiomas::definir_nesta_thread(None);
}

#[test]
fn avisos_da_exportacao_nas_cinco_linguas() {
    use utsim_produto_core::simulacao::Mensagem;
    let mut vistos = Vec::new();
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        for &c in Mensagem::CHAVES {
            let m = Mensagem::nova(
                c,
                &[
                    ("fluxo", "Bici"),
                    ("recurso", "Solda"),
                    ("operacao", "Cortar"),
                    ("erro", "x"),
                    ("nome", "Folga"),
                    ("tipo", "Bici"),
                    ("item", "Roda"),
                    ("quantidade", "2.5"),
                    ("usada", "3"),
                    ("objeto", "Juntar Bici"),
                ],
            );
            let t = utsim_produto_app::texto::mensagem(&m);
            assert!(!t.contains("exp-") && !t.contains('$'), "{i:?} {c}: {t}");
            vistos.push(t);
        }
        for &c in Mensagem::REGRAS {
            let m = Mensagem::nova(c, &[("id", "7"), ("codigo", "PM-001"), ("n", "2")]);
            let t = utsim_produto_app::texto::regra(&m);
            assert!(!t.contains("err-") && !t.contains('$'), "{i:?} {c}: {t}");
        }
    }
    utsim_idiomas::definir_nesta_thread(None);
    // O português do núcleo (Display) também tem texto para cada chave.
    for &c in Mensagem::CHAVES {
        assert!(!Mensagem::nova(c, &[]).to_string().is_empty());
    }
    // Uma exportação sem produto dá o erro na língua escolhida.
    utsim_idiomas::definir_nesta_thread(Some(Idioma::TODOS[1]));
    let p = utsim_produto_core::Projeto::novo("Vazio", Default::default());
    let e = utsim_produto_app::texto::erro(&p.linha().unwrap_err());
    utsim_idiomas::definir_nesta_thread(None);
    assert!(vistos.contains(&e), "{e}");
}

#[test]
fn relatorio_do_portao() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    utsim_idiomas::definir_nesta_thread(Some(Idioma::PtBr));
    let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
    quadros(&mut app, &ctx, 2);
    app.config.autor = "Ana".into();
    let pasta_p = dir.path().join("p");
    assert!(app.criar(&pasta_p, "Bicicleta <leve>"));
    preencher(&mut app);
    {
        let f = &mut app.projeto.as_mut().unwrap().fases.fases[0];
        f.entregas.push(utsim_produto_core::fases::Entrega {
            nome: "Estudo de mercado".into(),
            feita: true,
            ..Default::default()
        });
        f.aprovadores.push(utsim_produto_core::fases::Aprovador {
            nome: "Beto".into(),
            aprovou: Some(true),
            data: "2026-11-17".into(),
        });
    }
    let h = app.relatorio_portao(0).expect("gravou");
    utsim_idiomas::definir_nesta_thread(None);
    assert!(h.starts_with(pasta_p.join("relatorios")), "{h:?}");
    let html = std::fs::read_to_string(&h).unwrap();
    assert!(html.contains("Estudo de mercado"));
    assert!(html.contains("Beto"));
    // O nome do projeto sai escapado.
    assert!(html.contains("Bicicleta &lt;leve&gt;"));
    assert!(!html.contains("rel-"), "chave sem texto");
    let pdf = std::fs::read(h.with_extension("pdf")).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    if let Some(d) = std::env::var_os("UTSIM_CAPTURAS") {
        let d = std::path::PathBuf::from(d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("produto_relatorio_portao.html"), &html).unwrap();
        std::fs::write(d.join("produto_relatorio_portao.pdf"), &pdf).unwrap();
    }
    assert!(app.mensagem.contains("relatorios"), "{}", app.mensagem);
    // Fase que não existe: nada é gravado.
    assert!(app.relatorio_portao(99).is_none());
}

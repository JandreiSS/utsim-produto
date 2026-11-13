//! A janela sem tela: cada tela desenha nas cinco línguas com um projeto de exemplo, toda
//! chave pedida existe, o projeto é gravado sozinho e a abertura pinta. Com
//! `UTSIM_CAPTURAS=<pasta>` os PNG ficam lá para conferência.

use eframe::egui::{self, vec2};
use utsim_core::Dist;
use utsim_idiomas::Idioma;
use utsim_produto_app::texto::{TEXTOS, tx};
use utsim_produto_app::{App, Tela};
use utsim_produto_core::fases::Decisao;
use utsim_produto_core::{TipoItem, TipoRequisito, pasta};
use utsim_ui_tema::captura::{Captura, Imagem};

const TELAS: [Tela; 11] = [
    Tela::Requisitos,
    Tela::Rastreabilidade,
    Tela::Mudancas,
    Tela::Qfd,
    Tela::Fases,
    Tela::Estrutura,
    Tela::Variantes,
    Tela::Roteiros,
    Tela::Caracteristicas,
    Tela::Simulacao,
    Tela::Inicio,
];

fn quadros(app: &mut App, ctx: &egui::Context, n: usize) {
    for _ in 0..n {
        let mut saida = ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui));
        saida.textures_delta.clear();
    }
}

/// Um projeto com requisitos, estrutura, variante, roteiro, característica e QFD.
fn preencher(app: &mut App) {
    let p = app.projeto.as_mut().unwrap();
    let r = p.novo_requisito(TipoRequisito::Cliente, "Leve");
    let t = p.novo_requisito(TipoRequisito::Tecnico, "Massa até 12 kg");
    p.definir_pai(t, Some(r)).unwrap();
    let pm = p.novo_pedido_mudanca("Mudar a massa", "Ana", "2026-11-13");
    p.mudancas[0].requisitos.push(t);
    let _ = pm;
    let bike = p.novo_item("Bicicleta", TipoItem::Produto);
    let quadro = p.novo_item("Quadro", TipoItem::Peca);
    p.adicionar_componente(bike, quadro, 1.0).unwrap();
    p.nova_variante("Aro 29", bike);
    let op = p.nova_operacao(quadro, "Soldar", "Solda", Dist::Const(5.0));
    let c = p.nova_caracteristica("comprimento", 500.0, Some(498.0), Some(502.0));
    p.caracteristicas[0].operacao = Some(op);
    let _ = c;
    p.qfd
        .necessidades
        .push(utsim_produto_core::qfd::Necessidade {
            texto: "Leve".into(),
            peso: 5,
            requisito: Some(r),
        });
    p.qfd.tecnicas.push(Default::default());
    app.requisitos.sel = Some(t);
    app.estrutura.sel = Some(bike);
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
        let lido = pasta::abrir(&pasta_p).unwrap();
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
    assert_eq!(pasta::abrir(&pasta_p).unwrap().fases.atual, 1);
    // Reabrir pelos recentes.
    let mut outro = App::new(Some(dir.path().join("cfg.json")));
    assert_eq!(outro.config.recentes.len(), 1);
    assert!(outro.abrir(&pasta_p));
    assert_eq!(outro.tela, Tela::Requisitos);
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
    app.config.autor = "Ana".into();
    assert!(app.criar(&dir.path().join("Bicicleta"), "Bicicleta"));
    preencher(&mut app);
    for (t, nome) in [
        (Tela::Requisitos, "produto_requisitos"),
        (Tela::Fases, "produto_fases"),
        (Tela::Estrutura, "produto_estrutura"),
        (Tela::Simulacao, "produto_simulacao"),
        (Tela::Qfd, "produto_qfd"),
        (Tela::Rastreabilidade, "produto_rastreabilidade"),
    ] {
        app.tela = t;
        let img = cap.imagem(3, |ui| app.draw(ui));
        conferir(&img, nome);
    }
    assert!(!tx("app-requisitos").is_empty());
    utsim_idiomas::definir_nesta_thread(None);
}

//! `utsim-produto`: abre a janela do UTSim Desenvolvimento de Produto.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

use eframe::egui;
use utsim_produto_app::{App, ICONE, TITULO};

fn main() -> ExitCode {
    // A primeira vez segue a língua do sistema; a guardada vale por cima (`App::new`).
    utsim_idiomas::definir(utsim_idiomas::Idioma::inicial());
    if let Some(a) = std::env::args().nth(1) {
        match a.as_str() {
            "--versao" | "--version" | "-V" => {
                println!("utsim-produto {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--ajuda" | "--help" | "-h" => {
                println!(
                    "utsim-produto\n  abre a janela do UTSim Desenvolvimento de Produto
  --utsim-abrir=<pasta do projeto | produto.json>   abre o projeto
  --utsim-abrir=<modelo.ron> --utsim-no=<nó>   abre o projeto de onde veio o modelo, no roteiro do nó
  --utsim-pedido=<id.utsim-pedido.json>   atende o pedido de outro app e responde ao fechar"
                );
                return ExitCode::SUCCESS;
            }
            _ => {}
        }
    }
    let chegada = utsim_produto_app::integracao::Chegada::de_args(std::env::args().skip(1));
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(TITULO)
        .with_inner_size([1180.0, 780.0])
        .with_min_inner_size([800.0, 520.0])
        .with_maximized(true);
    if let Some((w, h, rgba)) = utsim_ui_tema::familia::png_rgba(ICONE) {
        viewport = viewport.with_icon(std::sync::Arc::new(egui::IconData {
            rgba,
            width: w as u32,
            height: h as u32,
        }));
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let result = eframe::run_native(
        TITULO,
        options,
        Box::new(move |cc| {
            utsim_ui_tema::install(&cc.egui_ctx);
            utsim_ui_tema::usar_cor_do_app(&cc.egui_ctx, utsim_produto_app::COR_APP);
            let mut app = App::new(utsim_produto_app::config::arquivo_padrao());
            if !chegada.vazia() {
                app.atender(&chegada);
            }
            Ok(Box::new(app))
        }),
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro na janela: {e}");
            ExitCode::FAILURE
        }
    }
}

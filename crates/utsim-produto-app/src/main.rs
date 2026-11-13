//! `utsim-produto`: abre a janela do UTSim Desenvolvimento de Produto.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::ExitCode;

use eframe::egui;
use utsim_produto_app::{App, ICONE, TITULO};

fn main() -> ExitCode {
    // A primeira vez segue a língua do sistema; a guardada vale por cima (`App::new`).
    utsim_idiomas::definir(utsim_idiomas::Idioma::inicial());
    let mut abrir: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--versao" | "--version" | "-V" => {
                println!("utsim-produto {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--ajuda" | "--help" | "-h" => {
                println!(
                    "utsim-produto\n  abre a janela do UTSim Desenvolvimento de Produto
  --utsim-abrir=<pasta do projeto | produto.json>   abre o projeto"
                );
                return ExitCode::SUCCESS;
            }
            "--utsim-abrir" => abrir = args.next().map(PathBuf::from),
            _ => {
                if let Some(c) = a.strip_prefix("--utsim-abrir=") {
                    abrir = Some(PathBuf::from(c));
                } else if !a.starts_with("--") {
                    abrir = Some(PathBuf::from(a));
                }
            }
        }
    }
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
            if let Some(p) = abrir {
                let pasta = if p.is_file() {
                    p.parent().map(PathBuf::from).unwrap_or(p)
                } else {
                    p
                };
                app.abrir(&pasta);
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

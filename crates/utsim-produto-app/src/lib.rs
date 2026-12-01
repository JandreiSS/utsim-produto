//! UTSim Produto (`docs/plano_desenvolvimento_produto.md`): requisitos
//! com rastreabilidade e controle de mudança, fases com portões, estrutura do produto,
//! variantes, roteiros, características críticas, QFD e o modelo do UTSim gerado a partir
//! do produto. Janela nativa (eframe/egui).

pub mod app;
pub mod config;
pub mod exemplo;
pub mod ferramentas;
pub mod integracao;
pub mod relatorio;
pub mod relatorio_ferramenta;
pub mod telas;
pub mod texto;
pub mod visual;
pub mod widgets;

pub use app::{App, Tela};
use eframe::egui;

pub const TITULO: &str = "UTSim Produto";
/// A cor do app (a mesma do lançador).
pub const COR: &str = "#D9467A";
pub const COR_APP: egui::Color32 = egui::Color32::from_rgb(0xD9, 0x46, 0x7A);
/// O ícone do app (o mesmo do lançador).
pub const ICONE: &[u8] = include_bytes!("../../../assets/icone/familia/produto_256.png");

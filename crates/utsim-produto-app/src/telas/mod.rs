//! As telas do app.

pub mod diario;
pub mod estrutura;
pub mod fases;
pub mod fmea;
pub mod qfd;
pub mod requisitos;
pub mod roteiros;
pub mod simulacao;
pub mod visao;

/// O resultado de uma ação para a barra de estado: `Ok` informa, `Err` é erro.
pub type Msg = Option<Result<String, String>>;

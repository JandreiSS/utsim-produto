//! A pasta do projeto:
//!
//! ```text
//! <Projeto>/
//!   produto.json          o estado atual (um gravador por vez)
//!   revisoes/r0001.json   cada revisão gravada, que nunca muda
//! ```
//!
//! `produto.json` é gravado com [`utsim_pasta::write_replace`] e as revisões com
//! [`utsim_pasta::write_new`], seguras numa pasta sincronizada (decisão G6).

use std::path::{Path, PathBuf};

use crate::{Erro, Projeto};

pub const ARQUIVO: &str = "produto.json";
pub const REVISOES: &str = "revisoes";

/// Se a pasta tem um projeto de produto.
pub fn e_projeto(pasta: &Path) -> bool {
    pasta.join(ARQUIVO).is_file()
}

pub fn abrir(pasta: &Path) -> Result<Projeto, Erro> {
    let texto = utsim_pasta::read_text(&pasta.join(ARQUIVO))?;
    Projeto::de_json(&texto)
}

/// Cria a pasta e o projeto; recusa uma pasta que já tem um projeto.
pub fn criar(pasta: &Path, projeto: &Projeto) -> Result<(), Erro> {
    utsim_pasta::write_new(&pasta.join(ARQUIVO), projeto.para_json().as_bytes())?;
    Ok(())
}

pub fn gravar(pasta: &Path, projeto: &Projeto) -> Result<(), Erro> {
    utsim_pasta::write_replace(&pasta.join(ARQUIVO), projeto.para_json().as_bytes())?;
    Ok(())
}

/// O arquivo de uma revisão.
pub fn arquivo_revisao(pasta: &Path, n: u32) -> PathBuf {
    pasta.join(REVISOES).join(format!("r{n:04}.json"))
}

/// Grava uma revisão nova (a seguinte à maior que já existe) e o estado atual com ela.
/// Devolve o número.
pub fn gravar_revisao(pasta: &Path, projeto: &mut Projeto) -> Result<u32, Erro> {
    let n = escrever_revisao(pasta, projeto)?;
    gravar(pasta, projeto)?;
    Ok(n)
}

/// Só a cópia da revisão (o número novo fica em `projeto.revisao`); quem chama grava o
/// estado (com o diário, como uma gravação qualquer).
pub fn escrever_revisao(pasta: &Path, projeto: &mut Projeto) -> Result<u32, Erro> {
    let maior = revisoes(pasta)
        .last()
        .copied()
        .unwrap_or(0)
        .max(projeto.revisao);
    let n = maior + 1;
    let anterior = projeto.revisao;
    projeto.revisao = n;
    if let Err(e) =
        utsim_pasta::write_new(&arquivo_revisao(pasta, n), projeto.para_json().as_bytes())
    {
        projeto.revisao = anterior;
        return Err(e.into());
    }
    Ok(n)
}

/// Os números das revisões gravadas, em ordem.
pub fn revisoes(pasta: &Path) -> Vec<u32> {
    let mut v: Vec<u32> = utsim_pasta::json_files(&pasta.join(REVISOES))
        .iter()
        .filter_map(|p| p.file_stem()?.to_str()?.strip_prefix('r')?.parse().ok())
        .collect();
    v.sort_unstable();
    v
}

pub fn abrir_revisao(pasta: &Path, n: u32) -> Result<Projeto, Erro> {
    Projeto::de_json(&utsim_pasta::read_text(&arquivo_revisao(pasta, n))?)
}

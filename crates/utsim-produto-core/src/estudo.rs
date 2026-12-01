//! O estudo isolado: uma ferramenta só, num arquivo só.
//!
//! Quem quer só uma casa da qualidade (ou só os requisitos, ou só os roteiros) não precisa
//! de um projeto inteiro. O estudo é um [`Projeto`] com [`Projeto::ferramenta`] dizendo de
//! que ferramenta ele é, gravado num arquivo `<nome>.estudo.json`, sem pasta, sem diário e
//! sem revisões. O formato é o mesmo de `produto.json`, então um estudo pode virar um projeto
//! ou entrar num que já existe.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{Erro, Projeto};

/// O fim do nome do arquivo de um estudo.
pub const SUFIXO: &str = ".estudo.json";

/// Uma ferramenta que abre sozinha, num estudo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ferramenta {
    /// Os requisitos, a rastreabilidade e os pedidos de mudança.
    Requisitos,
    /// A casa da qualidade.
    Qfd,
    /// As fases e os portões.
    Fases,
    /// A estrutura do produto e as variantes.
    Estrutura,
    /// Os roteiros e as características críticas.
    Roteiros,
    /// A linha para a simulação: estrutura, roteiros e o modelo.
    Simulacao,
    /// A FMEA de projeto e de processo.
    Fmea,
}

impl Ferramenta {
    pub const TODAS: [Ferramenta; 7] = [
        Ferramenta::Requisitos,
        Ferramenta::Qfd,
        Ferramenta::Fases,
        Ferramenta::Estrutura,
        Ferramenta::Roteiros,
        Ferramenta::Simulacao,
        Ferramenta::Fmea,
    ];
}

/// Se o caminho tem o nome de um arquivo de estudo.
pub fn e_estudo(arquivo: &Path) -> bool {
    arquivo
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.to_lowercase().ends_with(SUFIXO))
}

/// O nome do estudo a partir do arquivo (sem o `.estudo.json`).
pub fn nome_do_arquivo(arquivo: &Path) -> String {
    let nome = arquivo
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let corte = nome.len().saturating_sub(SUFIXO.len());
    if e_estudo(arquivo) && nome.is_char_boundary(corte) {
        nome[..corte].to_string()
    } else {
        arquivo
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or(nome)
    }
}

/// O arquivo de um estudo com este nome nesta pasta (sem os caracteres que o Windows recusa).
pub fn arquivo_em(pasta: &Path, nome: &str) -> PathBuf {
    let limpo: String = nome
        .trim()
        .chars()
        .map(|c| if "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .collect();
    pasta.join(format!("{limpo}{SUFIXO}"))
}

/// Lê um estudo (ou um `produto.json` solto) de um arquivo.
pub fn abrir(arquivo: &Path) -> Result<Projeto, Erro> {
    Projeto::de_json(&utsim_pasta::read_text(arquivo)?)
}

/// Cria o arquivo do estudo; recusa um arquivo que já existe.
pub fn criar(arquivo: &Path, projeto: &Projeto) -> Result<(), Erro> {
    utsim_pasta::write_new(arquivo, projeto.para_json().as_bytes())?;
    Ok(())
}

/// Grava o estudo por cima do arquivo dele.
pub fn gravar(arquivo: &Path, projeto: &Projeto) -> Result<(), Erro> {
    utsim_pasta::write_replace(arquivo, projeto.para_json().as_bytes())?;
    Ok(())
}

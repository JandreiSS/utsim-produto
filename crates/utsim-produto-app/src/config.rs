//! A configuração do app na pasta do usuário: o nome de quem usa, os projetos recentes e a
//! língua.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub autor: String,
    #[serde(default)]
    pub recentes: Vec<String>,
    #[serde(default)]
    pub idioma: Option<String>,
    /// As pastas dos projetos com o salvamento automático desligado (o padrão é ligado).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sem_automatico: Vec<String>,
}

/// `%APPDATA%/UTSim/produto.json` (ou `~/.config/UTSim/produto.json`).
pub fn arquivo_padrao() -> Option<PathBuf> {
    utsim_pasta::config::arquivo("produto.json")
}

impl Config {
    pub fn ler(arquivo: Option<&Path>) -> Config {
        arquivo.map(utsim_pasta::config::ler).unwrap_or_default()
    }

    pub fn gravar(&self, arquivo: Option<&Path>) {
        if let Some(a) = arquivo {
            let _ = utsim_pasta::config::gravar(a, self);
        }
    }
}

/// A data de hoje (UTC), `AAAA-MM-DD`.
pub fn hoje() -> String {
    let dias = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400) as i64;
    data(dias)
}

/// Um instante (milissegundos desde 1970, UTC) como `AAAA-MM-DD HH:MM UTC`.
pub fn data_hora_utc(ms: i64) -> String {
    let s = ms.div_euclid(1000);
    let dias = s.div_euclid(86_400);
    let resto = s.rem_euclid(86_400);
    format!(
        "{} {:02}:{:02} UTC",
        data(dias),
        resto / 3600,
        (resto % 3600) / 60
    )
}

/// Dias desde 1970-01-01 para a data civil (algoritmo de Howard Hinnant).
fn data(dias: i64) -> String {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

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
}

/// `%APPDATA%/UTSim/produto.json` (ou `~/.config/UTSim/produto.json`).
pub fn arquivo_padrao() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("UTSim").join("produto.json"))
}

impl Config {
    pub fn ler(arquivo: Option<&Path>) -> Config {
        arquivo
            .and_then(|a| std::fs::read_to_string(a).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn gravar(&self, arquivo: Option<&Path>) {
        let Some(a) = arquivo else { return };
        if let Some(d) = a.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Ok(t) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(a, t);
        }
    }
}

/// A data de hoje (UTC), `AAAA-MM-DD`.
pub fn hoje() -> String {
    let dias = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400) as i64;
    // Dias desde 1970-01-01 para a data civil (algoritmo de Howard Hinnant).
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

//! A casa da qualidade (QFD): necessidades do cliente com peso × características técnicas,
//! a relação entre elas (0, 1, 3 ou 9) e a importância técnica que sai disso.

use serde::{Deserialize, Serialize};

/// Para onde a característica técnica deve ir.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sentido {
    Aumentar,
    #[default]
    Alvo,
    Diminuir,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Necessidade {
    pub texto: String,
    /// Peso de 1 a 5.
    pub peso: u8,
    /// O requisito do cliente ligado, se houver.
    #[serde(default)]
    pub requisito: Option<crate::Id>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CaracteristicaTecnica {
    pub nome: String,
    #[serde(default)]
    pub unidade: String,
    #[serde(default)]
    pub sentido: Sentido,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qfd {
    pub necessidades: Vec<Necessidade>,
    pub tecnicas: Vec<CaracteristicaTecnica>,
    /// `relacao[n][t]`: 0, 1, 3 ou 9.
    #[serde(default)]
    pub relacao: Vec<Vec<u8>>,
}

/// Os valores aceitos numa célula.
pub const FORCAS: [u8; 4] = [0, 1, 3, 9];

impl Qfd {
    /// Acerta o tamanho da matriz às listas (células novas valem 0).
    pub fn ajustar(&mut self) {
        let t = self.tecnicas.len();
        self.relacao.resize(self.necessidades.len(), Vec::new());
        for linha in &mut self.relacao {
            linha.resize(t, 0);
        }
    }

    pub fn relacao(&self, n: usize, t: usize) -> u8 {
        self.relacao
            .get(n)
            .and_then(|l| l.get(t))
            .copied()
            .unwrap_or(0)
    }

    /// A importância de cada característica técnica: soma de peso × relação.
    pub fn importancia(&self) -> Vec<f64> {
        (0..self.tecnicas.len())
            .map(|t| {
                self.necessidades
                    .iter()
                    .enumerate()
                    .map(|(n, nec)| f64::from(nec.peso) * f64::from(self.relacao(n, t)))
                    .sum()
            })
            .collect()
    }

    /// A importância em porcentagem do total.
    pub fn importancia_relativa(&self) -> Vec<f64> {
        let imp = self.importancia();
        let total: f64 = imp.iter().sum();
        imp.iter()
            .map(|x| if total > 0.0 { 100.0 * x / total } else { 0.0 })
            .collect()
    }

    /// Necessidades sem nenhuma relação forte ou média (só 0 ou 1): mal atendidas.
    pub fn necessidades_fracas(&self) -> Vec<usize> {
        (0..self.necessidades.len())
            .filter(|&n| (0..self.tecnicas.len()).all(|t| self.relacao(n, t) < 3))
            .collect()
    }
}

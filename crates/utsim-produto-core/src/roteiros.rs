//! Os roteiros (operações de cada item, com recurso, tempo de processo e setup) e as
//! características críticas (valor nominal, LIE, LSE), que vão para a Qualidade pelo nó do
//! modelo.

use serde::{Deserialize, Serialize};
use utsim_core::Dist;

use crate::{Id, Projeto};

/// Uma operação do roteiro de um item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Operacao {
    pub id: Id,
    /// O item que a operação faz.
    pub item: Id,
    /// A ordem no roteiro (10, 20, 30...).
    pub sequencia: u32,
    pub nome: String,
    /// O posto ou máquina: no modelo, um processador com esse nome.
    pub recurso: String,
    /// Quantos itens o recurso faz ao mesmo tempo.
    #[serde(default = "um")]
    pub capacidade: usize,
    /// O tempo de processo por unidade.
    pub tempo: Dist,
    #[serde(default)]
    pub setup: Option<Dist>,
    /// Tempos próprios de algumas variantes.
    #[serde(default)]
    pub tempos_variante: Vec<(Id, Dist)>,
}

fn um() -> usize {
    1
}

impl Operacao {
    /// O tempo numa variante (o próprio dela ou o geral).
    pub fn tempo_em(&self, variante: Option<Id>) -> &Dist {
        variante
            .and_then(|v| self.tempos_variante.iter().find(|(id, _)| *id == v))
            .map_or(&self.tempo, |(_, d)| d)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Classe {
    Critica,
    #[default]
    Maior,
    Menor,
}

impl Classe {
    pub const TODAS: [Classe; 3] = [Classe::Critica, Classe::Maior, Classe::Menor];
}

/// Uma característica do produto com limites de especificação.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Caracteristica {
    pub id: Id,
    /// O nome no modelo (rótulo dos itens): sem espaços é melhor (`diametro`).
    pub nome: String,
    pub nominal: f64,
    #[serde(default)]
    pub lie: Option<f64>,
    #[serde(default)]
    pub lse: Option<f64>,
    #[serde(default)]
    pub unidade: String,
    #[serde(default)]
    pub classe: Classe,
    #[serde(default)]
    pub item: Option<Id>,
    /// A operação onde a característica nasce (e é medida na simulação).
    #[serde(default)]
    pub operacao: Option<Id>,
    /// O desvio-padrão esperado do processo (0: um oitavo da tolerância, Cp 1,33).
    #[serde(default)]
    pub desvio: f64,
}

/// Um problema de preenchimento de uma característica.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problema {
    SemNome,
    /// LIE maior ou igual a LSE.
    LimitesInvertidos,
    /// O nominal fora dos limites.
    NominalFora,
}

impl Caracteristica {
    /// O desvio usado na simulação: o dado, ou a tolerância / 8 (Cp = 1,33).
    pub fn desvio_efetivo(&self) -> f64 {
        if self.desvio > 0.0 {
            return self.desvio;
        }
        match (self.lie, self.lse) {
            (Some(a), Some(b)) if b > a => (b - a) / 8.0,
            _ => 0.0,
        }
    }

    /// Os problemas de preenchimento (vazio: tudo certo).
    pub fn problemas(&self) -> Vec<Problema> {
        let mut p = Vec::new();
        if self.nome.trim().is_empty() {
            p.push(Problema::SemNome);
        }
        if let (Some(a), Some(b)) = (self.lie, self.lse)
            && a >= b
        {
            p.push(Problema::LimitesInvertidos);
        }
        if self.lie.is_some_and(|a| self.nominal < a) || self.lse.is_some_and(|b| self.nominal > b)
        {
            p.push(Problema::NominalFora);
        }
        p
    }
}

impl Projeto {
    /// O roteiro de um item, na ordem da sequência.
    pub fn roteiro(&self, item: Id) -> Vec<&Operacao> {
        let mut v: Vec<&Operacao> = self.operacoes.iter().filter(|o| o.item == item).collect();
        v.sort_by_key(|o| (o.sequencia, o.id));
        v
    }

    /// Uma operação nova no fim do roteiro do item.
    pub fn nova_operacao(&mut self, item: Id, nome: &str, recurso: &str, tempo: Dist) -> Id {
        let id = self.novo_id();
        let seq = self.roteiro(item).last().map_or(10, |o| o.sequencia + 10);
        self.operacoes.push(Operacao {
            id,
            item,
            sequencia: seq,
            nome: nome.to_string(),
            recurso: recurso.to_string(),
            capacidade: 1,
            tempo,
            setup: None,
            tempos_variante: Vec::new(),
        });
        id
    }

    /// Uma característica nova.
    pub fn nova_caracteristica(
        &mut self,
        nome: &str,
        nominal: f64,
        lie: Option<f64>,
        lse: Option<f64>,
    ) -> Id {
        let id = self.novo_id();
        self.caracteristicas.push(Caracteristica {
            id,
            nome: nome.to_string(),
            nominal,
            lie,
            lse,
            ..Default::default()
        });
        id
    }
}

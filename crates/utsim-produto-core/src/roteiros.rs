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
    /// Estações em paralelo: outros postos que fazem a mesma operação. A peça vai para o
    /// que estiver livre.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paralelas: Vec<Paralela>,
    /// A fração das peças (0 a 1) que volta depois desta operação, para refazer.
    #[serde(default, skip_serializing_if = "zero")]
    pub retrabalho: f64,
    /// Para onde o retrabalho volta: uma operação anterior do mesmo fluxo (`None`: refaz
    /// esta mesma).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volta_para: Option<Id>,
    /// A fração das peças (0 a 1) que sai da linha depois desta operação.
    #[serde(default, skip_serializing_if = "zero")]
    pub refugo: f64,
}

/// Uma estação em paralelo: outro recurso que faz a mesma operação, com o tempo dele.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Paralela {
    pub recurso: String,
    #[serde(default = "um")]
    pub capacidade: usize,
    pub tempo: Dist,
}

fn um() -> usize {
    1
}

fn zero(x: &f64) -> bool {
    *x == 0.0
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
    /// Os estudos de capacidade que voltaram do UTSim Qualidade, do mais antigo ao mais
    /// novo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capacidade: Vec<EstudoCapacidade>,
}

/// Um estudo de capacidade de uma característica, feito no UTSim Qualidade (com os dados
/// simulados do nó ou com medições) e devolvido na resposta do pedido.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EstudoCapacidade {
    /// `AAAA-MM-DD`.
    pub data: String,
    /// O título do estudo ou da aplicação na Qualidade.
    #[serde(default)]
    pub titulo: String,
    /// O nó (processador) do modelo, quando veio de um.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desvio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cp: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpk: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pp: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ppk: Option<f64>,
}

/// Como está um Cpk: a meta usual é 1,33.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NivelCpk {
    /// 1,33 ou mais.
    Capaz,
    /// De 1,00 a 1,33.
    Justo,
    /// Abaixo de 1,00.
    Incapaz,
}

impl EstudoCapacidade {
    pub fn nivel(&self) -> Option<NivelCpk> {
        let k = self.cpk?;
        Some(if k >= 1.33 {
            NivelCpk::Capaz
        } else if k >= 1.0 {
            NivelCpk::Justo
        } else {
            NivelCpk::Incapaz
        })
    }

    /// Se o estudo traz algum índice.
    pub fn tem_indice(&self) -> bool {
        self.cp.is_some() || self.cpk.is_some() || self.pp.is_some() || self.ppk.is_some()
    }
}

/// Um número como a Qualidade escreve nos indicadores (`1,45`, `1.234,5`, `0.98`, `—`).
pub fn numero(v: &serde_json::Value) -> Option<f64> {
    if let Some(x) = v.as_f64() {
        return x.is_finite().then_some(x);
    }
    let t = v.as_str()?.trim().trim_end_matches('%').trim();
    let t = if t.contains(',') {
        t.replace('.', "").replace(',', ".")
    } else {
        t.to_string()
    };
    t.parse::<f64>().ok().filter(|x| x.is_finite())
}

fn sem_acento(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Os estudos de capacidade de uma resposta da Qualidade (`resultado.dados`), com o título
/// de cada um. Aceita as duas formas:
///
/// - a do estudo (`aplicacoes[]` com `ferramenta`, `titulo` e `indicadores[]` de `nome`,
///   `valor` e `nota`): pega as aplicações de capacidade, ou qualquer uma que tenha Cp,
///   Cpk, Pp ou Ppk;
/// - uma lista direta (`caracteristicas[]` com `nome`, `n`, `media`, `desvio`, `cp`, `cpk`,
///   `pp`, `ppk`).
pub fn estudos_da_resposta(dados: &serde_json::Value, data: &str) -> Vec<EstudoCapacidade> {
    let mut v = Vec::new();
    let vazio = Vec::new();
    for a in dados
        .get("aplicacoes")
        .and_then(|a| a.as_array())
        .unwrap_or(&vazio)
    {
        let mut e = EstudoCapacidade {
            data: data.to_string(),
            titulo: a
                .get("titulo")
                .and_then(|t| t.as_str())
                .unwrap_or_default()
                .to_string(),
            ..Default::default()
        };
        for k in a
            .get("indicadores")
            .and_then(|i| i.as_array())
            .unwrap_or(&vazio)
        {
            let nome = sem_acento(k.get("nome").and_then(|n| n.as_str()).unwrap_or_default());
            let valor = k.get("valor").and_then(numero);
            match nome.as_str() {
                "cp" => e.cp = valor,
                "cpk" => e.cpk = valor,
                "pp" => e.pp = valor,
                "ppk" => e.ppk = valor,
                "n" => e.n = valor.map(|x| x.max(0.0) as u64),
                "media" => e.media = valor,
                "desvio" | "desvio-padrao" | "desvio padrao" => e.desvio = valor,
                _ => {}
            }
        }
        if e.tem_indice() {
            v.push(e);
        }
    }
    for c in dados
        .get("caracteristicas")
        .and_then(|a| a.as_array())
        .unwrap_or(&vazio)
    {
        let campo = |k: &str| c.get(k).and_then(numero);
        let e = EstudoCapacidade {
            data: c
                .get("data")
                .and_then(|d| d.as_str())
                .unwrap_or(data)
                .to_string(),
            titulo: c
                .get("nome")
                .and_then(|t| t.as_str())
                .unwrap_or_default()
                .to_string(),
            // `objeto` é o nó na resposta da Qualidade (`capacidade_simulada`).
            no: c
                .get("no")
                .or_else(|| c.get("objeto"))
                .and_then(|t| t.as_str())
                .map(str::to_string),
            n: campo("n").map(|x| x.max(0.0) as u64),
            media: campo("media"),
            desvio: campo("desvio"),
            cp: campo("cp"),
            cpk: campo("cpk"),
            pp: campo("pp"),
            ppk: campo("ppk"),
        };
        if e.tem_indice() {
            v.push(e);
        }
    }
    v
}

/// Guarda cada estudo da lista direta (`caracteristicas[]`, que traz todas as
/// características do modelo) na característica de mesmo nome. Devolve (nome, Cpk) de cada
/// uma que recebeu um estudo.
pub fn guardar_por_nome(
    p: &mut crate::Projeto,
    estudos: &[EstudoCapacidade],
) -> Vec<(String, Option<f64>)> {
    let mut v = Vec::new();
    for c in &mut p.caracteristicas {
        let n = sem_acento(&c.nome);
        if n.is_empty() {
            continue;
        }
        if let Some(e) = estudos.iter().rev().find(|e| sem_acento(&e.titulo) == n) {
            v.push((c.nome.clone(), e.cpk));
            c.capacidade.push(e.clone());
        }
    }
    v
}

/// O estudo da resposta que é desta característica: o que tem o nome dela no título, ou o
/// único (ou o último) quando nenhum tem.
pub fn estudo_da_caracteristica(
    estudos: &[EstudoCapacidade],
    nome: &str,
) -> Option<EstudoCapacidade> {
    let n = sem_acento(nome);
    estudos
        .iter()
        .rev()
        .find(|e| !n.is_empty() && sem_acento(&e.titulo).contains(&n))
        .or_else(|| estudos.last())
        .cloned()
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
    /// O estudo de capacidade mais recente.
    pub fn ultimo_estudo(&self) -> Option<&EstudoCapacidade> {
        self.capacidade.iter().rev().find(|e| e.tem_indice())
    }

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
            paralelas: Vec::new(),
            retrabalho: 0.0,
            volta_para: None,
            refugo: 0.0,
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

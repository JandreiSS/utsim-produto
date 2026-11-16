//! O domínio do UTSim Desenvolvimento de Produto (`docs/plano_desenvolvimento_produto.md`),
//! sem janela:
//!
//! - [`requisitos`]: requisitos com hierarquia, especificações, verificações, versões e
//!   pedidos de mudança; a rastreabilidade (o que falta especificar ou verificar).
//! - [`fases`]: o modelo de fases e portões (stage-gate): entregas, checklist,
//!   aprovadores, a decisão de cada portão e a linha do tempo.
//! - [`estrutura`]: os itens, a lista de materiais em vários níveis e as variantes.
//! - [`roteiros`]: as operações de cada item e as características críticas (LIE, LSE).
//! - [`qfd`]: a casa da qualidade (necessidades × características técnicas).
//! - [`simulacao`]: o modelo do UTSim gerado a partir do produto, ou os tempos e as
//!   características gravados num modelo que já existe.
//! - [`pasta`]: a pasta do projeto (`produto.json` e as revisões).
//!
//! As datas vêm de quem chama (texto `AAAA-MM-DD`); o crate nunca lê o relógio.

pub mod estrutura;
pub mod fases;
pub mod pasta;
pub mod qfd;
pub mod requisitos;
pub mod roteiros;
pub mod simulacao;

use serde::{Deserialize, Serialize};

pub use estrutura::{Componente, Item, TipoItem, Troca, Variante};
pub use fases::{Decisao, Fase, ModeloFases};
pub use qfd::Qfd;
pub use requisitos::{PedidoMudanca, Requisito, TipoRequisito};
pub use roteiros::{Caracteristica, Classe, Operacao};

/// Versão do formato de `produto.json`. Um arquivo de formato maior é recusado.
pub const FORMATO: u32 = 1;

/// O identificador de qualquer coisa do projeto (único no projeto, nunca reaproveitado).
pub type Id = u32;

/// Um projeto de produto: tudo o que o app edita.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Projeto {
    #[serde(default = "formato_um")]
    pub formato: u32,
    pub nome: String,
    #[serde(default)]
    pub descricao: String,
    /// A revisão gravada por último (0: nenhuma ainda).
    #[serde(default)]
    pub revisao: u32,
    #[serde(default)]
    pub requisitos: Vec<Requisito>,
    #[serde(default)]
    pub mudancas: Vec<PedidoMudanca>,
    #[serde(default)]
    pub fases: ModeloFases,
    #[serde(default)]
    pub itens: Vec<Item>,
    #[serde(default)]
    pub variantes: Vec<Variante>,
    #[serde(default)]
    pub operacoes: Vec<Operacao>,
    #[serde(default)]
    pub caracteristicas: Vec<Caracteristica>,
    #[serde(default)]
    pub qfd: Qfd,
    /// O último modelo do UTSim gerado ou atualizado a partir deste projeto (caminho
    /// absoluto), para abrir os nós na Qualidade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modelo: Option<String>,
    /// O próximo [`Id`] livre.
    #[serde(default = "um")]
    pub proximo_id: Id,
}

fn formato_um() -> u32 {
    1
}

fn um() -> Id {
    1
}

impl Projeto {
    /// Um projeto vazio com as fases dadas.
    pub fn novo(nome: &str, fases: ModeloFases) -> Projeto {
        Projeto {
            formato: FORMATO,
            nome: nome.to_string(),
            descricao: String::new(),
            revisao: 0,
            requisitos: Vec::new(),
            mudancas: Vec::new(),
            fases,
            itens: Vec::new(),
            variantes: Vec::new(),
            operacoes: Vec::new(),
            caracteristicas: Vec::new(),
            qfd: Qfd::default(),
            modelo: None,
            proximo_id: 1,
        }
    }

    /// Um [`Id`] novo.
    pub fn novo_id(&mut self) -> Id {
        // Depois de uma edição à mão, nunca devolve um id já em uso.
        let maior = self.maior_id();
        if self.proximo_id <= maior {
            self.proximo_id = maior + 1;
        }
        let id = self.proximo_id;
        self.proximo_id += 1;
        id
    }

    fn maior_id(&self) -> Id {
        let mut m = 0;
        for r in &self.requisitos {
            m = m.max(r.id);
            for e in &r.especificacoes {
                m = m.max(e.id);
            }
            for v in &r.verificacoes {
                m = m.max(v.id);
            }
        }
        m = self.mudancas.iter().map(|x| x.id).fold(m, Id::max);
        m = self.itens.iter().map(|x| x.id).fold(m, Id::max);
        m = self.variantes.iter().map(|x| x.id).fold(m, Id::max);
        m = self.operacoes.iter().map(|x| x.id).fold(m, Id::max);
        m = self.caracteristicas.iter().map(|x| x.id).fold(m, Id::max);
        m
    }

    pub fn item(&self, id: Id) -> Option<&Item> {
        self.itens.iter().find(|i| i.id == id)
    }

    pub fn item_mut(&mut self, id: Id) -> Option<&mut Item> {
        self.itens.iter_mut().find(|i| i.id == id)
    }

    pub fn requisito(&self, id: Id) -> Option<&Requisito> {
        self.requisitos.iter().find(|r| r.id == id)
    }

    pub fn requisito_mut(&mut self, id: Id) -> Option<&mut Requisito> {
        self.requisitos.iter_mut().find(|r| r.id == id)
    }

    pub fn operacao(&self, id: Id) -> Option<&Operacao> {
        self.operacoes.iter().find(|o| o.id == id)
    }

    pub fn variante(&self, id: Id) -> Option<&Variante> {
        self.variantes.iter().find(|v| v.id == id)
    }

    /// O item cujo roteiro passa pelo recurso (o processador de mesmo nome no modelo): o da
    /// primeira operação com esse recurso.
    pub fn item_do_recurso(&self, recurso: &str) -> Option<Id> {
        let r = recurso.trim();
        let mut ops: Vec<&Operacao> = self
            .operacoes
            .iter()
            .filter(|o| o.recurso.trim() == r)
            .collect();
        ops.sort_by_key(|o| (o.sequencia, o.id));
        ops.first().map(|o| o.item)
    }

    /// O nome de um item para mostrar (`código · nome`), ou `#id` se ele sumiu.
    pub fn nome_item(&self, id: Id) -> String {
        match self.item(id) {
            Some(i) if i.codigo.is_empty() => i.nome.clone(),
            Some(i) => format!("{} · {}", i.codigo, i.nome),
            None => format!("#{id}"),
        }
    }

    /// Lê de JSON, recusando um formato mais novo que este app.
    pub fn de_json(texto: &str) -> Result<Projeto, Erro> {
        let v: serde_json::Value = serde_json::from_str(texto).map_err(Erro::Json)?;
        let f = v.get("formato").and_then(|f| f.as_u64()).unwrap_or(1) as u32;
        if f > FORMATO {
            return Err(Erro::FormatoNovo(f));
        }
        serde_json::from_value(v).map_err(Erro::Json)
    }

    pub fn para_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("o projeto vira JSON")
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Erro {
    #[error(transparent)]
    Pasta(#[from] utsim_pasta::Error),
    #[error("JSON inválido: {0}")]
    Json(serde_json::Error),
    #[error("formato {0} é mais novo que este app (lê até {FORMATO}); atualize pelo launcher")]
    FormatoNovo(u32),
    #[error("{0}")]
    Modelo(String),
    #[error("{0}")]
    Regra(String),
}

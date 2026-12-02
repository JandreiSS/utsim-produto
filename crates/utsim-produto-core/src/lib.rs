//! O domínio do UTSim Produto (`docs/plano_desenvolvimento_produto.md`),
//! sem janela:
//!
//! - [`requisitos`]: requisitos com hierarquia, especificações, verificações, versões e
//!   pedidos de mudança; a rastreabilidade (o que falta especificar ou verificar).
//! - [`fases`]: o modelo de fases e portões (stage-gate): entregas, checklist,
//!   aprovadores, a decisão de cada portão e a linha do tempo.
//! - [`estrutura`]: os itens, a lista de materiais em vários níveis e as variantes.
//! - [`roteiros`]: as operações de cada item e as características críticas (LIE, LSE).
//! - [`qfd`]: a casa da qualidade (necessidades × características técnicas).
//! - [`fmea`]: a FMEA de projeto e de processo, com o NPR e a prioridade de ação.
//! - [`simulacao`]: o modelo do UTSim gerado a partir do produto, ou os tempos e as
//!   características gravados num modelo que já existe.
//! - [`corrida`]: o modelo rodado aqui mesmo, com o motor do simulador, e o resultado.
//! - [`pasta`]: a pasta do projeto (`produto.json` e as revisões).
//! - [`estudo`]: o estudo isolado de uma ferramenta, num arquivo só.
//! - [`juntar`]: o estudo que entra num projeto, com ids e códigos novos.
//! - [`ligacoes`]: as ferramentas conversando (a casa que leva aos requisitos, a
//!   especificação que cria a característica crítica).
//! - [`evidencia`]: o que o projeto diz sobre um item do checklist de um portão.
//! - [`diario`]: o diário de operações, para várias pessoas editarem o mesmo projeto.
//! - [`assinaturas`]: as aprovações e decisões dos portões seladas com a chave de quem
//!   decidiu.
//!
//! As datas vêm de quem chama (texto `AAAA-MM-DD`); o crate nunca lê o relógio.

pub mod assinaturas;
pub mod corrida;
pub mod diario;
pub mod estrutura;
pub mod estudo;
pub mod evidencia;
pub mod fases;
pub mod fmea;
pub mod juntar;
pub mod ligacoes;
pub mod pasta;
pub mod qfd;
pub mod requisitos;
pub mod roteiros;
pub mod simulacao;

use serde::{Deserialize, Serialize};

pub use estrutura::{Componente, Item, TipoItem, Troca, Variante};
pub use estudo::Ferramenta;
pub use fases::{Decisao, Fase, ModeloFases};
pub use fmea::{LinhaFmea, TipoFmea};
pub use qfd::Qfd;
pub use requisitos::{PedidoMudanca, Requisito, TipoRequisito};
pub use roteiros::{Caracteristica, Classe, EstudoCapacidade, Operacao, Paralela};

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
    /// Num estudo isolado, a ferramenta dele (`None`: um projeto, com todas).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ferramenta: Option<Ferramenta>,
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
    /// As linhas da FMEA, de projeto e de processo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fmea: Vec<LinhaFmea>,
    /// Os parâmetros da corrida e onde gerar o modelo (a tela da simulação), quando alguém
    /// mexeu neles; `None`: os padrões.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulacao: Option<simulacao::Config>,
    /// O resultado da última simulação feita no app (a média das replicações).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resultado: Option<corrida::Resultado>,
    /// O último modelo do UTSim gerado ou atualizado a partir deste projeto (caminho
    /// absoluto), para abrir os nós na Qualidade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modelo: Option<String>,
    /// O resumo (SHA-256) do que vai para a simulação quando o modelo foi gerado ou
    /// atualizado por último: mudou, o modelo está para trás.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modelo_resumo: Option<String>,
    /// O próximo [`Id`] livre.
    #[serde(default = "um")]
    pub proximo_id: Id,
    /// Ids sorteados em vez de seguidos: com o diário, duas pessoas criando ao mesmo tempo
    /// nunca pegam o mesmo id.
    #[serde(skip)]
    pub ids_soltos: bool,
}

fn formato_um() -> u32 {
    1
}

fn um() -> Id {
    1
}

/// Um número sorteado (a semente aleatória de cada `RandomState`, sem relógio).
fn sorteio() -> Id {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u8(0);
    h.finish() as Id
}

impl Projeto {
    /// Um projeto vazio com as fases dadas.
    pub fn novo(nome: &str, fases: ModeloFases) -> Projeto {
        Projeto {
            formato: FORMATO,
            nome: nome.to_string(),
            descricao: String::new(),
            ferramenta: None,
            revisao: 0,
            requisitos: Vec::new(),
            mudancas: Vec::new(),
            fases,
            itens: Vec::new(),
            variantes: Vec::new(),
            operacoes: Vec::new(),
            caracteristicas: Vec::new(),
            qfd: Qfd::default(),
            fmea: Vec::new(),
            simulacao: None,
            resultado: None,
            modelo: None,
            modelo_resumo: None,
            proximo_id: 1,
            ids_soltos: false,
        }
    }

    /// Um estudo vazio de uma ferramenta só (as fases só entram no estudo de fases).
    pub fn estudo(ferramenta: Ferramenta, fases: ModeloFases) -> Projeto {
        let fases = if ferramenta == Ferramenta::Fases {
            fases
        } else {
            ModeloFases::default()
        };
        let mut p = Projeto::novo("", fases);
        p.ferramenta = Some(ferramenta);
        p
    }

    /// Um [`Id`] novo.
    pub fn novo_id(&mut self) -> Id {
        if self.ids_soltos {
            let usados = self.ids_em_uso();
            loop {
                let id = sorteio();
                if id >= 1_000 && !usados.contains(&id) {
                    return id;
                }
            }
        }
        // Depois de uma edição à mão, nunca devolve um id já em uso.
        let maior = self.maior_id();
        if self.proximo_id <= maior {
            self.proximo_id = maior + 1;
        }
        let id = self.proximo_id;
        self.proximo_id += 1;
        id
    }

    fn ids_em_uso(&self) -> std::collections::HashSet<Id> {
        let mut v = std::collections::HashSet::new();
        for r in &self.requisitos {
            v.insert(r.id);
            v.extend(r.especificacoes.iter().map(|e| e.id));
            v.extend(r.verificacoes.iter().map(|e| e.id));
        }
        v.extend(self.mudancas.iter().map(|x| x.id));
        v.extend(self.itens.iter().map(|x| x.id));
        v.extend(self.variantes.iter().map(|x| x.id));
        v.extend(self.operacoes.iter().map(|x| x.id));
        v.extend(self.caracteristicas.iter().map(|x| x.id));
        v.extend(self.fmea.iter().map(|x| x.id));
        v
    }

    fn maior_id(&self) -> Id {
        self.ids_em_uso().into_iter().max().unwrap_or(0)
    }

    /// O resumo do que vai para a simulação (itens, variantes, operações, características).
    pub fn resumo_simulacao(&self) -> String {
        let mut v = serde_json::json!([
            self.itens,
            self.variantes,
            self.operacoes,
            self.caracteristicas
                .iter()
                .map(|c| (c.id, &c.nome, c.nominal, c.lie, c.lse, c.operacao, c.desvio))
                .collect::<Vec<_>>(),
        ]);
        // A montagem em paralelo muda o modelo gerado. Só entra na conta quando ligada: o
        // resumo de um modelo antigo continua igual.
        if self.montagem_em_paralelo()
            && let Some(lista) = v.as_array_mut()
        {
            lista.push(serde_json::json!("juncao"));
        }
        utsim_diario::sha256_hex(v.to_string().as_bytes())
    }

    /// Se o modelo ligado ficou para trás (os roteiros mudaram depois de gerado).
    pub fn modelo_desatualizado(&self) -> bool {
        self.modelo.is_some()
            && self
                .modelo_resumo
                .as_ref()
                .is_some_and(|r| *r != self.resumo_simulacao())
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
    /// Um erro da exportação para a simulação, com a chave do texto.
    #[error("{0}")]
    Exportacao(crate::simulacao::Mensagem),
    /// Uma regra do projeto que recusou a mudança, com a chave do texto (`err-<chave>` em
    /// `produto.ftl`), para o app mostrar na língua de quem usa.
    #[error("{0}")]
    Aviso(crate::simulacao::Mensagem),
}

/// Uma regra recusando a mudança: a chave de [`simulacao::Mensagem::REGRAS`] e os valores.
pub(crate) fn regra(chave: &'static str, args: &[(&'static str, &str)]) -> Erro {
    Erro::Aviso(crate::simulacao::Mensagem::nova(chave, args))
}

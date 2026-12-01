//! A estrutura do produto: itens, a lista de materiais em vários níveis (quantidade e
//! unidade) e as variantes (itens trocados ou incluídos, e a participação na demanda).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Erro, Id, Projeto};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoItem {
    Produto,
    Montagem,
    #[default]
    Peca,
    MateriaPrima,
    Comprado,
}

impl TipoItem {
    pub const TODOS: [TipoItem; 5] = [
        TipoItem::Produto,
        TipoItem::Montagem,
        TipoItem::Peca,
        TipoItem::MateriaPrima,
        TipoItem::Comprado,
    ];
}

/// Uma linha da lista de materiais: `quantidade` do item por unidade do pai.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Componente {
    pub item: Id,
    pub quantidade: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: Id,
    #[serde(default)]
    pub codigo: String,
    pub nome: String,
    #[serde(default)]
    pub tipo: TipoItem,
    /// A unidade de medida (`un`, `kg`, `m`).
    #[serde(default = "unidade_padrao")]
    pub unidade: String,
    /// A cor no 3D, `#rrggbb` (para os produtos e variantes).
    #[serde(default)]
    pub cor: Option<String>,
    #[serde(default)]
    pub componentes: Vec<Componente>,
}

fn unidade_padrao() -> String {
    "un".into()
}

/// Troca um componente por outro numa variante (`para: None` tira o componente).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Troca {
    pub de: Id,
    #[serde(default)]
    pub para: Option<Id>,
}

/// Uma variante do produto: o mesmo produto base com opções.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Variante {
    pub id: Id,
    pub nome: String,
    /// O produto base.
    pub produto: Id,
    /// Participação na demanda (pesos; não precisam somar 1).
    #[serde(default = "um")]
    pub demanda: f64,
    #[serde(default)]
    pub trocas: Vec<Troca>,
    /// Componentes a mais, direto no produto base.
    #[serde(default)]
    pub extras: Vec<Componente>,
    #[serde(default)]
    pub cor: Option<String>,
}

fn um() -> f64 {
    1.0
}

/// Uma linha da explosão da lista de materiais.
#[derive(Clone, Debug, PartialEq)]
pub struct LinhaExplosao {
    /// 0 é o produto.
    pub nivel: usize,
    pub item: Id,
    /// Quantidade por unidade do produto.
    pub quantidade: f64,
}

impl Projeto {
    /// Um item novo.
    pub fn novo_item(&mut self, nome: &str, tipo: TipoItem) -> Id {
        let id = self.novo_id();
        // O número seguinte ao maior em uso: depois de excluir um item, o código não repete.
        let codigo =
            crate::requisitos::proximo_codigo("IT", self.itens.iter().map(|i| i.codigo.as_str()));
        self.itens.push(Item {
            id,
            codigo,
            nome: nome.to_string(),
            tipo,
            unidade: unidade_padrao(),
            cor: None,
            componentes: Vec::new(),
        });
        id
    }

    /// Se `filho` aparece em algum lugar abaixo de `pai` (ou é ele).
    pub fn contem(&self, pai: Id, filho: Id) -> bool {
        let mut pilha = vec![pai];
        let mut vistos = std::collections::BTreeSet::new();
        while let Some(a) = pilha.pop() {
            if a == filho {
                return true;
            }
            if !vistos.insert(a) {
                continue;
            }
            if let Some(i) = self.item(a) {
                pilha.extend(i.componentes.iter().map(|c| c.item));
            }
        }
        false
    }

    /// Põe `filho` na lista de materiais de `pai`, recusando um ciclo e quantidades
    /// inválidas. Um componente que já estava tem a quantidade somada.
    pub fn adicionar_componente(
        &mut self,
        pai: Id,
        filho: Id,
        quantidade: f64,
    ) -> Result<(), Erro> {
        if !(quantidade.is_finite() && quantidade > 0.0) {
            return Err(crate::regra("quantidade_zero", &[]));
        }
        if self.item(filho).is_none() {
            return Err(crate::regra(
                "item_nao_existe",
                &[("id", &filho.to_string())],
            ));
        }
        if self.contem(filho, pai) {
            return Err(crate::regra("item_ciclo", &[]));
        }
        let p = self
            .item_mut(pai)
            .ok_or_else(|| crate::regra("item_nao_existe", &[("id", &pai.to_string())]))?;
        match p.componentes.iter_mut().find(|c| c.item == filho) {
            Some(c) => c.quantidade += quantidade,
            None => p.componentes.push(Componente {
                item: filho,
                quantidade,
            }),
        }
        Ok(())
    }

    /// Leva o componente `item` de `de` para `para`, com a mesma quantidade (arrastar e
    /// soltar na árvore). Nada muda se o destino faria um ciclo.
    pub fn mover_componente(&mut self, de: Id, para: Id, item: Id) -> Result<(), Erro> {
        if de == para {
            return Ok(());
        }
        let qtd = self
            .item(de)
            .and_then(|i| i.componentes.iter().find(|c| c.item == item))
            .map(|c| c.quantidade)
            .ok_or_else(|| crate::regra("componente_fora", &[]))?;
        self.adicionar_componente(para, item, qtd)?;
        if let Some(i) = self.item_mut(de) {
            i.componentes.retain(|c| c.item != item);
        }
        Ok(())
    }

    /// Tira um item e todas as referências a ele (listas, variantes, operações).
    pub fn remover_item(&mut self, id: Id) {
        self.itens.retain(|i| i.id != id);
        for i in &mut self.itens {
            i.componentes.retain(|c| c.item != id);
        }
        self.variantes.retain(|v| v.produto != id);
        for v in &mut self.variantes {
            v.trocas.retain(|t| t.de != id);
            for t in &mut v.trocas {
                if t.para == Some(id) {
                    t.para = None;
                }
            }
            v.extras.retain(|c| c.item != id);
        }
        let ops: Vec<Id> = self
            .operacoes
            .iter()
            .filter(|o| o.item == id)
            .map(|o| o.id)
            .collect();
        self.operacoes.retain(|o| o.item != id);
        for o in &mut self.operacoes {
            if o.volta_para.is_some_and(|v| ops.contains(&v)) {
                o.volta_para = None;
            }
        }
        for r in &mut self.requisitos {
            for e in &mut r.especificacoes {
                if e.item == Some(id) {
                    e.item = None;
                }
            }
        }
        for c in &mut self.caracteristicas {
            if c.item == Some(id) {
                c.item = None;
            }
            if c.operacao.is_some_and(|o| ops.contains(&o)) {
                c.operacao = None;
            }
        }
        // As linhas da FMEA ficam, com a função por extenso, sem a ligação.
        for l in &mut self.fmea {
            if l.item == Some(id) {
                l.item = None;
            }
            if l.operacao.is_some_and(|o| ops.contains(&o)) {
                l.operacao = None;
            }
        }
    }

    /// Tira uma variante e os tempos das operações para ela.
    pub fn remover_variante(&mut self, id: Id) {
        self.variantes.retain(|v| v.id != id);
        for o in &mut self.operacoes {
            o.tempos_variante.retain(|(v, _)| *v != id);
        }
    }

    /// Tira uma operação do roteiro; as características dela ficam sem operação.
    pub fn remover_operacao(&mut self, id: Id) {
        self.operacoes.retain(|o| o.id != id);
        // O retrabalho que voltava para ela passa a refazer a própria operação.
        for o in &mut self.operacoes {
            if o.volta_para == Some(id) {
                o.volta_para = None;
            }
        }
        for c in &mut self.caracteristicas {
            if c.operacao == Some(id) {
                c.operacao = None;
            }
        }
        for l in &mut self.fmea {
            if l.operacao == Some(id) {
                l.operacao = None;
            }
        }
    }

    /// Tira uma característica; as especificações ligadas a ela ficam sem característica.
    pub fn remover_caracteristica(&mut self, id: Id) {
        self.caracteristicas.retain(|c| c.id != id);
        for r in &mut self.requisitos {
            for e in &mut r.especificacoes {
                if e.caracteristica == Some(id) {
                    e.caracteristica = None;
                }
            }
        }
        for l in &mut self.fmea {
            if l.caracteristica == Some(id) {
                l.caracteristica = None;
            }
        }
    }

    /// Os componentes de um item numa variante (trocas aplicadas; extras só no produto).
    pub fn componentes_em(&self, item: Id, variante: Option<&Variante>) -> Vec<Componente> {
        let Some(i) = self.item(item) else {
            return Vec::new();
        };
        let mut lista: Vec<Componente> = Vec::new();
        for c in &i.componentes {
            let troca = variante.and_then(|v| v.trocas.iter().find(|t| t.de == c.item));
            match troca {
                Some(Troca { para: Some(p), .. }) => lista.push(Componente {
                    item: *p,
                    quantidade: c.quantidade,
                }),
                Some(Troca { para: None, .. }) => {}
                None => lista.push(c.clone()),
            }
        }
        if let Some(v) = variante
            && v.produto == item
        {
            lista.extend(v.extras.iter().cloned());
        }
        lista
    }

    /// A explosão do produto (ou da variante), em profundidade: cada linha com o nível e a
    /// quantidade por unidade do produto.
    pub fn explodir(&self, produto: Id, variante: Option<&Variante>) -> Vec<LinhaExplosao> {
        let mut saida = Vec::new();
        self.explodir_em(produto, 1.0, 0, variante, &mut saida);
        saida
    }

    fn explodir_em(
        &self,
        item: Id,
        qtd: f64,
        nivel: usize,
        variante: Option<&Variante>,
        saida: &mut Vec<LinhaExplosao>,
    ) {
        // Proteção contra um ciclo feito à mão no arquivo.
        if nivel > 64 {
            return;
        }
        saida.push(LinhaExplosao {
            nivel,
            item,
            quantidade: qtd,
        });
        for c in self.componentes_em(item, variante) {
            self.explodir_em(c.item, qtd * c.quantidade, nivel + 1, variante, saida);
        }
    }

    /// As quantidades totais de cada item por unidade do produto (somando os níveis).
    pub fn totais(&self, produto: Id, variante: Option<&Variante>) -> BTreeMap<Id, f64> {
        let mut t = BTreeMap::new();
        for l in self.explodir(produto, variante) {
            *t.entry(l.item).or_insert(0.0) += l.quantidade;
        }
        t
    }

    /// Uma variante nova do produto.
    pub fn nova_variante(&mut self, nome: &str, produto: Id) -> Id {
        let id = self.novo_id();
        self.variantes.push(Variante {
            id,
            nome: nome.to_string(),
            produto,
            demanda: 1.0,
            ..Default::default()
        });
        id
    }
}

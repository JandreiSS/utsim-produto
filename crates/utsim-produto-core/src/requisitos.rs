//! Requisitos: captura, hierarquia, especificações, verificações, versões e pedidos de
//! mudança, e a rastreabilidade requisito → especificação → verificação.

use serde::{Deserialize, Serialize};

use crate::{Erro, Id, Projeto};

/// De onde vem o requisito.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoRequisito {
    #[default]
    Cliente,
    Tecnico,
    Regulatorio,
    Seguranca,
    Qualidade,
}

impl TipoRequisito {
    pub const TODOS: [TipoRequisito; 5] = [
        TipoRequisito::Cliente,
        TipoRequisito::Tecnico,
        TipoRequisito::Regulatorio,
        TipoRequisito::Seguranca,
        TipoRequisito::Qualidade,
    ];

    /// O começo do código (`RC-001`).
    pub fn prefixo(self) -> &'static str {
        match self {
            TipoRequisito::Cliente => "RC",
            TipoRequisito::Tecnico => "RT",
            TipoRequisito::Regulatorio => "RR",
            TipoRequisito::Seguranca => "RS",
            TipoRequisito::Qualidade => "RQ",
        }
    }
}

/// Prioridade MoSCoW.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Prioridade {
    Deve,
    #[default]
    Deveria,
    Poderia,
    NaoAgora,
}

impl Prioridade {
    pub const TODAS: [Prioridade; 4] = [
        Prioridade::Deve,
        Prioridade::Deveria,
        Prioridade::Poderia,
        Prioridade::NaoAgora,
    ];
}

/// O ciclo de vida de um requisito.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoRequisito {
    #[default]
    Rascunho,
    Proposto,
    Aprovado,
    Implementado,
    Verificado,
    Rejeitado,
}

impl EstadoRequisito {
    pub const TODOS: [EstadoRequisito; 6] = [
        EstadoRequisito::Rascunho,
        EstadoRequisito::Proposto,
        EstadoRequisito::Aprovado,
        EstadoRequisito::Implementado,
        EstadoRequisito::Verificado,
        EstadoRequisito::Rejeitado,
    ];

    /// Já aprovado: mudar o texto pede um pedido de mudança.
    pub fn congelado(self) -> bool {
        matches!(
            self,
            EstadoRequisito::Aprovado | EstadoRequisito::Implementado | EstadoRequisito::Verificado
        )
    }
}

/// Como mostrar que a especificação foi atendida.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetodoVerificacao {
    #[default]
    Teste,
    Inspecao,
    Analise,
    Demonstracao,
}

impl MetodoVerificacao {
    pub const TODOS: [MetodoVerificacao; 4] = [
        MetodoVerificacao::Teste,
        MetodoVerificacao::Inspecao,
        MetodoVerificacao::Analise,
        MetodoVerificacao::Demonstracao,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resultado {
    #[default]
    Pendente,
    Passou,
    Falhou,
}

impl Resultado {
    pub const TODOS: [Resultado; 3] = [Resultado::Pendente, Resultado::Passou, Resultado::Falhou];
}

/// O que o requisito vira em número: valor-alvo e limites, ligados a um item ou a uma
/// característica do produto.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Especificacao {
    pub id: Id,
    pub descricao: String,
    #[serde(default)]
    pub alvo: Option<f64>,
    #[serde(default)]
    pub lie: Option<f64>,
    #[serde(default)]
    pub lse: Option<f64>,
    #[serde(default)]
    pub unidade: String,
    #[serde(default)]
    pub item: Option<Id>,
    #[serde(default)]
    pub caracteristica: Option<Id>,
}

/// Um teste, inspeção, análise ou demonstração de um requisito.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Verificacao {
    pub id: Id,
    /// A especificação verificada (`None`: o requisito como um todo).
    #[serde(default)]
    pub especificacao: Option<Id>,
    #[serde(default)]
    pub metodo: MetodoVerificacao,
    pub descricao: String,
    #[serde(default)]
    pub resultado: Resultado,
    #[serde(default)]
    pub data: String,
    #[serde(default)]
    pub responsavel: String,
}

/// Uma linha do histórico de um requisito.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mudanca {
    pub versao: u32,
    pub data: String,
    pub autor: String,
    pub resumo: String,
    /// O pedido de mudança que autorizou, se houve.
    #[serde(default)]
    pub pedido: Option<Id>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Requisito {
    pub id: Id,
    /// `RC-001`, único no projeto.
    pub codigo: String,
    #[serde(default)]
    pub tipo: TipoRequisito,
    pub titulo: String,
    #[serde(default)]
    pub texto: String,
    /// Quem pediu (cliente, norma, área).
    #[serde(default)]
    pub fonte: String,
    /// O requisito de cima na hierarquia.
    #[serde(default)]
    pub pai: Option<Id>,
    #[serde(default)]
    pub prioridade: Prioridade,
    #[serde(default)]
    pub estado: EstadoRequisito,
    #[serde(default)]
    pub criterio_aceitacao: String,
    #[serde(default = "versao_um")]
    pub versao: u32,
    #[serde(default)]
    pub especificacoes: Vec<Especificacao>,
    #[serde(default)]
    pub verificacoes: Vec<Verificacao>,
    #[serde(default)]
    pub historico: Vec<Mudanca>,
}

fn versao_um() -> u32 {
    1
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoPedido {
    #[default]
    Aberto,
    Aprovado,
    Rejeitado,
}

/// Um pedido de mudança: muda requisitos já aprovados.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PedidoMudanca {
    pub id: Id,
    /// `PM-001`.
    pub codigo: String,
    pub titulo: String,
    #[serde(default)]
    pub motivo: String,
    #[serde(default)]
    pub impacto: String,
    #[serde(default)]
    pub requisitos: Vec<Id>,
    #[serde(default)]
    pub estado: EstadoPedido,
    #[serde(default)]
    pub autor: String,
    #[serde(default)]
    pub data: String,
    #[serde(default)]
    pub decidido_por: String,
    #[serde(default)]
    pub decidido_em: String,
}

/// O que falta na rastreabilidade.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lacunas {
    /// Requisitos (não rejeitados) sem nenhuma especificação.
    pub sem_especificacao: Vec<Id>,
    /// Especificações sem verificação, como `(requisito, especificação)`.
    pub sem_verificacao: Vec<(Id, Id)>,
    /// Requisitos com alguma verificação que falhou.
    pub com_falha: Vec<Id>,
    /// Requisitos com todas as verificações aprovadas.
    pub verificados: Vec<Id>,
    /// Requisitos considerados (os não rejeitados).
    pub total: usize,
}

impl Lacunas {
    /// A fração dos requisitos com todas as verificações aprovadas (0 sem requisitos).
    pub fn cobertura(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.verificados.len() as f64 / self.total as f64
        }
    }
}

pub(crate) fn proximo_codigo<'a>(
    prefixo: &str,
    existentes: impl Iterator<Item = &'a str>,
) -> String {
    let n = existentes
        .filter_map(|c| {
            c.strip_prefix(prefixo)?
                .strip_prefix('-')?
                .parse::<u32>()
                .ok()
        })
        .max()
        .unwrap_or(0);
    format!("{prefixo}-{:03}", n + 1)
}

impl Projeto {
    /// Tira um requisito e o que apontava para ele: os filhos sobem para o topo, os pedidos de
    /// mudança e as necessidades da casa da qualidade deixam de citá-lo. Devolve se existia.
    pub fn remover_requisito(&mut self, id: Id) -> bool {
        let antes = self.requisitos.len();
        self.requisitos.retain(|r| r.id != id);
        if self.requisitos.len() == antes {
            return false;
        }
        for r in &mut self.requisitos {
            if r.pai == Some(id) {
                r.pai = None;
            }
        }
        for m in &mut self.mudancas {
            m.requisitos.retain(|r| *r != id);
        }
        for n in &mut self.qfd.necessidades {
            if n.requisito == Some(id) {
                n.requisito = None;
            }
        }
        for t in &mut self.qfd.tecnicas {
            if t.requisito == Some(id) {
                t.requisito = None;
            }
        }
        for l in &mut self.fmea {
            if l.requisito == Some(id) {
                l.requisito = None;
            }
        }
        true
    }

    /// Um requisito novo em rascunho, com o próximo código do tipo.
    pub fn novo_requisito(&mut self, tipo: TipoRequisito, titulo: &str) -> Id {
        let id = self.novo_id();
        let codigo = proximo_codigo(
            tipo.prefixo(),
            self.requisitos.iter().map(|r| r.codigo.as_str()),
        );
        self.requisitos.push(Requisito {
            id,
            codigo,
            tipo,
            titulo: titulo.to_string(),
            texto: String::new(),
            fonte: String::new(),
            pai: None,
            prioridade: Prioridade::default(),
            estado: EstadoRequisito::Rascunho,
            criterio_aceitacao: String::new(),
            versao: 1,
            especificacoes: Vec::new(),
            verificacoes: Vec::new(),
            historico: Vec::new(),
        });
        id
    }

    /// Os filhos diretos de um requisito (`None`: os de cima), na ordem do projeto.
    pub fn filhos(&self, pai: Option<Id>) -> Vec<Id> {
        self.requisitos
            .iter()
            .filter(|r| {
                r.pai == pai
                    || (pai.is_none() && r.pai.is_some_and(|p| self.requisito(p).is_none()))
            })
            .map(|r| r.id)
            .collect()
    }

    /// Se `pai` pode ficar acima de `filho` sem fazer um ciclo.
    pub fn pode_ser_pai(&self, filho: Id, pai: Id) -> bool {
        let mut atual = Some(pai);
        let mut passos = 0;
        while let Some(a) = atual {
            if a == filho || passos > self.requisitos.len() {
                return false;
            }
            atual = self.requisito(a).and_then(|r| r.pai);
            passos += 1;
        }
        true
    }

    /// Muda o pai, recusando um ciclo.
    pub fn definir_pai(&mut self, filho: Id, pai: Option<Id>) -> Result<(), Erro> {
        if let Some(p) = pai
            && !self.pode_ser_pai(filho, p)
        {
            return Err(crate::regra("requisito_ciclo", &[]));
        }
        if let Some(r) = self.requisito_mut(filho) {
            r.pai = pai;
        }
        Ok(())
    }

    /// Põe o requisito `id` logo antes de `alvo`, com o mesmo pai dele (arrastar e soltar
    /// na lista). Recusa um ciclo.
    pub fn mover_antes(&mut self, id: Id, alvo: Id) -> Result<(), Erro> {
        if id == alvo {
            return Ok(());
        }
        let pai = self
            .requisito(alvo)
            .ok_or_else(|| crate::regra("requisito_nao_existe", &[("id", &alvo.to_string())]))?
            .pai;
        self.definir_pai(id, pai)?;
        let k = self
            .requisitos
            .iter()
            .position(|r| r.id == id)
            .ok_or_else(|| crate::regra("requisito_nao_existe", &[("id", &id.to_string())]))?;
        let r = self.requisitos.remove(k);
        let j = self
            .requisitos
            .iter()
            .position(|r| r.id == alvo)
            .unwrap_or(self.requisitos.len());
        self.requisitos.insert(j, r);
        Ok(())
    }

    /// Registra uma alteração do requisito: sobe a versão e guarda quem, quando e o quê.
    /// Um requisito já aprovado só muda com um pedido de mudança aprovado.
    pub fn registrar_alteracao(
        &mut self,
        id: Id,
        autor: &str,
        data: &str,
        resumo: &str,
        pedido: Option<Id>,
    ) -> Result<u32, Erro> {
        let autorizado = pedido.is_some_and(|p| {
            self.mudancas.iter().any(|m| {
                m.id == p && m.estado == EstadoPedido::Aprovado && m.requisitos.contains(&id)
            })
        });
        let r = self
            .requisito_mut(id)
            .ok_or_else(|| crate::regra("requisito_nao_existe", &[("id", &id.to_string())]))?;
        if r.estado.congelado() && !autorizado {
            return Err(crate::regra("requisito_aprovado", &[("codigo", &r.codigo)]));
        }
        r.versao += 1;
        r.historico.push(Mudanca {
            versao: r.versao,
            data: data.to_string(),
            autor: autor.to_string(),
            resumo: resumo.to_string(),
            pedido,
        });
        Ok(r.versao)
    }

    /// Dá código novo a um requisito ou pedido de mudança com o código de outro (duas pessoas
    /// criaram ao mesmo tempo). O primeiro da lista fica com o código; a escolha é a mesma em
    /// todos os computadores. Devolve os pares (antigo, novo).
    pub fn renumerar_repetidos(&mut self) -> Vec<(String, String)> {
        let mut trocas = Vec::new();
        for k in 0..self.requisitos.len() {
            let c = self.requisitos[k].codigo.clone();
            if self.requisitos[..k].iter().any(|r| r.codigo == c) {
                let novo = proximo_codigo(
                    self.requisitos[k].tipo.prefixo(),
                    self.requisitos.iter().map(|r| r.codigo.as_str()),
                );
                self.requisitos[k].codigo = novo.clone();
                trocas.push((c, novo));
            }
        }
        for k in 0..self.mudancas.len() {
            let c = self.mudancas[k].codigo.clone();
            if self.mudancas[..k].iter().any(|m| m.codigo == c) {
                let novo = proximo_codigo("PM", self.mudancas.iter().map(|m| m.codigo.as_str()));
                self.mudancas[k].codigo = novo.clone();
                trocas.push((c, novo));
            }
        }
        trocas
    }

    /// Apaga um pedido de mudança aberto ou rejeitado. Um aprovado já está no histórico dos
    /// requisitos que mudou e fica como registro.
    pub fn remover_pedido(&mut self, id: Id) -> Result<(), Erro> {
        let p = self
            .mudancas
            .iter()
            .find(|m| m.id == id)
            .ok_or_else(|| crate::regra("pedido_nao_existe", &[("id", &id.to_string())]))?;
        let usado = self
            .requisitos
            .iter()
            .any(|r| r.historico.iter().any(|h| h.pedido == Some(id)));
        if p.estado == EstadoPedido::Aprovado || usado {
            return Err(crate::regra("pedido_usado", &[("codigo", &p.codigo)]));
        }
        self.mudancas.retain(|m| m.id != id);
        Ok(())
    }

    /// Um pedido de mudança novo, aberto.
    pub fn novo_pedido_mudanca(&mut self, titulo: &str, autor: &str, data: &str) -> Id {
        let id = self.novo_id();
        let codigo = proximo_codigo("PM", self.mudancas.iter().map(|m| m.codigo.as_str()));
        self.mudancas.push(PedidoMudanca {
            id,
            codigo,
            titulo: titulo.to_string(),
            autor: autor.to_string(),
            data: data.to_string(),
            ..Default::default()
        });
        id
    }

    /// Decide um pedido aberto. Aprovar volta os requisitos afetados para "proposto" (para
    /// serem revistos e aprovados de novo) e anota o pedido no histórico de cada um.
    pub fn decidir_pedido(
        &mut self,
        id: Id,
        aprovar: bool,
        quem: &str,
        data: &str,
    ) -> Result<(), Erro> {
        let p = self
            .mudancas
            .iter_mut()
            .find(|m| m.id == id)
            .ok_or_else(|| crate::regra("pedido_nao_existe", &[("id", &id.to_string())]))?;
        if p.estado != EstadoPedido::Aberto {
            return Err(crate::regra("pedido_decidido", &[("codigo", &p.codigo)]));
        }
        p.estado = if aprovar {
            EstadoPedido::Aprovado
        } else {
            EstadoPedido::Rejeitado
        };
        p.decidido_por = quem.to_string();
        p.decidido_em = data.to_string();
        if !aprovar {
            return Ok(());
        }
        let (codigo, titulo, afetados) = (p.codigo.clone(), p.titulo.clone(), p.requisitos.clone());
        for r in afetados {
            self.registrar_alteracao(r, quem, data, &format!("{codigo}: {titulo}"), Some(id))?;
            if let Some(r) = self.requisito_mut(r)
                && r.estado.congelado()
            {
                r.estado = EstadoRequisito::Proposto;
            }
        }
        Ok(())
    }

    /// A rastreabilidade: o que falta especificar, verificar e o que falhou.
    pub fn lacunas(&self) -> Lacunas {
        let mut l = Lacunas::default();
        for r in &self.requisitos {
            if r.estado == EstadoRequisito::Rejeitado {
                continue;
            }
            l.total += 1;
            if r.especificacoes.is_empty() {
                l.sem_especificacao.push(r.id);
            }
            for e in &r.especificacoes {
                if !r.verificacoes.iter().any(|v| v.especificacao == Some(e.id)) {
                    l.sem_verificacao.push((r.id, e.id));
                }
            }
            if r.verificacoes
                .iter()
                .any(|v| v.resultado == Resultado::Falhou)
            {
                l.com_falha.push(r.id);
            }
            let cobre_tudo = r
                .especificacoes
                .iter()
                .all(|e| r.verificacoes.iter().any(|v| v.especificacao == Some(e.id)));
            if !r.verificacoes.is_empty()
                && cobre_tudo
                && r.verificacoes
                    .iter()
                    .all(|v| v.resultado == Resultado::Passou)
            {
                l.verificados.push(r.id);
            }
        }
        l
    }
}

//! A FMEA do produto: o que pode falhar, por quê, o que já controla e o que fazer.
//!
//! - **De projeto** (do produto): cada linha parte de um item da estrutura e da função dele.
//! - **De processo**: cada linha parte de uma operação do roteiro.
//!
//! As contas são as da família ([`utsim_ferramentas::fmea`]): `NPR = S × O × D` e a
//! prioridade de ação (alta, média, baixa) pela tabela embutida, em que a severidade pesa
//! primeiro. Aqui ficam o que é do produto: as ligações com a estrutura, os roteiros, os
//! requisitos e as características críticas, e a evidência para o portão.

use serde::{Deserialize, Serialize};
use utsim_ferramentas::ap::{Ap, builtin};
use utsim_ferramentas::fmea::{CRITICAL_FROM, Revision, Row, rpn};

use crate::{Classe, Id, Projeto, TipoItem};

/// De que é a análise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoFmea {
    /// Do projeto do produto: o que o item pode deixar de fazer.
    #[default]
    Projeto,
    /// Do processo: o que pode dar errado na operação.
    Processo,
}

impl TipoFmea {
    pub const TODOS: [TipoFmea; 2] = [TipoFmea::Projeto, TipoFmea::Processo];
}

/// Uma linha da FMEA.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LinhaFmea {
    pub id: Id,
    #[serde(default)]
    pub tipo: TipoFmea,
    /// O item da estrutura analisado (FMEA de projeto).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<Id>,
    /// A operação do roteiro analisada (FMEA de processo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operacao: Option<Id>,
    /// A função do item ou a etapa do processo, por extenso.
    #[serde(default)]
    pub funcao: String,
    /// Como pode falhar.
    #[serde(default)]
    pub modo: String,
    /// O que acontece se falhar.
    #[serde(default)]
    pub efeito: String,
    /// Severidade do efeito, de 1 a 10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub s: Option<u8>,
    /// Por que falharia.
    #[serde(default)]
    pub causa: String,
    /// Ocorrência da causa, de 1 a 10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub o: Option<u8>,
    /// O que já existe para a causa não acontecer.
    #[serde(default)]
    pub prevencao: String,
    /// O que já existe para pegar a falha antes do cliente.
    #[serde(default)]
    pub deteccao: String,
    /// Detecção, de 1 (pega sempre) a 10 (não pega).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d: Option<u8>,
    /// A ação recomendada.
    #[serde(default)]
    pub acao: String,
    #[serde(default)]
    pub responsavel: String,
    #[serde(default)]
    pub prazo: String,
    /// O que foi feito.
    #[serde(default)]
    pub acao_tomada: String,
    /// As notas revistas depois da ação (vazio: a nota de antes continua valendo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub s2: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub o2: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2: Option<u8>,
    /// O requisito que esta falha deixa de atender.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requisito: Option<Id>,
    /// A característica crítica que controla esta falha.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caracteristica: Option<Id>,
}

impl LinhaFmea {
    /// A linha nas regras da família.
    pub fn regra(&self) -> Row<Id> {
        Row {
            id: self.id,
            step: self.funcao.clone(),
            mode: self.modo.clone(),
            effect: self.efeito.clone(),
            s: self.s,
            cause: self.causa.clone(),
            o: self.o,
            prevention: self.prevencao.clone(),
            detection: self.deteccao.clone(),
            d: self.d,
            action: self.acao.clone(),
            card: None,
            action_taken: self.acao_tomada.clone(),
            s2: self.s2,
            o2: self.o2,
            d2: self.d2,
        }
    }

    /// As três notas, quando todas foram dadas.
    fn notas(&self) -> Option<(u8, u8, u8)> {
        Some((self.s?, self.o?, self.d?))
    }

    /// As notas depois da ação: cada revista, ou a de antes onde não houve revisão. `None`
    /// enquanto nada foi revisto.
    fn notas_depois(&self) -> Option<(u8, u8, u8)> {
        if self.s2.is_none() && self.o2.is_none() && self.d2.is_none() {
            return None;
        }
        let (s, o, d) = self.notas()?;
        Some((
            self.s2.unwrap_or(s),
            self.o2.unwrap_or(o),
            self.d2.unwrap_or(d),
        ))
    }

    /// `S × O × D`, com as três notas dadas.
    pub fn npr(&self) -> Option<u32> {
        self.notas().map(rpn)
    }

    /// A prioridade de ação, com as três notas dadas.
    pub fn ap(&self) -> Option<Ap> {
        self.notas().map(|(s, o, d)| builtin(s, o, d))
    }

    /// O NPR e a prioridade antes e depois da ação, quando alguma nota foi revista.
    pub fn revisao(&self) -> Option<Revision> {
        let (antes, depois) = (self.notas()?, self.notas_depois()?);
        Some(Revision {
            rpn_before: rpn(antes),
            rpn_after: rpn(depois),
            ap_before: builtin(antes.0, antes.1, antes.2),
            ap_after: builtin(depois.0, depois.1, depois.2),
        })
    }

    /// A prioridade que vale agora: a de depois da ação, se houve revisão.
    pub fn ap_atual(&self) -> Option<Ap> {
        self.revisao().map(|r| r.ap_after).or_else(|| self.ap())
    }

    /// O NPR que vale agora.
    pub fn npr_atual(&self) -> Option<u32> {
        self.revisao().map(|r| r.rpn_after).or_else(|| self.npr())
    }

    /// Severidade 9 ou 10 (a revista, se houver): a falha afeta a segurança ou a lei, e pede
    /// uma característica crítica que a controle.
    pub fn critica(&self) -> bool {
        self.s2.or(self.s).is_some_and(|s| s >= CRITICAL_FROM)
    }

    /// Com as três notas dadas.
    pub fn avaliada(&self) -> bool {
        self.s.is_some() && self.o.is_some() && self.d.is_some()
    }

    /// A linha pede uma ação e ainda não tem: prioridade alta sem ação recomendada.
    pub fn sem_acao(&self) -> bool {
        self.ap() == Some(Ap::High) && self.acao.trim().is_empty()
    }

    /// Resolvida para o portão: avaliada e, se a prioridade era alta, com ação escrita.
    pub fn resolvida(&self) -> bool {
        self.avaliada() && !self.sem_acao()
    }
}

/// O retrato de uma FMEA (de projeto, de processo ou das duas).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResumoFmea {
    pub linhas: usize,
    pub avaliadas: usize,
    /// Pela prioridade que vale agora (depois da ação, se revista).
    pub alta: usize,
    pub media: usize,
    pub baixa: usize,
    /// Severidade 9 ou 10.
    pub criticas: usize,
    /// Críticas sem característica crítica ligada.
    pub criticas_sem_controle: usize,
    /// Prioridade alta sem ação recomendada.
    pub sem_acao: usize,
}

impl Projeto {
    /// Uma linha nova, em branco.
    pub fn nova_linha_fmea(&mut self, tipo: TipoFmea) -> Id {
        let id = self.novo_id();
        self.fmea.push(LinhaFmea {
            id,
            tipo,
            ..Default::default()
        });
        id
    }

    pub fn linha_fmea(&self, id: Id) -> Option<&LinhaFmea> {
        self.fmea.iter().find(|l| l.id == id)
    }

    pub fn linha_fmea_mut(&mut self, id: Id) -> Option<&mut LinhaFmea> {
        self.fmea.iter_mut().find(|l| l.id == id)
    }

    /// Tira a linha. Devolve se existia.
    pub fn remover_linha_fmea(&mut self, id: Id) -> bool {
        let antes = self.fmea.len();
        self.fmea.retain(|l| l.id != id);
        self.fmea.len() != antes
    }

    /// As linhas de um tipo na ordem de agir: prioridade alta primeiro, depois o NPR, depois
    /// a severidade; as ainda sem nota ficam no fim, na ordem em que foram escritas.
    pub fn fmea_ordenada(&self, tipo: TipoFmea) -> Vec<Id> {
        let mut v: Vec<&LinhaFmea> = self.fmea.iter().filter(|l| l.tipo == tipo).collect();
        v.sort_by(|a, b| {
            b.ap_atual()
                .cmp(&a.ap_atual())
                .then(b.npr_atual().cmp(&a.npr_atual()))
                .then(b.s.cmp(&a.s))
        });
        v.into_iter().map(|l| l.id).collect()
    }

    /// O retrato das linhas de um tipo (`None`: de todas).
    pub fn resumo_fmea(&self, tipo: Option<TipoFmea>) -> ResumoFmea {
        let mut r = ResumoFmea::default();
        for l in self
            .fmea
            .iter()
            .filter(|l| tipo.is_none_or(|t| l.tipo == t))
        {
            r.linhas += 1;
            r.avaliadas += usize::from(l.avaliada());
            match l.ap_atual() {
                Some(Ap::High) => r.alta += 1,
                Some(Ap::Medium) => r.media += 1,
                Some(Ap::Low) => r.baixa += 1,
                None => {}
            }
            if l.critica() {
                r.criticas += 1;
                let controlada = l
                    .caracteristica
                    .is_some_and(|c| self.caracteristicas.iter().any(|x| x.id == c));
                r.criticas_sem_controle += usize::from(!controlada);
            }
            r.sem_acao += usize::from(l.sem_acao());
        }
        r
    }

    /// Uma linha de FMEA de projeto para cada item fabricado (produto, montagem, peça) que
    /// ainda não tem nenhuma. Devolve quantas criou.
    pub fn fmea_dos_itens(&mut self) -> usize {
        let faltam: Vec<(Id, String)> = self
            .itens
            .iter()
            .filter(|i| {
                matches!(
                    i.tipo,
                    TipoItem::Produto | TipoItem::Montagem | TipoItem::Peca
                )
            })
            .filter(|i| {
                !self
                    .fmea
                    .iter()
                    .any(|l| l.tipo == TipoFmea::Projeto && l.item == Some(i.id))
            })
            .map(|i| (i.id, i.nome.clone()))
            .collect();
        for (item, nome) in &faltam {
            let id = self.nova_linha_fmea(TipoFmea::Projeto);
            if let Some(l) = self.linha_fmea_mut(id) {
                l.item = Some(*item);
                l.funcao = nome.clone();
            }
        }
        faltam.len()
    }

    /// Uma linha de FMEA de processo para cada operação dos roteiros que ainda não tem
    /// nenhuma. Devolve quantas criou.
    pub fn fmea_das_operacoes(&mut self) -> usize {
        let mut ops: Vec<&crate::Operacao> = self
            .operacoes
            .iter()
            .filter(|o| {
                !self
                    .fmea
                    .iter()
                    .any(|l| l.tipo == TipoFmea::Processo && l.operacao == Some(o.id))
            })
            .collect();
        ops.sort_by_key(|o| (o.item, o.sequencia, o.id));
        let faltam: Vec<(Id, Id, String)> =
            ops.iter().map(|o| (o.id, o.item, o.nome.clone())).collect();
        for (op, item, nome) in &faltam {
            let id = self.nova_linha_fmea(TipoFmea::Processo);
            if let Some(l) = self.linha_fmea_mut(id) {
                l.operacao = Some(*op);
                l.item = Some(*item);
                l.funcao = nome.clone();
            }
        }
        faltam.len()
    }

    /// Cria a característica crítica que controla a falha de uma linha e liga as duas: o
    /// nome vem do modo de falha, a classe da severidade (9 ou 10: crítica) e a operação e o
    /// item, da linha. `None`: a linha não existe ou já tem característica.
    pub fn caracteristica_da_fmea(&mut self, linha: Id) -> Option<Id> {
        let l = self.linha_fmea(linha)?.clone();
        if l.caracteristica
            .is_some_and(|c| self.caracteristicas.iter().any(|x| x.id == c))
        {
            return None;
        }
        let nome = [l.modo.trim(), l.funcao.trim()]
            .into_iter()
            .find(|t| !t.is_empty())
            .unwrap_or_default()
            .to_string();
        let id = self.nova_caracteristica(&nome, 0.0, None, None);
        // A operação de uma linha de processo; o item, o dela ou o da própria linha.
        let item = l
            .operacao
            .and_then(|o| self.operacao(o))
            .map(|o| o.item)
            .or(l.item);
        if let Some(c) = self.caracteristicas.iter_mut().find(|c| c.id == id) {
            c.classe = if l.critica() {
                Classe::Critica
            } else {
                Classe::Maior
            };
            c.operacao = l.operacao;
            c.item = item;
        }
        self.linha_fmea_mut(linha)?.caracteristica = Some(id);
        Some(id)
    }
}

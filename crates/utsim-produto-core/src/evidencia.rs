//! A evidência que o projeto dá a um item do checklist de um portão.
//!
//! "Requisitos do cliente aprovados" deixa de ser só uma caixa para marcar: o item pode ser
//! ligado a uma [`Regra`], e o projeto diz quantos já estão e quantos são. Marcar o item
//! continua sendo de quem responde pelo portão; a evidência fica ao lado, para a decisão não
//! depender de memória.

use serde::{Deserialize, Serialize};

use crate::estrutura::TipoItem;
use crate::roteiros::NivelCpk;
use crate::{Projeto, TipoRequisito};

/// O que o projeto confere para um item do checklist.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Regra {
    /// Os requisitos do cliente aprovados (ou adiante: implementados, verificados).
    RequisitosCliente,
    /// Os requisitos com pelo menos uma especificação em número.
    Especificados,
    /// Os requisitos com todas as verificações aprovadas.
    Verificados,
    /// Os produtos com lista de materiais.
    Estrutura,
    /// Os itens fabricados (produto, montagem, peça) com roteiro.
    Roteiros,
    /// As características críticas completas: com limites certos e a operação onde nascem.
    Caracteristicas,
    /// As características críticas com o processo capaz (Cpk de 1,33 para cima).
    Capacidade,
    /// O modelo da simulação gerado e em dia com os roteiros.
    Modelo,
    /// As linhas da FMEA de projeto avaliadas e, com prioridade alta, com ação escrita.
    FmeaProjeto,
    /// O mesmo, para a FMEA de processo.
    FmeaProcesso,
}

impl Regra {
    pub const TODAS: [Regra; 10] = [
        Regra::RequisitosCliente,
        Regra::Especificados,
        Regra::Verificados,
        Regra::Estrutura,
        Regra::Roteiros,
        Regra::Caracteristicas,
        Regra::Capacidade,
        Regra::Modelo,
        Regra::FmeaProjeto,
        Regra::FmeaProcesso,
    ];
}

/// Quantos já estão, de quantos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Evidencia {
    pub feito: usize,
    pub total: usize,
}

impl Evidencia {
    /// Há o que conferir e está tudo conferido.
    pub fn completa(&self) -> bool {
        self.total > 0 && self.feito >= self.total
    }
}

impl Projeto {
    /// O que o projeto tem a dizer sobre a regra, agora.
    pub fn evidencia(&self, regra: Regra) -> Evidencia {
        let conta = |total: usize, feito: usize| Evidencia { feito, total };
        match regra {
            Regra::RequisitosCliente => {
                let clientes: Vec<_> = self
                    .requisitos
                    .iter()
                    .filter(|r| r.tipo == TipoRequisito::Cliente)
                    .filter(|r| r.estado != crate::requisitos::EstadoRequisito::Rejeitado)
                    .collect();
                conta(
                    clientes.len(),
                    clientes.iter().filter(|r| r.estado.congelado()).count(),
                )
            }
            Regra::Especificados => {
                let l = self.lacunas();
                conta(l.total, l.total - l.sem_especificacao.len())
            }
            Regra::Verificados => {
                let l = self.lacunas();
                conta(l.total, l.verificados.len())
            }
            Regra::Estrutura => {
                let produtos: Vec<_> = self
                    .itens
                    .iter()
                    .filter(|i| i.tipo == TipoItem::Produto)
                    .collect();
                conta(
                    produtos.len(),
                    produtos
                        .iter()
                        .filter(|i| !i.componentes.is_empty())
                        .count(),
                )
            }
            Regra::Roteiros => {
                let fabricados: Vec<_> = self
                    .itens
                    .iter()
                    .filter(|i| {
                        matches!(
                            i.tipo,
                            TipoItem::Produto | TipoItem::Montagem | TipoItem::Peca
                        )
                    })
                    .collect();
                conta(
                    fabricados.len(),
                    fabricados
                        .iter()
                        .filter(|i| self.operacoes.iter().any(|o| o.item == i.id))
                        .count(),
                )
            }
            Regra::Caracteristicas => conta(
                self.caracteristicas.len(),
                self.caracteristicas
                    .iter()
                    .filter(|c| c.problemas().is_empty() && c.operacao.is_some())
                    .count(),
            ),
            Regra::Capacidade => conta(
                self.caracteristicas.len(),
                self.caracteristicas
                    .iter()
                    .filter(|c| {
                        c.ultimo_estudo()
                            .is_some_and(|e| e.nivel() == Some(NivelCpk::Capaz))
                    })
                    .count(),
            ),
            Regra::Modelo => conta(
                1,
                usize::from(self.modelo.is_some() && !self.modelo_desatualizado()),
            ),
            Regra::FmeaProjeto | Regra::FmeaProcesso => {
                let tipo = if regra == Regra::FmeaProjeto {
                    crate::TipoFmea::Projeto
                } else {
                    crate::TipoFmea::Processo
                };
                let linhas: Vec<_> = self.fmea.iter().filter(|l| l.tipo == tipo).collect();
                conta(
                    linhas.len(),
                    linhas.iter().filter(|l| l.resolvida()).count(),
                )
            }
        }
    }
}

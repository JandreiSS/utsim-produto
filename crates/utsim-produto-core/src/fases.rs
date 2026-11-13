//! As fases do desenvolvimento e os portões entre elas (stage-gate). Cada fase tem
//! entregas, checklist e um portão no fim, com aprovadores e o registro das decisões.

use serde::{Deserialize, Serialize};

use crate::Erro;

/// Uma entrega da fase (documento, protótipo, relatório).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Entrega {
    pub nome: String,
    #[serde(default)]
    pub responsavel: String,
    #[serde(default)]
    pub feita: bool,
    /// Onde está (caminho ou endereço).
    #[serde(default)]
    pub documento: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ItemChecklist {
    pub texto: String,
    #[serde(default)]
    pub ok: bool,
}

/// Quem aprova o portão e o que disse.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Aprovador {
    pub nome: String,
    /// `None`: ainda não se manifestou.
    #[serde(default)]
    pub aprovou: Option<bool>,
    #[serde(default)]
    pub data: String,
}

/// A decisão de um portão.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decisao {
    /// Passa para a fase seguinte.
    Seguir,
    /// Fica na fase até resolver as pendências.
    Segurar,
    /// Volta para a fase anterior.
    Voltar,
    /// Encerra o projeto.
    Parar,
}

impl Decisao {
    pub const TODAS: [Decisao; 4] = [
        Decisao::Seguir,
        Decisao::Segurar,
        Decisao::Voltar,
        Decisao::Parar,
    ];
}

/// Uma decisão registrada.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegistroDecisao {
    /// O índice da fase cujo portão decidiu.
    pub fase: usize,
    pub decisao: Decisao,
    pub data: String,
    pub quem: String,
    #[serde(default)]
    pub justificativa: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fase {
    pub nome: String,
    #[serde(default)]
    pub objetivo: String,
    #[serde(default)]
    pub inicio_previsto: String,
    #[serde(default)]
    pub fim_previsto: String,
    #[serde(default)]
    pub entregas: Vec<Entrega>,
    #[serde(default)]
    pub checklist: Vec<ItemChecklist>,
    #[serde(default)]
    pub aprovadores: Vec<Aprovador>,
}

/// O que ainda impede seguir no portão.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pendencia {
    Entrega(String),
    Checklist(String),
    Aprovador(String),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ModeloFases {
    pub fases: Vec<Fase>,
    /// A fase em andamento (índice em `fases`).
    #[serde(default)]
    pub atual: usize,
    /// O projeto foi parado num portão.
    #[serde(default)]
    pub encerrado: bool,
    /// Todas as decisões, na ordem.
    #[serde(default)]
    pub decisoes: Vec<RegistroDecisao>,
}

impl ModeloFases {
    /// Fases com nome, objetivo e checklist dados (os textos vêm da língua do app).
    pub fn com(fases: &[(&str, &str, &[&str])]) -> ModeloFases {
        ModeloFases {
            fases: fases
                .iter()
                .map(|(nome, objetivo, check)| Fase {
                    nome: nome.to_string(),
                    objetivo: objetivo.to_string(),
                    checklist: check
                        .iter()
                        .map(|t| ItemChecklist {
                            texto: t.to_string(),
                            ok: false,
                        })
                        .collect(),
                    ..Default::default()
                })
                .collect(),
            atual: 0,
            encerrado: false,
            decisoes: Vec::new(),
        }
    }

    /// O modelo padrão em português: Ideia → Conceito → Projeto → Validação → Lançamento.
    pub fn padrao() -> ModeloFases {
        ModeloFases::com(&[
            (
                "Ideia",
                "Oportunidade e escopo",
                &["Problema ou oportunidade descrito", "Cliente-alvo definido"],
            ),
            (
                "Conceito",
                "Requisitos e conceito escolhido",
                &["Requisitos do cliente aprovados", "Conceito escolhido"],
            ),
            (
                "Projeto",
                "Estrutura, especificações e processo",
                &["Estrutura do produto completa", "Roteiros definidos"],
            ),
            (
                "Validação",
                "Protótipo, testes e processo validados",
                &["Verificações aprovadas", "Capacidade do processo conferida"],
            ),
            (
                "Lançamento",
                "Produção e mercado",
                &["Plano de controle liberado", "Produção piloto concluída"],
            ),
        ])
    }

    /// O que falta para seguir no portão da fase `i`.
    pub fn pendencias(&self, i: usize) -> Vec<Pendencia> {
        let Some(f) = self.fases.get(i) else {
            return Vec::new();
        };
        let mut p = Vec::new();
        p.extend(
            f.entregas
                .iter()
                .filter(|e| !e.feita)
                .map(|e| Pendencia::Entrega(e.nome.clone())),
        );
        p.extend(
            f.checklist
                .iter()
                .filter(|c| !c.ok)
                .map(|c| Pendencia::Checklist(c.texto.clone())),
        );
        p.extend(
            f.aprovadores
                .iter()
                .filter(|a| a.aprovou != Some(true))
                .map(|a| Pendencia::Aprovador(a.nome.clone())),
        );
        p
    }

    /// A fração do que está pronto na fase `i` (entregas, checklist e aprovadores).
    pub fn progresso(&self, i: usize) -> f64 {
        let Some(f) = self.fases.get(i) else {
            return 0.0;
        };
        let total = f.entregas.len() + f.checklist.len() + f.aprovadores.len();
        if total == 0 {
            return 0.0;
        }
        1.0 - self.pendencias(i).len() as f64 / total as f64
    }

    /// Registra a decisão do portão da fase atual. Seguir exige o portão sem pendências;
    /// seguir no último portão conclui o projeto.
    pub fn decidir(
        &mut self,
        decisao: Decisao,
        quem: &str,
        data: &str,
        justificativa: &str,
    ) -> Result<(), Erro> {
        if self.encerrado {
            return Err(Erro::Regra("o projeto já foi encerrado".into()));
        }
        if self.fases.is_empty() {
            return Err(Erro::Regra("não há fases".into()));
        }
        let i = self.atual.min(self.fases.len() - 1);
        match decisao {
            Decisao::Seguir => {
                let n = self.pendencias(i).len();
                if n > 0 {
                    return Err(Erro::Regra(format!("o portão tem {n} pendência(s)")));
                }
                if i + 1 < self.fases.len() {
                    self.atual = i + 1;
                } else {
                    self.encerrado = true;
                }
            }
            Decisao::Segurar => {}
            Decisao::Voltar => {
                if i == 0 {
                    return Err(Erro::Regra("já está na primeira fase".into()));
                }
                self.atual = i - 1;
            }
            Decisao::Parar => self.encerrado = true,
        }
        self.decisoes.push(RegistroDecisao {
            fase: i,
            decisao,
            data: data.to_string(),
            quem: quem.to_string(),
            justificativa: justificativa.to_string(),
        });
        Ok(())
    }

    /// Move a fase `de` para a posição `para`. Só as fases ainda não começadas (depois da
    /// atual) mudam de lugar; as decisões passadas continuam apontando para as suas fases.
    pub fn mover(&mut self, de: usize, para: usize) -> Result<(), Erro> {
        let n = self.fases.len();
        if de >= n || para >= n {
            return Err(Erro::Regra("fase fora da lista".into()));
        }
        if de <= self.atual || para <= self.atual {
            return Err(Erro::Regra(
                "só as fases que ainda não começaram mudam de lugar".into(),
            ));
        }
        let f = self.fases.remove(de);
        self.fases.insert(para, f);
        Ok(())
    }

    /// Se dá para trocar o modelo inteiro (nenhuma decisão de portão registrada ainda).
    pub fn pode_trocar_modelo(&self) -> bool {
        self.decisoes.is_empty() && self.atual == 0 && !self.encerrado
    }

    /// Se o projeto passou por todas as fases (seguiu no último portão).
    pub fn concluido(&self) -> bool {
        self.encerrado
            && self
                .decisoes
                .last()
                .is_some_and(|d| d.decisao == Decisao::Seguir)
    }
}

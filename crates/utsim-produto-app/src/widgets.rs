//! Peças de tela comuns: os nomes das listas fixas na língua de agora, o editor de
//! distribuição de tempo e o campo de número opcional.

use eframe::egui::{self, RichText, Ui};
use utsim_core::Dist;
use utsim_produto_core::fases::Decisao;
use utsim_produto_core::requisitos::{
    EstadoPedido, EstadoRequisito, MetodoVerificacao, Prioridade, Resultado,
};
use utsim_produto_core::{Classe, TipoItem, TipoRequisito};

use crate::texto::tx;

pub fn nome_tipo_req(t: TipoRequisito) -> &'static str {
    tx(match t {
        TipoRequisito::Cliente => "tipo-cliente",
        TipoRequisito::Tecnico => "tipo-tecnico",
        TipoRequisito::Regulatorio => "tipo-regulatorio",
        TipoRequisito::Seguranca => "tipo-seguranca",
        TipoRequisito::Qualidade => "tipo-qualidade",
    })
}

pub fn nome_prioridade(p: Prioridade) -> &'static str {
    tx(match p {
        Prioridade::Deve => "prio-deve",
        Prioridade::Deveria => "prio-deveria",
        Prioridade::Poderia => "prio-poderia",
        Prioridade::NaoAgora => "prio-nao_agora",
    })
}

pub fn nome_estado(e: EstadoRequisito) -> &'static str {
    tx(match e {
        EstadoRequisito::Rascunho => "estado-rascunho",
        EstadoRequisito::Proposto => "estado-proposto",
        EstadoRequisito::Aprovado => "estado-aprovado",
        EstadoRequisito::Implementado => "estado-implementado",
        EstadoRequisito::Verificado => "estado-verificado",
        EstadoRequisito::Rejeitado => "estado-rejeitado",
    })
}

pub fn nome_metodo(m: MetodoVerificacao) -> &'static str {
    tx(match m {
        MetodoVerificacao::Teste => "metodo-teste",
        MetodoVerificacao::Inspecao => "metodo-inspecao",
        MetodoVerificacao::Analise => "metodo-analise",
        MetodoVerificacao::Demonstracao => "metodo-demonstracao",
    })
}

pub fn nome_resultado(r: Resultado) -> &'static str {
    tx(match r {
        Resultado::Pendente => "resultado-pendente",
        Resultado::Passou => "resultado-passou",
        Resultado::Falhou => "resultado-falhou",
    })
}

pub fn nome_pedido(e: EstadoPedido) -> &'static str {
    tx(match e {
        EstadoPedido::Aberto => "pedido-aberto",
        EstadoPedido::Aprovado => "pedido-aprovado",
        EstadoPedido::Rejeitado => "pedido-rejeitado",
    })
}

pub fn nome_decisao(d: Decisao) -> &'static str {
    tx(match d {
        Decisao::Seguir => "decisao-seguir",
        Decisao::Segurar => "decisao-segurar",
        Decisao::Voltar => "decisao-voltar",
        Decisao::Parar => "decisao-parar",
    })
}

pub fn nome_tipo_item(t: TipoItem) -> &'static str {
    tx(match t {
        TipoItem::Produto => "item-produto",
        TipoItem::Montagem => "item-montagem",
        TipoItem::Peca => "item-peca",
        TipoItem::MateriaPrima => "item-materia_prima",
        TipoItem::Comprado => "item-comprado",
    })
}

pub fn nome_classe(c: Classe) -> &'static str {
    tx(match c {
        Classe::Critica => "classe-critica",
        Classe::Maior => "classe-maior",
        Classe::Menor => "classe-menor",
    })
}

/// Uma lista de escolha de um valor `Copy` com os nomes dados.
pub fn escolha<T: Copy + PartialEq>(
    ui: &mut Ui,
    id: impl egui::AsIdSalt,
    valor: &mut T,
    todos: &[T],
    nome: impl Fn(T) -> &'static str,
) -> bool {
    let mut mudou = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(nome(*valor))
        .show_ui(ui, |ui| {
            for &t in todos {
                if ui.selectable_label(*valor == t, nome(t)).clicked() && *valor != t {
                    *valor = t;
                    mudou = true;
                }
            }
        });
    mudou
}

/// Um número opcional: a caixa marca se há valor.
pub fn opcional(ui: &mut Ui, valor: &mut Option<f64>, padrao: f64) -> bool {
    let mut tem = valor.is_some();
    let mut mudou = ui.checkbox(&mut tem, "").changed();
    if tem && valor.is_none() {
        *valor = Some(padrao);
    } else if !tem {
        *valor = None;
    }
    if let Some(v) = valor {
        mudou |= ui.add(egui::DragValue::new(v).speed(0.01)).changed();
    }
    mudou
}

/// As formas de distribuição que a tela edita (as outras ficam como estão).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Forma {
    Const,
    Uniform,
    Triangular,
    Normal,
    Exp,
    LogNormal,
    Outra,
}

fn forma(d: &Dist) -> Forma {
    match d {
        Dist::Const(_) => Forma::Const,
        Dist::Uniform { .. } => Forma::Uniform,
        Dist::Triangular { .. } => Forma::Triangular,
        Dist::Normal { .. } => Forma::Normal,
        Dist::Exp { .. } => Forma::Exp,
        Dist::LogNormal { .. } => Forma::LogNormal,
        _ => Forma::Outra,
    }
}

fn nome_forma(f: Forma) -> &'static str {
    tx(match f {
        Forma::Const => "dist-constante",
        Forma::Uniform => "dist-uniforme",
        Forma::Triangular => "dist-triangular",
        Forma::Normal => "dist-normal",
        Forma::Exp => "dist-exponencial",
        Forma::LogNormal => "dist-lognormal",
        Forma::Outra => "dist-outra",
    })
}

/// Edita uma distribuição de tempo: a forma e os parâmetros, mantendo a média ao trocar.
pub fn distribuicao(ui: &mut Ui, id: impl egui::AsIdSalt, d: &mut Dist) -> bool {
    let mut mudou = false;
    let atual = forma(d);
    let mut nova = atual;
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt(id)
            .width(110.0)
            .selected_text(nome_forma(atual))
            .show_ui(ui, |ui| {
                for f in [
                    Forma::Const,
                    Forma::Uniform,
                    Forma::Triangular,
                    Forma::Normal,
                    Forma::Exp,
                    Forma::LogNormal,
                ] {
                    ui.selectable_value(&mut nova, f, nome_forma(f));
                }
            });
        if nova != atual {
            let m = d.mean();
            let m = if m.is_finite() && m >= 0.0 { m } else { 1.0 };
            *d = match nova {
                Forma::Const => Dist::Const(m),
                Forma::Uniform => Dist::Uniform {
                    min: m * 0.8,
                    max: m * 1.2,
                },
                Forma::Triangular => Dist::Triangular {
                    min: m * 0.8,
                    mode: m,
                    max: m * 1.2,
                },
                Forma::Normal => Dist::Normal {
                    mean: m,
                    sd: m * 0.1,
                },
                Forma::Exp => Dist::Exp { mean: m },
                Forma::LogNormal => Dist::LogNormal {
                    mean: m,
                    sd: m * 0.2,
                },
                Forma::Outra => d.clone(),
            };
            mudou = true;
        }
        let mut campo = |ui: &mut Ui, rotulo: &str, v: &mut f64| {
            ui.label(RichText::new(rotulo).weak());
            mudou |= ui
                .add(egui::DragValue::new(v).speed(0.1).range(0.0..=f64::MAX))
                .changed();
        };
        match d {
            Dist::Const(v) => campo(ui, "", v),
            Dist::Uniform { min, max } => {
                campo(ui, tx("dist-min"), min);
                campo(ui, tx("dist-max"), max);
            }
            Dist::Triangular { min, mode, max } => {
                campo(ui, tx("dist-min"), min);
                campo(ui, tx("dist-moda"), mode);
                campo(ui, tx("dist-max"), max);
            }
            Dist::Normal { mean, sd } | Dist::LogNormal { mean, sd } => {
                campo(ui, tx("dist-media"), mean);
                campo(ui, tx("dist-desvio"), sd);
            }
            Dist::Exp { mean } => campo(ui, tx("dist-media"), mean),
            _ => {
                ui.label(RichText::new(format!("{d:?}")).weak());
            }
        }
    });
    mudou
}

/// O título de uma tela, com uma linha de explicação.
pub fn titulo(ui: &mut Ui, titulo: &str, explicacao: &str) {
    ui.add_space(6.0);
    ui.heading(titulo);
    ui.label(RichText::new(explicacao).weak());
    ui.add_space(8.0);
}

//! A visão geral: o nome do produto e os passos de quem monta um projeto do zero, na ordem,
//! com o que cada um já tem e um botão para ir.

use eframe::egui::{self, CornerRadius, RichText, Stroke, Ui};
use utsim_produto_core::Projeto;

use crate::COR_APP;
use crate::app::Tela;
use crate::texto::{fx, sx, tx};
use crate::visual::{VERDE, tinta};
use crate::widgets::titulo;

/// Um passo: a tela, o nome, a explicação e quantas coisas já tem (`None`: não se conta).
struct Passo {
    tela: Tela,
    nome: &'static str,
    texto: &'static str,
    quantos: usize,
    /// O que mostrar no lugar da contagem, quando há.
    situacao: Option<String>,
}

fn passos(p: &Projeto) -> Vec<Passo> {
    let fase = p
        .fases
        .fases
        .get(p.fases.atual)
        .map(|f| fx("app-fase_atual", &[("fase", sx(f.nome.clone()))]));
    vec![
        Passo {
            tela: Tela::Requisitos,
            nome: tx("app-requisitos"),
            texto: tx("vis-requisitos"),
            quantos: p.requisitos.len(),
            situacao: None,
        },
        Passo {
            tela: Tela::Qfd,
            nome: tx("app-qfd"),
            texto: tx("vis-qfd"),
            quantos: p.qfd.necessidades.len(),
            situacao: None,
        },
        Passo {
            tela: Tela::Estrutura,
            nome: tx("app-estrutura"),
            texto: tx("vis-estrutura"),
            quantos: p.itens.len(),
            situacao: None,
        },
        Passo {
            tela: Tela::Roteiros,
            nome: tx("app-roteiros"),
            texto: tx("vis-roteiros"),
            quantos: p.operacoes.len(),
            situacao: None,
        },
        Passo {
            tela: Tela::Caracteristicas,
            nome: tx("app-caracteristicas"),
            texto: tx("vis-caracteristicas"),
            quantos: p.caracteristicas.len(),
            situacao: None,
        },
        Passo {
            tela: Tela::Fmea,
            nome: tx("app-fmea"),
            texto: tx("vis-fmea"),
            quantos: p.fmea.len(),
            situacao: None,
        },
        Passo {
            tela: Tela::Simulacao,
            nome: tx("app-simulacao"),
            texto: tx("vis-simulacao"),
            quantos: usize::from(p.modelo.is_some()),
            situacao: p
                .modelo
                .is_some()
                .then(|| tx("vis-modelo_gerado").to_string()),
        },
        Passo {
            tela: Tela::Fases,
            nome: tx("app-fases"),
            texto: tx("vis-fases"),
            quantos: p.fases.decisoes.len(),
            situacao: fase,
        },
    ]
}

/// O que a visão geral pede ao app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pedido {
    /// Ir para a tela de um passo.
    Ir(Tela),
    /// Escolher o arquivo de um estudo e juntá-lo a este projeto.
    TrazerEstudo,
}

/// Desenha a visão geral. Devolve o que a pessoa pediu: ir a um passo, ou trazer um estudo.
pub fn ui(ui: &mut Ui, p: &mut Projeto) -> Option<Pedido> {
    titulo(ui, tx("vis-titulo"), tx("vis-explicacao"));
    egui::Grid::new("vis_projeto")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label(RichText::new(tx("ab-nome_do_produto")).weak());
            ui.add_sized(
                [420.0, 22.0],
                egui::TextEdit::singleline(&mut p.nome).hint_text(tx("vis-nome_dica")),
            );
            ui.end_row();
            ui.label(RichText::new(tx("vis-descricao")).weak());
            ui.add(
                egui::TextEdit::multiline(&mut p.descricao)
                    .desired_rows(2)
                    .desired_width(420.0)
                    .hint_text(tx("vis-descricao_dica")),
            );
            ui.end_row();
        });
    ui.add_space(14.0);
    ui.strong(tx("vis-passos"));
    ui.add_space(4.0);
    let mut ir = None;
    let passos = passos(p);
    // O primeiro passo ainda vazio é o próximo a fazer: só ele leva o botão principal.
    let proximo = passos.iter().position(|x| x.quantos == 0);
    for (k, passo) in passos.into_iter().enumerate() {
        let feito = passo.quantos > 0;
        egui::Frame::new()
            .fill(tinta(if feito { 14 } else { 6 }))
            .stroke(Stroke::new(1.0, tinta(if feito { 70 } else { 40 })))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(680.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{}", k + 1))
                            .size(18.0)
                            .strong()
                            .color(if feito { VERDE } else { COR_APP }),
                    );
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.set_width(430.0);
                        ui.strong(passo.nome);
                        ui.label(RichText::new(passo.texto).weak());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let botao = if feito {
                            tx("vis-abrir")
                        } else {
                            tx("vis-comecar")
                        };
                        let botao = if proximo == Some(k) {
                            utsim_ui_tema::widgets::primary(botao)
                        } else {
                            egui::Button::new(botao)
                        };
                        if ui.add(botao).clicked() {
                            ir = Some(Pedido::Ir(passo.tela));
                        }
                        let situacao = match (&passo.situacao, feito) {
                            (Some(s), _) => s.clone(),
                            (None, true) => {
                                fx("vis-quantos", &[("n", (passo.quantos as i64).into())])
                            }
                            (None, false) => tx("vis-vazio").to_string(),
                        };
                        ui.label(RichText::new(situacao).weak());
                    });
                });
            });
        ui.add_space(4.0);
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        // O que foi feito numa ferramenta sozinha entra aqui.
        if ui
            .button(tx("lev-trazer"))
            .on_hover_text(tx("lev-trazer_ajuda"))
            .clicked()
        {
            ir = Some(Pedido::TrazerEstudo);
        }
        if p.requisitos.is_empty()
            && p.itens.is_empty()
            && ui
                .button(tx("app-carregar_exemplo"))
                .on_hover_text(tx("vis-exemplo_ajuda"))
                .clicked()
        {
            crate::exemplo::bicicleta(p);
        }
    });
    ir
}

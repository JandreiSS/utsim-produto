//! A casa da qualidade: necessidades com peso nas linhas, características técnicas nas
//! colunas, a relação em cada célula (clique para trocar 0 → 1 → 3 → 9) e a importância.

use eframe::egui::{self, RichText, Ui};
use utsim_produto_core::Projeto;
use utsim_produto_core::qfd::{CaracteristicaTecnica, FORCAS, Necessidade, Sentido};

use crate::texto::tx;
use crate::widgets::titulo;

fn simbolo(f: u8) -> &'static str {
    match f {
        9 => "●",
        3 => "○",
        1 => "1",
        _ => "·",
    }
}

fn nome_sentido(s: Sentido) -> &'static str {
    match s {
        Sentido::Aumentar => "▲",
        Sentido::Alvo => "◎",
        Sentido::Diminuir => "▼",
    }
}

pub fn ui(ui: &mut Ui, p: &mut Projeto) {
    titulo(ui, tx("qfd-titulo"), tx("qfd-explicacao"));
    let q = &mut p.qfd;
    ui.horizontal(|ui| {
        if ui.button(tx("qfd-nova_necessidade")).clicked() {
            q.necessidades.push(Necessidade {
                texto: String::new(),
                peso: 3,
                requisito: None,
            });
        }
        if ui.button(tx("qfd-nova_tecnica")).clicked() {
            q.tecnicas.push(CaracteristicaTecnica::default());
        }
        let clientes: Vec<_> = p
            .requisitos
            .iter()
            .filter(|r| r.tipo == utsim_produto_core::TipoRequisito::Cliente)
            .filter(|r| !q.necessidades.iter().any(|n| n.requisito == Some(r.id)))
            .map(|r| (r.id, r.titulo.clone()))
            .collect();
        if ui
            .add_enabled(
                !clientes.is_empty(),
                egui::Button::new(tx("qfd-trazer_requisitos")),
            )
            .on_hover_text(tx("qfd-trazer_ajuda"))
            .clicked()
        {
            for (id, t) in clientes {
                q.necessidades.push(Necessidade {
                    texto: t,
                    peso: 3,
                    requisito: Some(id),
                });
            }
        }
    });
    ui.label(RichText::new(tx("qfd-legenda")).weak());
    q.ajustar();
    if q.necessidades.is_empty() || q.tecnicas.is_empty() {
        ui.label(RichText::new(tx("qfd-vazio")).weak());
        return;
    }
    let imp = q.importancia();
    let rel = q.importancia_relativa();
    let fracas = q.necessidades_fracas();
    let mut tirar_n = None;
    let mut tirar_t = None;
    egui::Grid::new("qfd")
        .striped(true)
        .spacing([6.0, 4.0])
        .show(ui, |ui| {
            ui.label(RichText::new(tx("qfd-necessidade")).weak());
            ui.label(RichText::new(tx("qfd-peso")).weak());
            for (t, tec) in q.tecnicas.iter_mut().enumerate() {
                ui.vertical(|ui| {
                    ui.push_id(("tn", t), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut tec.nome)
                                .hint_text(tx("qfd-tecnica_dica"))
                                .desired_width(90.0),
                        )
                    });
                    ui.horizontal(|ui| {
                        for s in [Sentido::Aumentar, Sentido::Alvo, Sentido::Diminuir] {
                            ui.selectable_value(&mut tec.sentido, s, nome_sentido(s));
                        }
                        if ui.small_button("×").clicked() {
                            tirar_t = Some(t);
                        }
                    });
                });
            }
            ui.end_row();
            for n in 0..q.necessidades.len() {
                ui.horizontal(|ui| {
                    if ui.small_button("×").clicked() {
                        tirar_n = Some(n);
                    }
                    let nec = &mut q.necessidades[n];
                    ui.push_id(("nn", n), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut nec.texto)
                                .hint_text(tx("qfd-necessidade_dica"))
                                .desired_width(200.0),
                        )
                    });
                    if fracas.contains(&n) {
                        ui.label("⚠").on_hover_text(tx("qfd-fraca"));
                    }
                });
                ui.push_id(("np", n), |ui| {
                    ui.add(egui::DragValue::new(&mut q.necessidades[n].peso).range(1..=5))
                });
                for t in 0..q.tecnicas.len() {
                    let f = q.relacao(n, t);
                    if ui
                        .add_sized([90.0, 22.0], egui::Button::new(simbolo(f)))
                        .clicked()
                    {
                        let k = FORCAS.iter().position(|x| *x == f).unwrap_or(0);
                        q.relacao[n][t] = FORCAS[(k + 1) % FORCAS.len()];
                    }
                }
                ui.end_row();
            }
            ui.strong(tx("qfd-importancia"));
            ui.label("");
            for t in 0..q.tecnicas.len() {
                ui.label(format!("{:.0} ({:.0}%)", imp[t], rel[t]));
            }
            ui.end_row();
        });
    if let Some(n) = tirar_n {
        q.necessidades.remove(n);
        q.relacao.remove(n);
    }
    if let Some(t) = tirar_t {
        q.tecnicas.remove(t);
        for l in &mut q.relacao {
            if t < l.len() {
                l.remove(t);
            }
        }
    }
}

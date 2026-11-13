//! As fases e os portões: a linha das fases, o detalhe da fase escolhida (entregas,
//! checklist, aprovadores), a decisão do portão e o registro das decisões.

use eframe::egui::{self, Color32, RichText, Stroke, Ui};
use utsim_produto_core::Projeto;
use utsim_produto_core::fases::{Aprovador, Decisao, Entrega, Fase, ItemChecklist, Pendencia};

use super::Msg;
use crate::app::hoje;
use crate::texto::{fx, sx, tx};
use crate::widgets::{self, escolha, titulo};

pub struct Estado {
    pub sel: Option<usize>,
    decisao: Decisao,
    justificativa: String,
}

impl Default for Estado {
    fn default() -> Self {
        Estado {
            sel: None,
            decisao: Decisao::Seguir,
            justificativa: String::new(),
        }
    }
}

impl Estado {
    pub fn ui(&mut self, ui: &mut Ui, p: &mut Projeto, autor: &str) -> Msg {
        titulo(ui, tx("fas-titulo"), tx("fas-explicacao"));
        let mut msg = None;
        let m = &mut p.fases;
        if m.fases.is_empty() {
            ui.label(RichText::new(tx("fas-vazio")).weak());
        }
        let cor = crate::COR_APP;
        // A linha das fases.
        ui.horizontal_top(|ui| {
            for i in 0..m.fases.len() {
                let atual = i == m.atual && !m.encerrado;
                let feita = i < m.atual || m.concluido();
                let prog = m.progresso(i);
                let f = &m.fases[i];
                let borda = if atual {
                    Stroke::new(2.0, cor)
                } else {
                    Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color)
                };
                let r = egui::Frame::group(ui.style()).stroke(borda).show(ui, |ui| {
                    ui.set_width(150.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{}", i + 1)).strong());
                            ui.label(RichText::new(&f.nome).strong());
                        });
                        let estado = if feita {
                            tx("fas-concluida")
                        } else if atual {
                            tx("fas-em_andamento")
                        } else {
                            tx("fas-a_fazer")
                        };
                        ui.label(RichText::new(estado).small().weak());
                        ui.add(egui::ProgressBar::new(prog as f32).desired_height(6.0));
                    });
                });
                if r.response.interact(egui::Sense::click()).clicked() {
                    self.sel = Some(i);
                }
                if i + 1 < m.fases.len() {
                    ui.label(RichText::new("▶").weak());
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.button(tx("fas-nova_fase")).clicked() {
                m.fases.push(Fase {
                    nome: fx("fas-fase_n", &[("n", ((m.fases.len() + 1) as i64).into())]),
                    ..Default::default()
                });
            }
            if m.encerrado {
                ui.colored_label(
                    if m.concluido() {
                        Color32::from_rgb(115, 217, 128)
                    } else {
                        Color32::from_rgb(255, 115, 107)
                    },
                    if m.concluido() {
                        tx("fas-projeto_concluido")
                    } else {
                        tx("fas-projeto_parado")
                    },
                );
            }
        });
        ui.add_space(10.0);
        let i = self
            .sel
            .unwrap_or(m.atual)
            .min(m.fases.len().saturating_sub(1));
        if m.fases.is_empty() {
            return None;
        }
        let atual = m.atual;
        let encerrado = m.encerrado;
        let pend = m.pendencias(i);
        let mut remover = false;
        {
            let f = &mut m.fases[i];
            ui.heading(fx(
                "fas-fase_titulo",
                &[("n", ((i + 1) as i64).into()), ("nome", sx(f.nome.clone()))],
            ));
            egui::Grid::new("fase_campos")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label(tx("fas-nome"));
                    ui.add(egui::TextEdit::singleline(&mut f.nome).desired_width(260.0));
                    ui.end_row();
                    ui.label(tx("fas-objetivo"));
                    ui.add(egui::TextEdit::singleline(&mut f.objetivo).desired_width(420.0));
                    ui.end_row();
                    ui.label(tx("fas-inicio"));
                    ui.add(
                        egui::TextEdit::singleline(&mut f.inicio_previsto)
                            .hint_text("AAAA-MM-DD")
                            .desired_width(110.0),
                    );
                    ui.end_row();
                    ui.label(tx("fas-fim"));
                    ui.add(
                        egui::TextEdit::singleline(&mut f.fim_previsto)
                            .hint_text("AAAA-MM-DD")
                            .desired_width(110.0),
                    );
                    ui.end_row();
                });

            ui.add_space(8.0);
            ui.strong(tx("fas-entregas"));
            let mut tirar = None;
            egui::Grid::new("entregas")
                .striped(true)
                .num_columns(5)
                .show(ui, |ui| {
                    for (k, e) in f.entregas.iter_mut().enumerate() {
                        ui.checkbox(&mut e.feita, "");
                        ui.push_id(("en", k), |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut e.nome)
                                    .hint_text(tx("fas-entrega_dica"))
                                    .desired_width(220.0),
                            )
                        });
                        ui.push_id(("er", k), |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut e.responsavel)
                                    .hint_text(tx("fas-responsavel"))
                                    .desired_width(120.0),
                            )
                        });
                        ui.push_id(("ed", k), |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut e.documento)
                                    .hint_text(tx("fas-documento"))
                                    .desired_width(200.0),
                            )
                        });
                        if ui.small_button("×").clicked() {
                            tirar = Some(k);
                        }
                        ui.end_row();
                    }
                });
            if let Some(k) = tirar {
                f.entregas.remove(k);
            }
            if ui.button(tx("fas-nova_entrega")).clicked() {
                f.entregas.push(Entrega::default());
            }

            ui.add_space(8.0);
            ui.strong(tx("fas-checklist"));
            let mut tirar = None;
            for (k, c) in f.checklist.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut c.ok, "");
                    ui.push_id(("ck", k), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut c.texto).desired_width(420.0))
                    });
                    if ui.small_button("×").clicked() {
                        tirar = Some(k);
                    }
                });
            }
            if let Some(k) = tirar {
                f.checklist.remove(k);
            }
            if ui.button(tx("fas-novo_item")).clicked() {
                f.checklist.push(ItemChecklist::default());
            }

            ui.add_space(8.0);
            ui.strong(tx("fas-aprovadores"));
            let mut tirar = None;
            for (k, a) in f.aprovadores.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.push_id(("ap", k), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut a.nome)
                                .hint_text(tx("fas-aprovador_dica"))
                                .desired_width(200.0),
                        )
                    });
                    let mut aprovou = a.aprovou == Some(true);
                    if ui.checkbox(&mut aprovou, tx("fas-aprovou")).changed() {
                        a.aprovou = aprovou.then_some(true);
                        a.data = if aprovou { hoje() } else { String::new() };
                    }
                    if !a.data.is_empty() {
                        ui.label(RichText::new(&a.data).weak());
                    }
                    if ui.small_button("×").clicked() {
                        tirar = Some(k);
                    }
                });
            }
            if let Some(k) = tirar {
                f.aprovadores.remove(k);
            }
            ui.horizontal(|ui| {
                if ui.button(tx("fas-novo_aprovador")).clicked() {
                    f.aprovadores.push(Aprovador::default());
                }
                if i != atual && ui.button(tx("fas-remover_fase")).clicked() {
                    remover = true;
                }
            });
        }

        if i == atual && !encerrado {
            ui.add_space(12.0);
            egui::Frame::group(ui.style())
                .stroke(Stroke::new(1.5, cor))
                .show(ui, |ui| {
                    ui.strong(tx("fas-portao"));
                    if pend.is_empty() {
                        ui.colored_label(
                            Color32::from_rgb(115, 217, 128),
                            tx("fas-sem_pendencias"),
                        );
                    } else {
                        ui.label(fx("fas-pendencias", &[("n", (pend.len() as i64).into())]));
                        for pd in &pend {
                            let t = match pd {
                                Pendencia::Entrega(n) => {
                                    fx("fas-pend_entrega", &[("nome", sx(n.clone()))])
                                }
                                Pendencia::Checklist(n) => {
                                    fx("fas-pend_checklist", &[("nome", sx(n.clone()))])
                                }
                                Pendencia::Aprovador(n) => {
                                    fx("fas-pend_aprovador", &[("nome", sx(n.clone()))])
                                }
                            };
                            ui.label(format!("• {t}"));
                        }
                    }
                    ui.horizontal(|ui| {
                        escolha(
                            ui,
                            "decisao",
                            &mut self.decisao,
                            &Decisao::TODAS,
                            widgets::nome_decisao,
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.justificativa)
                                .hint_text(tx("fas-justificativa"))
                                .desired_width(360.0),
                        );
                        if ui.button(tx("fas-registrar_decisao")).clicked() {
                            match p.fases.decidir(
                                self.decisao,
                                autor,
                                &hoje(),
                                self.justificativa.trim(),
                            ) {
                                Ok(()) => {
                                    msg = Some(Ok(tx("fas-decisao_registrada").to_string()));
                                    self.justificativa.clear();
                                    self.sel = None;
                                }
                                Err(e) => msg = Some(Err(e.to_string())),
                            }
                        }
                    });
                });
        }
        if remover {
            let m = &mut p.fases;
            m.fases.remove(i);
            if m.atual > i {
                m.atual -= 1;
            }
            self.sel = None;
        }

        ui.add_space(12.0);
        ui.strong(tx("fas-linha_do_tempo"));
        let m = &p.fases;
        if m.decisoes.is_empty() {
            ui.label(RichText::new(tx("fas-sem_decisoes")).weak());
        }
        for d in m.decisoes.iter().rev() {
            let nome = m.fases.get(d.fase).map_or("?", |f| f.nome.as_str());
            let mut linha = format!(
                "{} · {} · {} · {}",
                d.data,
                nome,
                widgets::nome_decisao(d.decisao),
                d.quem
            );
            if !d.justificativa.is_empty() {
                linha.push_str(&format!(" · {}", d.justificativa));
            }
            ui.label(linha);
        }
        msg
    }
}

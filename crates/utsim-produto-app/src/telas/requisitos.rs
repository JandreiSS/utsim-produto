//! Requisitos (lista em árvore e o editor), rastreabilidade e pedidos de mudança.

use eframe::egui::{self, Color32, RichText, Ui};
use utsim_produto_core::requisitos::{
    Especificacao, EstadoPedido, EstadoRequisito, MetodoVerificacao, Prioridade, Resultado,
    Verificacao,
};
use utsim_produto_core::{Id, Projeto, TipoRequisito};

use super::Msg;
use crate::app::{Tela, hoje};
use crate::texto::{fx, sx, tx};
use crate::widgets::{self, escolha, opcional, titulo};

#[derive(Default)]
pub struct Estado {
    pub sel: Option<Id>,
    novo_tipo: TipoRequisito,
    novo_titulo: String,
    filtro: Option<TipoRequisito>,
    resumo: String,
    novo_pedido: String,
    pedido_sel: Option<Id>,
    /// A tela pede para ir a outra (clique num requisito da rastreabilidade).
    pub ir_para: Option<Tela>,
}

impl Estado {
    pub fn requisitos(&mut self, ui: &mut Ui, p: &mut Projeto, autor: &str) -> Msg {
        titulo(ui, tx("req-titulo"), tx("req-explicacao"));
        let mut msg = None;
        ui.horizontal(|ui| {
            escolha(
                ui,
                "novo_tipo",
                &mut self.novo_tipo,
                &TipoRequisito::TODOS,
                widgets::nome_tipo_req,
            );
            let r = ui.add(
                egui::TextEdit::singleline(&mut self.novo_titulo)
                    .hint_text(tx("req-novo_dica"))
                    .desired_width(360.0),
            );
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button(tx("req-adicionar")).clicked() || enter)
                && !self.novo_titulo.trim().is_empty()
            {
                let id = p.novo_requisito(self.novo_tipo, self.novo_titulo.trim());
                // Um requisito novo fica abaixo do selecionado.
                if let Some(s) = self.sel {
                    let _ = p.definir_pai(id, Some(s));
                }
                self.sel = Some(id);
                self.novo_titulo.clear();
            }
            ui.separator();
            ui.label(tx("req-filtro"));
            egui::ComboBox::from_id_salt("filtro")
                .selected_text(self.filtro.map_or(tx("req-todos"), widgets::nome_tipo_req))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.filtro, None, tx("req-todos"));
                    for t in TipoRequisito::TODOS {
                        ui.selectable_value(&mut self.filtro, Some(t), widgets::nome_tipo_req(t));
                    }
                });
        });
        ui.add_space(6.0);
        if p.requisitos.is_empty() {
            ui.label(RichText::new(tx("req-vazio")).weak());
            return None;
        }
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(360.0);
                let mut lista = Vec::new();
                arvore(p, None, 0, &mut lista);
                for (nivel, id) in lista {
                    let Some(r) = p.requisito(id) else { continue };
                    if self.filtro.is_some_and(|f| f != r.tipo) {
                        continue;
                    }
                    ui.horizontal(|ui| {
                        ui.add_space(16.0 * nivel as f32);
                        let texto = format!("{}  {}", r.codigo, r.titulo);
                        let rt = if r.estado == EstadoRequisito::Rejeitado {
                            RichText::new(texto).strikethrough().weak()
                        } else {
                            RichText::new(texto)
                        };
                        if ui.selectable_label(self.sel == Some(id), rt).clicked() {
                            self.sel = Some(id);
                            self.resumo.clear();
                        }
                        ui.label(RichText::new(widgets::nome_estado(r.estado)).small().weak());
                    });
                }
            });
            ui.separator();
            ui.vertical(|ui| {
                if let Some(id) = self.sel.filter(|id| p.requisito(*id).is_some()) {
                    msg = self.editor(ui, p, id, autor);
                } else {
                    ui.label(RichText::new(tx("req-escolha")).weak());
                }
            });
        });
        msg
    }

    fn editor(&mut self, ui: &mut Ui, p: &mut Projeto, id: Id, autor: &str) -> Msg {
        let mut msg = None;
        let pais: Vec<(Id, String)> = p
            .requisitos
            .iter()
            .filter(|r| r.id != id && p.pode_ser_pai(id, r.id))
            .map(|r| (r.id, format!("{} {}", r.codigo, r.titulo)))
            .collect();
        let caracteristicas: Vec<(Id, String)> = p
            .caracteristicas
            .iter()
            .map(|c| (c.id, c.nome.clone()))
            .collect();
        let mut novo_pai = None;
        let mut excluir = false;
        let mut novo_id_spec = false;
        let mut novo_id_verif = false;
        let r = p.requisito_mut(id).expect("existe");
        let congelado = r.estado.congelado();
        ui.heading(format!("{} · v{}", r.codigo, r.versao));
        if congelado {
            ui.colored_label(Color32::from_rgb(250, 204, 89), tx("req-congelado"));
        }
        ui.add_enabled_ui(!congelado, |ui| {
            egui::Grid::new("req_campos")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label(tx("req-campo_titulo"));
                    ui.add(egui::TextEdit::singleline(&mut r.titulo).desired_width(420.0));
                    ui.end_row();
                    ui.label(tx("req-campo_tipo"));
                    escolha(
                        ui,
                        "tipo",
                        &mut r.tipo,
                        &TipoRequisito::TODOS,
                        widgets::nome_tipo_req,
                    );
                    ui.end_row();
                    ui.label(tx("req-campo_prioridade"));
                    escolha(
                        ui,
                        "prio",
                        &mut r.prioridade,
                        &Prioridade::TODAS,
                        widgets::nome_prioridade,
                    );
                    ui.end_row();
                    ui.label(tx("req-campo_pai"));
                    let atual = r
                        .pai
                        .and_then(|x| pais.iter().find(|(i, _)| *i == x))
                        .map_or(tx("req-sem_pai").to_string(), |(_, n)| n.clone());
                    egui::ComboBox::from_id_salt("pai")
                        .selected_text(atual)
                        .width(300.0)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(r.pai.is_none(), tx("req-sem_pai"))
                                .clicked()
                            {
                                novo_pai = Some(None);
                            }
                            for (i, n) in &pais {
                                if ui.selectable_label(r.pai == Some(*i), n).clicked() {
                                    novo_pai = Some(Some(*i));
                                }
                            }
                        });
                    ui.end_row();
                    ui.label(tx("req-campo_fonte"));
                    ui.add(egui::TextEdit::singleline(&mut r.fonte).desired_width(420.0));
                    ui.end_row();
                    ui.label(tx("req-campo_texto"));
                    ui.add(
                        egui::TextEdit::multiline(&mut r.texto)
                            .desired_rows(3)
                            .desired_width(420.0),
                    );
                    ui.end_row();
                    ui.label(tx("req-campo_criterio"));
                    ui.add(
                        egui::TextEdit::multiline(&mut r.criterio_aceitacao)
                            .desired_rows(2)
                            .desired_width(420.0),
                    );
                    ui.end_row();
                });
        });
        ui.horizontal(|ui| {
            ui.label(tx("req-campo_estado"));
            escolha(
                ui,
                "estado",
                &mut r.estado,
                &EstadoRequisito::TODOS,
                widgets::nome_estado,
            );
            if ui.button(tx("req-excluir")).clicked() {
                excluir = true;
            }
        });

        ui.add_space(10.0);
        ui.strong(tx("req-especificacoes"));
        ui.add_enabled_ui(!congelado, |ui| {
            let mut tirar = None;
            egui::Grid::new("specs")
                .striped(true)
                .num_columns(7)
                .show(ui, |ui| {
                    for h in [
                        "req-spec_descricao",
                        "req-spec_alvo",
                        "req-spec_lie",
                        "req-spec_lse",
                        "req-spec_unidade",
                        "req-spec_caracteristica",
                        "",
                    ] {
                        ui.label(RichText::new(if h.is_empty() { "" } else { tx(h) }).weak());
                    }
                    ui.end_row();
                    for (k, e) in r.especificacoes.iter_mut().enumerate() {
                        ui.push_id(("spec", e.id), |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut e.descricao).desired_width(180.0),
                            );
                        });
                        ui.push_id(("alvo", e.id), |ui| {
                            ui.horizontal(|ui| opcional(ui, &mut e.alvo, 0.0))
                        });
                        ui.push_id(("lie", e.id), |ui| {
                            ui.horizontal(|ui| opcional(ui, &mut e.lie, 0.0))
                        });
                        ui.push_id(("lse", e.id), |ui| {
                            ui.horizontal(|ui| opcional(ui, &mut e.lse, 0.0))
                        });
                        ui.push_id(("un", e.id), |ui| {
                            ui.add(egui::TextEdit::singleline(&mut e.unidade).desired_width(50.0));
                        });
                        let atual = e
                            .caracteristica
                            .and_then(|c| caracteristicas.iter().find(|(i, _)| *i == c))
                            .map_or("—".to_string(), |(_, n)| n.clone());
                        egui::ComboBox::from_id_salt(("car", e.id))
                            .selected_text(atual)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut e.caracteristica, None, "—");
                                for (i, n) in &caracteristicas {
                                    ui.selectable_value(&mut e.caracteristica, Some(*i), n);
                                }
                            });
                        if ui.small_button("×").clicked() {
                            tirar = Some(k);
                        }
                        ui.end_row();
                    }
                });
            if let Some(k) = tirar {
                r.especificacoes.remove(k);
            }
            if ui.button(tx("req-nova_spec")).clicked() {
                novo_id_spec = true;
            }
        });

        ui.add_space(10.0);
        ui.strong(tx("req-verificacoes"));
        let specs: Vec<(Id, String)> = r
            .especificacoes
            .iter()
            .map(|e| (e.id, e.descricao.clone()))
            .collect();
        let mut tirar = None;
        egui::Grid::new("verifs")
            .striped(true)
            .num_columns(7)
            .show(ui, |ui| {
                for h in [
                    "req-ver_metodo",
                    "req-ver_descricao",
                    "req-ver_spec",
                    "req-ver_resultado",
                    "req-ver_data",
                    "req-ver_responsavel",
                    "",
                ] {
                    ui.label(RichText::new(if h.is_empty() { "" } else { tx(h) }).weak());
                }
                ui.end_row();
                for (k, v) in r.verificacoes.iter_mut().enumerate() {
                    escolha(
                        ui,
                        ("met", v.id),
                        &mut v.metodo,
                        &MetodoVerificacao::TODOS,
                        widgets::nome_metodo,
                    );
                    ui.push_id(("vd", v.id), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut v.descricao).desired_width(180.0));
                    });
                    let atual = v
                        .especificacao
                        .and_then(|c| specs.iter().find(|(i, _)| *i == c))
                        .map_or(tx("req-ver_todo"), |(_, n)| n.as_str())
                        .to_string();
                    egui::ComboBox::from_id_salt(("vs", v.id))
                        .selected_text(atual)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut v.especificacao, None, tx("req-ver_todo"));
                            for (i, n) in &specs {
                                ui.selectable_value(&mut v.especificacao, Some(*i), n);
                            }
                        });
                    escolha(
                        ui,
                        ("res", v.id),
                        &mut v.resultado,
                        &Resultado::TODOS,
                        widgets::nome_resultado,
                    );
                    ui.push_id(("vdt", v.id), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut v.data).desired_width(90.0));
                    });
                    ui.push_id(("vr", v.id), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut v.responsavel).desired_width(100.0));
                    });
                    if ui.small_button("×").clicked() {
                        tirar = Some(k);
                    }
                    ui.end_row();
                }
            });
        if let Some(k) = tirar {
            r.verificacoes.remove(k);
        }
        if ui.button(tx("req-nova_verif")).clicked() {
            novo_id_verif = true;
        }

        ui.add_space(10.0);
        ui.strong(tx("req-historico"));
        if r.historico.is_empty() {
            ui.label(RichText::new(tx("req-sem_historico")).weak());
        }
        for h in r.historico.iter().rev() {
            ui.label(format!(
                "v{} · {} · {} · {}",
                h.versao, h.data, h.autor, h.resumo
            ));
        }
        let mut registrar = false;
        if !congelado {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.resumo)
                        .hint_text(tx("req-resumo_dica"))
                        .desired_width(320.0),
                );
                registrar = ui
                    .add_enabled(
                        !self.resumo.trim().is_empty(),
                        egui::Button::new(tx("req-registrar")),
                    )
                    .clicked();
            });
        }

        // Agora, com o requisito solto, as mudanças que pedem o projeto inteiro.
        if let Some(pai) = novo_pai
            && let Err(e) = p.definir_pai(id, pai)
        {
            msg = Some(Err(e.to_string()));
        }
        if novo_id_spec {
            let nid = p.novo_id();
            if let Some(r) = p.requisito_mut(id) {
                r.especificacoes.push(Especificacao {
                    id: nid,
                    ..Default::default()
                });
            }
        }
        if novo_id_verif {
            let nid = p.novo_id();
            if let Some(r) = p.requisito_mut(id) {
                r.verificacoes.push(Verificacao {
                    id: nid,
                    data: hoje(),
                    responsavel: autor.to_string(),
                    ..Default::default()
                });
            }
        }
        if registrar {
            match p.registrar_alteracao(id, autor, &hoje(), self.resumo.trim(), None) {
                Ok(v) => {
                    msg = Some(Ok(fx("req-registrado", &[("versao", (v as i64).into())])));
                    self.resumo.clear();
                }
                Err(e) => msg = Some(Err(e.to_string())),
            }
        }
        if excluir {
            p.requisitos.retain(|r| r.id != id);
            for r in &mut p.requisitos {
                if r.pai == Some(id) {
                    r.pai = None;
                }
            }
            for m in &mut p.mudancas {
                m.requisitos.retain(|r| *r != id);
            }
            self.sel = None;
        }
        msg
    }

    pub fn mudancas(&mut self, ui: &mut Ui, p: &mut Projeto, autor: &str) -> Msg {
        titulo(ui, tx("pm-titulo"), tx("pm-explicacao"));
        let mut msg = None;
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.novo_pedido)
                    .hint_text(tx("pm-novo_dica"))
                    .desired_width(360.0),
            );
            if ui.button(tx("pm-abrir")).clicked() && !self.novo_pedido.trim().is_empty() {
                let id = p.novo_pedido_mudanca(self.novo_pedido.trim(), autor, &hoje());
                self.pedido_sel = Some(id);
                self.novo_pedido.clear();
            }
        });
        ui.add_space(6.0);
        if p.mudancas.is_empty() {
            ui.label(RichText::new(tx("pm-vazio")).weak());
            return None;
        }
        let reqs: Vec<(Id, String)> = p
            .requisitos
            .iter()
            .map(|r| (r.id, format!("{} {}", r.codigo, r.titulo)))
            .collect();
        let mut decidir = None;
        for m in &mut p.mudancas {
            let aberto = m.estado == EstadoPedido::Aberto;
            egui::CollapsingHeader::new(format!(
                "{}  {}  ·  {}",
                m.codigo,
                m.titulo,
                widgets::nome_pedido(m.estado)
            ))
            .id_salt(("pm", m.id))
            .default_open(self.pedido_sel == Some(m.id))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(fx(
                        "pm-aberto_por",
                        &[("autor", sx(m.autor.clone())), ("data", sx(m.data.clone()))],
                    ))
                    .weak(),
                );
                ui.add_enabled_ui(aberto, |ui| {
                    ui.label(tx("pm-motivo"));
                    ui.add(
                        egui::TextEdit::multiline(&mut m.motivo)
                            .desired_rows(2)
                            .desired_width(520.0),
                    );
                    ui.label(tx("pm-impacto"));
                    ui.add(
                        egui::TextEdit::multiline(&mut m.impacto)
                            .desired_rows(2)
                            .desired_width(520.0),
                    );
                    ui.label(tx("pm-requisitos"));
                    ui.horizontal_wrapped(|ui| {
                        for (i, n) in &reqs {
                            let mut marcado = m.requisitos.contains(i);
                            if ui.checkbox(&mut marcado, n).changed() {
                                if marcado {
                                    m.requisitos.push(*i);
                                } else {
                                    m.requisitos.retain(|x| x != i);
                                }
                            }
                        }
                    });
                });
                if aberto {
                    ui.horizontal(|ui| {
                        if ui.button(tx("pm-aprovar")).clicked() {
                            decidir = Some((m.id, true));
                        }
                        if ui.button(tx("pm-rejeitar")).clicked() {
                            decidir = Some((m.id, false));
                        }
                    });
                } else {
                    ui.label(fx(
                        "pm-decidido",
                        &[
                            ("quem", sx(m.decidido_por.clone())),
                            ("data", sx(m.decidido_em.clone())),
                        ],
                    ));
                }
            });
        }
        if let Some((id, aprovar)) = decidir {
            msg = Some(
                p.decidir_pedido(id, aprovar, autor, &hoje())
                    .map(|_| tx("pm-decisao_registrada").to_string())
                    .map_err(|e| e.to_string()),
            );
        }
        msg
    }
}

/// A árvore dos requisitos em profundidade: `(nível, id)`.
fn arvore(p: &Projeto, pai: Option<Id>, nivel: usize, saida: &mut Vec<(usize, Id)>) {
    if nivel > 32 {
        return;
    }
    for id in p.filhos(pai) {
        saida.push((nivel, id));
        arvore(p, Some(id), nivel + 1, saida);
    }
}

/// A matriz requisito → especificação → verificação e o resumo do que falta.
pub fn rastreabilidade(ui: &mut Ui, p: &mut Projeto, estado: &mut Estado) {
    titulo(ui, tx("ras-titulo"), tx("ras-explicacao"));
    let l = p.lacunas();
    ui.horizontal(|ui| {
        ui.label(fx(
            "ras-cobertura",
            &[("pct", sx(format!("{:.0}", 100.0 * l.cobertura())))],
        ));
        ui.separator();
        ui.label(fx(
            "ras-sem_spec",
            &[("n", (l.sem_especificacao.len() as i64).into())],
        ));
        ui.separator();
        ui.label(fx(
            "ras-sem_verif",
            &[("n", (l.sem_verificacao.len() as i64).into())],
        ));
        ui.separator();
        ui.label(fx(
            "ras-com_falha",
            &[("n", (l.com_falha.len() as i64).into())],
        ));
    });
    ui.add_space(8.0);
    if p.requisitos.is_empty() {
        ui.label(RichText::new(tx("req-vazio")).weak());
        return;
    }
    let verde = Color32::from_rgb(115, 217, 128);
    let vermelho = Color32::from_rgb(255, 115, 107);
    let amarelo = Color32::from_rgb(250, 204, 89);
    egui::Grid::new("rastreabilidade")
        .striped(true)
        .num_columns(4)
        .spacing([16.0, 4.0])
        .show(ui, |ui| {
            for h in [
                "ras-requisito",
                "ras-estado",
                "ras-especificacao",
                "ras-verificacao",
            ] {
                ui.strong(tx(h));
            }
            ui.end_row();
            for r in &p.requisitos {
                if ui.link(format!("{} {}", r.codigo, r.titulo)).clicked() {
                    estado.sel = Some(r.id);
                    estado.ir_para = Some(Tela::Requisitos);
                }
                ui.label(widgets::nome_estado(r.estado));
                if r.especificacoes.is_empty() {
                    ui.colored_label(amarelo, tx("ras-falta_spec"));
                    ui.label("");
                    ui.end_row();
                    continue;
                }
                let mut primeira = true;
                for e in &r.especificacoes {
                    if !primeira {
                        ui.label("");
                        ui.label("");
                    }
                    primeira = false;
                    let limites = match (e.lie, e.lse) {
                        (Some(a), Some(b)) => format!(" [{a} – {b}] {}", e.unidade),
                        (Some(a), None) => format!(" ≥ {a} {}", e.unidade),
                        (None, Some(b)) => format!(" ≤ {b} {}", e.unidade),
                        (None, None) => String::new(),
                    };
                    ui.label(format!("{}{limites}", e.descricao));
                    let vs: Vec<_> = r
                        .verificacoes
                        .iter()
                        .filter(|v| v.especificacao == Some(e.id))
                        .collect();
                    if vs.is_empty() {
                        ui.colored_label(amarelo, tx("ras-falta_verif"));
                    } else {
                        ui.horizontal(|ui| {
                            for v in vs {
                                let cor = match v.resultado {
                                    Resultado::Passou => verde,
                                    Resultado::Falhou => vermelho,
                                    Resultado::Pendente => ui.visuals().weak_text_color(),
                                };
                                ui.colored_label(
                                    cor,
                                    format!(
                                        "{} · {}",
                                        widgets::nome_metodo(v.metodo),
                                        widgets::nome_resultado(v.resultado)
                                    ),
                                );
                            }
                        });
                    }
                    ui.end_row();
                }
            }
        });
}

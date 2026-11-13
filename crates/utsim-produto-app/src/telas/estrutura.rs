//! A estrutura do produto (itens e lista de materiais em vários níveis, com a explosão) e
//! as variantes.

use eframe::egui::{self, RichText, Ui};
use utsim_produto_core::{Componente, Id, Projeto, TipoItem, Troca};

use super::Msg;
use crate::texto::{fx, sx, tx};
use crate::widgets::{self, escolha, titulo};

#[derive(Default)]
pub struct Estado {
    pub sel: Option<Id>,
    novo_nome: String,
    novo_tipo: TipoItem,
    comp: Option<Id>,
    comp_qtd: f64,
    nova_variante: String,
}

/// Uma lista de escolha de item.
fn escolher_item(
    ui: &mut Ui,
    id: impl egui::AsIdSalt,
    p: &Projeto,
    valor: &mut Option<Id>,
    vazio: &str,
) {
    let atual = valor.map_or(vazio.to_string(), |i| p.nome_item(i));
    egui::ComboBox::from_id_salt(id)
        .selected_text(atual)
        .width(220.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(valor, None, vazio);
            for it in &p.itens {
                ui.selectable_value(valor, Some(it.id), p.nome_item(it.id));
            }
        });
}

impl Estado {
    pub fn estrutura(&mut self, ui: &mut Ui, p: &mut Projeto) -> Msg {
        titulo(ui, tx("est-titulo"), tx("est-explicacao"));
        let mut msg = None;
        ui.horizontal(|ui| {
            escolha(
                ui,
                "novo_tipo_item",
                &mut self.novo_tipo,
                &TipoItem::TODOS,
                widgets::nome_tipo_item,
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.novo_nome)
                    .hint_text(tx("est-novo_dica"))
                    .desired_width(280.0),
            );
            if ui.button(tx("est-adicionar")).clicked() && !self.novo_nome.trim().is_empty() {
                let id = p.novo_item(self.novo_nome.trim(), self.novo_tipo);
                // Um item novo entra como componente do item escolhido.
                if let Some(s) = self.sel
                    && let Err(e) = p.adicionar_componente(s, id, 1.0)
                {
                    msg = Some(Err(e.to_string()));
                }
                self.sel = Some(id);
                self.novo_nome.clear();
            }
        });
        ui.add_space(6.0);
        if p.itens.is_empty() {
            ui.label(RichText::new(tx("est-vazio")).weak());
            return msg;
        }
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(300.0);
                for t in TipoItem::TODOS {
                    let ids: Vec<Id> = p
                        .itens
                        .iter()
                        .filter(|i| i.tipo == t)
                        .map(|i| i.id)
                        .collect();
                    if ids.is_empty() {
                        continue;
                    }
                    ui.label(RichText::new(widgets::nome_tipo_item(t)).weak());
                    for id in ids {
                        if ui
                            .selectable_label(self.sel == Some(id), p.nome_item(id))
                            .clicked()
                        {
                            self.sel = Some(id);
                        }
                    }
                    ui.add_space(4.0);
                }
            });
            ui.separator();
            ui.vertical(|ui| {
                if let Some(id) = self.sel.filter(|i| p.item(*i).is_some()) {
                    if let Some(m) = self.editor(ui, p, id) {
                        msg = Some(m);
                    }
                } else {
                    ui.label(RichText::new(tx("est-escolha")).weak());
                }
            });
        });
        msg
    }

    fn editor(&mut self, ui: &mut Ui, p: &mut Projeto, id: Id) -> Msg {
        let mut msg = None;
        let mut excluir = false;
        let nomes: Vec<(Id, String, String)> = p
            .itens
            .iter()
            .map(|i| (i.id, p.nome_item(i.id), i.unidade.clone()))
            .collect();
        {
            let it = p.item_mut(id).expect("existe");
            egui::Grid::new("item_campos")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label(tx("est-codigo"));
                    ui.add(egui::TextEdit::singleline(&mut it.codigo).desired_width(120.0));
                    ui.end_row();
                    ui.label(tx("est-nome"));
                    ui.add(egui::TextEdit::singleline(&mut it.nome).desired_width(300.0));
                    ui.end_row();
                    ui.label(tx("est-tipo"));
                    escolha(
                        ui,
                        "tipo_item",
                        &mut it.tipo,
                        &TipoItem::TODOS,
                        widgets::nome_tipo_item,
                    );
                    ui.end_row();
                    ui.label(tx("est-unidade"));
                    ui.add(egui::TextEdit::singleline(&mut it.unidade).desired_width(60.0));
                    ui.end_row();
                    ui.label(tx("est-cor"));
                    let mut c = it.cor.clone().unwrap_or_default();
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut c)
                                .hint_text("#rrggbb")
                                .desired_width(90.0),
                        )
                        .changed()
                    {
                        it.cor = (!c.trim().is_empty()).then(|| c.trim().to_string());
                    }
                    ui.end_row();
                });
            ui.add_space(8.0);
            ui.strong(tx("est-componentes"));
            let mut tirar = None;
            egui::Grid::new("componentes")
                .striped(true)
                .num_columns(4)
                .show(ui, |ui| {
                    for (k, c) in it.componentes.iter_mut().enumerate() {
                        let (nome, un) = nomes
                            .iter()
                            .find(|(i, _, _)| *i == c.item)
                            .map_or((format!("#{}", c.item), String::new()), |(_, n, u)| {
                                (n.clone(), u.clone())
                            });
                        ui.label(nome);
                        ui.add(
                            egui::DragValue::new(&mut c.quantidade)
                                .speed(0.1)
                                .range(0.0001..=f64::MAX),
                        );
                        ui.label(un);
                        if ui.small_button("×").clicked() {
                            tirar = Some(k);
                        }
                        ui.end_row();
                    }
                });
            if let Some(k) = tirar {
                it.componentes.remove(k);
            }
        }
        ui.horizontal(|ui| {
            escolher_item(ui, "comp", p, &mut self.comp, tx("est-escolha_componente"));
            if self.comp_qtd <= 0.0 {
                self.comp_qtd = 1.0;
            }
            ui.add(
                egui::DragValue::new(&mut self.comp_qtd)
                    .speed(0.1)
                    .range(0.0001..=f64::MAX),
            );
            if ui.button(tx("est-por_componente")).clicked()
                && let Some(c) = self.comp
            {
                match p.adicionar_componente(id, c, self.comp_qtd) {
                    Ok(()) => self.comp = None,
                    Err(e) => msg = Some(Err(e.to_string())),
                }
            }
        });
        ui.add_space(8.0);
        if ui.button(tx("est-excluir")).clicked() {
            excluir = true;
        }

        let explosao = p.explodir(id, None);
        if explosao.len() > 1 {
            ui.add_space(10.0);
            ui.strong(tx("est-explosao"));
            egui::Grid::new("explosao")
                .striped(true)
                .num_columns(3)
                .show(ui, |ui| {
                    for h in ["est-nivel", "est-item", "est-qtd_por_unidade"] {
                        ui.label(RichText::new(tx(h)).weak());
                    }
                    ui.end_row();
                    for l in &explosao {
                        ui.label(l.nivel.to_string());
                        ui.horizontal(|ui| {
                            ui.add_space(14.0 * l.nivel as f32);
                            ui.label(p.nome_item(l.item));
                        });
                        let un = p.item(l.item).map_or("", |i| i.unidade.as_str());
                        ui.label(format!(
                            "{} {un}",
                            utsim_idiomas::marca_decimal(&format!("{}", l.quantidade))
                        ));
                        ui.end_row();
                    }
                });
        }
        if excluir {
            p.remover_item(id);
            self.sel = None;
        }
        msg
    }

    pub fn variantes(&mut self, ui: &mut Ui, p: &mut Projeto) {
        titulo(ui, tx("var-titulo"), tx("var-explicacao"));
        let produtos: Vec<Id> = p
            .itens
            .iter()
            .filter(|i| i.tipo == TipoItem::Produto)
            .map(|i| i.id)
            .collect();
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.nova_variante)
                    .hint_text(tx("var-nova_dica"))
                    .desired_width(260.0),
            );
            let pode = !produtos.is_empty() && !self.nova_variante.trim().is_empty();
            if ui
                .add_enabled(pode, egui::Button::new(tx("var-adicionar")))
                .clicked()
            {
                p.nova_variante(self.nova_variante.trim(), produtos[0]);
                self.nova_variante.clear();
            }
            if produtos.is_empty() {
                ui.label(RichText::new(tx("var-sem_produto")).weak());
            }
        });
        ui.add_space(6.0);
        if p.variantes.is_empty() {
            ui.label(RichText::new(tx("var-vazio")).weak());
            return;
        }
        let total: f64 = p.variantes.iter().map(|v| v.demanda.max(0.0)).sum();
        let copia = p.clone();
        let mut remover = None;
        for v in &mut p.variantes {
            egui::CollapsingHeader::new(&v.nome)
                .id_salt(("var", v.id))
                .default_open(true)
                .show(ui, |ui| {
                    egui::Grid::new(("var_campos", v.id))
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(tx("var-nome"));
                            ui.add(egui::TextEdit::singleline(&mut v.nome).desired_width(240.0));
                            ui.end_row();
                            ui.label(tx("var-produto"));
                            let mut prod = Some(v.produto);
                            let atual = copia.nome_item(v.produto);
                            egui::ComboBox::from_id_salt(("vp", v.id))
                                .selected_text(atual)
                                .show_ui(ui, |ui| {
                                    for &i in &produtos {
                                        ui.selectable_value(&mut prod, Some(i), copia.nome_item(i));
                                    }
                                });
                            if let Some(x) = prod {
                                v.produto = x;
                            }
                            ui.end_row();
                            ui.label(tx("var-demanda"));
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::DragValue::new(&mut v.demanda)
                                        .speed(0.1)
                                        .range(0.0..=f64::MAX),
                                );
                                if total > 0.0 {
                                    ui.label(
                                        RichText::new(fx(
                                            "var-pct",
                                            &[(
                                                "pct",
                                                sx(format!(
                                                    "{:.0}",
                                                    100.0 * v.demanda.max(0.0) / total
                                                )),
                                            )],
                                        ))
                                        .weak(),
                                    );
                                }
                            });
                            ui.end_row();
                            ui.label(tx("est-cor"));
                            let mut c = v.cor.clone().unwrap_or_default();
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut c)
                                        .hint_text("#rrggbb")
                                        .desired_width(90.0),
                                )
                                .changed()
                            {
                                v.cor = (!c.trim().is_empty()).then(|| c.trim().to_string());
                            }
                            ui.end_row();
                        });
                    ui.label(RichText::new(tx("var-trocas")).strong());
                    let mut tirar = None;
                    for (k, t) in v.trocas.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            let mut de = Some(t.de);
                            escolher_item(ui, ("tde", v.id, k), &copia, &mut de, "—");
                            if let Some(d) = de {
                                t.de = d;
                            }
                            ui.label("→");
                            escolher_item(
                                ui,
                                ("tpara", v.id, k),
                                &copia,
                                &mut t.para,
                                tx("var-tirar"),
                            );
                            if ui.small_button("×").clicked() {
                                tirar = Some(k);
                            }
                        });
                    }
                    if let Some(k) = tirar {
                        v.trocas.remove(k);
                    }
                    ui.horizontal(|ui| {
                        if ui.button(tx("var-nova_troca")).clicked()
                            && let Some(c) =
                                copia.item(v.produto).and_then(|i| i.componentes.first())
                        {
                            v.trocas.push(Troca {
                                de: c.item,
                                para: None,
                            });
                        }
                        if ui.button(tx("var-novo_extra")).clicked()
                            && let Some(i) =
                                copia.itens.iter().find(|i| i.tipo != TipoItem::Produto)
                        {
                            v.extras.push(Componente {
                                item: i.id,
                                quantidade: 1.0,
                            });
                        }
                    });
                    let mut tirar = None;
                    for (k, c) in v.extras.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label("+");
                            let mut it = Some(c.item);
                            escolher_item(ui, ("ext", v.id, k), &copia, &mut it, "—");
                            if let Some(x) = it {
                                c.item = x;
                            }
                            ui.add(
                                egui::DragValue::new(&mut c.quantidade)
                                    .speed(0.1)
                                    .range(0.0001..=f64::MAX),
                            );
                            if ui.small_button("×").clicked() {
                                tirar = Some(k);
                            }
                        });
                    }
                    if let Some(k) = tirar {
                        v.extras.remove(k);
                    }
                    if ui.button(tx("var-excluir")).clicked() {
                        remover = Some(v.id);
                    }
                });
        }
        if let Some(id) = remover {
            p.variantes.retain(|v| v.id != id);
            for o in &mut p.operacoes {
                o.tempos_variante.retain(|(v, _)| *v != id);
            }
        }
    }
}

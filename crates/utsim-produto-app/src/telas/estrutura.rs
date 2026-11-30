//! A estrutura do produto (itens e lista de materiais em vários níveis, com a explosão) e
//! as variantes.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, Ui, pos2, vec2,
};
use utsim_produto_core::{Componente, Id, Projeto, TipoItem, Troca};

use super::Msg;
use crate::texto::{fx, sx, tx};
use crate::visual::tinta;
use crate::widgets::{self, escolha, titulo};

#[derive(Default)]
pub struct Estado {
    pub sel: Option<Id>,
    novo_nome: String,
    novo_tipo: TipoItem,
    comp: Option<Id>,
    comp_qtd: f64,
    nova_variante: String,
    /// O item com a exclusão pedida, à espera da confirmação.
    confirmar_excluir: Option<Id>,
    /// A tela pede para ir a outra (as variantes sem produto levam à estrutura).
    pub ir_para: Option<crate::app::Tela>,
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
            ui.add_sized(
                [280.0, 22.0],
                egui::TextEdit::singleline(&mut self.novo_nome).hint_text(tx("est-novo_dica")),
            );
            if ui.button(widgets::mais(tx("est-adicionar"))).clicked()
                && !self.novo_nome.trim().is_empty()
            {
                let id = p.novo_item(self.novo_nome.trim(), self.novo_tipo);
                // Um item novo entra como componente do item escolhido.
                if let Some(s) = self.sel
                    && let Err(e) = p.adicionar_componente(s, id, 1.0)
                {
                    msg = Some(Err(crate::texto::erro(&e)));
                }
                self.sel = Some(id);
                self.novo_nome.clear();
            }
        });
        ui.add_space(6.0);
        if p.itens.is_empty() {
            let b = crate::visual::estado_vazio(
                ui,
                utsim_ui_tema::abertura::Simbolo::Novo,
                tx("est-vazio_titulo"),
                tx("est-vazio_texto"),
                &[tx("est-primeiro_produto"), tx("app-ver_exemplo")],
            );
            match b {
                Some(0) => {
                    let id = p.novo_item(tx("est-novo_produto"), TipoItem::Produto);
                    self.sel = Some(id);
                }
                Some(1) => crate::exemplo::da_ferramenta(p),
                _ => {}
            }
            return msg;
        }
        widgets::tecla_excluir(ui, self.sel, &mut self.confirmar_excluir);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(320.0);
                if let Some(m) = self.lista(ui, p) {
                    msg = Some(m);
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
        ui.horizontal(|ui| {
            ui.heading(p.nome_item(id));
            excluir = widgets::excluir(
                ui,
                &mut self.confirmar_excluir,
                id,
                tx("est-excluir"),
                tx("est-confirmar_excluir"),
            );
        });
        {
            let it = p.item_mut(id).expect("existe");
            widgets::secao(ui, tx("est-sec_identificacao"));
            egui::Grid::new("item_campos")
                .striped(false)
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    widgets::rotulo(ui, tx("est-nome"), tx("est-nome_ajuda"));
                    ui.add_sized([300.0, 22.0], egui::TextEdit::singleline(&mut it.nome));
                    ui.end_row();
                    widgets::rotulo(ui, tx("est-tipo"), tx("est-tipo_ajuda"));
                    escolha(
                        ui,
                        "tipo_item",
                        &mut it.tipo,
                        &TipoItem::TODOS,
                        widgets::nome_tipo_item,
                    );
                    ui.end_row();
                    widgets::rotulo(ui, tx("est-unidade"), tx("est-unidade_ajuda"));
                    ui.add_sized([60.0, 22.0], egui::TextEdit::singleline(&mut it.unidade));
                    ui.end_row();
                });
            // O que se usa menos: o código e a cor na simulação 3D.
            egui::CollapsingHeader::new(RichText::new(tx("req-mais_detalhes")).strong())
                .id_salt(("item_mais", id))
                .show(ui, |ui| {
                    egui::Grid::new("item_mais")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            widgets::rotulo(ui, tx("est-codigo"), tx("est-codigo_ajuda"));
                            ui.add_sized([120.0, 22.0], egui::TextEdit::singleline(&mut it.codigo));
                            ui.end_row();
                            widgets::rotulo(ui, tx("est-cor"), tx("est-cor_ajuda"));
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
                });
            ui.add_space(8.0);
            widgets::secao(ui, tx("est-componentes"));
            let mut tirar = None;
            egui::Grid::new("componentes")
                .striped(false)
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
                            crate::widgets::arrasto(&mut c.quantidade)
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
        // A zona de soltar: sempre à vista, acesa durante um arrasto.
        {
            let arrastando = egui::DragAndDrop::has_payload_of_type::<ArrastoItem>(ui.ctx());
            let (r, resp) = ui.allocate_exact_size(vec2(420.0, 36.0), Sense::hover());
            let em_cima = arrastando && resp.contains_pointer();
            if arrastando {
                ui.painter().rect_filled(
                    r,
                    CornerRadius::same(6),
                    tinta(if em_cima { 80 } else { 26 }),
                );
            }
            crate::visual::tracejado(
                ui.painter(),
                r,
                if arrastando {
                    tinta(220)
                } else {
                    ui.visuals().weak_text_color()
                },
            );
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                if arrastando {
                    tx("est-soltar_aqui")
                } else {
                    tx("est-arraste_para_ca")
                },
                FontId::proportional(12.5),
                if arrastando {
                    ui.visuals().text_color()
                } else {
                    ui.visuals().weak_text_color()
                },
            );
            if let Some(a) = resp.dnd_release_payload::<ArrastoItem>()
                && let Err(e) = p.adicionar_componente(id, a.0, 1.0)
            {
                msg = Some(Err(crate::texto::erro(&e)));
            }
        }
        ui.horizontal(|ui| {
            escolher_item(ui, "comp", p, &mut self.comp, tx("est-escolha_componente"));
            if self.comp_qtd <= 0.0 {
                self.comp_qtd = 1.0;
            }
            ui.add(
                crate::widgets::arrasto(&mut self.comp_qtd)
                    .speed(0.1)
                    .range(0.0001..=f64::MAX),
            );
            if ui.button(widgets::mais(tx("est-por_componente"))).clicked()
                && let Some(c) = self.comp
            {
                match p.adicionar_componente(id, c, self.comp_qtd) {
                    Ok(()) => self.comp = None,
                    Err(e) => msg = Some(Err(crate::texto::erro(&e))),
                }
            }
        });
        ui.add_space(8.0);

        let explosao = p.explodir(id, None);
        if explosao.len() > 1 {
            crate::widgets::secao(ui, tx("est-explosao"));
            arvore_explosao(ui, p, &explosao);
        }
        if excluir {
            let nome = p.nome_item(id);
            p.remover_item(id);
            msg = Some(Ok(fx("est-excluido", &[("nome", sx(nome))])));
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
            ui.add_sized(
                [260.0, 22.0],
                egui::TextEdit::singleline(&mut self.nova_variante).hint_text(tx("var-nova_dica")),
            );
            let pode = !produtos.is_empty() && !self.nova_variante.trim().is_empty();
            if ui
                .add_enabled(pode, egui::Button::new(widgets::mais(tx("var-adicionar"))))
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
            // Sem produto, o primeiro passo é a estrutura; com produto, a primeira variante
            // nasce aqui mesmo.
            if produtos.is_empty() {
                if crate::visual::estado_vazio(
                    ui,
                    utsim_ui_tema::abertura::Simbolo::Pessoas,
                    tx("var-vazio_titulo"),
                    tx("var-sem_produto"),
                    &[tx("app-estrutura")],
                ) == Some(0)
                {
                    self.ir_para = Some(crate::app::Tela::Estrutura);
                }
            } else if crate::visual::estado_vazio(
                ui,
                utsim_ui_tema::abertura::Simbolo::Pessoas,
                tx("var-vazio_titulo"),
                tx("var-vazio"),
                &[tx("var-primeira")],
            ) == Some(0)
            {
                p.nova_variante(tx("var-nome_padrao"), produtos[0]);
            }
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
                            ui.add_sized([240.0, 22.0], egui::TextEdit::singleline(&mut v.nome));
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
                                    crate::widgets::arrasto(&mut v.demanda)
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
                        if ui.button(widgets::mais(tx("var-nova_troca"))).clicked()
                            && let Some(c) =
                                copia.item(v.produto).and_then(|i| i.componentes.first())
                        {
                            v.trocas.push(Troca {
                                de: c.item,
                                para: None,
                            });
                        }
                        if ui.button(widgets::mais(tx("var-novo_extra"))).clicked()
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
                                crate::widgets::arrasto(&mut c.quantidade)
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
                    if utsim_ui_tema::campos::botao_confirmado(
                        ui,
                        tx("var-excluir"),
                        ("variante", v.id),
                    ) {
                        remover = Some(v.id);
                    }
                });
        }
        if let Some(id) = remover {
            p.remover_variante(id);
        }
    }
}

/// O que se arrasta na lista de itens.
#[derive(Clone, Copy)]
struct ArrastoItem(Id);

/// A cor de um tipo de item.
fn cor_tipo_item(t: TipoItem) -> Color32 {
    match t {
        TipoItem::Produto => crate::COR_APP,
        TipoItem::Montagem => Color32::from_rgb(110, 160, 245),
        TipoItem::Peca => Color32::from_rgb(70, 200, 180),
        TipoItem::MateriaPrima => Color32::from_rgb(200, 170, 110),
        TipoItem::Comprado => Color32::from_rgb(180, 140, 240),
    }
}

impl Estado {
    /// A lista dos itens por tipo, desenhada. Arrastar um item para cima de outro (ou para a
    /// faixa do editor) o põe como componente dele.
    fn lista(&mut self, ui: &mut Ui, p: &mut Projeto) -> Msg {
        let mut acao: Option<(Id, Id)> = None;
        let arrasto = egui::DragAndDrop::payload::<ArrastoItem>(ui.ctx());
        let largura = ui.available_width();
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
            ui.add_space(4.0);
            ui.label(
                RichText::new(widgets::nome_tipo_item(t).to_uppercase())
                    .small()
                    .weak(),
            );
            for id in ids {
                let Some(it) = p.item(id) else { continue };
                let (rect, resp) =
                    ui.allocate_exact_size(vec2(largura, 34.0), Sense::click_and_drag());
                if resp.drag_started() {
                    egui::DragAndDrop::set_payload(ui.ctx(), ArrastoItem(id));
                }
                let alvo = arrasto.as_ref().is_some_and(|a| a.0 != id) && resp.contains_pointer();
                if let Some(a) = resp.dnd_release_payload::<ArrastoItem>()
                    && a.0 != id
                {
                    acao = Some((id, a.0));
                }
                let pnt = ui.painter();
                let corpo = rect.shrink2(vec2(0.0, 2.0));
                let fundo = if self.sel == Some(id) {
                    tinta(80)
                } else if alvo {
                    tinta(60)
                } else if resp.hovered() {
                    Color32::from_white_alpha(10)
                } else {
                    Color32::TRANSPARENT
                };
                pnt.rect_filled(corpo, CornerRadius::same(6), fundo);
                if alvo {
                    pnt.rect_stroke(
                        corpo,
                        CornerRadius::same(6),
                        Stroke::new(2.0, Color32::WHITE),
                        egui::StrokeKind::Inside,
                    );
                }
                let cor = cor_tipo_item(t);
                let quad = Rect::from_center_size(
                    pos2(corpo.left() + 16.0, corpo.center().y),
                    vec2(18.0, 18.0),
                );
                pnt.rect_filled(quad, CornerRadius::same(4), cor);
                pnt.text(
                    pos2(corpo.left() + 34.0, corpo.center().y),
                    Align2::LEFT_CENTER,
                    p.nome_item(id),
                    FontId::proportional(13.5),
                    ui.visuals().text_color(),
                );
                if !it.componentes.is_empty() {
                    pnt.text(
                        pos2(corpo.right() - 8.0, corpo.center().y),
                        Align2::RIGHT_CENTER,
                        it.componentes.len().to_string(),
                        FontId::proportional(11.5),
                        ui.visuals().weak_text_color(),
                    );
                }
                let resp = resp.on_hover_text(tx("est-dica_arrastar"));
                if resp.clicked() {
                    self.sel = Some(id);
                }
                resp.context_menu(|ui| {
                    if ui.button(tx("est-excluir")).clicked() {
                        self.sel = Some(id);
                        self.confirmar_excluir = Some(id);
                        ui.close();
                    }
                });
            }
        }
        if let (Some(a), Some(pos)) = (arrasto, ui.ctx().pointer_interact_pos()) {
            let camada = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                ui.id().with("arrasto_item"),
            ));
            let g =
                camada.layout_no_wrap(p.nome_item(a.0), FontId::proportional(13.0), Color32::WHITE);
            let rr = Rect::from_min_size(pos + vec2(12.0, 6.0), g.size() + vec2(18.0, 10.0));
            camada.rect_filled(rr, CornerRadius::same(6), crate::COR_APP);
            camada.galley(rr.min + vec2(9.0, 5.0), g, Color32::WHITE);
        }
        let (pai, filho) = acao?;
        Some(
            p.adicionar_componente(pai, filho, 1.0)
                .map(|_| {
                    crate::texto::fx(
                        "est-posto_em",
                        &[
                            ("item", sx(p.nome_item(filho))),
                            ("pai", sx(p.nome_item(pai))),
                        ],
                    )
                })
                .map_err(|e| crate::texto::erro(&e)),
        )
    }
}

/// A explosão desenhada como árvore: linhas guia por nível, a cor do tipo e a quantidade
/// alinhada à direita.
fn arvore_explosao(
    ui: &mut Ui,
    p: &Projeto,
    linhas: &[utsim_produto_core::estrutura::LinhaExplosao],
) {
    let largura = 460.0;
    let h = 26.0;
    let (area, _) = ui.allocate_exact_size(vec2(largura, h * linhas.len() as f32), Sense::hover());
    let pnt = ui.painter_at(area);
    let fraco = ui.visuals().weak_text_color();
    let texto = ui.visuals().text_color();
    for (k, l) in linhas.iter().enumerate() {
        let y = area.top() + k as f32 * h;
        let meio = y + h / 2.0;
        if k % 2 == 1 {
            pnt.rect_filled(
                Rect::from_min_size(pos2(area.left(), y), vec2(largura, h)),
                CornerRadius::ZERO,
                Color32::from_white_alpha(5),
            );
        }
        let x = area.left() + 8.0 + 20.0 * l.nivel as f32;
        if l.nivel > 0 {
            // A guia vem do pai: sobe até a linha do item de nível acima.
            let pai = linhas[..k]
                .iter()
                .rposition(|o| o.nivel + 1 == l.nivel)
                .unwrap_or(0);
            let x_pai = area.left() + 8.0 + 20.0 * (l.nivel - 1) as f32 + 6.0;
            let y_pai = area.top() + pai as f32 * h + h / 2.0 + 6.0;
            let s = Stroke::new(1.0, fraco);
            pnt.line_segment([pos2(x_pai, y_pai), pos2(x_pai, meio)], s);
            pnt.line_segment([pos2(x_pai, meio), pos2(x - 2.0, meio)], s);
        }
        let tipo = p.item(l.item).map_or(TipoItem::Peca, |i| i.tipo);
        pnt.rect_filled(
            Rect::from_center_size(pos2(x + 6.0, meio), vec2(12.0, 12.0)),
            CornerRadius::same(3),
            cor_tipo_item(tipo),
        );
        pnt.text(
            pos2(x + 18.0, meio),
            Align2::LEFT_CENTER,
            p.nome_item(l.item),
            FontId::proportional(13.0),
            texto,
        );
        let un = p.item(l.item).map_or("", |i| i.unidade.as_str());
        pnt.text(
            pos2(area.right() - 8.0, meio),
            Align2::RIGHT_CENTER,
            format!(
                "{} {un}",
                utsim_idiomas::marca_decimal(&format!("{}", l.quantidade))
            ),
            FontId::proportional(13.0),
            texto,
        );
    }
}

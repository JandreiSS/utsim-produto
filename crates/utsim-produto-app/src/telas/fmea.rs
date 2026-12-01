//! A FMEA: de projeto (o que cada item pode deixar de fazer) e de processo (o que pode dar
//! errado em cada operação). A lista vem na ordem de agir; o editor segue o raciocínio de
//! quem analisa: o que falha, por quê, o que já controla, o que fazer e o que mudou depois.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, StrokeKind, Ui, pos2,
    vec2,
};
use utsim_ferramentas::ap::Ap;
use utsim_produto_core::fmea::TipoFmea;
use utsim_produto_core::{Id, Projeto};

use super::Msg;
use crate::app::Tela;
use crate::texto::{fx, sx, tx};
use crate::visual::{AMARELO, VERDE, VERMELHO, tinta};
use crate::widgets::{self, titulo};

#[derive(Default)]
pub struct Estado {
    pub sel: Option<Id>,
    /// O tipo à vista: de projeto ou de processo.
    pub tipo: TipoFmea,
    /// A linha com a exclusão pedida, à espera da confirmação.
    confirmar_excluir: Option<Id>,
    /// A tela pede para ir a outra (a característica criada, a estrutura, os roteiros).
    pub ir_para: Option<Tela>,
}

/// O nome de um tipo de FMEA.
pub fn nome_tipo(t: TipoFmea) -> &'static str {
    tx(match t {
        TipoFmea::Projeto => "fmea-tipo_projeto",
        TipoFmea::Processo => "fmea-tipo_processo",
    })
}

/// O nome e a cor de uma prioridade de ação.
pub fn nome_ap(a: Ap) -> (&'static str, Color32) {
    match a {
        Ap::High => (tx("fmea-ap_alta"), VERMELHO),
        Ap::Medium => (tx("fmea-ap_media"), AMARELO),
        Ap::Low => (tx("fmea-ap_baixa"), VERDE),
    }
}

/// A cor de uma nota de 1 a 10 (10 é o pior nas três escalas).
fn cor_nota(k: u8) -> Color32 {
    match k {
        0..=3 => VERDE,
        4..=6 => AMARELO,
        _ => VERMELHO,
    }
}

/// A nota de 1 a 10, em dez botões: um clique escolhe, outro clique no mesmo limpa.
fn nota(ui: &mut Ui, v: &mut Option<u8>, ajuda: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for k in 1..=10u8 {
            let (r, resp) = ui.allocate_exact_size(vec2(25.0, 22.0), Sense::click());
            let sel = *v == Some(k);
            let cor = cor_nota(k);
            let fundo = if sel {
                cor
            } else if resp.hovered() {
                cor.gamma_multiply(0.3)
            } else {
                Color32::TRANSPARENT
            };
            let p = ui.painter();
            p.rect(
                r,
                CornerRadius::same(4),
                fundo,
                Stroke::new(1.0, cor.gamma_multiply(if sel { 1.0 } else { 0.55 })),
                StrokeKind::Inside,
            );
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                k.to_string(),
                FontId::proportional(12.5),
                if sel {
                    Color32::BLACK
                } else {
                    ui.visuals().text_color()
                },
            );
            if resp
                .on_hover_text(ajuda)
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                *v = if sel { None } else { Some(k) };
            }
        }
    });
}

/// O rótulo de um campo, numa coluna de largura fixa, com a ajuda ao passar o ponteiro.
fn rotulo(ui: &mut Ui, texto: &str, ajuda: &str) {
    ui.allocate_ui_with_layout(
        vec2(150.0, 22.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(150.0);
            let r = ui.label(RichText::new(texto).weak());
            if !ajuda.is_empty() {
                r.on_hover_text(ajuda);
            }
        },
    );
}

/// Uma lista de escolha com "—" para nenhum.
fn escolher(ui: &mut Ui, id: impl egui::AsIdSalt, valor: &mut Option<Id>, lista: &[(Id, String)]) {
    let atual = valor
        .and_then(|v| lista.iter().find(|(i, _)| *i == v))
        .map_or("—".to_string(), |(_, n)| n.clone());
    egui::ComboBox::from_id_salt(id)
        .selected_text(atual)
        .width(320.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(valor, None, "—");
            for (i, n) in lista {
                ui.selectable_value(valor, Some(*i), n);
            }
        });
}

impl Estado {
    pub fn ui(&mut self, ui: &mut Ui, p: &mut Projeto) -> Msg {
        titulo(ui, tx("fmea-titulo"), tx("fmea-explicacao"));
        let mut msg = None;
        // O que o documento tem para ligar: num estudo só de FMEA, nada disso existe.
        let com_estrutura = crate::ferramentas::tem_tela(p.ferramenta, Tela::Estrutura);
        let com_requisitos = crate::ferramentas::tem_tela(p.ferramenta, Tela::Requisitos);
        let com_caracteristicas = crate::ferramentas::tem_tela(p.ferramenta, Tela::Caracteristicas);

        // A barra de cima: o tipo à vista, a linha nova e o que dá para trazer do projeto.
        let mut nova = false;
        let mut trazer = false;
        ui.horizontal_wrapped(|ui| {
            for t in TipoFmea::TODOS {
                let n = p.fmea.iter().filter(|l| l.tipo == t).count();
                let texto = format!("{} ({n})", nome_tipo(t));
                if crate::visual::chip(ui, &texto, self.tipo == t, crate::COR_APP).clicked() {
                    self.tipo = t;
                    self.sel = None;
                }
            }
            ui.separator();
            nova = ui.button(widgets::mais(tx("fmea-nova"))).clicked();
            if com_estrutura {
                let (falta, chave, ajuda) = match self.tipo {
                    TipoFmea::Projeto => (
                        p.itens
                            .iter()
                            .filter(|i| {
                                matches!(
                                    i.tipo,
                                    utsim_produto_core::TipoItem::Produto
                                        | utsim_produto_core::TipoItem::Montagem
                                        | utsim_produto_core::TipoItem::Peca
                                )
                            })
                            .filter(|i| {
                                !p.fmea
                                    .iter()
                                    .any(|l| l.tipo == TipoFmea::Projeto && l.item == Some(i.id))
                            })
                            .count(),
                        "fmea-trazer_itens",
                        "fmea-trazer_itens_ajuda",
                    ),
                    TipoFmea::Processo => (
                        p.operacoes
                            .iter()
                            .filter(|o| {
                                !p.fmea.iter().any(|l| {
                                    l.tipo == TipoFmea::Processo && l.operacao == Some(o.id)
                                })
                            })
                            .count(),
                        "fmea-trazer_operacoes",
                        "fmea-trazer_operacoes_ajuda",
                    ),
                };
                let texto = if falta > 0 {
                    format!("{} ({falta})", tx(chave))
                } else {
                    tx(chave).to_string()
                };
                trazer = ui
                    .add_enabled(falta > 0, egui::Button::new(texto))
                    .on_hover_text(tx(ajuda))
                    .on_disabled_hover_text(tx("fmea-trazer_nada"))
                    .clicked();
            }
        });
        if nova {
            self.sel = Some(p.nova_linha_fmea(self.tipo));
        }
        if trazer {
            let n = match self.tipo {
                TipoFmea::Projeto => p.fmea_dos_itens(),
                TipoFmea::Processo => p.fmea_das_operacoes(),
            };
            msg = Some(Ok(fx("fmea-trazidas", &[("n", (n as i64).into())])));
        }
        ui.add_space(4.0);

        let ordem = p.fmea_ordenada(self.tipo);
        if ordem.is_empty() {
            // O exemplo só cabe num documento ainda sem FMEA nenhuma.
            let mut botoes = vec![tx("fmea-nova")];
            if p.fmea.is_empty() {
                botoes.push(tx("app-ver_exemplo"));
            }
            match crate::visual::estado_vazio(
                ui,
                utsim_ui_tema::abertura::Simbolo::Planilha,
                tx("fmea-vazio_titulo"),
                tx(match self.tipo {
                    TipoFmea::Projeto => "fmea-vazio_projeto",
                    TipoFmea::Processo => "fmea-vazio_processo",
                }),
                &botoes,
            ) {
                Some(0) => self.sel = Some(p.nova_linha_fmea(self.tipo)),
                Some(_) => {
                    crate::exemplo::fmea(p);
                    self.sel = None;
                }
                None => {}
            }
            return msg;
        }

        // O retrato: quantas de cada prioridade e o que ainda pede atenção.
        let r = p.resumo_fmea(Some(self.tipo));
        ui.horizontal_wrapped(|ui| {
            for (a, n) in [
                (Ap::High, r.alta),
                (Ap::Medium, r.media),
                (Ap::Low, r.baixa),
            ] {
                let (nome, cor) = nome_ap(a);
                crate::visual::pilula(ui, &format!("{nome}: {n}"), cor);
            }
            if r.linhas > r.avaliadas {
                ui.label(
                    RichText::new(fx(
                        "fmea-sem_nota",
                        &[("n", ((r.linhas - r.avaliadas) as i64).into())],
                    ))
                    .weak(),
                );
            }
            if r.sem_acao > 0 {
                ui.colored_label(
                    AMARELO,
                    fx("fmea-sem_acao", &[("n", (r.sem_acao as i64).into())]),
                );
            }
            if r.criticas_sem_controle > 0 && com_caracteristicas {
                ui.colored_label(
                    AMARELO,
                    fx(
                        "fmea-criticas_sem_controle",
                        &[("n", (r.criticas_sem_controle as i64).into())],
                    ),
                );
            }
        });
        ui.add_space(6.0);

        if self.sel.is_none_or(|s| !ordem.contains(&s)) {
            self.sel = ordem.first().copied();
        }
        widgets::tecla_excluir(ui, self.sel, &mut self.confirmar_excluir);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(400.0);
                self.lista(ui, p, &ordem);
            });
            ui.separator();
            ui.vertical(|ui| {
                if let Some(id) = self.sel
                    && let Some(m) = self.editor(
                        ui,
                        p,
                        id,
                        com_estrutura,
                        com_requisitos,
                        com_caracteristicas,
                    )
                {
                    msg = Some(m);
                }
            });
        });
        msg
    }

    /// A lista, na ordem de agir: a prioridade, o NPR, o modo de falha e a função.
    fn lista(&mut self, ui: &mut Ui, p: &Projeto, ordem: &[Id]) {
        let largura = ui.available_width();
        for &id in ordem {
            let Some(l) = p.linha_fmea(id) else { continue };
            let (rect, resp) = ui.allocate_exact_size(vec2(largura, 50.0), Sense::click());
            let corpo = rect.shrink2(vec2(0.0, 2.0));
            let pnt = ui.painter();
            let sel = self.sel == Some(id);
            pnt.rect_filled(
                corpo,
                CornerRadius::same(6),
                if sel {
                    tinta(70)
                } else if resp.hovered() {
                    Color32::from_white_alpha(10)
                } else {
                    Color32::from_white_alpha(4)
                },
            );
            // À esquerda, a faixa na cor da prioridade que vale agora.
            let cor = l
                .ap_atual()
                .map_or(ui.visuals().weak_text_color(), |a| nome_ap(a).1);
            pnt.rect_filled(
                egui::Rect::from_min_size(corpo.min, vec2(4.0, corpo.height())),
                CornerRadius::same(2),
                cor,
            );
            let modo = if l.modo.trim().is_empty() {
                tx("fmea-sem_modo")
            } else {
                l.modo.trim()
            };
            let limite = corpo.right() - 96.0;
            let clip = pnt.with_clip_rect(egui::Rect::from_min_max(
                corpo.min,
                pos2(limite, corpo.bottom()),
            ));
            clip.text(
                pos2(corpo.left() + 12.0, corpo.top() + 15.0),
                Align2::LEFT_CENTER,
                modo,
                FontId::proportional(14.0),
                ui.visuals().strong_text_color(),
            );
            clip.text(
                pos2(corpo.left() + 12.0, corpo.bottom() - 13.0),
                Align2::LEFT_CENTER,
                l.funcao.trim(),
                FontId::proportional(12.0),
                ui.visuals().weak_text_color(),
            );
            // À direita, o NPR e a prioridade.
            let direita = match (l.npr_atual(), l.ap_atual()) {
                (Some(n), Some(a)) => (format!("{} {n}", tx("fmea-npr")), nome_ap(a).0.to_string()),
                _ => (
                    format!("{} —", tx("fmea-npr")),
                    tx("fmea-a_avaliar").to_string(),
                ),
            };
            pnt.text(
                pos2(corpo.right() - 10.0, corpo.top() + 15.0),
                Align2::RIGHT_CENTER,
                direita.0,
                FontId::proportional(13.0),
                ui.visuals().text_color(),
            );
            pnt.text(
                pos2(corpo.right() - 10.0, corpo.bottom() - 13.0),
                Align2::RIGHT_CENTER,
                direita.1,
                FontId::proportional(12.0),
                cor,
            );
            if resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.sel = Some(id);
            }
        }
    }

    /// O editor de uma linha, nos passos de quem analisa.
    fn editor(
        &mut self,
        ui: &mut Ui,
        p: &mut Projeto,
        id: Id,
        com_estrutura: bool,
        com_requisitos: bool,
        com_caracteristicas: bool,
    ) -> Msg {
        let mut msg = None;
        // O que dá para ligar, antes de pegar a linha.
        let itens: Vec<(Id, String)> = p.itens.iter().map(|i| (i.id, p.nome_item(i.id))).collect();
        let operacoes: Vec<(Id, String)> = p
            .operacoes
            .iter()
            .map(|o| {
                (
                    o.id,
                    format!("{} · {} {}", p.nome_item(o.item), o.sequencia, o.nome),
                )
            })
            .collect();
        let requisitos: Vec<(Id, String)> = p
            .requisitos
            .iter()
            .map(|r| (r.id, format!("{} {}", r.codigo, r.titulo)))
            .collect();
        let caracteristicas: Vec<(Id, String)> = p
            .caracteristicas
            .iter()
            .map(|c| (c.id, c.nome.clone()))
            .collect();
        let mut excluir = false;
        let mut criar_caracteristica = false;
        let l = p.linha_fmea_mut(id)?;
        ui.horizontal(|ui| {
            ui.heading(nome_tipo(l.tipo));
            excluir = widgets::excluir(
                ui,
                &mut self.confirmar_excluir,
                id,
                tx("fmea-excluir"),
                tx("fmea-confirmar_excluir"),
            );
        });
        // O resultado da linha, sempre à vista: o NPR e a prioridade de ação.
        egui::Frame::new()
            .fill(tinta(14))
            .stroke(Stroke::new(1.0, tinta(70)))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(560.0);
                match (l.npr(), l.ap()) {
                    (Some(npr), Some(ap)) => {
                        let (nome, cor) = nome_ap(ap);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{} {npr}", tx("fmea-npr")))
                                    .size(20.0)
                                    .strong(),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "= S {} × O {} × D {}",
                                    l.s.unwrap_or(0),
                                    l.o.unwrap_or(0),
                                    l.d.unwrap_or(0)
                                ))
                                .weak(),
                            );
                            ui.add_space(10.0);
                            crate::visual::pilula(
                                ui,
                                &fx("fmea-prioridade", &[("ap", sx(nome.to_string()))]),
                                cor,
                            );
                        });
                        ui.label(
                            RichText::new(tx(match ap {
                                Ap::High => "fmea-ap_alta_ajuda",
                                Ap::Medium => "fmea-ap_media_ajuda",
                                Ap::Low => "fmea-ap_baixa_ajuda",
                            }))
                            .small()
                            .weak(),
                        );
                        if let Some(r) = l.revisao() {
                            let (depois, cor_depois) = nome_ap(r.ap_after);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(fx(
                                        "fmea-depois_da_acao",
                                        &[
                                            ("antes", (i64::from(r.rpn_before)).into()),
                                            ("depois", (i64::from(r.rpn_after)).into()),
                                        ],
                                    ))
                                    .strong(),
                                );
                                crate::visual::pilula(ui, depois, cor_depois);
                            });
                        }
                    }
                    _ => {
                        ui.label(RichText::new(tx("fmea-falta_nota")).weak());
                    }
                }
            });

        widgets::passo(ui, 1, tx("fmea-passo_falha"), tx("fmea-passo_falha_ajuda"));
        egui::Grid::new(("fmea_falha", id))
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                // A ligação com a estrutura ou com o roteiro, quando o documento os tem.
                if com_estrutura {
                    match l.tipo {
                        TipoFmea::Projeto if !itens.is_empty() => {
                            rotulo(ui, tx("fmea-item"), tx("fmea-item_ajuda"));
                            escolher(ui, ("fmea_item", id), &mut l.item, &itens);
                            ui.end_row();
                        }
                        TipoFmea::Processo if !operacoes.is_empty() => {
                            rotulo(ui, tx("fmea-operacao"), tx("fmea-operacao_ajuda"));
                            escolher(ui, ("fmea_op", id), &mut l.operacao, &operacoes);
                            ui.end_row();
                        }
                        _ => {}
                    }
                }
                let (chave, ajuda, dica) = match l.tipo {
                    TipoFmea::Projeto => ("fmea-funcao", "fmea-funcao_ajuda", "fmea-funcao_dica"),
                    TipoFmea::Processo => ("fmea-etapa", "fmea-etapa_ajuda", "fmea-etapa_dica"),
                };
                rotulo(ui, tx(chave), tx(ajuda));
                ui.add_sized(
                    [400.0, 22.0],
                    egui::TextEdit::singleline(&mut l.funcao).hint_text(tx(dica)),
                );
                ui.end_row();
                rotulo(ui, tx("fmea-modo"), tx("fmea-modo_ajuda"));
                ui.add_sized(
                    [400.0, 22.0],
                    egui::TextEdit::singleline(&mut l.modo).hint_text(tx("fmea-modo_dica")),
                );
                ui.end_row();
                rotulo(ui, tx("fmea-efeito"), tx("fmea-efeito_ajuda"));
                ui.add_sized(
                    [400.0, 22.0],
                    egui::TextEdit::singleline(&mut l.efeito).hint_text(tx("fmea-efeito_dica")),
                );
                ui.end_row();
                rotulo(ui, tx("fmea-s"), tx("fmea-s_ajuda"));
                nota(ui, &mut l.s, tx("fmea-s_ajuda"));
                ui.end_row();
            });

        widgets::passo(ui, 2, tx("fmea-passo_causa"), tx("fmea-passo_causa_ajuda"));
        egui::Grid::new(("fmea_causa", id))
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                rotulo(ui, tx("fmea-causa"), tx("fmea-causa_ajuda"));
                ui.add_sized(
                    [400.0, 22.0],
                    egui::TextEdit::singleline(&mut l.causa).hint_text(tx("fmea-causa_dica")),
                );
                ui.end_row();
                rotulo(ui, tx("fmea-o"), tx("fmea-o_ajuda"));
                nota(ui, &mut l.o, tx("fmea-o_ajuda"));
                ui.end_row();
            });

        widgets::passo(
            ui,
            3,
            tx("fmea-passo_controles"),
            tx("fmea-passo_controles_ajuda"),
        );
        egui::Grid::new(("fmea_controles", id))
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                rotulo(ui, tx("fmea-prevencao"), tx("fmea-prevencao_ajuda"));
                ui.add_sized([400.0, 22.0], egui::TextEdit::singleline(&mut l.prevencao));
                ui.end_row();
                rotulo(ui, tx("fmea-deteccao"), tx("fmea-deteccao_ajuda"));
                ui.add_sized([400.0, 22.0], egui::TextEdit::singleline(&mut l.deteccao));
                ui.end_row();
                rotulo(ui, tx("fmea-d"), tx("fmea-d_ajuda"));
                nota(ui, &mut l.d, tx("fmea-d_ajuda"));
                ui.end_row();
            });

        widgets::passo(ui, 4, tx("fmea-passo_acao"), tx("fmea-passo_acao_ajuda"));
        if l.sem_acao() {
            ui.colored_label(AMARELO, tx("fmea-pede_acao"));
        }
        egui::Grid::new(("fmea_acao", id))
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                rotulo(ui, tx("fmea-acao"), tx("fmea-acao_ajuda"));
                ui.add_sized([400.0, 22.0], egui::TextEdit::singleline(&mut l.acao));
                ui.end_row();
                rotulo(ui, tx("fmea-responsavel"), "");
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [180.0, 22.0],
                        egui::TextEdit::singleline(&mut l.responsavel),
                    );
                    ui.label(RichText::new(tx("fmea-prazo")).weak());
                    widgets::campo_data(ui, &mut l.prazo);
                });
                ui.end_row();
            });

        widgets::passo(
            ui,
            5,
            tx("fmea-passo_depois"),
            tx("fmea-passo_depois_ajuda"),
        );
        egui::Grid::new(("fmea_depois", id))
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                rotulo(ui, tx("fmea-acao_tomada"), tx("fmea-acao_tomada_ajuda"));
                ui.add_sized(
                    [400.0, 22.0],
                    egui::TextEdit::singleline(&mut l.acao_tomada),
                );
                ui.end_row();
                rotulo(ui, tx("fmea-s2"), tx("fmea-revista_ajuda"));
                nota(ui, &mut l.s2, tx("fmea-s_ajuda"));
                ui.end_row();
                rotulo(ui, tx("fmea-o2"), tx("fmea-revista_ajuda"));
                nota(ui, &mut l.o2, tx("fmea-o_ajuda"));
                ui.end_row();
                rotulo(ui, tx("fmea-d2"), tx("fmea-revista_ajuda"));
                nota(ui, &mut l.d2, tx("fmea-d_ajuda"));
                ui.end_row();
            });

        // As ligações com as outras ferramentas, num projeto.
        if com_requisitos || com_caracteristicas {
            widgets::secao(ui, tx("fmea-ligacoes"));
            egui::Grid::new(("fmea_ligacoes", id))
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    if com_requisitos {
                        rotulo(ui, tx("fmea-requisito"), tx("fmea-requisito_ajuda"));
                        escolher(ui, ("fmea_req", id), &mut l.requisito, &requisitos);
                        ui.end_row();
                    }
                    if com_caracteristicas {
                        rotulo(
                            ui,
                            tx("fmea-caracteristica"),
                            tx("fmea-caracteristica_ajuda"),
                        );
                        ui.horizontal(|ui| {
                            escolher(
                                ui,
                                ("fmea_car", id),
                                &mut l.caracteristica,
                                &caracteristicas,
                            );
                            let ligada = l
                                .caracteristica
                                .is_some_and(|c| caracteristicas.iter().any(|(i, _)| *i == c));
                            if !ligada {
                                let botao = if l.critica() {
                                    utsim_ui_tema::widgets::primary(tx("fmea-criar_car"))
                                } else {
                                    egui::Button::new(tx("fmea-criar_car"))
                                };
                                criar_caracteristica = ui
                                    .add(botao)
                                    .on_hover_text(tx("fmea-criar_car_ajuda"))
                                    .clicked();
                            }
                        });
                        ui.end_row();
                    }
                });
            if l.critica() && l.caracteristica.is_none() && com_caracteristicas {
                ui.colored_label(AMARELO, tx("fmea-critica_sem_controle"));
            }
        }

        // Agora, com a linha solta, o que pede o projeto inteiro.
        if criar_caracteristica && p.caracteristica_da_fmea(id).is_some() {
            msg = Some(Ok(tx("fmea-car_criada").to_string()));
        }
        if excluir && p.remover_linha_fmea(id) {
            self.sel = None;
            msg = Some(Ok(tx("fmea-excluida").to_string()));
        }
        msg
    }
}

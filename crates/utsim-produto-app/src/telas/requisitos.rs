//! Requisitos (lista em árvore e o editor), rastreabilidade e pedidos de mudança.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, Ui, pos2, vec2,
};
use utsim_produto_core::requisitos::{
    Especificacao, EstadoPedido, EstadoRequisito, MetodoVerificacao, Prioridade, Resultado,
    Verificacao,
};
use utsim_produto_core::{Id, Projeto, TipoRequisito};

use super::Msg;
use crate::app::{Tela, hoje};
use crate::texto::{fx, sx, tx};
use crate::visual::tinta;
use crate::widgets::{self, escolha, titulo};

#[derive(Default)]
pub struct Estado {
    pub sel: Option<Id>,
    novo_tipo: TipoRequisito,
    novo_titulo: String,
    filtro: Option<TipoRequisito>,
    resumo: String,
    novo_pedido: String,
    pedido_sel: Option<Id>,
    /// O requisito com a exclusão pedida, à espera da confirmação.
    confirmar_excluir: Option<Id>,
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
            let r = ui.add_sized(
                [360.0, 22.0],
                egui::TextEdit::singleline(&mut self.novo_titulo).hint_text(tx("req-novo_dica")),
            );
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button(widgets::mais(tx("req-adicionar"))).clicked() || enter)
                && !self.novo_titulo.trim().is_empty()
            {
                let id = p.novo_requisito(self.novo_tipo, self.novo_titulo.trim());
                // Um requisito técnico novo atende o que está escolhido; os outros entram
                // no topo.
                if let Some(s) = self.sel
                    && self.novo_tipo == TipoRequisito::Tecnico
                {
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
            let b = crate::visual::estado_vazio(
                ui,
                utsim_ui_tema::abertura::Simbolo::Novo,
                tx("req-vazio_titulo"),
                tx("req-vazio_texto"),
                &[tx("req-primeiro"), tx("app-ver_exemplo")],
            );
            match b {
                Some(0) => {
                    let id = p.novo_requisito(TipoRequisito::Cliente, tx("req-novo_titulo"));
                    self.sel = Some(id);
                }
                Some(1) => crate::exemplo::da_ferramenta(p),
                _ => {}
            }
            return None;
        }
        widgets::tecla_excluir(ui, self.sel, &mut self.confirmar_excluir);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(380.0);
                if let Some(m) = self.lista(ui, p) {
                    msg = Some(m);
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
        // As características críticas só existem onde há a tela delas (num estudo só de
        // requisitos, a coluna some).
        let com_caracteristicas = crate::ferramentas::tem_tela(p.ferramenta, Tela::Caracteristicas);
        // As especificações cuja característica ligada ficou com limites diferentes.
        let diferem: Vec<Id> = p.requisito(id).map_or_else(Vec::new, |r| {
            r.especificacoes
                .iter()
                .filter(|e| p.especificacao_difere(e))
                .map(|e| e.id)
                .collect()
        });
        // O que a casa da qualidade diz deste requisito, quando ele está nela.
        let na_casa: Option<String> = {
            let q = &p.qfd;
            if let Some(n) = q.necessidades.iter().find(|n| n.requisito == Some(id)) {
                Some(fx(
                    "req-na_casa_peso",
                    &[("peso", i64::from(n.peso).into())],
                ))
            } else {
                q.tecnicas
                    .iter()
                    .position(|t| t.requisito == Some(id))
                    .map(|t| {
                        let pct = q.importancia_relativa().get(t).copied().unwrap_or(0.0);
                        let ordem = q.ranking().get(t).copied().unwrap_or(0);
                        fx(
                            "req-na_casa_importancia",
                            &[
                                ("pct", sx(format!("{pct:.0}"))),
                                ("ordem", (ordem as i64).into()),
                            ],
                        )
                    })
            }
        };
        let mut criar_caracteristica = None;
        let mut igualar = None;
        let mut novo_pai = None;
        let mut excluir = false;
        let mut novo_id_spec = false;
        let mut novo_id_verif = false;
        let r = p.requisito_mut(id).expect("existe");
        let congelado = r.estado.congelado();
        ui.horizontal(|ui| {
            ui.heading(format!("{} · v{}", r.codigo, r.versao));
            ui.add_space(8.0);
            crate::visual::pilula(
                ui,
                widgets::nome_estado(r.estado),
                crate::visual::cor_estado(r.estado),
            );
            // Excluir fica à vista, no topo, e pede confirmação ali mesmo.
            excluir = widgets::excluir(
                ui,
                &mut self.confirmar_excluir,
                id,
                tx("req-excluir"),
                tx("req-confirmar_excluir"),
            );
        });
        if congelado {
            ui.colored_label(crate::visual::AMARELO, tx("req-congelado"));
        }
        ui.label(RichText::new(tx(ajuda_tipo(r.tipo))).weak());
        if let Some(t) = &na_casa {
            ui.horizontal(|ui| {
                crate::visual::pilula(ui, tx("app-qfd"), crate::COR_APP);
                ui.label(RichText::new(t).weak());
                if ui
                    .add(egui::Button::new(RichText::new(tx("vis-abrir")).small()).small())
                    .clicked()
                {
                    self.ir_para = Some(Tela::Qfd);
                }
            });
        }
        ui.add_space(6.0);
        // O rótulo de um campo, com a ajuda curta ao passar o ponteiro.
        let rotulo = |ui: &mut Ui, t: &str, ajuda: &str| {
            ui.allocate_ui_with_layout(
                vec2(190.0, 22.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_min_width(190.0);
                    ui.label(RichText::new(t).weak()).on_hover_text(ajuda);
                },
            );
        };
        ui.add_enabled_ui(!congelado, |ui| {
            egui::Grid::new("req_campos")
                .striped(false)
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    rotulo(ui, tx("req-campo_titulo"), tx("req-campo_titulo_ajuda"));
                    ui.add_sized([440.0, 22.0], egui::TextEdit::singleline(&mut r.titulo));
                    ui.end_row();
                    rotulo(ui, tx("req-campo_tipo"), tx("req-campo_tipo_ajuda"));
                    ui.horizontal(|ui| {
                        escolha(
                            ui,
                            "tipo",
                            &mut r.tipo,
                            &TipoRequisito::TODOS,
                            widgets::nome_tipo_req,
                        );
                        ui.label(RichText::new(tx("req-campo_prioridade")).weak())
                            .on_hover_text(tx("req-campo_prioridade_ajuda"));
                        escolha(
                            ui,
                            "prio",
                            &mut r.prioridade,
                            &Prioridade::TODAS,
                            widgets::nome_prioridade,
                        );
                    });
                    ui.end_row();
                    // Um requisito técnico traduz um pedido: "Atende a" fica à vista.
                    if r.tipo == TipoRequisito::Tecnico {
                        rotulo(ui, tx("req-campo_atende"), tx("req-campo_atende_ajuda"));
                        campo_pai(ui, "pai", r.pai, &pais, &mut novo_pai);
                        ui.end_row();
                    }
                    // De onde vem, com o nome que o tipo pede.
                    if let Some((nome, ajuda, dica)) = campo_fonte(r.tipo) {
                        rotulo(ui, tx(nome), tx(ajuda));
                        ui.add_sized(
                            [440.0, 22.0],
                            egui::TextEdit::singleline(&mut r.fonte).hint_text(tx(dica)),
                        );
                        ui.end_row();
                    }
                    rotulo(ui, tx("req-campo_texto"), tx("req-campo_texto_ajuda"));
                    ui.add(
                        egui::TextEdit::multiline(&mut r.texto)
                            .desired_rows(3)
                            .desired_width(440.0),
                    );
                    ui.end_row();
                    rotulo(
                        ui,
                        tx("req-campo_como_saber"),
                        tx("req-campo_como_saber_ajuda"),
                    );
                    ui.add(
                        egui::TextEdit::multiline(&mut r.criterio_aceitacao)
                            .desired_rows(2)
                            .desired_width(440.0)
                            .hint_text(tx("req-campo_como_saber_dica")),
                    );
                    ui.end_row();
                });
        });
        ui.horizontal(|ui| {
            rotulo(ui, tx("req-campo_situacao"), tx("req-campo_situacao_ajuda"));
            escolha(
                ui,
                "estado",
                &mut r.estado,
                &EstadoRequisito::TODOS,
                widgets::nome_estado,
            );
        });

        let tipo = r.tipo;
        let em_numeros = matches!(
            tipo,
            TipoRequisito::Tecnico | TipoRequisito::Seguranca | TipoRequisito::Qualidade
        );
        ui.add_space(10.0);
        let nome_secao = if em_numeros {
            tx("req-especificacoes")
        } else {
            tx("req-especificacoes_opcional")
        };
        egui::CollapsingHeader::new(
            RichText::new(format!("{nome_secao} ({})", r.especificacoes.len())).strong(),
        )
        .id_salt(("sec_spec", id, em_numeros))
        .default_open(em_numeros || !r.especificacoes.is_empty())
        .show(ui, |ui| {
            ui.label(RichText::new(tx("req-especificacoes_ajuda")).small().weak());
            ui.add_enabled_ui(!congelado, |ui| {
                let mut tirar = None;
                if r.especificacoes.is_empty() {
                    ui.label(RichText::new(tx("req-sem_spec")).weak());
                } else {
                    egui::Grid::new(("specs", com_caracteristicas))
                        .num_columns(if com_caracteristicas { 8 } else { 6 })
                        .spacing([6.0, 4.0])
                        .show(ui, |ui| {
                            for h in [
                                "req-spec_descricao",
                                "req-spec_alvo",
                                "req-spec_lie",
                                "req-spec_lse",
                                "req-spec_unidade",
                                "req-spec_caracteristica",
                                "",
                                "",
                            ] {
                                if !com_caracteristicas && h == "req-spec_caracteristica" {
                                    continue;
                                }
                                ui.label(
                                    RichText::new(if h.is_empty() { "" } else { tx(h) })
                                        .small()
                                        .weak(),
                                );
                            }
                            ui.end_row();
                            for (k, e) in r.especificacoes.iter_mut().enumerate() {
                                ui.push_id(("spec", e.id), |ui| {
                                    ui.add_sized(
                                        [230.0, 22.0],
                                        egui::TextEdit::singleline(&mut e.descricao)
                                            .hint_text(tx("req-spec_descricao_dica")),
                                    );
                                });
                                widgets::numero_opcional(ui, ("alvo", e.id), &mut e.alvo, 64.0);
                                widgets::numero_opcional(ui, ("lie", e.id), &mut e.lie, 64.0);
                                widgets::numero_opcional(ui, ("lse", e.id), &mut e.lse, 64.0);
                                ui.push_id(("un", e.id), |ui| {
                                    ui.add_sized(
                                        [50.0, 22.0],
                                        egui::TextEdit::singleline(&mut e.unidade),
                                    );
                                });
                                if com_caracteristicas {
                                    let ligada = e.caracteristica.and_then(|c| {
                                        caracteristicas.iter().find(|(i, _)| *i == c)
                                    });
                                    let atual =
                                        ligada.map_or("—".to_string(), |(_, n)| n.clone());
                                    egui::ComboBox::from_id_salt(("car", e.id))
                                        .selected_text(atual)
                                        .width(150.0)
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(&mut e.caracteristica, None, "—");
                                            for (i, n) in &caracteristicas {
                                                ui.selectable_value(
                                                    &mut e.caracteristica,
                                                    Some(*i),
                                                    n,
                                                );
                                            }
                                        });
                                    // Sem característica: a especificação cria a dela. Com
                                    // uma de limites diferentes: avisa e iguala.
                                    let em_numero =
                                        e.alvo.is_some() || e.lie.is_some() || e.lse.is_some();
                                    if ligada.is_none() {
                                        if ui
                                            .add_enabled(
                                                em_numero,
                                                egui::Button::new(tx("req-criar_car")).small(),
                                            )
                                            .on_hover_text(tx("req-criar_car_ajuda"))
                                            .on_disabled_hover_text(tx("req-criar_car_sem_numero"))
                                            .clicked()
                                        {
                                            criar_caracteristica = Some(e.id);
                                        }
                                    } else if diferem.contains(&e.id) {
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(tx("req-igualar"))
                                                        .color(crate::visual::AMARELO),
                                                )
                                                .small(),
                                            )
                                            .on_hover_text(tx("req-igualar_ajuda"))
                                            .clicked()
                                        {
                                            igualar = Some(e.id);
                                        }
                                    } else {
                                        ui.label("");
                                    }
                                }
                                if ui.small_button("×").clicked() {
                                    tirar = Some(k);
                                }
                                ui.end_row();
                            }
                        });
                    ui.label(RichText::new(tx("req-spec_vazio_ajuda")).small().weak());
                }
                if let Some(k) = tirar {
                    // As verificações dela passam a valer para o requisito como um todo.
                    let e = r.especificacoes.remove(k).id;
                    for v in &mut r.verificacoes {
                        if v.especificacao == Some(e) {
                            v.especificacao = None;
                        }
                    }
                }
                if ui.button(format!("+ {}", tx("req-nova_spec"))).clicked() {
                    novo_id_spec = true;
                }
            });
        });

        ui.add_space(4.0);
        egui::CollapsingHeader::new(
            RichText::new(format!(
                "{} ({})",
                tx("req-verificacoes"),
                r.verificacoes.len()
            ))
            .strong(),
        )
        .id_salt(("sec_verif", id, tipo == TipoRequisito::Regulatorio))
        .default_open(tipo == TipoRequisito::Regulatorio || !r.verificacoes.is_empty())
        .show(ui, |ui| {
            ui.label(RichText::new(tx("req-verificacoes_ajuda")).small().weak());
            let specs: Vec<(Id, String)> = r
                .especificacoes
                .iter()
                .map(|e| (e.id, e.descricao.clone()))
                .collect();
            let mut tirar = None;
            if r.verificacoes.is_empty() {
                ui.label(RichText::new(tx("req-sem_verif")).weak());
            }
            for (k, v) in r.verificacoes.iter_mut().enumerate() {
                let cor = match v.resultado {
                    Resultado::Passou => crate::visual::VERDE,
                    Resultado::Falhou => crate::visual::VERMELHO,
                    Resultado::Pendente => ui.visuals().weak_text_color(),
                };
                egui::Frame::new()
                    .fill(Color32::from_white_alpha(6))
                    .stroke(Stroke::new(
                        1.0,
                        Color32::from_rgba_unmultiplied(cor.r(), cor.g(), cor.b(), 110),
                    ))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(560.0);
                        ui.horizontal(|ui| {
                            escolha(
                                ui,
                                ("met", v.id),
                                &mut v.metodo,
                                &MetodoVerificacao::TODOS,
                                widgets::nome_metodo,
                            );
                            ui.push_id(("vd", v.id), |ui| {
                                ui.add_sized(
                                    [250.0, 22.0],
                                    egui::TextEdit::singleline(&mut v.descricao)
                                        .hint_text(tx("req-ver_descricao")),
                                );
                            });
                            escolha(
                                ui,
                                ("res", v.id),
                                &mut v.resultado,
                                &Resultado::TODOS,
                                widgets::nome_resultado,
                            );
                            if ui.small_button("×").clicked() {
                                tirar = Some(k);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(tx("req-ver_spec")).small().weak());
                            let atual = v
                                .especificacao
                                .and_then(|c| specs.iter().find(|(i, _)| *i == c))
                                .map_or(tx("req-ver_todo"), |(_, n)| n.as_str())
                                .to_string();
                            egui::ComboBox::from_id_salt(("vs", v.id))
                                .selected_text(atual)
                                .width(200.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut v.especificacao,
                                        None,
                                        tx("req-ver_todo"),
                                    );
                                    for (i, n) in &specs {
                                        ui.selectable_value(&mut v.especificacao, Some(*i), n);
                                    }
                                });
                            ui.label(RichText::new(tx("req-ver_data")).small().weak());
                            ui.push_id(("vdt", v.id), |ui| widgets::campo_data(ui, &mut v.data));
                            ui.label(RichText::new(tx("req-ver_responsavel")).small().weak());
                            ui.push_id(("vr", v.id), |ui| {
                                ui.add_sized(
                                    [110.0, 22.0],
                                    egui::TextEdit::singleline(&mut v.responsavel),
                                );
                            });
                        });
                    });
                ui.add_space(4.0);
            }
            if let Some(k) = tirar {
                r.verificacoes.remove(k);
            }
            if ui.button(format!("+ {}", tx("req-nova_verif"))).clicked() {
                novo_id_verif = true;
            }
        });

        let mut registrar = false;
        ui.add_space(4.0);
        egui::CollapsingHeader::new(RichText::new(tx("req-mais_detalhes")).strong())
            .id_salt(("sec_mais", id))
            .show(ui, |ui| {
                ui.add_enabled_ui(!congelado, |ui| {
                    egui::Grid::new("req_mais")
                        .num_columns(2)
                        .spacing([8.0, 6.0])
                        .show(ui, |ui| {
                            if tipo != TipoRequisito::Tecnico {
                                rotulo(ui, tx("req-campo_pai"), tx("req-campo_pai_ajuda"));
                                campo_pai(ui, "pai_mais", r.pai, &pais, &mut novo_pai);
                                ui.end_row();
                            }
                            if campo_fonte(tipo).is_none() {
                                rotulo(ui, tx("req-campo_origem"), tx("req-campo_origem_ajuda"));
                                ui.add_sized(
                                    [440.0, 22.0],
                                    egui::TextEdit::singleline(&mut r.fonte),
                                );
                                ui.end_row();
                            }
                        });
                });
                widgets::secao(ui, tx("req-historico"));
                ui.label(RichText::new(tx("req-historico_ajuda")).small().weak());
                if r.historico.is_empty() {
                    ui.label(RichText::new(tx("req-sem_historico")).weak());
                }
                for h in r.historico.iter().rev() {
                    ui.label(format!(
                        "v{} · {} · {} · {}",
                        h.versao, h.data, h.autor, h.resumo
                    ));
                }
                if !congelado {
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [320.0, 22.0],
                            egui::TextEdit::singleline(&mut self.resumo)
                                .hint_text(tx("req-resumo_dica")),
                        );
                        registrar = ui
                            .add_enabled(
                                !self.resumo.trim().is_empty(),
                                egui::Button::new(tx("req-registrar")),
                            )
                            .clicked();
                    });
                }
            });

        // Agora, com o requisito solto, as mudanças que pedem o projeto inteiro.
        if let Some(pai) = novo_pai
            && let Err(e) = p.definir_pai(id, pai)
        {
            msg = Some(Err(crate::texto::erro(&e)));
        }
        if let Some(e) = criar_caracteristica
            && p.caracteristica_da_especificacao(id, e).is_some()
        {
            msg = Some(Ok(tx("req-car_criada").to_string()));
        }
        if let Some(e) = igualar
            && p.igualar_caracteristica(id, e)
        {
            msg = Some(Ok(tx("req-car_igualada").to_string()));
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
                Err(e) => msg = Some(Err(crate::texto::erro(&e))),
            }
        }
        if excluir {
            let codigo = p
                .requisito(id)
                .map(|r| r.codigo.clone())
                .unwrap_or_default();
            if p.remover_requisito(id) {
                msg = Some(Ok(fx("req-excluido", &[("codigo", sx(codigo))])));
            }
            self.sel = None;
        }
        msg
    }

    pub fn mudancas(&mut self, ui: &mut Ui, p: &mut Projeto, autor: &str) -> Msg {
        titulo(ui, tx("pm-titulo"), tx("pm-explicacao"));
        let mut msg = None;
        ui.horizontal(|ui| {
            ui.add_sized(
                [360.0, 22.0],
                egui::TextEdit::singleline(&mut self.novo_pedido).hint_text(tx("pm-novo_dica")),
            );
            if ui.button(widgets::mais(tx("pm-abrir"))).clicked()
                && !self.novo_pedido.trim().is_empty()
            {
                let id = p.novo_pedido_mudanca(self.novo_pedido.trim(), autor, &hoje());
                self.pedido_sel = Some(id);
                self.novo_pedido.clear();
            }
        });
        ui.add_space(6.0);
        if p.mudancas.is_empty() {
            // Um pedido só faz sentido com um requisito aprovado: sem nenhum, a tela diz
            // isso e leva aos requisitos.
            let aprovados = p.requisitos.iter().any(|r| r.estado.congelado());
            if aprovados {
                crate::visual::estado_vazio(
                    ui,
                    utsim_ui_tema::abertura::Simbolo::Continuar,
                    tx("pm-vazio_titulo"),
                    tx("pm-vazio_como"),
                    &[],
                );
            } else if crate::visual::estado_vazio(
                ui,
                utsim_ui_tema::abertura::Simbolo::Continuar,
                tx("pm-vazio_titulo"),
                tx("pm-sem_aprovados"),
                &[tx("app-requisitos")],
            ) == Some(0)
            {
                self.ir_para = Some(crate::app::Tela::Requisitos);
            }
            return None;
        }
        // Um pedido muda o que já foi aprovado: só esses aparecem para marcar (e os que o
        // pedido já marcou).
        let reqs: Vec<(Id, String, bool)> = p
            .requisitos
            .iter()
            .map(|r| {
                (
                    r.id,
                    format!("{} {}", r.codigo, r.titulo),
                    r.estado.congelado(),
                )
            })
            .collect();
        let mut decidir = None;
        let mut apagar = None;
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
                    ui.label(tx("pm-requisitos"))
                        .on_hover_text(tx("pm-requisitos_ajuda"));
                    if !reqs.iter().any(|(i, _, c)| *c || m.requisitos.contains(i)) {
                        ui.label(RichText::new(tx("pm-sem_aprovados")).weak());
                    }
                    ui.horizontal_wrapped(|ui| {
                        for (i, n, congelado) in &reqs {
                            let mut marcado = m.requisitos.contains(i);
                            if !congelado && !marcado {
                                continue;
                            }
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
                // Aberto ou rejeitado sai; aprovado fica no histórico dos requisitos.
                if m.estado != EstadoPedido::Aprovado
                    && utsim_ui_tema::campos::botao_confirmado_com_aviso(
                        ui,
                        tx("pm-excluir"),
                        tx("pm-excluir_aviso"),
                        ("pm_excluir", m.id),
                    )
                {
                    apagar = Some((m.id, m.codigo.clone()));
                }
            });
        }
        if let Some((id, codigo)) = apagar {
            msg = Some(
                p.remover_pedido(id)
                    .map(|_| fx("pm-excluido", &[("codigo", sx(codigo))]))
                    .map_err(|e| crate::texto::erro(&e)),
            );
        }
        if let Some((id, aprovar)) = decidir {
            msg = Some(
                p.decidir_pedido(id, aprovar, autor, &hoje())
                    .map(|_| tx("pm-decisao_registrada").to_string())
                    .map_err(|e| crate::texto::erro(&e)),
            );
        }
        msg
    }
}

/// A linha que diz o que é cada tipo de requisito.
fn ajuda_tipo(t: TipoRequisito) -> &'static str {
    match t {
        TipoRequisito::Cliente => "tipo-cliente_ajuda",
        TipoRequisito::Tecnico => "tipo-tecnico_ajuda",
        TipoRequisito::Regulatorio => "tipo-regulatorio_ajuda",
        TipoRequisito::Seguranca => "tipo-seguranca_ajuda",
        TipoRequisito::Qualidade => "tipo-qualidade_ajuda",
    }
}

/// O campo "de onde vem" com o nome que o tipo pede: `(rótulo, ajuda, dica)`. `None`: o
/// tipo não pede (a origem fica em "Mais detalhes").
fn campo_fonte(t: TipoRequisito) -> Option<(&'static str, &'static str, &'static str)> {
    match t {
        TipoRequisito::Cliente => Some((
            "req-fonte_cliente",
            "req-fonte_cliente_ajuda",
            "req-fonte_cliente_dica",
        )),
        TipoRequisito::Regulatorio => Some((
            "req-fonte_norma",
            "req-fonte_norma_ajuda",
            "req-fonte_norma_dica",
        )),
        TipoRequisito::Seguranca => Some((
            "req-fonte_perigo",
            "req-fonte_perigo_ajuda",
            "req-fonte_perigo_dica",
        )),
        TipoRequisito::Tecnico | TipoRequisito::Qualidade => None,
    }
}

/// A caixa que escolhe o requisito de cima na hierarquia.
fn campo_pai(
    ui: &mut Ui,
    id: &str,
    pai: Option<Id>,
    pais: &[(Id, String)],
    novo_pai: &mut Option<Option<Id>>,
) {
    let atual = pai
        .and_then(|x| pais.iter().find(|(i, _)| *i == x))
        .map_or(tx("req-sem_pai").to_string(), |(_, n)| n.clone());
    egui::ComboBox::from_id_salt(id)
        .selected_text(atual)
        .width(300.0)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(pai.is_none(), tx("req-sem_pai"))
                .clicked()
            {
                *novo_pai = Some(None);
            }
            for (i, n) in pais {
                if ui.selectable_label(pai == Some(*i), n).clicked() {
                    *novo_pai = Some(Some(*i));
                }
            }
        });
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
    // A coluna da característica crítica só aparece quando alguma especificação tem uma.
    let com_caracteristica = p
        .requisitos
        .iter()
        .flat_map(|r| &r.especificacoes)
        .any(|e| e.caracteristica.is_some());
    // As verificações de um requisito, com a cor do resultado.
    let verificacoes = |ui: &mut Ui, vs: &[&Verificacao]| {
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
    };
    egui::Grid::new(("rastreabilidade", com_caracteristica))
        .striped(true)
        .num_columns(if com_caracteristica { 5 } else { 4 })
        .spacing([16.0, 4.0])
        .show(ui, |ui| {
            for h in [
                "ras-requisito",
                "ras-estado",
                "ras-especificacao",
                "ras-caracteristica",
                "ras-verificacao",
            ] {
                if h == "ras-caracteristica" && !com_caracteristica {
                    continue;
                }
                ui.strong(tx(h));
            }
            ui.end_row();
            for r in &p.requisitos {
                if ui.link(format!("{} {}", r.codigo, r.titulo)).clicked() {
                    estado.sel = Some(r.id);
                    estado.ir_para = Some(Tela::Requisitos);
                }
                ui.label(widgets::nome_estado(r.estado));
                // As verificações do requisito como um todo (sem especificação).
                let do_todo: Vec<&Verificacao> = r
                    .verificacoes
                    .iter()
                    .filter(|v| v.especificacao.is_none())
                    .collect();
                if r.especificacoes.is_empty() {
                    ui.colored_label(amarelo, tx("ras-falta_spec"));
                    if com_caracteristica {
                        ui.label("");
                    }
                    verificacoes(ui, &do_todo);
                    ui.end_row();
                    continue;
                }
                let mut primeira = true;
                let mut primeira_linha = true;
                for e in &r.especificacoes {
                    if !primeira {
                        ui.label("");
                        ui.label("");
                    }
                    primeira = false;
                    // Os números saem com a vírgula ou o ponto da língua.
                    let num = |x: f64| utsim_idiomas::marca_decimal(&x.to_string());
                    let limites = match (e.lie, e.lse) {
                        (Some(a), Some(b)) => {
                            format!(" [{} – {}] {}", num(a), num(b), e.unidade)
                        }
                        (Some(a), None) => format!(" ≥ {} {}", num(a), e.unidade),
                        (None, Some(b)) => format!(" ≤ {} {}", num(b), e.unidade),
                        (None, None) => match e.alvo {
                            Some(a) => format!(" = {} {}", num(a), e.unidade),
                            None => String::new(),
                        },
                    };
                    ui.label(format!("{}{limites}", e.descricao));
                    if com_caracteristica {
                        // A característica crítica da especificação e o último Cpk dela.
                        match e
                            .caracteristica
                            .and_then(|c| p.caracteristicas.iter().find(|x| x.id == c))
                        {
                            Some(c) => {
                                ui.horizontal(|ui| {
                                    ui.label(&c.nome);
                                    if let Some(est) = c.ultimo_estudo() {
                                        use utsim_produto_core::roteiros::NivelCpk;
                                        let cor = match est.nivel() {
                                            Some(NivelCpk::Capaz) => verde,
                                            Some(NivelCpk::Justo) => amarelo,
                                            Some(NivelCpk::Incapaz) => vermelho,
                                            None => Color32::GRAY,
                                        };
                                        let cpk = est.cpk.map_or("—".to_string(), |x| {
                                            utsim_idiomas::marca_decimal(&format!("{x:.2}"))
                                        });
                                        crate::visual::pilula(ui, &format!("Cpk {cpk}"), cor);
                                    }
                                });
                            }
                            None => {
                                ui.label(RichText::new("—").weak());
                            }
                        }
                    }
                    let mut vs: Vec<&Verificacao> = r
                        .verificacoes
                        .iter()
                        .filter(|v| v.especificacao == Some(e.id))
                        .collect();
                    // Na primeira linha do requisito entram também as do requisito todo.
                    let falta = vs.is_empty();
                    if std::mem::take(&mut primeira_linha) {
                        vs.extend(do_todo.iter().copied());
                    }
                    ui.horizontal(|ui| {
                        if falta {
                            ui.colored_label(amarelo, tx("ras-falta_verif"));
                        }
                        verificacoes(ui, &vs);
                    });
                    ui.end_row();
                }
            }
        });
}

/// O que se arrasta na lista de requisitos.
#[derive(Clone, Copy)]
struct ArrastoReq(Id);

impl Estado {
    /// A lista em árvore, desenhada: a faixa da cor do tipo, o código, o título, o estado
    /// e quantas especificações e verificações tem. Arrastar um requisito para cima de outro
    /// o põe abaixo dele; com Shift, logo antes dele, no mesmo nível; na faixa do topo, ele
    /// sobe para o topo.
    fn lista(&mut self, ui: &mut Ui, p: &mut Projeto) -> Option<Result<String, String>> {
        let mut acao: Option<(Id, Option<Id>, bool)> = None;
        let arrasto = egui::DragAndDrop::payload::<ArrastoReq>(ui.ctx());
        let mut lista = Vec::new();
        arvore(p, None, 0, &mut lista);
        let largura = ui.available_width();
        // A faixa do topo aparece só durante um arrasto.
        if arrasto.is_some() {
            let (r, resp) = ui.allocate_exact_size(vec2(largura, 26.0), Sense::hover());
            let em_cima = resp.contains_pointer();
            ui.painter().rect(
                r,
                CornerRadius::same(6),
                tinta(if em_cima { 70 } else { 20 }),
                Stroke::new(1.0, tinta(140)),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                tx("req-soltar_topo"),
                FontId::proportional(12.0),
                ui.visuals().text_color(),
            );
            if let Some(a) = resp.dnd_release_payload::<ArrastoReq>() {
                acao = Some((a.0, None, false));
            }
        }
        for (nivel, id) in lista {
            let Some(r) = p.requisito(id) else { continue };
            if self.filtro.is_some_and(|f| f != r.tipo) {
                continue;
            }
            let (rect, resp) = ui.allocate_exact_size(vec2(largura, 46.0), Sense::click_and_drag());
            if resp.drag_started() {
                egui::DragAndDrop::set_payload(ui.ctx(), ArrastoReq(id));
            }
            let alvo = arrasto.as_ref().is_some_and(|a| a.0 != id) && resp.contains_pointer();
            if let Some(a) = resp.dnd_release_payload::<ArrastoReq>()
                && a.0 != id
            {
                let antes = ui.input(|i| i.modifiers.shift);
                acao = Some((a.0, Some(id), antes));
            }
            let sel = self.sel == Some(id);
            let pnt = ui.painter();
            let recuo = 18.0 * nivel as f32;
            let corpo = Rect::from_min_max(rect.min + vec2(recuo, 2.0), rect.max - vec2(0.0, 2.0));
            let fundo = if sel {
                tinta(45)
            } else if alvo {
                tinta(60)
            } else if resp.hovered() {
                Color32::from_white_alpha(10)
            } else {
                Color32::TRANSPARENT
            };
            pnt.rect_filled(corpo, CornerRadius::same(6), fundo);
            if alvo {
                let shift = ui.input(|i| i.modifiers.shift);
                if shift {
                    pnt.line_segment(
                        [corpo.left_top(), corpo.right_top()],
                        Stroke::new(3.0, Color32::WHITE),
                    );
                } else {
                    pnt.rect_stroke(
                        corpo,
                        CornerRadius::same(6),
                        Stroke::new(2.0, Color32::WHITE),
                        egui::StrokeKind::Inside,
                    );
                }
            }
            if sel {
                pnt.rect_filled(
                    Rect::from_min_size(corpo.min - vec2(6.0, 0.0), vec2(3.0, corpo.height())),
                    CornerRadius::same(1),
                    crate::COR_APP,
                );
            }
            // A faixa do tipo.
            pnt.rect_filled(
                Rect::from_min_size(corpo.min, vec2(4.0, corpo.height())),
                CornerRadius::same(2),
                crate::visual::cor_tipo(r.tipo),
            );
            if nivel > 0 {
                let x = corpo.left() - 10.0;
                let fraco = ui.visuals().weak_text_color();
                pnt.line_segment(
                    [pos2(x, rect.top()), pos2(x, rect.center().y)],
                    Stroke::new(1.0, fraco),
                );
                pnt.line_segment(
                    [
                        pos2(x, rect.center().y),
                        pos2(corpo.left(), rect.center().y),
                    ],
                    Stroke::new(1.0, fraco),
                );
            }
            let cor_estado = crate::visual::cor_estado(r.estado);
            let fonte = FontId::proportional(13.5);
            let texto = ui.visuals().text_color();
            let fraco = ui.visuals().weak_text_color();
            pnt.text(
                pos2(corpo.left() + 12.0, corpo.top() + 12.0),
                Align2::LEFT_CENTER,
                &r.codigo,
                FontId::monospace(12.0),
                crate::visual::cor_tipo(r.tipo),
            );
            let titulo = if r.estado == EstadoRequisito::Rejeitado {
                format!("~ {}", r.titulo)
            } else {
                r.titulo.clone()
            };
            let galley = pnt.layout(
                titulo,
                fonte,
                if r.estado == EstadoRequisito::Rejeitado {
                    fraco
                } else {
                    texto
                },
                corpo.width() - 130.0,
            );
            let corte = Rect::from_min_max(
                pos2(corpo.left() + 12.0, corpo.top() + 20.0),
                pos2(corpo.right() - 110.0, corpo.bottom()),
            );
            pnt.with_clip_rect(corte).galley(corte.min, galley, texto);
            // O estado numa pílula à direita.
            let nome_estado = widgets::nome_estado(r.estado);
            let g = pnt.layout_no_wrap(
                nome_estado.to_string(),
                FontId::proportional(11.0),
                cor_estado,
            );
            let pil = Rect::from_min_size(
                pos2(corpo.right() - g.size().x - 20.0, corpo.top() + 5.0),
                vec2(g.size().x + 14.0, 17.0),
            );
            pnt.rect_filled(
                pil,
                CornerRadius::same(8),
                Color32::from_rgba_unmultiplied(cor_estado.r(), cor_estado.g(), cor_estado.b(), 40),
            );
            pnt.galley(pil.center() - g.size() / 2.0, g, cor_estado);
            let ok = r
                .verificacoes
                .iter()
                .filter(|v| v.resultado == Resultado::Passou)
                .count();
            pnt.text(
                pos2(corpo.right() - 8.0, corpo.bottom() - 9.0),
                Align2::RIGHT_CENTER,
                fx(
                    "req-contagem",
                    &[
                        ("spec", (r.especificacoes.len() as i64).into()),
                        ("ok", (ok as i64).into()),
                        ("ver", (r.verificacoes.len() as i64).into()),
                    ],
                ),
                FontId::proportional(11.0),
                if r.verificacoes
                    .iter()
                    .any(|v| v.resultado == Resultado::Falhou)
                {
                    crate::visual::VERMELHO
                } else {
                    fraco
                },
            );
            let resp = resp.on_hover_text(format!(
                "{}\n{}",
                tx("req-contagem_ajuda"),
                tx("req-dica_arrastar")
            ));
            if resp.clicked() {
                self.sel = Some(id);
                self.resumo.clear();
            }
            resp.context_menu(|ui| {
                if ui.button(tx("req-excluir")).clicked() {
                    self.sel = Some(id);
                    self.confirmar_excluir = Some(id);
                    ui.close();
                }
            });
        }
        // O requisito sendo arrastado acompanha o ponteiro.
        if let (Some(a), Some(pos)) = (arrasto, ui.ctx().pointer_interact_pos())
            && let Some(r) = p.requisito(a.0)
        {
            let camada = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                ui.id().with("arrasto_req"),
            ));
            let txt = format!("{}  {}", r.codigo, r.titulo);
            let g = camada.layout_no_wrap(txt, FontId::proportional(13.0), Color32::WHITE);
            let rr = Rect::from_min_size(pos + vec2(12.0, 6.0), g.size() + vec2(18.0, 10.0));
            camada.rect_filled(rr, CornerRadius::same(6), crate::COR_APP);
            camada.galley(rr.min + vec2(9.0, 5.0), g, Color32::WHITE);
        }
        let (de, alvo, antes) = acao?;
        let r = match (alvo, antes) {
            (None, _) => p.definir_pai(de, None),
            (Some(a), true) => p.mover_antes(de, a),
            (Some(a), false) => p.definir_pai(de, Some(a)),
        };
        Some(
            r.map(|_| tx("req-movido").to_string())
                .map_err(|e| crate::texto::erro(&e)),
        )
    }
}

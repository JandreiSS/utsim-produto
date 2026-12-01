//! As fases e os portões: a linha das fases, o detalhe da fase escolhida (entregas,
//! checklist, aprovadores), a decisão do portão e o registro das decisões.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Shape, Stroke, Ui, pos2,
    vec2,
};
use utsim_produto_core::Projeto;
use utsim_produto_core::assinaturas::{self, Aprovacao, Papel, Selado, Situacao};
use utsim_produto_core::evidencia::{Evidencia, Regra};
use utsim_produto_core::fases::{Aprovador, Decisao, Entrega, ItemChecklist, ModeloFases};

use super::Msg;
use crate::COR_APP;
use crate::app::hoje;
use crate::texto::{fx, sx, tx};
use crate::visual::{AMARELO, VERDE, VERMELHO, tinta};
use crate::widgets::{self, titulo};

pub struct Estado {
    pub sel: Option<usize>,
    decisao: Decisao,
    justificativa: String,
    /// As assinaturas lidas da pasta (o app põe antes de desenhar).
    pub selos: Vec<Selado>,
    /// O projeto está numa pasta: só assim há onde guardar uma assinatura.
    pub com_pasta: bool,
    /// Uma aprovação ou decisão a selar (o app tira e sela depois de desenhar).
    pub assinar: Option<Aprovacao>,
    /// O portão (índice da fase) cujo relatório gravar (o app tira e grava).
    pub relatorio: Option<usize>,
    /// A decisão clicada, esperando "Confirmar" (decidir não se desfaz).
    confirmar: Option<Decisao>,
    /// A tela pede para ir a outra (a ferramenta que dá a evidência de um item).
    pub ir_para: Option<crate::app::Tela>,
}

/// O nome de uma regra de evidência.
pub fn nome_regra(r: Regra) -> &'static str {
    tx(match r {
        Regra::RequisitosCliente => "regra-requisitos_cliente",
        Regra::Especificados => "regra-especificados",
        Regra::Verificados => "regra-verificados",
        Regra::Estrutura => "regra-estrutura",
        Regra::Roteiros => "regra-roteiros",
        Regra::Caracteristicas => "regra-caracteristicas",
        Regra::Capacidade => "regra-capacidade",
        Regra::Modelo => "regra-modelo",
        Regra::FmeaProjeto => "regra-fmea_projeto",
        Regra::FmeaProcesso => "regra-fmea_processo",
    })
}

/// A tela onde se resolve o que a regra confere.
fn tela_da_regra(r: Regra) -> crate::app::Tela {
    use crate::app::Tela;
    match r {
        Regra::RequisitosCliente | Regra::Especificados => Tela::Requisitos,
        Regra::Verificados => Tela::Rastreabilidade,
        Regra::Estrutura => Tela::Estrutura,
        Regra::Roteiros => Tela::Roteiros,
        Regra::Caracteristicas | Regra::Capacidade => Tela::Caracteristicas,
        Regra::Modelo => Tela::Simulacao,
        Regra::FmeaProjeto | Regra::FmeaProcesso => Tela::Fmea,
    }
}

/// O que o projeto diz de uma regra, numa linha, e a cor dela: verde quando está tudo, âmbar
/// quando falta, apagada quando o projeto ainda não tem o que conferir.
pub fn texto_evidencia(ui: &Ui, r: Regra, e: Evidencia) -> (String, eframe::egui::Color32) {
    if e.total == 0 {
        return (
            fx("ev-nada", &[("regra", sx(nome_regra(r).to_string()))]),
            ui.visuals().weak_text_color(),
        );
    }
    (
        fx(
            "ev-contagem",
            &[
                ("regra", sx(nome_regra(r).to_string())),
                ("feito", (e.feito as i64).into()),
                ("total", (e.total as i64).into()),
            ],
        ),
        if e.completa() { VERDE } else { AMARELO },
    )
}

impl Default for Estado {
    fn default() -> Self {
        Estado {
            sel: None,
            decisao: Decisao::Seguir,
            justificativa: String::new(),
            selos: Vec::new(),
            com_pasta: false,
            assinar: None,
            relatorio: None,
            confirmar: None,
            ir_para: None,
        }
    }
}

impl Estado {
    pub fn ui(&mut self, ui: &mut Ui, p: &mut Projeto, autor: &str) -> Msg {
        titulo(ui, tx("fas-titulo"), tx("fas-explicacao"));
        let mut msg = None;
        let pode_trocar = p.fases.pode_trocar_modelo();
        // A evidência que o projeto dá a cada regra. Num estudo só de fases não há projeto
        // para conferir: o checklist é só a caixa.
        let evidencias: Vec<(Regra, Evidencia)> = if p.ferramenta.is_some() {
            Vec::new()
        } else {
            Regra::TODAS.iter().map(|r| (*r, p.evidencia(*r))).collect()
        };
        let evidencia = |r: Regra| evidencias.iter().find(|(x, _)| *x == r).map(|(_, e)| *e);
        if p.fases.fases.is_empty() {
            let b = crate::visual::estado_vazio(
                ui,
                utsim_ui_tema::abertura::Simbolo::Continuar,
                tx("fas-vazio_titulo"),
                tx("fas-vazio_texto"),
                &[
                    tx("fas-usar_padrao"),
                    tx("fas-usar_apqp"),
                    tx("fas-nova_fase"),
                ],
            );
            match b {
                Some(0) => p.fases = crate::app::fases_padrao(),
                Some(1) => p.fases = crate::app::fases_apqp(),
                Some(2) => {
                    p.fases.nova_fase(&fx("fas-fase_n", &[("n", 1i64.into())]));
                }
                _ => {}
            }
            return None;
        }
        if let Some((de, para)) = self.linha_do_tempo(ui, &p.fases) {
            if let Err(e) = p.fases.mover(de, para) {
                msg = Some(Err(crate::texto::erro(&e)));
            } else {
                self.sel = Some(para);
            }
        }
        let nome_projeto = p.nome.clone();
        let m = &mut p.fases;
        ui.horizontal(|ui| {
            if ui.button(format!("+ {}", tx("fas-nova_fase"))).clicked() {
                let nome = fx("fas-fase_n", &[("n", ((m.fases.len() + 1) as i64).into())]);
                self.sel = Some(m.nova_fase(&nome));
            }
            ui.separator();
            ui.label(RichText::new(tx("fas-dica_arrastar")).weak().small());
        });
        if m.encerrado {
            ui.horizontal(|ui| {
                ui.colored_label(
                    if m.concluido() { VERDE } else { VERMELHO },
                    if m.concluido() {
                        tx("fas-projeto_concluido")
                    } else {
                        tx("fas-projeto_parado")
                    },
                );
                if utsim_ui_tema::campos::botao_confirmado_com_aviso(
                    ui,
                    tx("fas-reabrir"),
                    tx("fas-reabrir_aviso"),
                    "reabrir_projeto",
                ) {
                    msg = Some(
                        m.reabrir(autor, &hoje(), "")
                            .map(|_| tx("fas-reaberto").to_string())
                            .map_err(|e| crate::texto::erro(&e)),
                    );
                    self.sel = None;
                }
            });
        }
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
        // Tudo o que o portão pede, feito ou não, para a lista com ✓ e ✗. O terceiro campo é
        // o aviso de um item marcado que o projeto ainda não confirma.
        let itens_portao: Vec<(bool, String, Option<String>)> = {
            let f = &m.fases[i];
            let mut v = Vec::new();
            for e in &f.entregas {
                v.push((
                    e.feita,
                    fx("fas-pend_entrega", &[("nome", sx(e.nome.clone()))]),
                    None,
                ));
            }
            for c in &f.checklist {
                let aviso = c
                    .regra
                    .and_then(|r| evidencia(r).map(|e| (r, e)))
                    .filter(|(_, e)| c.ok && !e.completa())
                    .map(|(r, e)| texto_evidencia(ui, r, e).0);
                v.push((
                    c.ok,
                    fx("fas-pend_checklist", &[("nome", sx(c.texto.clone()))]),
                    aviso,
                ));
            }
            for a in &f.aprovadores {
                v.push((
                    a.aprovou == Some(true),
                    fx("fas-pend_aprovador", &[("nome", sx(a.nome.clone()))]),
                    None,
                ));
            }
            v
        };
        let resumo = assinaturas::resumo_fase(&m.fases[i]);
        let nome_fase = m.fases[i].nome.clone();
        let base = Aprovacao {
            projeto: nome_projeto,
            fase: m.id_fase(i),
            nome_fase,
            pessoa: autor.to_string(),
            papel: Papel::Aprovador { aprovou: true },
            data: hoje(),
            conteudo: resumo,
        };
        let selos = std::mem::take(&mut self.selos);
        let mut remover = false;
        let mut trocar: Option<ModeloFases> = None;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_max_width(700.0);
                {
                    let f = &mut m.fases[i];
                    ui.heading(fx(
                        "fas-fase_titulo",
                        &[("n", ((i + 1) as i64).into()), ("nome", sx(f.nome.clone()))],
                    ));
                    egui::Grid::new("fase_campos")
                        .striped(false)
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            widgets::rotulo(ui, tx("fas-nome"), tx("fas-nome_ajuda"));
                            ui.add_sized([260.0, 22.0], egui::TextEdit::singleline(&mut f.nome));
                            ui.end_row();
                            widgets::rotulo(ui, tx("fas-objetivo"), tx("fas-objetivo_ajuda"));
                            ui.add_sized(
                                [420.0, 22.0],
                                egui::TextEdit::singleline(&mut f.objetivo),
                            );
                            ui.end_row();
                        });

                    widgets::passo(
                        ui,
                        1,
                        tx("fas-passo_entregas"),
                        tx("fas-passo_entregas_ajuda"),
                    );
                    let mut tirar = None;
                    egui::Grid::new("entregas")
                        .striped(false)
                        .num_columns(5)
                        .show(ui, |ui| {
                            if !f.entregas.is_empty() {
                                for h in [
                                    "",
                                    "fas-entrega_dica",
                                    "fas-responsavel",
                                    "fas-documento",
                                    "",
                                ] {
                                    ui.label(
                                        RichText::new(if h.is_empty() { "" } else { tx(h) })
                                            .small()
                                            .weak(),
                                    );
                                }
                                ui.end_row();
                            }
                            for (k, e) in f.entregas.iter_mut().enumerate() {
                                ui.checkbox(&mut e.feita, "");
                                ui.push_id(("en", k), |ui| {
                                    ui.add_sized(
                                        [220.0, 22.0],
                                        egui::TextEdit::singleline(&mut e.nome)
                                            .hint_text(tx("fas-entrega_dica")),
                                    )
                                });
                                ui.push_id(("er", k), |ui| {
                                    ui.add_sized(
                                        [120.0, 22.0],
                                        egui::TextEdit::singleline(&mut e.responsavel)
                                            .hint_text(tx("fas-responsavel")),
                                    )
                                });
                                ui.push_id(("ed", k), |ui| {
                                    ui.add_sized(
                                        [200.0, 22.0],
                                        egui::TextEdit::singleline(&mut e.documento)
                                            .hint_text(tx("fas-documento")),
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
                    if ui.button(widgets::mais(tx("fas-nova_entrega"))).clicked() {
                        f.entregas.push(Entrega::default());
                    }

                    widgets::passo(
                        ui,
                        2,
                        tx("fas-passo_checklist"),
                        tx("fas-passo_checklist_ajuda"),
                    );
                    let mut tirar = None;
                    for (k, c) in f.checklist.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.ok, "");
                            ui.push_id(("ck", k), |ui| {
                                ui.add_sized(
                                    [420.0, 22.0],
                                    egui::TextEdit::singleline(&mut c.texto),
                                )
                            });
                            // A evidência do projeto para este item (só num projeto).
                            if !evidencias.is_empty() {
                                egui::ComboBox::from_id_salt(("regra", k))
                                    // Ligado, o seletor fica na cor do app; solto, apagado.
                                    .selected_text(if c.regra.is_some() {
                                        RichText::new(tx("fas-evidencia")).small().color(COR_APP)
                                    } else {
                                        RichText::new(tx("fas-evidencia")).small().weak()
                                    })
                                    .width(96.0)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut c.regra,
                                            None,
                                            tx("regra-nenhuma"),
                                        );
                                        for r in Regra::TODAS {
                                            ui.selectable_value(
                                                &mut c.regra,
                                                Some(r),
                                                nome_regra(r),
                                            );
                                        }
                                    })
                                    .response
                                    .on_hover_text(tx("fas-evidencia_ajuda"));
                            }
                            if ui.small_button("×").clicked() {
                                tirar = Some(k);
                            }
                        });
                        if let Some(r) = c.regra
                            && let Some(e) = evidencia(r)
                        {
                            ui.horizontal(|ui| {
                                ui.add_space(30.0);
                                let (texto, cor) = texto_evidencia(ui, r, e);
                                ui.label(RichText::new(texto).small().color(cor));
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new(tx("vis-abrir")).small())
                                            .small(),
                                    )
                                    .on_hover_text(tx("ev-abrir_ajuda"))
                                    .clicked()
                                {
                                    self.ir_para = Some(tela_da_regra(r));
                                }
                            });
                        }
                    }
                    if let Some(k) = tirar {
                        f.checklist.remove(k);
                    }
                    if ui.button(widgets::mais(tx("fas-novo_item"))).clicked() {
                        f.checklist.push(ItemChecklist::default());
                    }

                    widgets::passo(
                        ui,
                        3,
                        tx("fas-passo_aprovadores"),
                        tx("fas-passo_aprovadores_ajuda"),
                    );
                    let mut tirar = None;
                    for (k, a) in f.aprovadores.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.push_id(("ap", k), |ui| {
                                ui.add_sized(
                                    [200.0, 22.0],
                                    egui::TextEdit::singleline(&mut a.nome)
                                        .hint_text(tx("fas-aprovador_dica")),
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
                            let eu = !autor.trim().is_empty()
                                && a.nome.trim().to_lowercase() == autor.trim().to_lowercase();
                            if let Some(s) = assinaturas::do_aprovador(&selos, base.fase, &a.nome) {
                                selo(ui, s, &situacao_aprovador(s, &base));
                            } else if eu
                                && self.com_pasta
                                && a.aprovou == Some(true)
                                && ui
                                    .small_button(tx("fas-assinar"))
                                    .on_hover_text(tx("fas-assinar_ajuda"))
                                    .clicked()
                            {
                                self.assinar = Some(base.clone());
                            }
                            if ui.small_button("×").clicked() {
                                tirar = Some(k);
                            }
                        });
                    }
                    if let Some(k) = tirar {
                        f.aprovadores.remove(k);
                    }
                    if ui.button(widgets::mais(tx("fas-novo_aprovador"))).clicked() {
                        f.aprovadores.push(Aprovador::default());
                    }

                    // O que se usa menos: as datas, trocar o modelo e excluir a fase.
                    ui.add_space(10.0);
                    egui::CollapsingHeader::new(RichText::new(tx("req-mais_detalhes")).strong())
                        .id_salt(("fase_mais", i))
                        .show(ui, |ui| {
                            egui::Grid::new("fase_datas")
                                .num_columns(2)
                                .spacing([10.0, 6.0])
                                .show(ui, |ui| {
                                    widgets::rotulo(ui, tx("fas-inicio"), tx("fas-datas_ajuda"));
                                    widgets::campo_data(ui, &mut f.inicio_previsto);
                                    ui.end_row();
                                    widgets::rotulo(ui, tx("fas-fim"), tx("fas-datas_ajuda"));
                                    let inicio = f.inicio_previsto.clone();
                                    widgets::campo_data_desde(
                                        ui,
                                        &mut f.fim_previsto,
                                        Some(&inicio),
                                    );
                                    ui.end_row();
                                });
                            if pode_trocar {
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(tx("fas-trocar_modelo")).weak());
                                    if utsim_ui_tema::campos::botao_confirmado_com_aviso(
                                        ui,
                                        tx("fas-usar_padrao"),
                                        tx("fas-trocar_modelo_aviso"),
                                        "usar_padrao",
                                    ) {
                                        trocar = Some(crate::app::fases_padrao());
                                    }
                                    let aviso_apqp = format!(
                                        "{} {}",
                                        tx("fas-apqp_ajuda"),
                                        tx("fas-trocar_modelo_aviso")
                                    );
                                    if utsim_ui_tema::campos::botao_confirmado_com_aviso(
                                        ui,
                                        tx("fas-usar_apqp"),
                                        &aviso_apqp,
                                        "usar_apqp",
                                    ) {
                                        trocar = Some(crate::app::fases_apqp());
                                    }
                                });
                            }
                            ui.add_space(6.0);
                            if i > atual {
                                if utsim_ui_tema::campos::botao_confirmado_com_aviso(
                                    ui,
                                    tx("fas-remover_fase"),
                                    tx("fas-remover_fase_aviso"),
                                    ("remover_fase", i),
                                ) {
                                    remover = true;
                                }
                            } else {
                                ui.label(RichText::new(tx("fas-remover_fase_nao")).small().weak());
                            }
                        });
                }
            });
            ui.add_space(18.0);
            ui.vertical(|ui| {
                if i == atual && !encerrado {
                    egui::Frame::group(ui.style())
                        .stroke(Stroke::new(1.5, COR_APP))
                        .show(ui, |ui| {
                            widgets::passo(
                                ui,
                                4,
                                tx("fas-passo_decidir"),
                                tx("fas-passo_decidir_ajuda"),
                            );
                            if pend.is_empty() {
                                ui.colored_label(VERDE, tx("fas-sem_pendencias"));
                            } else {
                                ui.label(fx(
                                    "fas-pendencias",
                                    &[("n", (pend.len() as i64).into())],
                                ));
                            }
                            for (feito, texto, aviso) in &itens_portao {
                                ui.horizontal(|ui| {
                                    let (r, _) =
                                        ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                                    marca(ui.painter(), r.center(), *feito);
                                    if *feito {
                                        ui.label(RichText::new(texto).weak());
                                    } else {
                                        ui.label(texto);
                                    }
                                });
                                // Marcado, mas o projeto ainda não confirma: o portão avisa.
                                if let Some(a) = aviso {
                                    ui.horizontal(|ui| {
                                        ui.add_space(22.0);
                                        ui.label(RichText::new(a).small().color(AMARELO));
                                    });
                                }
                            }
                            ui.add_space(4.0);
                            ui.add_sized(
                                [520.0, 22.0],
                                egui::TextEdit::singleline(&mut self.justificativa)
                                    .hint_text(tx("fas-justificativa_dica")),
                            );
                            ui.add_space(4.0);
                            // A decisão: um botão colorido por saída do portão.
                            let mut decidir = None;
                            ui.horizontal(|ui| {
                                for (d, cor) in [
                                    (Decisao::Seguir, VERDE),
                                    (Decisao::Segurar, AMARELO),
                                    (Decisao::Voltar, crate::visual::AZUL),
                                    (Decisao::Parar, VERMELHO),
                                ] {
                                    let pode = d != Decisao::Seguir || pend.is_empty();
                                    let r = crate::visual::botao_cor(
                                        ui,
                                        widgets::nome_decisao(d),
                                        cor,
                                        pode,
                                    );
                                    let r = if pode {
                                        r.on_hover_text(widgets::ajuda_decisao(d))
                                    } else {
                                        r.on_hover_text(tx("fas-seguir_bloqueado"))
                                    };
                                    if r.clicked() {
                                        self.confirmar = Some(d);
                                    }
                                }
                            });
                            if let Some(d) = self.confirmar {
                                ui.horizontal(|ui| {
                                    ui.label(fx(
                                        "fas-confirmar_decisao",
                                        &[("decisao", crate::texto::vx(&widgets::nome_decisao(d)))],
                                    ));
                                    let erro = ui.visuals().error_fg_color;
                                    if ui
                                        .button(RichText::new(tx("fas-confirmar")).color(erro))
                                        .clicked()
                                    {
                                        decidir = Some(d);
                                        self.confirmar = None;
                                    }
                                    if ui.button(tx("fas-cancelar")).clicked() {
                                        self.confirmar = None;
                                    }
                                });
                            }
                            if let Some(d) = decidir {
                                self.decisao = d;
                                {
                                    match m.decidir(
                                        self.decisao,
                                        autor,
                                        &hoje(),
                                        self.justificativa.trim(),
                                    ) {
                                        Ok(()) => {
                                            msg =
                                                Some(Ok(tx("fas-decisao_registrada").to_string()));
                                            // Quem decide sela a decisão.
                                            self.assinar = Some(Aprovacao {
                                                papel: Papel::Decisao {
                                                    decisao: self.decisao,
                                                    justificativa: self
                                                        .justificativa
                                                        .trim()
                                                        .to_string(),
                                                },
                                                ..base.clone()
                                            });
                                            self.justificativa.clear();
                                            self.sel = None;
                                        }
                                        Err(e) => msg = Some(Err(crate::texto::erro(&e))),
                                    }
                                }
                            }
                        });
                } else {
                    ui.label(
                        RichText::new(if i < atual || encerrado {
                            tx("fas-portao_passado")
                        } else {
                            tx("fas-portao_futuro")
                        })
                        .weak(),
                    );
                }
                ui.add_space(8.0);
                if ui
                    .button(tx("rel-botao"))
                    .on_hover_text(tx("rel-botao_ajuda"))
                    .clicked()
                {
                    self.relatorio = Some(i);
                }
            });
        });
        if let Some(novo) = trocar {
            p.fases = novo;
            self.sel = None;
            return msg;
        }
        if remover {
            match p.fases.remover(i) {
                Ok(f) => msg = Some(Ok(fx("fas-removida", &[("nome", sx(f.nome))]))),
                Err(e) => msg = Some(Err(crate::texto::erro(&e))),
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
            ui.horizontal(|ui| {
                ui.label(linha);
                if let Some(s) = assinaturas::da_decisao(&selos, d, m) {
                    selo(ui, s, &assinaturas::situacao(s, m));
                }
            });
        }
        self.selos = selos;
        msg
    }
}

/// A situação de um selo de aprovador diante da fase como está agora (o resumo de `base`).
fn situacao_aprovador(s: &Selado, base: &Aprovacao) -> Situacao {
    match &s.aprovacao {
        None => Situacao::Invalida,
        Some(a) if a.conteudo == base.conteudo => Situacao::Valida,
        Some(_) => Situacao::MudouDepois,
    }
}

/// A pílula de uma assinatura: verde valendo, amarela se a fase mudou depois, vermelha se o
/// arquivo foi mexido. Passando o ponteiro, a chave e o momento.
fn selo(ui: &mut Ui, s: &Selado, situacao: &Situacao) {
    let (texto, cor) = match situacao {
        Situacao::Valida => (tx("fas-assinada"), VERDE),
        Situacao::MudouDepois => (tx("fas-assinada_mudou"), AMARELO),
        Situacao::Invalida => (tx("fas-assinatura_invalida"), VERMELHO),
    };
    let r = ui
        .scope(|ui| crate::visual::pilula(ui, texto, cor))
        .response;
    let quem = s.aprovacao.as_ref().map_or("?", |a| a.pessoa.as_str());
    r.on_hover_text(fx(
        "fas-assinada_ajuda",
        &[
            ("quem", sx(quem.to_string())),
            ("chave", sx(s.chave_curta().to_string())),
        ],
    ));
}

/// O que se arrasta na linha do tempo: o índice da fase.
#[derive(Clone, Copy)]
struct ArrastoFase(usize);

const W_FASE: f32 = 200.0;
const H_FASE: f32 = 92.0;
const PONTA: f32 = 16.0;
const VAO: f32 = 6.0;

impl Estado {
    /// A linha do tempo desenhada: um cartão em seta por fase (feita, atual, a fazer), com
    /// o número, o nome, o andamento e o portão. Devolve o pedido de mover uma fase.
    fn linha_do_tempo(&mut self, ui: &mut Ui, m: &ModeloFases) -> Option<(usize, usize)> {
        let n = m.fases.len();
        let mut mover = None;
        egui::ScrollArea::horizontal()
            .id_salt("linha_fases")
            .show(ui, |ui| {
                let largura = n as f32 * (W_FASE + VAO) + PONTA;
                let (area, _) =
                    ui.allocate_exact_size(vec2(largura, H_FASE + 26.0), Sense::hover());
                let p = ui.painter_at(area);
                let fraco = ui.visuals().weak_text_color();
                let arrasto = egui::DragAndDrop::payload::<ArrastoFase>(ui.ctx());
                for i in 0..n {
                    let f = &m.fases[i];
                    let x = area.left() + i as f32 * (W_FASE + VAO);
                    let r = Rect::from_min_size(pos2(x, area.top()), vec2(W_FASE + PONTA, H_FASE));
                    let atual = i == m.atual && !m.encerrado;
                    let feita = i < m.atual || m.concluido();
                    let movel = i > m.atual && !m.encerrado;
                    let sentido = if movel {
                        Sense::click_and_drag()
                    } else {
                        Sense::click()
                    };
                    let resp = ui.interact(r, ui.id().with(("fase", i)), sentido);
                    if resp.drag_started() && movel {
                        egui::DragAndDrop::set_payload(ui.ctx(), ArrastoFase(i));
                    }
                    let alvo_arrasto = arrasto.as_ref().is_some_and(|a| a.0 != i)
                        && movel
                        && resp.contains_pointer();
                    if let Some(a) = resp.dnd_release_payload::<ArrastoFase>()
                        && movel
                        && a.0 != i
                    {
                        mover = Some((a.0, i));
                    }
                    let texto = ui.visuals().text_color();
                    let (fundo, borda, cor_texto) = if atual {
                        (COR_APP, Stroke::new(2.0, Color32::WHITE), Color32::WHITE)
                    } else if feita {
                        (
                            Color32::from_rgba_unmultiplied(115, 217, 128, 40),
                            Stroke::new(1.2, VERDE),
                            texto,
                        )
                    } else {
                        let a = if resp.hovered() || alvo_arrasto {
                            50
                        } else {
                            16
                        };
                        (tinta(a), Stroke::new(1.2, tinta(150)), texto)
                    };
                    let sel = self.sel.unwrap_or(m.atual) == i;
                    let entra = if i == 0 { 0.0 } else { PONTA };
                    let pts = vec![
                        r.left_top(),
                        pos2(r.right() - PONTA, r.top()),
                        pos2(r.right(), r.center().y),
                        pos2(r.right() - PONTA, r.bottom()),
                        r.left_bottom(),
                        pos2(r.left() + entra, r.center().y),
                    ];
                    p.add(Shape::convex_polygon(pts.clone(), fundo, Stroke::NONE));
                    let contorno = if sel {
                        Stroke::new(2.4, Color32::WHITE)
                    } else {
                        borda
                    };
                    p.add(Shape::closed_line(pts, contorno));
                    if alvo_arrasto {
                        p.line_segment(
                            [
                                pos2(r.left() + entra + 4.0, r.top() + 8.0),
                                pos2(r.left() + entra + 4.0, r.bottom() - 8.0),
                            ],
                            Stroke::new(3.0, Color32::WHITE),
                        );
                    }
                    let x_txt = r.left() + entra + 12.0;
                    // O número num círculo (com visto quando feita).
                    let c = pos2(x_txt + 11.0, r.top() + 22.0);
                    if feita {
                        p.circle_filled(c, 11.0, VERDE);
                        let s = Stroke::new(2.2, Color32::BLACK);
                        p.line_segment([c + vec2(-5.0, 0.0), c + vec2(-1.0, 4.0)], s);
                        p.line_segment([c + vec2(-1.0, 4.0), c + vec2(5.0, -4.0)], s);
                    } else {
                        p.circle_stroke(c, 11.0, Stroke::new(1.6, cor_texto));
                        p.text(
                            c,
                            Align2::CENTER_CENTER,
                            (i + 1).to_string(),
                            FontId::proportional(13.0),
                            cor_texto,
                        );
                    }
                    p.text(
                        pos2(x_txt + 28.0, r.top() + 22.0),
                        Align2::LEFT_CENTER,
                        &f.nome,
                        FontId::proportional(15.0),
                        cor_texto,
                    );
                    let estado = if feita {
                        tx("fas-concluida")
                    } else if atual {
                        tx("fas-em_andamento")
                    } else {
                        tx("fas-a_fazer")
                    };
                    let secundaria = if atual { Color32::WHITE } else { fraco };
                    p.text(
                        pos2(x_txt, r.top() + 46.0),
                        Align2::LEFT_CENTER,
                        estado,
                        FontId::proportional(12.0),
                        secundaria,
                    );
                    // O andamento.
                    let prog = m.progresso(i) as f32;
                    let barra = Rect::from_min_size(
                        pos2(x_txt, r.top() + 62.0),
                        vec2(W_FASE - 44.0 - entra, 7.0),
                    );
                    p.rect_filled(barra, CornerRadius::same(3), Color32::from_black_alpha(90));
                    let cor_barra = if atual {
                        Color32::WHITE
                    } else if feita {
                        VERDE
                    } else {
                        COR_APP
                    };
                    p.rect_filled(
                        Rect::from_min_size(barra.min, vec2(barra.width() * prog, barra.height())),
                        CornerRadius::same(3),
                        cor_barra,
                    );
                    let total = f.entregas.len() + f.checklist.len() + f.aprovadores.len();
                    let falta = m.pendencias(i).len().min(total);
                    p.text(
                        pos2(barra.right(), r.top() + 46.0),
                        Align2::RIGHT_CENTER,
                        format!("{}/{}", total - falta, total),
                        FontId::proportional(12.0),
                        secundaria,
                    );
                    if !f.fim_previsto.is_empty() {
                        p.text(
                            pos2(x_txt, r.bottom() - 10.0),
                            Align2::LEFT_CENTER,
                            &f.fim_previsto,
                            FontId::proportional(11.0),
                            secundaria,
                        );
                    }
                    // O portão no fim da fase, com a última decisão.
                    let g = pos2(r.right() - PONTA / 2.0, r.bottom() + 14.0);
                    let ultima = m
                        .decisoes
                        .iter()
                        .rev()
                        .find(|d| d.fase == i)
                        .map(|d| d.decisao);
                    let cor_g = match ultima {
                        Some(Decisao::Seguir) => VERDE,
                        Some(Decisao::Segurar | Decisao::Voltar) => AMARELO,
                        Some(Decisao::Parar) => VERMELHO,
                        Some(Decisao::Reabrir) => crate::visual::AZUL,
                        None => fraco,
                    };
                    let h = 7.0;
                    let losango = vec![
                        g + vec2(0.0, -h),
                        g + vec2(h, 0.0),
                        g + vec2(0.0, h),
                        g + vec2(-h, 0.0),
                    ];
                    if ultima.is_some() {
                        p.add(Shape::convex_polygon(losango, cor_g, Stroke::NONE));
                    } else {
                        p.add(Shape::closed_line(losango, Stroke::new(1.3, cor_g)));
                    }
                    let resp = if movel {
                        resp.on_hover_text(tx("fas-dica_arrastar"))
                    } else {
                        resp
                    };
                    if resp.clicked() {
                        self.sel = Some(i);
                    }
                }
                // A fase sendo arrastada acompanha o ponteiro.
                if let (Some(a), Some(pos)) = (arrasto, ui.ctx().pointer_interact_pos())
                    && let Some(f) = m.fases.get(a.0)
                {
                    let camada = ui.ctx().layer_painter(egui::LayerId::new(
                        egui::Order::Tooltip,
                        ui.id().with("arrasto_fase"),
                    ));
                    let r = Rect::from_center_size(pos, vec2(170.0, 34.0));
                    camada.rect_filled(r, CornerRadius::same(8), COR_APP);
                    camada.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        &f.nome,
                        FontId::proportional(14.0),
                        Color32::WHITE,
                    );
                }
            });
        mover
    }
}

/// A marca de um item do portão: ✓ verde quando feito, ✗ vermelho fraco quando falta.
fn marca(p: &egui::Painter, c: egui::Pos2, feito: bool) {
    if feito {
        let s = Stroke::new(2.2, VERDE);
        p.line_segment([c + vec2(-5.0, 0.0), c + vec2(-1.5, 4.0)], s);
        p.line_segment([c + vec2(-1.5, 4.0), c + vec2(5.0, -4.5)], s);
    } else {
        let s = Stroke::new(2.0, Color32::from_rgba_unmultiplied(255, 115, 107, 170));
        p.line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], s);
        p.line_segment([c + vec2(-4.0, 4.0), c + vec2(4.0, -4.0)], s);
    }
}

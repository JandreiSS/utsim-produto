//! O diário: quem grava neste projeto, se cada gravação confere com a assinatura de quem
//! gravou, e a linha do tempo das gravações (D6 e P6 de `docs/plano_desenvolvimento_produto.md`).

use eframe::egui::{self, Color32, RichText, Sense, Ui, vec2};
use utsim_diario::Problema;
use utsim_produto_core::ModeloFases;
use utsim_produto_core::assinaturas::{self, Selado, Situacao};
use utsim_produto_core::diario::{self, Compartilhado, ProblemaLote};

use crate::texto::{fx, sx, tx};
use crate::visual::{AMARELO, VERDE, VERMELHO, cor_serie, pilula};
use crate::widgets::{secao, titulo};

/// Quantas gravações a linha do tempo mostra (as mais recentes).
const NA_LINHA: usize = 200;

/// O nome de uma área do projeto (o primeiro campo que uma operação toca).
fn nome_area(a: &str) -> String {
    let chave = match a {
        "requisitos" => "app-requisitos",
        "mudancas" => "app-mudancas",
        "qfd" => "app-qfd",
        "fases" => "app-fases",
        "itens" => "app-estrutura",
        "variantes" => "app-variantes",
        "operacoes" => "app-roteiros",
        "caracteristicas" => "app-caracteristicas",
        "modelo" | "modelo_resumo" => "app-simulacao",
        "revisao" => "dia-area_revisao",
        _ => "dia-area_projeto",
    };
    tx(chave).to_string()
}

fn texto_problema(p: &ProblemaLote) -> String {
    let pessoa = || {
        sx(if p.pessoa.is_empty() {
            diario::curta(&p.chave).to_string()
        } else {
            p.pessoa.clone()
        })
    };
    match &p.problema {
        Problema::HashNaoConfere { .. } => fx("dia-prob_hash", &[("pessoa", pessoa())]),
        Problema::AssinaturaInvalida { .. } => fx("dia-prob_assinatura", &[("pessoa", pessoa())]),
        Problema::OutroAutor { .. } => fx("dia-prob_autor", &[("pessoa", pessoa())]),
        Problema::CorpoInvalido { .. } => fx("dia-prob_corpo", &[("pessoa", pessoa())]),
        Problema::Falta { depois_de } => fx(
            "dia-prob_falta",
            &[("pessoa", pessoa()), ("n", (*depois_de as i64).into())],
        ),
        Problema::ForaDeOrdem { sequencia } => fx(
            "dia-prob_ordem",
            &[("pessoa", pessoa()), ("n", (*sequencia as i64).into())],
        ),
        Problema::Bifurcacao { sequencia } => fx(
            "dia-prob_bifurcacao",
            &[("pessoa", pessoa()), ("n", (*sequencia as i64).into())],
        ),
    }
}

/// Uma bolinha da cor da pessoa.
fn bolinha(ui: &mut Ui, cor: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(12.0, 16.0), Sense::hover());
    ui.painter().circle_filled(r.center(), 5.0, cor);
}

pub fn ui(
    ui: &mut Ui,
    c: &Compartilhado,
    minha: Option<&str>,
    selos: &[Selado],
    fases: &ModeloFases,
) {
    titulo(ui, tx("dia-titulo"), tx("dia-explicacao"));
    let autores = c.autores();
    let cor_de = |chave: &str| {
        autores
            .iter()
            .position(|a| a.chave == chave)
            .map_or(Color32::GRAY, cor_serie)
    };

    // A situação geral.
    let problemas = c.problemas();
    let selos_ruins: Vec<&Selado> = selos
        .iter()
        .filter(|s| assinaturas::situacao(s, fases) == Situacao::Invalida)
        .collect();
    if problemas.is_empty() && selos_ruins.is_empty() {
        ui.horizontal(|ui| {
            pilula(ui, tx("dia-confere"), VERDE);
            ui.label(fx(
                "dia-resumo",
                &[
                    ("lotes", (c.lotes().len() as i64).into()),
                    ("pessoas", (autores.len() as i64).into()),
                    ("selos", (selos.len() as i64).into()),
                ],
            ));
        });
    } else {
        egui::Frame::group(ui.style())
            .stroke(egui::Stroke::new(1.5, VERMELHO))
            .show(ui, |ui| {
                ui.colored_label(VERMELHO, tx("dia-problemas"));
                for p in problemas {
                    ui.label(texto_problema(p));
                }
                if !selos_ruins.is_empty() {
                    ui.label(fx(
                        "dia-selos_ruins",
                        &[("n", (selos_ruins.len() as i64).into())],
                    ));
                }
                ui.label(RichText::new(tx("dia-problemas_ajuda")).small().weak());
            });
    }
    if c.pendentes() > 0 {
        ui.colored_label(
            AMARELO,
            fx("dia-pendentes", &[("n", (c.pendentes() as i64).into())]),
        );
    }

    ui.add_space(10.0);
    secao(ui, tx("dia-pessoas"));
    if autores.is_empty() {
        ui.label(RichText::new(tx("dia-ninguem")).weak());
    }
    egui::Grid::new("autores")
        .num_columns(5)
        .spacing([14.0, 6.0])
        .show(ui, |ui| {
            for (k, a) in autores.iter().enumerate() {
                ui.horizontal(|ui| {
                    bolinha(ui, cor_serie(k));
                    ui.strong(if a.pessoa.is_empty() { "?" } else { &a.pessoa });
                    if minha == Some(a.chave.as_str()) {
                        pilula(ui, tx("dia-voce"), crate::COR_APP);
                    }
                });
                ui.label(RichText::new(diario::curta(&a.chave)).monospace().weak())
                    .on_hover_text(&a.chave);
                ui.label(fx("dia-n_lotes", &[("n", (a.lotes as i64).into())]));
                ui.label(
                    RichText::new(fx(
                        "dia-ultima",
                        &[("quando", sx(crate::config::data_hora_utc(a.ultimo)))],
                    ))
                    .weak(),
                );
                let n_selos = selos
                    .iter()
                    .filter(|s| s.selo.publica == a.chave && s.aprovacao.is_some())
                    .count();
                if n_selos > 0 {
                    ui.label(fx("dia-n_selos", &[("n", (n_selos as i64).into())]));
                } else {
                    ui.label("");
                }
                ui.end_row();
            }
        });
    if let Some(m) = minha {
        ui.add_space(4.0);
        ui.label(
            RichText::new(fx(
                "dia-sua_chave",
                &[("chave", sx(diario::curta(m).to_string()))],
            ))
            .small()
            .weak(),
        );
    }

    ui.add_space(10.0);
    secao(ui, tx("dia-linha"));
    let lotes = c.lotes();
    if lotes.is_empty() {
        ui.label(RichText::new(tx("dia-sem_lotes")).weak());
    }
    egui::Grid::new("lotes")
        .num_columns(4)
        .striped(true)
        .spacing([14.0, 4.0])
        .show(ui, |ui| {
            for l in lotes.iter().rev().take(NA_LINHA) {
                ui.label(RichText::new(crate::config::data_hora_utc(l.quando)).monospace());
                ui.horizontal(|ui| {
                    bolinha(ui, cor_de(&l.chave));
                    ui.label(&l.pessoa);
                });
                let areas: Vec<String> = l.areas().into_iter().map(nome_area).collect();
                let mut areas_sem_rep: Vec<String> = Vec::new();
                for a in areas {
                    if !areas_sem_rep.contains(&a) {
                        areas_sem_rep.push(a);
                    }
                }
                ui.label(areas_sem_rep.join(", "));
                ui.label(
                    RichText::new(fx("dia-n_ops", &[("n", (l.ops.len() as i64).into())])).weak(),
                );
                ui.end_row();
            }
        });
    if lotes.len() > NA_LINHA {
        ui.label(
            RichText::new(fx(
                "dia-mais_antigos",
                &[("n", ((lotes.len() - NA_LINHA) as i64).into())],
            ))
            .weak(),
        );
    }
}

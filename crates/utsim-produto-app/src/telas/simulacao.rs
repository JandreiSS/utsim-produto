//! O produto na simulação: a linha que os roteiros pedem, os parâmetros da corrida, gerar
//! um modelo do UTSim novo ou gravar os tempos e as características num que já existe.

use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, RichText, Ui};
use utsim_produto_core::Projeto;
use utsim_produto_core::simulacao::{self, Config};
use utsim_ui_tema::arquivos::{self, Filtro, Tipo};

use super::Msg;
use crate::app::textos;
use crate::texto::{fx, sx, tx};
use crate::widgets::titulo;

#[derive(Default)]
pub struct Estado {
    pub cfg: Config,
    pub destino: String,
    pub existente: String,
    pub avisos: Vec<String>,
}

fn filtro_ron() -> Filtro {
    Filtro {
        nome: tx("sim-filtro_ron"),
        extensoes: &["ron"],
    }
}

impl Estado {
    pub fn ui(&mut self, ui: &mut Ui, p: &mut Projeto, pasta: Option<&Path>) -> Msg {
        titulo(ui, tx("sim-titulo"), tx("sim-explicacao"));
        let mut msg = None;
        match p.linha() {
            Err(e) => {
                ui.colored_label(Color32::from_rgb(250, 204, 89), e.to_string());
                return None;
            }
            Ok(l) => {
                ui.strong(tx("sim-linha"));
                egui::Grid::new("linha")
                    .striped(true)
                    .spacing([14.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new(tx("sim-recurso")).weak());
                        ui.label(RichText::new(tx("sim-capacidade")).weak());
                        for f in &l.fluxos {
                            ui.label(
                                RichText::new(fx("sim-tempo_de", &[("nome", sx(f.nome.clone()))]))
                                    .weak(),
                            );
                        }
                        ui.end_row();
                        for r in &l.recursos {
                            ui.label(&r.nome);
                            ui.label(r.capacidade.to_string());
                            for t in &r.tempos {
                                ui.label(t.as_ref().map_or("—".to_string(), |d| {
                                    utsim_idiomas::marca_decimal(&format!("{:.2}", d.mean()))
                                }));
                            }
                            ui.end_row();
                        }
                    });
                if l.fluxos.len() > 1 {
                    ui.label(RichText::new(tx("sim-mistura")).weak());
                }
                for a in &l.avisos {
                    ui.colored_label(Color32::from_rgb(250, 204, 89), a);
                }
            }
        }
        ui.add_space(10.0);
        ui.strong(tx("sim-corrida"));
        egui::Grid::new("corrida")
            .num_columns(2)
            .spacing([10.0, 6.0])
            .show(ui, |ui| {
                ui.label(tx("sim-intervalo"));
                ui.add(
                    egui::DragValue::new(&mut self.cfg.intervalo)
                        .speed(0.1)
                        .range(0.001..=f64::MAX),
                );
                ui.end_row();
                ui.label(tx("sim-duracao"));
                ui.add(
                    egui::DragValue::new(&mut self.cfg.duracao)
                        .speed(10.0)
                        .range(1.0..=f64::MAX),
                );
                ui.end_row();
                ui.label(tx("sim-aquecimento"));
                ui.add(
                    egui::DragValue::new(&mut self.cfg.aquecimento)
                        .speed(10.0)
                        .range(0.0..=f64::MAX),
                );
                ui.end_row();
                ui.label(tx("sim-replicacoes"));
                ui.add(egui::DragValue::new(&mut self.cfg.replicacoes).range(1..=1000));
                ui.end_row();
            });

        ui.add_space(10.0);
        ui.strong(tx("sim-gerar_titulo"));
        if self.destino.is_empty()
            && let Some(d) = pasta
        {
            self.destino = d
                .join(format!("{}.ron", nome_arquivo(&p.nome)))
                .display()
                .to_string();
        }
        arquivos::campo_com(
            ui,
            &mut self.destino,
            Tipo::Salvar,
            tx("sim-gerar_titulo"),
            &[filtro_ron()],
            420.0,
            &textos(),
        );
        if ui
            .button(tx("sim-gerar"))
            .on_hover_text(tx("sim-gerar_ajuda"))
            .clicked()
        {
            let destino = PathBuf::from(self.destino.trim());
            msg = Some(match simulacao::exportar(p, &self.cfg, &destino) {
                Ok(avisos) => {
                    self.avisos = avisos;
                    Ok(fx(
                        "sim-gerado",
                        &[("arquivo", sx(destino.display().to_string()))],
                    ))
                }
                Err(e) => Err(e.to_string()),
            });
        }

        ui.add_space(10.0);
        ui.strong(tx("sim-atualizar_titulo"));
        ui.label(RichText::new(tx("sim-atualizar_explicacao")).weak());
        arquivos::campo_com(
            ui,
            &mut self.existente,
            Tipo::Abrir,
            tx("sim-atualizar_titulo"),
            &[filtro_ron()],
            420.0,
            &textos(),
        );
        let pode = Path::new(self.existente.trim()).is_file();
        if ui
            .add_enabled(pode, egui::Button::new(tx("sim-atualizar")))
            .clicked()
        {
            let alvo = PathBuf::from(self.existente.trim());
            msg = Some(match simulacao::atualizar_arquivo(p, &alvo) {
                Ok(avisos) => {
                    self.avisos = avisos;
                    Ok(fx(
                        "sim-atualizado",
                        &[("arquivo", sx(alvo.display().to_string()))],
                    ))
                }
                Err(e) => Err(e.to_string()),
            });
        }
        if !self.avisos.is_empty() {
            ui.add_space(8.0);
            ui.strong(tx("sim-avisos"));
            for a in &self.avisos {
                ui.colored_label(Color32::from_rgb(250, 204, 89), a);
            }
        }
        msg
    }
}

/// Um nome de arquivo a partir do nome do projeto.
fn nome_arquivo(s: &str) -> String {
    let t: String = s
        .trim()
        .chars()
        .map(|c| if "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .collect();
    if t.is_empty() { "produto".into() } else { t }
}

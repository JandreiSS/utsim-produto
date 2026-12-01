//! O produto na simulação: a linha que os roteiros pedem, os parâmetros da corrida, gerar
//! um modelo do UTSim novo ou gravar os tempos e as características num que já existe.

use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, RichText, Ui};
use utsim_produto_core::corrida::Resultado;
use utsim_produto_core::simulacao::{self, Config, Linha, Mensagem};
use utsim_produto_core::{Erro, Projeto};
use utsim_ui_tema::arquivos::{self, Filtro, Tipo};

use super::Msg;
use crate::app::textos;
use crate::texto::{erro, fx, mensagem, sx, tx};
use crate::widgets::titulo;

#[derive(Default)]
pub struct Estado {
    /// A tela pede para ir a outra (o que falta para simular).
    pub ir_para: Option<crate::app::Tela>,
    pub existente: String,
    pub avisos: Vec<Mensagem>,
    /// A corrida em andamento, noutra thread: o resultado chega por aqui.
    correndo: Option<std::sync::mpsc::Receiver<Result<Resultado, Erro>>>,
}

fn dec(x: f64, casas: usize) -> String {
    utsim_idiomas::marca_decimal(&format!("{x:.casas$}"))
}

fn filtro_ron() -> Filtro {
    Filtro {
        nome: tx("sim-filtro_ron"),
        extensoes: &["ron"],
    }
}

impl Estado {
    /// `pasta` é a do projeto (vai no modelo, para o simulador voltar a ele); `saida` é
    /// onde o modelo é gravado quando ninguém escolheu outro lugar (a pasta do projeto, ou a
    /// pasta do arquivo do estudo).
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        p: &mut Projeto,
        pasta: Option<&Path>,
        saida: Option<&Path>,
    ) -> Msg {
        titulo(ui, tx("sim-titulo"), tx("sim-explicacao"));
        let mut msg = self.ligado(ui, p, pasta);
        if let Some(m) = self.colher(ui, p) {
            msg = Some(m);
        }
        // A ocupação medida na última corrida, enquanto ela vale para os roteiros de agora.
        let medido: Option<Vec<(String, f64)>> = p
            .resultado
            .as_ref()
            .filter(|_| !p.corrida_desatualizada())
            .map(|r| {
                r.recursos
                    .iter()
                    .map(|x| (x.nome.clone(), x.ocupacao))
                    .collect()
            });
        // A corrida fica no projeto, mas só depois que alguém mexe: abrir a tela não grava.
        let antes = p.simulacao.clone().unwrap_or_default();
        let mut cfg = antes.clone();
        match p.linha() {
            Err(e) => {
                // Ainda não há linha: diz o que falta e leva até lá.
                // O exemplo só cabe num documento ainda sem estrutura.
                let mut botoes = vec![tx("app-estrutura"), tx("app-roteiros")];
                if p.itens.is_empty() {
                    botoes.push(tx("app-ver_exemplo"));
                }
                match crate::visual::estado_vazio(
                    ui,
                    utsim_ui_tema::abertura::Simbolo::Continuar,
                    tx("sim-falta_titulo"),
                    &erro(&e),
                    &botoes,
                ) {
                    Some(0) => self.ir_para = Some(crate::app::Tela::Estrutura),
                    Some(1) => self.ir_para = Some(crate::app::Tela::Roteiros),
                    Some(_) => crate::exemplo::da_ferramenta(p),
                    None => {}
                }
                return msg;
            }
            Ok(l) => {
                diagrama(ui, &l, cfg.intervalo, medido.as_deref());
                ui.add_space(8.0);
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
                    ui.colored_label(Color32::from_rgb(250, 204, 89), mensagem(a));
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
                    crate::widgets::arrasto(&mut cfg.intervalo)
                        .speed(0.1)
                        .range(0.001..=f64::MAX),
                );
                ui.end_row();
                ui.label(tx("sim-duracao"));
                ui.add(
                    crate::widgets::arrasto(&mut cfg.duracao)
                        .speed(10.0)
                        .range(1.0..=f64::MAX),
                );
                ui.end_row();
                ui.label(tx("sim-aquecimento"));
                ui.add(
                    crate::widgets::arrasto(&mut cfg.aquecimento)
                        .speed(10.0)
                        .range(0.0..=f64::MAX),
                );
                ui.end_row();
                ui.label(tx("sim-replicacoes"));
                ui.add(crate::widgets::arrasto(&mut cfg.replicacoes).range(1..=1000));
                ui.end_row();
            });
        // O núcleo passa os tempos como estão: o modelo não tem unidade fixa.
        ui.label(RichText::new(tx("sim-unidade_tempo")).weak());

        // Simular aqui mesmo: o mesmo motor do simulador, noutra thread.
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let livre = self.correndo.is_none();
            if ui
                .add_enabled(livre, utsim_ui_tema::widgets::primary(tx("sim-simular")))
                .on_hover_text(tx("sim-simular_ajuda"))
                .clicked()
            {
                self.iniciar(p, &cfg, ui.ctx());
            }
            if !livre {
                ui.spinner();
                ui.label(RichText::new(tx("sim-simulando")).weak());
            }
        });
        if let Some(r) = &p.resultado {
            resultado(ui, r, p.corrida_desatualizada());
        }

        ui.add_space(10.0);
        ui.strong(tx("sim-gerar_titulo"));
        // Sem destino escolhido: o último modelo gerado, ou ao lado do projeto.
        let padrao = p
            .modelo
            .clone()
            .or_else(|| {
                saida.map(|d| {
                    d.join(format!("{}.ron", nome_arquivo(&p.nome)))
                        .display()
                        .to_string()
                })
            })
            .unwrap_or_default();
        let mut destino = if cfg.destino.is_empty() {
            padrao.clone()
        } else {
            cfg.destino.clone()
        };
        arquivos::campo_com(
            ui,
            &mut destino,
            Tipo::Salvar,
            tx("sim-gerar_titulo"),
            &[filtro_ron()],
            420.0,
            &textos(),
        );
        cfg.destino = if destino.trim() == padrao {
            String::new()
        } else {
            destino.trim().to_string()
        };
        if ui
            .button(tx("sim-gerar"))
            .on_hover_text(tx("sim-gerar_ajuda"))
            .clicked()
        {
            let destino = PathBuf::from(destino.trim());
            msg = Some(match simulacao::exportar(p, &cfg, &destino, pasta) {
                Ok(avisos) => {
                    self.avisos = avisos;
                    p.modelo = Some(absoluto(&destino));
                    p.modelo_resumo = Some(p.resumo_simulacao());
                    Ok(fx(
                        "sim-gerado",
                        &[("arquivo", sx(destino.display().to_string()))],
                    ))
                }
                Err(e) => Err(erro(&e)),
            });
        }
        if cfg != antes {
            p.simulacao = Some(cfg);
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
            msg = Some(match simulacao::atualizar_arquivo(p, &alvo, pasta) {
                Ok(avisos) => {
                    self.avisos = avisos;
                    p.modelo = Some(absoluto(&alvo));
                    p.modelo_resumo = Some(p.resumo_simulacao());
                    Ok(fx(
                        "sim-atualizado",
                        &[("arquivo", sx(alvo.display().to_string()))],
                    ))
                }
                Err(e) => Err(erro(&e)),
            });
        }
        if !self.avisos.is_empty() {
            ui.add_space(8.0);
            ui.strong(tx("sim-avisos"));
            for a in &self.avisos {
                ui.colored_label(Color32::from_rgb(250, 204, 89), mensagem(a));
            }
        }
        msg
    }
}

impl Estado {
    /// Começa a corrida noutra thread, com uma cópia do projeto: a janela continua viva.
    pub fn iniciar(&mut self, p: &Projeto, cfg: &Config, ctx: &egui::Context) {
        let (envia, recebe) = std::sync::mpsc::channel();
        let (p, cfg, ctx) = (p.clone(), cfg.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = envia.send(p.simular(&cfg));
            ctx.request_repaint();
        });
        self.correndo = Some(recebe);
    }

    /// Há uma corrida em andamento.
    pub fn simulando(&self) -> bool {
        self.correndo.is_some()
    }

    /// Recolhe o resultado da corrida, quando chega, e o guarda no projeto.
    fn colher(&mut self, ui: &Ui, p: &mut Projeto) -> Msg {
        use std::sync::mpsc::TryRecvError;
        let chegou = self.correndo.as_ref()?.try_recv();
        match chegou {
            Ok(Ok(r)) => {
                self.correndo = None;
                let n = r.replicacoes as i64;
                p.resultado = Some(r);
                Some(Ok(fx("sim-simulado", &[("n", n.into())])))
            }
            Ok(Err(e)) => {
                self.correndo = None;
                Some(Err(erro(&e)))
            }
            Err(TryRecvError::Empty) => {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(60));
                None
            }
            Err(TryRecvError::Disconnected) => {
                self.correndo = None;
                None
            }
        }
    }
}

/// Um indicador grande: o rótulo, o valor e uma linha de detalhe.
fn indicador(ui: &mut Ui, rotulo: &str, valor: &str, detalhe: &str) {
    egui::Frame::new()
        .fill(crate::visual::tinta(14))
        .stroke(egui::Stroke::new(1.0, crate::visual::tinta(70)))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(210.0);
            ui.set_min_height(64.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(rotulo).small().weak());
                ui.label(RichText::new(valor).size(22.0).strong());
                ui.label(RichText::new(detalhe).small().weak());
            });
        });
}

/// O resultado da última corrida: os indicadores, o que cada recurso fez e, com mais de uma
/// variante, o que saiu de cada uma.
fn resultado(ui: &mut Ui, r: &Resultado, para_tras: bool) {
    use crate::visual::{AMARELO, VERDE, VERMELHO};
    ui.add_space(8.0);
    ui.strong(tx("sim-resultado"));
    if para_tras {
        ui.horizontal_wrapped(|ui| {
            crate::visual::pilula(ui, tx("sim-para_tras_pilula"), AMARELO);
            ui.label(tx("sim-res_para_tras"));
        });
    }
    let gargalo = r.gargalo();
    ui.horizontal_wrapped(|ui| {
        indicador(
            ui,
            tx("sim-kpi_saida"),
            &dec(r.produzidos, 0),
            &fx(
                "sim-kpi_saida_det",
                &[
                    ("chegaram", sx(dec(r.chegaram, 0))),
                    ("min", sx(dec(r.produzidos_min, 0))),
                    ("max", sx(dec(r.produzidos_max, 0))),
                ],
            ),
        );
        indicador(
            ui,
            tx("sim-kpi_cadencia"),
            &r.intervalo_de_saida()
                .map_or("—".to_string(), |x| dec(x, 1)),
            "",
        );
        indicador(
            ui,
            tx("sim-kpi_atravessamento"),
            &dec(r.atravessamento, 1),
            &fx(
                "sim-kpi_atravessamento_det",
                &[("max", sx(dec(r.atravessamento_maximo, 1)))],
            ),
        );
        indicador(
            ui,
            tx("sim-kpi_gargalo"),
            gargalo.map_or("—", |g| g.nome.as_str()),
            &gargalo.map_or(String::new(), |g| {
                fx(
                    "sim-ocupacao",
                    &[("pct", sx(format!("{:.0}", 100.0 * g.ocupacao)))],
                )
            }),
        );
    });
    if r.saturada()
        && let Some(g) = gargalo
    {
        ui.add_space(4.0);
        egui::Frame::group(ui.style())
            .stroke(egui::Stroke::new(1.5, VERMELHO))
            .show(ui, |ui| {
                ui.set_max_width(860.0);
                ui.label(fx("sim-saturada", &[("recurso", sx(g.nome.clone()))]));
            });
    }
    ui.add_space(6.0);
    egui::Grid::new("resultado")
        .striped(true)
        .spacing([18.0, 4.0])
        .show(ui, |ui| {
            for h in [
                "sim-recurso",
                "sim-col_ocupacao",
                "sim-col_fila",
                "sim-col_fila_max",
                "sim-col_espera",
                "sim-col_atendidos",
            ] {
                ui.label(RichText::new(tx(h)).weak());
            }
            ui.end_row();
            for x in &r.recursos {
                ui.label(&x.nome);
                ui.horizontal(|ui| {
                    let cor = if x.ocupacao >= 0.98 {
                        VERMELHO
                    } else if x.ocupacao >= 0.85 {
                        AMARELO
                    } else {
                        VERDE
                    };
                    let (barra, _) =
                        ui.allocate_exact_size(egui::vec2(90.0, 8.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        barra,
                        egui::CornerRadius::same(4),
                        Color32::from_black_alpha(90),
                    );
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            barra.min,
                            egui::vec2(
                                barra.width() * x.ocupacao.clamp(0.0, 1.0) as f32,
                                barra.height(),
                            ),
                        ),
                        egui::CornerRadius::same(4),
                        cor,
                    );
                    ui.colored_label(cor, format!("{} %", dec(100.0 * x.ocupacao, 0)));
                });
                ui.label(dec(x.fila_media, 1));
                ui.label(dec(x.fila_maxima, 0));
                ui.label(dec(x.espera, 1));
                ui.label(dec(x.atendidos, 0));
                ui.end_row();
            }
        });
    if !r.fluxos.is_empty() {
        ui.add_space(6.0);
        ui.label(RichText::new(tx("sim-por_fluxo")).weak());
        egui::Grid::new("resultado_fluxos")
            .striped(true)
            .spacing([18.0, 4.0])
            .show(ui, |ui| {
                for h in [
                    "sim-col_fluxo",
                    "sim-col_produzidos",
                    "sim-kpi_atravessamento",
                ] {
                    ui.label(RichText::new(tx(h)).weak());
                }
                ui.end_row();
                for f in &r.fluxos {
                    ui.label(&f.nome);
                    ui.label(dec(f.produzidos, 0));
                    ui.label(dec(f.atravessamento, 1));
                    ui.end_row();
                }
            });
    }
    ui.label(
        RichText::new(fx(
            "sim-resultado_explicacao",
            &[("n", (r.replicacoes as i64).into())],
        ))
        .weak()
        .small(),
    );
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

/// A carga estimada de cada recurso: tempo médio ponderado pela demanda das variantes,
/// dividido pela capacidade e pelo intervalo entre chegadas (acima de 1, a fila cresce).
pub fn cargas(l: &Linha, intervalo: f64) -> Vec<f64> {
    let total: f64 = l.fluxos.iter().map(|f| f.demanda.max(0.0)).sum();
    l.recursos
        .iter()
        .map(|r| {
            let media: f64 = r
                .tempos
                .iter()
                .zip(&l.fluxos)
                .map(|(t, f)| {
                    let peso = if total > 0.0 {
                        f.demanda.max(0.0) / total
                    } else {
                        1.0 / l.fluxos.len().max(1) as f64
                    };
                    peso * t.as_ref().map_or(0.0, |d| d.mean())
                })
                .sum();
            if intervalo > 0.0 {
                media / (r.capacidade.max(1) as f64 * intervalo)
            } else {
                0.0
            }
        })
        .collect()
}

/// A linha desenhada: chegada, um bloco por recurso com a carga estimada (o gargalo em
/// destaque) e a saída.
fn diagrama(ui: &mut Ui, l: &Linha, intervalo: f64, medido: Option<&[(String, f64)]>) {
    use eframe::egui::{Align2, CornerRadius, FontId, Rect, Sense, Shape, Stroke, pos2, vec2};
    // Com uma corrida em dia, cada bloco mostra a ocupação medida; sem ela, a carga
    // estimada pela média dos tempos.
    let estimada = cargas(l, intervalo);
    let carga: Vec<f64> = l
        .recursos
        .iter()
        .zip(&estimada)
        .map(|(r, e)| {
            medido
                .and_then(|m| m.iter().find(|(n, _)| *n == r.nome))
                .map_or(*e, |(_, o)| *o)
        })
        .collect();
    let chave_carga = if medido.is_some() {
        "sim-ocupacao"
    } else {
        "sim-carga"
    };
    let gargalo = carga
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(i, _)| i);
    let w = 150.0;
    let vao = 34.0;
    let h = 92.0;
    let n = l.recursos.len();
    let largura = 2.0 * 96.0 + n as f32 * (w + vao) + vao;
    egui::ScrollArea::horizontal()
        .id_salt("diagrama")
        .show(ui, |ui| {
            let (area, _) = ui.allocate_exact_size(vec2(largura, h + 30.0), Sense::hover());
            let p = ui.painter_at(area);
            let texto = ui.visuals().text_color();
            let fraco = ui.visuals().weak_text_color();
            let y = area.top() + 10.0;
            let seta = |de: f32, ate: f32| {
                let m = y + h / 2.0;
                p.line_segment([pos2(de, m), pos2(ate - 6.0, m)], Stroke::new(2.0, fraco));
                p.add(Shape::convex_polygon(
                    vec![
                        pos2(ate, m),
                        pos2(ate - 8.0, m - 5.0),
                        pos2(ate - 8.0, m + 5.0),
                    ],
                    fraco,
                    Stroke::NONE,
                ));
            };
            // A chegada: um círculo com as variantes.
            let c = pos2(area.left() + 46.0, y + h / 2.0);
            p.circle_filled(c, 34.0, crate::visual::tinta(40));
            p.circle_stroke(c, 34.0, Stroke::new(1.5, crate::COR_APP));
            p.text(
                c - vec2(0.0, 8.0),
                Align2::CENTER_CENTER,
                tx("sim-chegada"),
                FontId::proportional(12.5),
                texto,
            );
            p.text(
                c + vec2(0.0, 10.0),
                Align2::CENTER_CENTER,
                fx(
                    "sim-a_cada",
                    &[(
                        "t",
                        sx(utsim_idiomas::marca_decimal(&format!("{intervalo:.1}"))),
                    )],
                ),
                FontId::proportional(11.0),
                fraco,
            );
            let mut x = area.left() + 96.0;
            for (i, r) in l.recursos.iter().enumerate() {
                seta(x - 16.0, x + vao - 4.0);
                x += vao;
                let caixa = Rect::from_min_size(pos2(x, y), vec2(w, h));
                let rho = carga[i];
                let cor = if rho >= 0.98 {
                    crate::visual::VERMELHO
                } else if rho >= 0.85 {
                    crate::visual::AMARELO
                } else {
                    crate::visual::VERDE
                };
                let eh_gargalo = gargalo == Some(i) && rho > 0.0;
                p.rect(
                    caixa,
                    CornerRadius::same(10),
                    if eh_gargalo {
                        crate::visual::tinta(70)
                    } else {
                        crate::visual::tinta(22)
                    },
                    Stroke::new(
                        if eh_gargalo { 2.2 } else { 1.2 },
                        if eh_gargalo {
                            crate::COR_APP
                        } else {
                            crate::visual::tinta(140)
                        },
                    ),
                    egui::StrokeKind::Inside,
                );
                // A fila: pequenos quadrados à esquerda.
                for k in 0..3 {
                    let q = Rect::from_min_size(
                        pos2(caixa.left() + 10.0 + k as f32 * 9.0, caixa.top() + 12.0),
                        vec2(7.0, 7.0),
                    );
                    p.rect_filled(q, CornerRadius::same(1), fraco);
                }
                p.text(
                    pos2(caixa.left() + 12.0, caixa.top() + 36.0),
                    Align2::LEFT_CENTER,
                    &r.nome,
                    FontId::proportional(14.5),
                    texto,
                );
                if r.capacidade > 1 {
                    p.text(
                        pos2(caixa.right() - 10.0, caixa.top() + 15.0),
                        Align2::RIGHT_CENTER,
                        format!("× {}", r.capacidade),
                        FontId::proportional(12.0),
                        fraco,
                    );
                }
                let barra = Rect::from_min_size(
                    pos2(caixa.left() + 12.0, caixa.top() + 56.0),
                    vec2(w - 24.0, 8.0),
                );
                p.rect_filled(
                    barra,
                    CornerRadius::same(4),
                    egui::Color32::from_black_alpha(90),
                );
                p.rect_filled(
                    Rect::from_min_size(
                        barra.min,
                        vec2(barra.width() * rho.min(1.0) as f32, barra.height()),
                    ),
                    CornerRadius::same(4),
                    cor,
                );
                p.text(
                    pos2(caixa.left() + 12.0, caixa.bottom() - 13.0),
                    Align2::LEFT_CENTER,
                    fx(chave_carga, &[("pct", sx(format!("{:.0}", 100.0 * rho)))]),
                    FontId::proportional(11.5),
                    cor,
                );
                if eh_gargalo {
                    p.text(
                        pos2(caixa.center().x, caixa.bottom() + 12.0),
                        Align2::CENTER_CENTER,
                        tx("sim-gargalo"),
                        FontId::proportional(12.0),
                        crate::COR_APP,
                    );
                }
                x += w;
            }
            seta(x + 4.0, x + vao - 4.0);
            x += vao;
            let s = Rect::from_min_size(pos2(x, y + h / 2.0 - 24.0), vec2(80.0, 48.0));
            p.rect(
                s,
                CornerRadius::same(24),
                crate::visual::tinta(40),
                Stroke::new(1.5, crate::COR_APP),
                egui::StrokeKind::Inside,
            );
            p.text(
                s.center(),
                Align2::CENTER_CENTER,
                tx("sim-saida"),
                FontId::proportional(12.5),
                texto,
            );
        });
    ui.label(
        egui::RichText::new(if medido.is_some() {
            tx("sim-medido")
        } else {
            tx("sim-carga_ajuda")
        })
        .weak()
        .small(),
    );
}

/// O caminho absoluto (para abrir o modelo de outro app, em outra pasta de trabalho).
impl Estado {
    /// O modelo ligado (o último gerado ou atualizado): em dia, ou para trás com o botão de
    /// atualizar ali mesmo (D5, ligação viva).
    fn ligado(&mut self, ui: &mut Ui, p: &mut Projeto, pasta: Option<&Path>) -> Msg {
        let modelo = PathBuf::from(p.modelo.clone()?);
        let caminho = modelo.display().to_string();
        let nome = modelo
            .file_name()
            .map_or_else(|| caminho.clone(), |n| n.to_string_lossy().into_owned());
        if !p.modelo_desatualizado() {
            let chave = if p.modelo_resumo.is_some() {
                "sim-ligado_em_dia"
            } else {
                "sim-ligado"
            };
            ui.horizontal_wrapped(|ui| {
                crate::visual::pilula(ui, tx("sim-ligado_pilula"), crate::visual::VERDE);
                ui.label(RichText::new(fx(chave, &[("arquivo", sx(nome))])).weak())
                    .on_hover_text(&caminho);
            });
            ui.add_space(6.0);
            return None;
        }
        let mut msg = None;
        egui::Frame::group(ui.style())
            .stroke(egui::Stroke::new(1.5, crate::visual::AMARELO))
            .show(ui, |ui| {
                ui.set_max_width(900.0);
                ui.horizontal_wrapped(|ui| {
                    crate::visual::pilula(ui, tx("sim-para_tras_pilula"), crate::visual::AMARELO);
                    ui.label(fx("sim-para_tras", &[("arquivo", sx(nome.clone()))]))
                        .on_hover_text(&caminho);
                });
                let existe = modelo.is_file();
                let b = ui.add_enabled(existe, egui::Button::new(tx("sim-atualizar_ligado")));
                let b = if existe {
                    b.on_hover_text(tx("sim-atualizar_ligado_ajuda"))
                } else {
                    b.on_disabled_hover_text(tx("sim-ligado_sumiu"))
                };
                if b.clicked() {
                    msg = Some(match simulacao::atualizar_arquivo(p, &modelo, pasta) {
                        Ok(avisos) => {
                            self.avisos = avisos;
                            p.modelo_resumo = Some(p.resumo_simulacao());
                            Ok(fx("sim-atualizado", &[("arquivo", sx(nome.clone()))]))
                        }
                        Err(e) => Err(erro(&e)),
                    });
                }
            });
        ui.add_space(6.0);
        msg
    }
}

fn absoluto(p: &Path) -> String {
    std::path::absolute(p)
        .unwrap_or_else(|_| p.to_path_buf())
        .display()
        .to_string()
}

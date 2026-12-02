//! O produto na simulação: a linha que os roteiros pedem, os parâmetros da corrida, gerar
//! um modelo do UTSim novo ou gravar os tempos e as características num que já existe.

use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, RichText, Ui};
use utsim_produto_core::corrida::Resultado;
use utsim_produto_core::simulacao::{self, Config, Mensagem, Rede};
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
        // A montagem em paralelo só aparece quando há o que juntar: mais de um componente
        // com roteiro, ou mais de uma unidade de um deles.
        if p.rede_com(true).is_ok_and(|r| r.tem_juncao()) {
            ui.horizontal_wrapped(|ui| {
                ui.label(tx("sim-montagem"));
                ui.radio_value(&mut cfg.juncao, false, tx("sim-montagem_serie"))
                    .on_hover_text(tx("sim-montagem_ajuda"));
                ui.radio_value(&mut cfg.juncao, true, tx("sim-montagem_paralelo"))
                    .on_hover_text(tx("sim-montagem_ajuda"));
            });
            ui.add_space(4.0);
        }
        let rede = match p.rede_com(cfg.juncao) {
            Err(e) => {
                // Ainda não há linha: diz o que falta e leva até lá.
                // Os exemplos só cabem num documento ainda sem estrutura: a bicicleta, em
                // série, e a cadeira, com estações em paralelo, desvio, retrabalho e refugo.
                let mut botoes = vec![tx("app-estrutura"), tx("app-roteiros")];
                if p.itens.is_empty() {
                    botoes.push(tx("app-ver_exemplo"));
                    botoes.push(tx("sim-exemplo_rede"));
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
                    Some(2) => crate::exemplo::da_ferramenta(p),
                    Some(_) => crate::exemplo::cadeira(p),
                    None => {}
                }
                return msg;
            }
            Ok(r) => r,
        };
        let l = &rede.linha;
        diagrama(ui, &rede, cfg.intervalo, medido.as_deref());

        // A corrida, numa linha só, com o Simular agora ao lado: o resultado fica logo abaixo
        // do desenho, sem rolar a tela.
        ui.add_space(8.0);
        ui.strong(tx("sim-corrida"));
        ui.horizontal_wrapped(|ui| {
            ui.label(tx("sim-intervalo"));
            ui.add(
                crate::widgets::arrasto(&mut cfg.intervalo)
                    .speed(0.1)
                    .range(0.001..=f64::MAX),
            );
            ui.add_space(10.0);
            ui.label(tx("sim-duracao"));
            ui.add(
                crate::widgets::arrasto(&mut cfg.duracao)
                    .speed(10.0)
                    .range(1.0..=f64::MAX),
            );
            ui.add_space(10.0);
            ui.label(tx("sim-aquecimento"));
            ui.add(
                crate::widgets::arrasto(&mut cfg.aquecimento)
                    .speed(10.0)
                    .range(0.0..=f64::MAX),
            );
            ui.add_space(10.0);
            ui.label(tx("sim-replicacoes"));
            ui.add(crate::widgets::arrasto(&mut cfg.replicacoes).range(1..=1000));
        });
        // O núcleo passa os tempos como estão: o modelo não tem unidade fixa.
        ui.label(RichText::new(tx("sim-unidade_tempo")).weak().small());

        // Simular aqui mesmo: o mesmo motor do simulador, noutra thread.
        ui.add_space(6.0);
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
        tabela_da_linha(ui, &rede);
        let _ = l;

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
            ui.set_width(196.0);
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
        if r.refugados > 0.0 {
            indicador(
                ui,
                tx("sim-kpi_refugo"),
                &dec(r.refugados, 0),
                &fx(
                    "sim-kpi_refugo_det",
                    &[("pct", sx(dec(100.0 * r.refugados / r.chegaram.max(1.0), 1)))],
                ),
            );
        }
        if r.pecas_refugadas > 0.0 {
            indicador(
                ui,
                tx("sim-kpi_repostas"),
                &dec(r.pecas_refugadas, 0),
                tx("sim-kpi_repostas_det"),
            );
        }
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
            let mut fila_anterior = String::new();
            for x in &r.recursos {
                // Estações em paralelo dividem a fila: os números dela aparecem uma vez.
                let mesma_fila = !x.fila.is_empty() && x.fila == fila_anterior;
                fila_anterior = x.fila.clone();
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
                if mesma_fila {
                    ui.label(RichText::new(tx("sim-mesma_fila")).weak());
                    ui.label("");
                    ui.label("");
                } else {
                    ui.label(dec(x.fila_media, 1));
                    ui.label(dec(x.fila_maxima, 0));
                    ui.label(dec(x.espera, 1));
                }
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

/// A tabela da linha: cada recurso com a capacidade e o tempo médio de cada variante. Uma
/// estação em paralelo diz com quem divide a fila.
fn tabela_da_linha(ui: &mut Ui, rede: &Rede) {
    let l = &rede.linha;
    ui.strong(tx("sim-linha"));
    egui::Grid::new("linha")
        .striped(true)
        .spacing([14.0, 4.0])
        .show(ui, |ui| {
            ui.label(RichText::new(tx("sim-recurso")).weak());
            ui.label(RichText::new(tx("sim-capacidade")).weak());
            for f in &l.fluxos {
                ui.label(RichText::new(fx("sim-tempo_de", &[("nome", sx(f.nome.clone()))])).weak());
            }
            ui.end_row();
            for (e, r) in l.recursos.iter().enumerate() {
                // A primeira estação do grupo dá o nome à fila; as outras trabalham com ela.
                let principal = rede
                    .grupos
                    .iter()
                    .find(|g| g.estacoes.len() > 1 && g.estacoes[1..].contains(&e))
                    .map(|g| l.recursos[g.estacoes[0]].nome.clone());
                ui.horizontal(|ui| {
                    ui.label(&r.nome);
                    if let Some(nome) = principal {
                        ui.label(
                            RichText::new(fx("sim-paralela_de", &[("recurso", sx(nome))]))
                                .small()
                                .weak(),
                        );
                    }
                });
                ui.label(r.capacidade.to_string());
                for k in 0..l.fluxos.len() {
                    ui.label(tempos(rede, e, k));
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

/// Os tempos médios de um fluxo numa estação, para a tabela: um só, ou um por componente
/// que passa por ela (com a montagem em paralelo); um traço se o fluxo não passa.
pub fn tempos(rede: &Rede, recurso: usize, fluxo: usize) -> String {
    let v = rede.tempos_do_fluxo(recurso, fluxo);
    if v.is_empty() {
        return "—".to_string();
    }
    v.iter()
        .map(|m| utsim_idiomas::marca_decimal(&format!("{m:.2}")))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Uma seta do desenho: de um grupo a outro (`None`: a chegada na origem, a saída no
/// destino), quem passa por ela e, numa junção, quantas unidades entram.
struct Aresta {
    de: Option<usize>,
    ate: Option<usize>,
    fluxos: Vec<usize>,
    vezes: usize,
}

/// O que um grupo escreve embaixo.
#[derive(Clone, Copy, PartialEq)]
enum Nota {
    Junta,
    Volta,
    Refugo,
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

/// A rede desenhada em camadas: a chegada, um bloco por estação com a carga estimada (ou a
/// ocupação medida) e o gargalo em destaque, e a saída. As estações em paralelo ficam
/// empilhadas dentro do mesmo contorno; as setas mostram por onde cada variante segue; o
/// retrabalho e o refugo vêm escritos embaixo do posto. Com a montagem em paralelo, a
/// linha de cada componente chega a um losango, que marca a junção, com a quantidade na
/// seta.
fn diagrama(ui: &mut Ui, rede: &Rede, intervalo: f64, medido: Option<&[(String, f64)]>) {
    use eframe::egui::{
        Align2, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, pos2, vec2,
    };
    let l = &rede.linha;
    // Com uma corrida em dia, cada bloco mostra a ocupação medida; sem ela, a carga
    // estimada pela média dos tempos.
    let estimada = rede.cargas(intervalo);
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
        .filter(|(_, c)| **c > 0.0)
        .map(|(i, _)| i);

    // As setas: por onde as peças passam, sem repetir. O trecho que não recebe componentes
    // começa na chegada; o que recebe começa na junção, onde chegam as setas dos trechos
    // dos componentes.
    let niveis = rede.niveis();
    let mut arestas: Vec<Aresta> = Vec::new();
    let mut liga = |de: Option<usize>, ate: Option<usize>, k: usize, vezes: usize| match arestas
        .iter_mut()
        .find(|a| a.de == de && a.ate == ate)
    {
        Some(a) => {
            if !a.fluxos.contains(&k) {
                a.fluxos.push(k);
            }
            a.vezes = a.vezes.max(vezes);
        }
        None => arestas.push(Aresta {
            de,
            ate,
            fluxos: vec![k],
            vezes,
        }),
    };
    // Os grupos onde a linha de um componente começa longe da chegada (um pequeno círculo
    // marca o começo) e os destinos onde as peças se juntam (`None`: na saída).
    let mut comecos: Vec<usize> = Vec::new();
    let mut juncoes: Vec<Option<usize>> = Vec::new();
    for (t, trecho) in rede.trechos.iter().enumerate() {
        let k = trecho.fluxo;
        let primeiro = trecho.passos.first().map(|x| x.grupo);
        if rede.trechos.iter().any(|x| x.pai == Some(t)) {
            if !juncoes.contains(&primeiro) {
                juncoes.push(primeiro);
            }
        } else {
            match primeiro {
                Some(g) if trecho.pai.is_some() && niveis[g] > 0 => {
                    if !comecos.contains(&g) {
                        comecos.push(g);
                    }
                }
                Some(g) => liga(None, Some(g), k, 1),
                None if trecho.pai.is_none() => liga(None, None, k, 1),
                None => {}
            }
        }
        for par in trecho.passos.windows(2) {
            liga(Some(par[0].grupo), Some(par[1].grupo), k, 1);
        }
        if let Some(ultimo) = trecho.passos.last() {
            match trecho.pai {
                None => liga(Some(ultimo.grupo), None, k, 1),
                Some(pai) => liga(
                    Some(ultimo.grupo),
                    rede.trechos[pai].passos.first().map(|x| x.grupo),
                    k,
                    trecho.quantidade,
                ),
            }
        }
    }
    // Uma seta de um grupo para ele mesmo não se desenha.
    arestas.retain(|a| a.de.is_none() || a.de != a.ate);

    // A geometria: a caixa de uma estação encolhe até caber na largura da tela.
    let camadas = niveis.iter().max().map_or(0, |m| m + 1);
    let (h, vao) = (92.0_f32, 40.0_f32);
    let w = ((ui.available_width() - 2.0 * 96.0 - vao * (camadas as f32 + 1.0))
        / camadas.max(1) as f32)
        .clamp(112.0, 150.0);
    let entre_estacoes = 6.0;
    // O que cada grupo escreve embaixo: o que se junta ali e uma linha por desvio diferente
    // dos fluxos.
    let mut notas: Vec<Vec<(String, Nota)>> = vec![Vec::new(); rede.grupos.len()];
    for (t, trecho) in rede.trechos.iter().enumerate() {
        let (Some(primeiro), filhos) = (trecho.passos.first(), rede.filhos(t)) else {
            continue;
        };
        if filhos.is_empty() {
            continue;
        }
        let itens: Vec<String> = filhos
            .iter()
            .map(|c| {
                let filho = &rede.trechos[*c];
                if filho.quantidade > 1 {
                    format!("{} × {}", filho.quantidade, filho.nome)
                } else {
                    filho.nome.clone()
                }
            })
            .collect();
        let nota = fx("sim-junta", &[("itens", sx(itens.join(" + ")))]);
        if !notas[primeiro.grupo].iter().any(|(x, _)| *x == nota) {
            notas[primeiro.grupo].push((nota, Nota::Junta));
        }
    }
    for trecho in &rede.trechos {
        let caminho = &trecho.passos;
        for passo in caminho {
            let pct = |x: f64| sx(dec(100.0 * x, 0));
            if passo.retrabalho > 0.0 {
                let destino = &rede.grupos[caminho[passo.volta].grupo];
                let nota = fx(
                    "sim-volta",
                    &[
                        ("pct", pct(passo.retrabalho)),
                        ("recurso", sx(l.recursos[destino.estacoes[0]].nome.clone())),
                    ],
                );
                if !notas[passo.grupo].iter().any(|(t, _)| *t == nota) {
                    notas[passo.grupo].push((nota, Nota::Volta));
                }
            }
            if passo.refugo > 0.0 {
                // Num componente, a peça refugada é reposta; no produto, sai da linha.
                let chave = if trecho.pai.is_some() {
                    "sim-refugo_repoe"
                } else {
                    "sim-refugo_pct"
                };
                let nota = fx(chave, &[("pct", pct(passo.refugo))]);
                if !notas[passo.grupo].iter().any(|(t, _)| *t == nota) {
                    notas[passo.grupo].push((nota, Nota::Refugo));
                }
            }
        }
    }
    let altura = |g: usize| {
        let n = rede.grupos[g].estacoes.len() as f32;
        n * h + (n - 1.0) * entre_estacoes
    };
    let rodape = |g: usize| 24.0 + 15.0 * notas[g].len() as f32;
    // A faixa de cima é a principal: a chegada, a saída e a primeira estação de cada camada
    // ficam nela. Numa camada que alguma seta pula (um desvio que nem todos fazem), a faixa
    // principal fica livre para a seta passar, e os grupos descem uma faixa.
    let camada_de = |x: &Option<usize>, fim: bool| match x {
        Some(g) => niveis[*g] as isize,
        None if fim => camadas as isize,
        None => -1,
    };
    let mut altura_da_camada = vec![0.0_f32; camadas];
    for (c, alt) in altura_da_camada.iter_mut().enumerate() {
        let pulada = arestas.iter().any(|a| {
            camada_de(&a.de, false) < c as isize && (c as isize) < camada_de(&a.ate, true)
        });
        if pulada {
            *alt = h + 24.0;
        }
    }
    let mut topo_do_grupo = vec![0.0_f32; rede.grupos.len()];
    for g in 0..rede.grupos.len() {
        let c = niveis[g];
        topo_do_grupo[g] = altura_da_camada[c];
        altura_da_camada[c] += altura(g) + rodape(g);
    }
    let total = altura_da_camada.iter().copied().fold(h + 24.0, f32::max);
    let largura = 2.0 * 96.0 + camadas as f32 * (w + vao) + vao;
    egui::ScrollArea::horizontal()
        .id_salt("diagrama")
        .show(ui, |ui| {
            let (area, _) = ui.allocate_exact_size(vec2(largura, total + 22.0), Sense::hover());
            let p = ui.painter_at(area);
            let texto = ui.visuals().text_color();
            let fraco = ui.visuals().weak_text_color();
            let y0 = area.top() + 22.0;
            let caixa_do_grupo = |g: usize| {
                let x = area.left() + 96.0 + vao + niveis[g] as f32 * (w + vao);
                Rect::from_min_size(pos2(x, y0 + topo_do_grupo[g]), vec2(w, altura(g)))
            };
            let seta = |de: Pos2, ate: Pos2| {
                let d = ate - de;
                let n = d.length().max(1.0);
                let u = d / n;
                let lado = vec2(-u.y, u.x);
                p.line_segment([de, ate - u * 6.0], Stroke::new(2.0, fraco));
                p.add(Shape::convex_polygon(
                    vec![ate, ate - u * 8.0 + lado * 5.0, ate - u * 8.0 - lado * 5.0],
                    fraco,
                    Stroke::NONE,
                ));
            };
            // A chegada e a saída, na faixa principal.
            let meio = y0 + h / 2.0;
            let chegada = pos2(area.left() + 46.0, meio);
            let x_saida = area.left() + 96.0 + vao + camadas as f32 * (w + vao);
            let saida = Rect::from_min_size(pos2(x_saida, meio - 24.0), vec2(80.0, 48.0));

            // As setas saem e chegam na altura da primeira estação do grupo (é onde a fila
            // está). Onde as peças se juntam, elas param antes, no losango da junção.
            let folga = |ate: &Option<usize>| if juncoes.contains(ate) { 22.0 } else { 4.0 };
            for a in &arestas {
                let origem = match a.de {
                    Some(g) => {
                        let c = caixa_do_grupo(g);
                        pos2(c.right() + 4.0, c.top() + h / 2.0)
                    }
                    None => chegada + vec2(36.0, 0.0),
                };
                let destino = match a.ate {
                    Some(g) => {
                        let c = caixa_do_grupo(g);
                        pos2(c.left() - folga(&a.ate), c.top() + h / 2.0)
                    }
                    None => saida.left_center() - vec2(folga(&a.ate), 0.0),
                };
                seta(origem, destino);
                // Onde os fluxos se separam, a seta diz quem vai por ela; numa junção, diz
                // quantas unidades entram.
                let bifurca = arestas.iter().filter(|x| x.de == a.de).count() > 1;
                let mut rotulo = String::new();
                if bifurca && a.fluxos.len() < l.fluxos.len() {
                    let nomes: Vec<&str> = a
                        .fluxos
                        .iter()
                        .map(|k| l.fluxos[*k].nome.as_str())
                        .collect();
                    rotulo = nomes.join(", ");
                }
                if a.vezes > 1 {
                    if !rotulo.is_empty() {
                        rotulo.push_str(" · ");
                    }
                    rotulo.push_str(&format!("× {}", a.vezes));
                }
                if !rotulo.is_empty() {
                    // Numa seta reta, o nome vai por cima; numa inclinada, ao lado dela.
                    let meio_da_seta = origem + (destino - origem) * 0.5;
                    let (onde, alinhamento) = if (destino.y - origem.y).abs() < 12.0 {
                        (meio_da_seta - vec2(0.0, 9.0), Align2::CENTER_CENTER)
                    } else {
                        (meio_da_seta + vec2(8.0, 0.0), Align2::LEFT_CENTER)
                    };
                    p.text(onde, alinhamento, rotulo, FontId::proportional(11.0), fraco);
                }
            }
            // A junção: um losango antes do grupo (ou da saída) onde as peças se juntam.
            for j in &juncoes {
                let ponta = match j {
                    Some(g) => {
                        let c = caixa_do_grupo(*g);
                        pos2(c.left(), c.top() + h / 2.0)
                    }
                    None => saida.left_center(),
                };
                let centro = ponta - vec2(12.0, 0.0);
                p.line_segment(
                    [centro, ponta - vec2(1.0, 0.0)],
                    Stroke::new(2.0, crate::COR_APP),
                );
                p.add(Shape::convex_polygon(
                    vec![
                        centro - vec2(7.0, 0.0),
                        centro - vec2(0.0, 7.0),
                        centro + vec2(7.0, 0.0),
                        centro + vec2(0.0, 7.0),
                    ],
                    crate::COR_APP,
                    Stroke::NONE,
                ));
            }
            // A linha de um componente que começa longe da chegada: um pequeno círculo e
            // uma seta curta, no canto de cima da caixa (longe da altura das outras setas,
            // para não parecer que vem do grupo ao lado).
            for g in &comecos {
                let c = caixa_do_grupo(*g);
                let centro = pos2(c.left() - 21.0, c.top() + 16.0);
                p.circle_stroke(centro, 4.5, Stroke::new(1.5, crate::COR_APP));
                seta(centro + vec2(5.5, 0.0), pos2(c.left() - 2.0, centro.y));
            }
            p.circle_filled(chegada, 34.0, crate::visual::tinta(40));
            p.circle_stroke(chegada, 34.0, Stroke::new(1.5, crate::COR_APP));
            p.text(
                chegada - vec2(0.0, 8.0),
                Align2::CENTER_CENTER,
                tx("sim-chegada"),
                FontId::proportional(12.5),
                texto,
            );
            p.text(
                chegada + vec2(0.0, 10.0),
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
            p.rect(
                saida,
                CornerRadius::same(24),
                crate::visual::tinta(40),
                Stroke::new(1.5, crate::COR_APP),
                egui::StrokeKind::Inside,
            );
            p.text(
                saida.center(),
                Align2::CENTER_CENTER,
                tx("sim-saida"),
                FontId::proportional(12.5),
                texto,
            );

            // Os grupos: uma caixa por estação, empilhadas quando trabalham em paralelo.
            for (g, grupo) in rede.grupos.iter().enumerate() {
                let corpo = caixa_do_grupo(g);
                if grupo.estacoes.len() > 1 {
                    crate::visual::tracejado(&p, corpo.expand(5.0), crate::visual::tinta(160));
                    p.text(
                        pos2(corpo.right() + 3.0, corpo.top() - 13.0),
                        Align2::RIGHT_CENTER,
                        tx("sim-paralelo"),
                        FontId::proportional(10.5),
                        fraco,
                    );
                }
                for (pos, &e) in grupo.estacoes.iter().enumerate() {
                    let r = &l.recursos[e];
                    let caixa = Rect::from_min_size(
                        pos2(
                            corpo.left(),
                            corpo.top() + pos as f32 * (h + entre_estacoes),
                        ),
                        vec2(w, h),
                    );
                    let rho = carga[e];
                    let cor = if rho >= 0.98 {
                        crate::visual::VERMELHO
                    } else if rho >= 0.85 {
                        crate::visual::AMARELO
                    } else {
                        crate::visual::VERDE
                    };
                    let eh_gargalo = gargalo == Some(e);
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
                    // A fila: pequenos quadrados à esquerda, só na primeira estação do grupo
                    // (as outras dividem a mesma).
                    if pos == 0 {
                        for k in 0..3 {
                            let q = Rect::from_min_size(
                                pos2(caixa.left() + 10.0 + k as f32 * 9.0, caixa.top() + 12.0),
                                vec2(7.0, 7.0),
                            );
                            p.rect_filled(q, CornerRadius::same(1), fraco);
                        }
                    }
                    // O nome não sai da caixa: a letra encolhe até caber e, se ainda assim
                    // não couber, o que sobra é cortado.
                    let mut letra = 14.0_f32;
                    while letra > 11.0
                        && p.layout_no_wrap(r.nome.clone(), FontId::proportional(letra), texto)
                            .size()
                            .x
                            > w - 22.0
                    {
                        letra -= 0.5;
                    }
                    p.with_clip_rect(caixa.shrink(8.0)).text(
                        pos2(caixa.left() + 12.0, caixa.top() + 36.0),
                        Align2::LEFT_CENTER,
                        &r.nome,
                        FontId::proportional(letra),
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
                            vec2(barra.width() * rho.clamp(0.0, 1.0) as f32, barra.height()),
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
                    // "gargalo" fica no canto de cima, junto da capacidade.
                    if eh_gargalo {
                        let x = if r.capacidade > 1 { 34.0 } else { 10.0 };
                        p.text(
                            pos2(caixa.right() - x, caixa.top() + 15.0),
                            Align2::RIGHT_CENTER,
                            tx("sim-gargalo"),
                            FontId::proportional(11.5),
                            crate::COR_APP,
                        );
                    }
                }
                // Embaixo do grupo: o que volta e o que sai.
                for (n, (nota, tipo)) in notas[g].iter().enumerate() {
                    let faixa = Rect::from_min_max(
                        pos2(corpo.left(), corpo.bottom()),
                        pos2(corpo.right() + vao - 6.0, area.bottom()),
                    );
                    p.with_clip_rect(faixa).text(
                        pos2(corpo.left() + 4.0, corpo.bottom() + 14.0 + 15.0 * n as f32),
                        Align2::LEFT_CENTER,
                        nota,
                        FontId::proportional(11.5),
                        match tipo {
                            Nota::Junta => fraco,
                            Nota::Volta => crate::visual::AMARELO,
                            Nota::Refugo => crate::visual::VERMELHO,
                        },
                    );
                }
            }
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
    if rede.tem_juncao() {
        ui.label(egui::RichText::new(tx("sim-juncao_ajuda")).weak().small());
    } else if !rede.em_serie() {
        ui.label(egui::RichText::new(tx("sim-rede_ajuda")).weak().small());
    }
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

//! As ferramentas do app: o que cada uma é, as telas dela e os cartões do Início.
//!
//! Cada ferramenta funciona de dois jeitos. Dentro de um projeto, é uma tela da barra
//! lateral e lê e grava os dados do projeto. Sozinha, abre do Início num estudo em branco
//! (ou com o exemplo), que mostra só as telas dela e é salvo num arquivo próprio
//! (`utsim_produto_core::estudo`).

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, UiBuilder, pos2, vec2,
};
use utsim_produto_core::Ferramenta;

use crate::app::Tela;
use crate::texto::tx;

/// O nome da ferramenta.
pub fn nome(f: Ferramenta) -> &'static str {
    tx(match f {
        Ferramenta::Requisitos => "fer-requisitos",
        Ferramenta::Qfd => "fer-qfd",
        Ferramenta::Fases => "fer-fases",
        Ferramenta::Estrutura => "fer-estrutura",
        Ferramenta::Roteiros => "fer-roteiros",
        Ferramenta::Simulacao => "fer-simulacao",
        Ferramenta::Fmea => "fer-fmea",
    })
}

/// O que a ferramenta faz, numa frase.
pub fn texto(f: Ferramenta) -> &'static str {
    tx(match f {
        Ferramenta::Requisitos => "fer-requisitos_texto",
        Ferramenta::Qfd => "fer-qfd_texto",
        Ferramenta::Fases => "fer-fases_texto",
        Ferramenta::Estrutura => "fer-estrutura_texto",
        Ferramenta::Roteiros => "fer-roteiros_texto",
        Ferramenta::Simulacao => "fer-simulacao_texto",
        Ferramenta::Fmea => "fer-fmea_texto",
    })
}

/// As telas de um estudo da ferramenta, na ordem da barra. A primeira é onde o estudo abre.
pub fn telas(f: Ferramenta) -> &'static [Tela] {
    match f {
        Ferramenta::Requisitos => &[Tela::Requisitos, Tela::Rastreabilidade, Tela::Mudancas],
        Ferramenta::Qfd => &[Tela::Qfd],
        Ferramenta::Fases => &[Tela::Fases],
        Ferramenta::Estrutura => &[Tela::Estrutura, Tela::Variantes],
        // Um roteiro é de um item: a estrutura vem junto, para criar e dar nome aos itens.
        Ferramenta::Roteiros => &[Tela::Roteiros, Tela::Caracteristicas, Tela::Estrutura],
        Ferramenta::Simulacao => &[
            Tela::Simulacao,
            Tela::Estrutura,
            Tela::Variantes,
            Tela::Roteiros,
            Tela::Caracteristicas,
        ],
        Ferramenta::Fmea => &[Tela::Fmea],
    }
}

/// A tela seguinte no caminho de quem trabalha num estudo da ferramenta (`None`: chegou ao
/// fim, e o passo seguinte é levar o estudo para um projeto).
pub fn proxima(f: Ferramenta, t: Tela) -> Option<Tela> {
    match (f, t) {
        (Ferramenta::Requisitos, Tela::Requisitos) => Some(Tela::Rastreabilidade),
        (Ferramenta::Estrutura, Tela::Estrutura) => Some(Tela::Variantes),
        (Ferramenta::Roteiros, Tela::Estrutura) => Some(Tela::Roteiros),
        (Ferramenta::Roteiros, Tela::Roteiros) => Some(Tela::Caracteristicas),
        (Ferramenta::Simulacao, Tela::Estrutura | Tela::Variantes) => Some(Tela::Roteiros),
        (Ferramenta::Simulacao, Tela::Roteiros | Tela::Caracteristicas) => Some(Tela::Simulacao),
        _ => None,
    }
}

/// O nome de uma tela, como na barra lateral.
pub fn nome_tela(t: Tela) -> &'static str {
    tx(match t {
        Tela::Inicio => "app-inicio",
        Tela::Visao => "app-visao",
        Tela::Requisitos => "app-requisitos",
        Tela::Rastreabilidade => "app-rastreabilidade",
        Tela::Mudancas => "app-mudancas",
        Tela::Qfd => "app-qfd",
        Tela::Fases => "app-fases",
        Tela::Estrutura => "app-estrutura",
        Tela::Variantes => "app-variantes",
        Tela::Roteiros => "app-roteiros",
        Tela::Caracteristicas => "app-caracteristicas",
        Tela::Fmea => "app-fmea",
        Tela::Simulacao => "app-simulacao",
        Tela::Diario => "app-diario",
    })
}

/// Se a tela existe no documento: num projeto, todas; num estudo, as da ferramenta dele.
pub fn tem_tela(f: Option<Ferramenta>, t: Tela) -> bool {
    match f {
        None => true,
        Some(f) => t == Tela::Inicio || telas(f).contains(&t),
    }
}

/// O que a pessoa escolheu num cartão.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Escolha {
    /// Um estudo em branco da ferramenta.
    EmBranco(Ferramenta),
    /// Um estudo com o exemplo.
    Exemplo(Ferramenta),
}

/// Os cartões das ferramentas no Início: o desenho, o nome, o que faz e os botões "Em
/// branco" e "Exemplo". `aberta` é a ferramenta do estudo aberto agora (ganha a borda na cor
/// do app).
pub fn cartoes(ui: &mut Ui, cor: Color32, aberta: Option<Ferramenta>) -> Option<Escolha> {
    let largura = ui.available_width();
    ui.label(
        egui::RichText::new(tx("ini-ferramentas").to_uppercase())
            .size(12.0)
            .strong()
            .color(ui.visuals().weak_text_color()),
    );
    ui.label(
        egui::RichText::new(tx("ini-ferramentas_texto"))
            .size(13.0)
            .color(ui.visuals().weak_text_color()),
    );
    ui.add_space(8.0);
    // Sete cartões: quatro por fileira numa janela larga (duas fileiras), três numa média.
    let colunas = if largura >= 1040.0 {
        4
    } else if largura >= 900.0 {
        3
    } else if largura >= 560.0 {
        2
    } else {
        1
    };
    let espaco = 14.0;
    let w = (largura - espaco * (colunas as f32 - 1.0)) / colunas as f32;
    let mut escolha = None;
    for linha in Ferramenta::TODAS.chunks(colunas) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = espaco;
            for &f in linha {
                if let Some(e) = cartao(ui, f, cor, w, aberta == Some(f)) {
                    escolha = Some(e);
                }
            }
        });
        ui.add_space(espaco - ui.spacing().item_spacing.y);
    }
    ui.add_space(10.0);
    escolha
}

fn cartao(ui: &mut Ui, f: Ferramenta, cor: Color32, largura: f32, aberta: bool) -> Option<Escolha> {
    // No cartão estreito (quatro por fileira), o texto e os botões usam a largura toda, por
    // baixo do desenho; no largo, ficam ao lado dele.
    let estreito = largura < 300.0;
    let altura = if estreito { 158.0 } else { 138.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(largura, altura), Sense::hover());
    let mut escolha = None;
    if !ui.is_rect_visible(r) {
        return None;
    }
    let v = ui.visuals().clone();
    let sobre = resp.hovered() || ui.rect_contains_pointer(r);
    let fundo = if sobre {
        v.widgets.hovered.weak_bg_fill
    } else {
        v.faint_bg_color
    };
    let borda = if aberta {
        Stroke::new(1.5, cor)
    } else if sobre {
        Stroke::new(1.0, cor.gamma_multiply(0.8))
    } else {
        v.widgets.noninteractive.bg_stroke
    };
    let p = ui.painter().clone();
    p.rect(r, CornerRadius::same(8), fundo, borda, StrokeKind::Inside);
    let lado = if estreito { 36.0 } else { 44.0 };
    let icone = Rect::from_min_size(r.min + vec2(14.0, 14.0), vec2(lado, lado));
    p.rect_filled(icone, CornerRadius::same(8), cor.gamma_multiply(0.22));
    pintar(&p, icone.shrink(if estreito { 8.0 } else { 10.0 }), f, cor);
    let x = icone.right() + 12.0;
    let w = (r.right() - 14.0 - x).max(40.0);
    // Onde começam e quanto medem a descrição e os botões.
    let (x_texto, w_texto) = if estreito {
        (r.left() + 14.0, r.width() - 28.0)
    } else {
        (x, w)
    };
    let mut job = egui::text::LayoutJob::simple_singleline(
        nome(f).to_string(),
        FontId::proportional(16.5),
        v.strong_text_color(),
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(w);
    let titulo = p.layout_job(job);
    let h_titulo = titulo.size().y;
    let topo_titulo = if estreito {
        icone.center().y - h_titulo / 2.0
    } else {
        r.top() + 13.0
    };
    p.galley(pos2(x, topo_titulo), titulo, v.strong_text_color());
    let desc = p.layout(
        texto(f).to_string(),
        FontId::proportional(13.0),
        v.weak_text_color(),
        w_texto,
    );
    let topo_desc = if estreito {
        icone.bottom() + 8.0
    } else {
        r.top() + 13.0 + h_titulo + 3.0
    };
    let botoes = Rect::from_min_max(
        pos2(x_texto, r.bottom() - 40.0),
        pos2(r.right() - 12.0, r.bottom() - 10.0),
    );
    p.with_clip_rect(Rect::from_min_max(
        pos2(x_texto, topo_desc),
        pos2(r.right() - 8.0, botoes.top() - 2.0),
    ))
    .galley(pos2(x_texto, topo_desc), desc, v.weak_text_color());
    // Os botões ficam num filho que não mexe no cursor da linha dos cartões.
    let mut filho = ui.new_child(
        UiBuilder::new()
            .id_salt(("ferramenta", f as u8))
            .max_rect(botoes)
            .layout(Layout::left_to_right(Align::Center)),
    );
    if filho
        .button(tx("ini-em_branco"))
        .on_hover_text(tx("ini-em_branco_ajuda"))
        .clicked()
    {
        escolha = Some(Escolha::EmBranco(f));
    }
    if filho
        .button(tx("ini-exemplo"))
        .on_hover_text(tx("ini-exemplo_ajuda"))
        .clicked()
    {
        escolha = Some(Escolha::Exemplo(f));
    }
    if aberta && !estreito {
        p.text(
            pos2(r.right() - 12.0, r.top() + 12.0),
            Align2::RIGHT_TOP,
            tx("ini-aberta"),
            FontId::proportional(11.5),
            cor,
        );
    }
    escolha
}

/// O desenho de linha de cada ferramenta, dentro de `r`.
pub fn pintar(p: &egui::Painter, r: Rect, f: Ferramenta, cor: Color32) {
    let st = Stroke::new(1.8, cor);
    let (x0, y0, w, h) = (r.left(), r.top(), r.width(), r.height());
    let at = |fx: f32, fy: f32| pos2(x0 + fx * w, y0 + fy * h);
    let caixa = |a: egui::Pos2, b: egui::Pos2| {
        p.rect_stroke(
            Rect::from_two_pos(a, b),
            CornerRadius::same(2),
            st,
            StrokeKind::Inside,
        );
    };
    match f {
        // Uma lista conferida: três linhas, cada uma com a marca na frente.
        Ferramenta::Requisitos => {
            for (k, y) in [0.18, 0.5, 0.82].into_iter().enumerate() {
                if k < 2 {
                    p.add(Shape::line(
                        vec![at(0.0, y), at(0.1, y + 0.1), at(0.26, y - 0.1)],
                        st,
                    ));
                } else {
                    p.circle_stroke(at(0.12, y), 0.09 * w, st);
                }
                p.line_segment([at(0.42, y), at(1.0, y)], st);
            }
        }
        // A casa: o telhado e a matriz embaixo.
        Ferramenta::Qfd => {
            p.add(Shape::line(
                vec![at(0.0, 0.42), at(0.5, 0.0), at(1.0, 0.42)],
                st,
            ));
            caixa(at(0.08, 0.42), at(0.92, 1.0));
            p.line_segment([at(0.5, 0.42), at(0.5, 1.0)], st);
            p.line_segment([at(0.08, 0.71), at(0.92, 0.71)], st);
        }
        // Duas fases em seta e o portão (um losango) entre elas.
        Ferramenta::Fases => {
            for x in [0.0, 0.62] {
                p.add(Shape::line(
                    vec![
                        at(x, 0.2),
                        at(x + 0.22, 0.2),
                        at(x + 0.38, 0.5),
                        at(x + 0.22, 0.8),
                        at(x, 0.8),
                    ],
                    st,
                ));
            }
            p.add(Shape::closed_line(
                vec![at(0.5, 0.36), at(0.6, 0.5), at(0.5, 0.64), at(0.4, 0.5)],
                st,
            ));
        }
        // A árvore: o produto em cima e dois componentes embaixo.
        Ferramenta::Estrutura => {
            caixa(at(0.32, 0.0), at(0.68, 0.3));
            caixa(at(0.0, 0.7), at(0.36, 1.0));
            caixa(at(0.64, 0.7), at(1.0, 1.0));
            p.line_segment([at(0.5, 0.3), at(0.5, 0.5)], st);
            p.line_segment([at(0.18, 0.5), at(0.82, 0.5)], st);
            p.line_segment([at(0.18, 0.5), at(0.18, 0.7)], st);
            p.line_segment([at(0.82, 0.5), at(0.82, 0.7)], st);
        }
        // Três operações em sequência, ligadas.
        Ferramenta::Roteiros => {
            for x in [0.0, 0.38, 0.76] {
                caixa(at(x, 0.32), at(x + 0.24, 0.68));
            }
            p.line_segment([at(0.24, 0.5), at(0.38, 0.5)], st);
            p.line_segment([at(0.62, 0.5), at(0.76, 0.5)], st);
            p.line_segment([at(0.0, 0.92), at(1.0, 0.92)], st);
        }
        // O aviso: um triângulo com a exclamação dentro.
        Ferramenta::Fmea => {
            p.add(Shape::closed_line(
                vec![at(0.5, 0.04), at(1.0, 0.94), at(0.0, 0.94)],
                st,
            ));
            p.line_segment([at(0.5, 0.36), at(0.5, 0.64)], st);
            p.circle_filled(at(0.5, 0.79), 0.045 * w, cor);
        }
        // A carga dos recursos: três barras, a do meio mais alta (o gargalo).
        Ferramenta::Simulacao => {
            p.line_segment([at(0.0, 1.0), at(1.0, 1.0)], st);
            for (x, topo) in [(0.08, 0.55), (0.4, 0.1), (0.72, 0.4)] {
                caixa(at(x, topo), at(x + 0.2, 1.0));
            }
        }
    }
}

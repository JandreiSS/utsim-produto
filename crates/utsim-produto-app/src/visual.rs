//! Peças visuais do app: o estado vazio que guia, os chips e as cores de estado.

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, Ui, vec2};
use utsim_ui_tema::abertura::{Simbolo, pintar_simbolo};

use crate::COR_APP;

pub const VERDE: Color32 = Color32::from_rgb(115, 217, 128);
pub const VERMELHO: Color32 = Color32::from_rgb(255, 115, 107);
pub const AMARELO: Color32 = Color32::from_rgb(250, 204, 89);
pub const AZUL: Color32 = Color32::from_rgb(110, 160, 245);

/// A cor de uma série (concorrente, variante): a do app e depois uma paleta fixa.
pub fn cor_serie(k: usize) -> Color32 {
    const P: [Color32; 6] = [
        COR_APP,
        Color32::from_rgb(110, 160, 245),
        Color32::from_rgb(242, 160, 70),
        Color32::from_rgb(70, 200, 180),
        Color32::from_rgb(180, 140, 240),
        Color32::from_rgb(200, 200, 110),
    ];
    P[k % P.len()]
}

/// A cor do app mais apagada (fundo de destaque).
pub fn tinta(alfa: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(COR_APP.r(), COR_APP.g(), COR_APP.b(), alfa)
}

/// Um estado vazio: um quadro com o símbolo, o título, uma linha do que fazer e botões.
/// Devolve o índice do botão clicado.
pub fn estado_vazio(
    ui: &mut Ui,
    simbolo: Simbolo,
    titulo: &str,
    texto: &str,
    botoes: &[&str],
) -> Option<usize> {
    let mut clicado = None;
    ui.add_space(18.0);
    egui::Frame::new()
        .fill(tinta(18))
        .stroke(Stroke::new(1.0, tinta(90)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(22))
        .show(ui, |ui| {
            ui.set_max_width(560.0);
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(46.0, 46.0), Sense::hover());
                ui.painter()
                    .rect_filled(r, CornerRadius::same(10), tinta(60));
                pintar_simbolo(ui.painter(), r.shrink(9.0), simbolo, Color32::WHITE);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(titulo).size(18.0).strong());
                    ui.add_space(2.0);
                    ui.label(egui::RichText::new(texto).weak());
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        for (k, b) in botoes.iter().enumerate() {
                            let botao = if k == 0 {
                                egui::Button::new(egui::RichText::new(*b).color(Color32::WHITE))
                                    .fill(COR_APP)
                            } else {
                                egui::Button::new(*b)
                            };
                            if ui.add(botao).clicked() {
                                clicado = Some(k);
                            }
                        }
                    });
                });
            });
        });
    clicado
}

/// Um chip clicável (selecionado: cheio na cor dada).
pub fn chip(ui: &mut Ui, texto: &str, selecionado: bool, cor: Color32) -> egui::Response {
    let fonte = FontId::proportional(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(texto.to_string(), fonte.clone(), Color32::WHITE);
    let tam = vec2(galley.size().x + 22.0, 24.0);
    let (r, resp) = ui.allocate_exact_size(tam, Sense::click());
    let p = ui.painter();
    let fundo = if selecionado {
        cor
    } else if resp.hovered() {
        Color32::from_rgba_unmultiplied(cor.r(), cor.g(), cor.b(), 50)
    } else {
        Color32::TRANSPARENT
    };
    p.rect(
        r,
        CornerRadius::same(12),
        fundo,
        Stroke::new(1.2, cor),
        egui::StrokeKind::Inside,
    );
    let texto_cor = if selecionado {
        Color32::WHITE
    } else {
        ui.visuals().text_color()
    };
    p.text(r.center(), Align2::CENTER_CENTER, texto, fonte, texto_cor);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Uma pílula de estado (texto pequeno sobre fundo colorido).
pub fn pilula(ui: &mut Ui, texto: &str, cor: Color32) {
    let fonte = FontId::proportional(11.5);
    let galley = ui
        .painter()
        .layout_no_wrap(texto.to_string(), fonte.clone(), cor);
    let (r, _) = ui.allocate_exact_size(vec2(galley.size().x + 14.0, 18.0), Sense::hover());
    ui.painter().rect_filled(
        r,
        CornerRadius::same(9),
        Color32::from_rgba_unmultiplied(cor.r(), cor.g(), cor.b(), 40),
    );
    ui.painter()
        .text(r.center(), Align2::CENTER_CENTER, texto, fonte, cor);
}

/// A cor de um estado de requisito.
pub fn cor_estado(e: utsim_produto_core::requisitos::EstadoRequisito) -> Color32 {
    use utsim_produto_core::requisitos::EstadoRequisito as E;
    match e {
        E::Rascunho => Color32::from_rgb(150, 160, 180),
        E::Proposto => AZUL,
        E::Aprovado => COR_APP,
        E::Implementado => Color32::from_rgb(180, 140, 240),
        E::Verificado => VERDE,
        E::Rejeitado => VERMELHO,
    }
}

/// A cor de um tipo de requisito.
pub fn cor_tipo(t: utsim_produto_core::TipoRequisito) -> Color32 {
    use utsim_produto_core::TipoRequisito as T;
    match t {
        T::Cliente => COR_APP,
        T::Tecnico => AZUL,
        T::Regulatorio => Color32::from_rgb(180, 140, 240),
        T::Seguranca => Color32::from_rgb(242, 140, 30),
        T::Qualidade => Color32::from_rgb(58, 110, 224),
    }
}

/// Um retângulo com as pontas arredondadas e a borda da cor dada, só contorno.
pub fn contorno(ui: &Ui, r: Rect, cor: Color32) {
    ui.painter().rect_stroke(
        r,
        CornerRadius::same(6),
        Stroke::new(1.5, cor),
        egui::StrokeKind::Inside,
    );
}

/// Um botão de cor própria: fundo da cor bem fraco, texto e borda na cor; cheio no hover.
pub fn botao_cor(ui: &mut Ui, texto: &str, cor: Color32, habilitado: bool) -> egui::Response {
    let fonte = FontId::proportional(14.0);
    let g = ui
        .painter()
        .layout_no_wrap(texto.to_string(), fonte.clone(), cor);
    let tam = vec2((g.size().x + 32.0).max(104.0), 30.0);
    let sentido = if habilitado {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (r, resp) = ui.allocate_exact_size(tam, sentido);
    let cheio = habilitado && resp.hovered();
    let (fundo, borda, letra) = if !habilitado {
        (
            Color32::TRANSPARENT,
            Color32::from_rgba_unmultiplied(cor.r(), cor.g(), cor.b(), 70),
            Color32::from_rgba_unmultiplied(cor.r(), cor.g(), cor.b(), 90),
        )
    } else if cheio {
        (cor, cor, Color32::BLACK)
    } else {
        (
            Color32::from_rgba_unmultiplied(cor.r(), cor.g(), cor.b(), 45),
            cor,
            cor,
        )
    };
    ui.painter().rect(
        r,
        CornerRadius::same(7),
        fundo,
        Stroke::new(1.4, borda),
        egui::StrokeKind::Inside,
    );
    ui.painter()
        .text(r.center(), Align2::CENTER_CENTER, texto, fonte, letra);
    if habilitado {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Um retângulo de borda tracejada (zona de soltar).
pub fn tracejado(p: &egui::Painter, r: Rect, cor: Color32) {
    let s = Stroke::new(1.3, cor);
    let cantos = [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    for par in cantos.windows(2) {
        p.extend(egui::Shape::dashed_line(&[par[0], par[1]], s, 6.0, 4.0));
    }
}

/// O ícone de aviso: um triângulo âmbar com "!".
pub fn aviso(p: &egui::Painter, c: egui::Pos2, lado: f32) {
    let h = lado * 0.5;
    p.add(egui::Shape::convex_polygon(
        vec![
            c + vec2(0.0, -h),
            c + vec2(h, h * 0.8),
            c + vec2(-h, h * 0.8),
        ],
        AMARELO,
        Stroke::NONE,
    ));
    p.text(
        c + vec2(0.0, h * 0.2),
        Align2::CENTER_CENTER,
        "!",
        FontId::proportional(lado * 0.6),
        Color32::BLACK,
    );
}

//! A casa da qualidade, desenhada: o telhado de correlações em triângulo, o sentido de
//! melhoria, as características técnicas, a matriz de relações (●○△), o peso das
//! necessidades, a avaliação competitiva à direita e, embaixo, alvos, importância (com
//! barras), ordem e dificuldade. Tudo se edita clicando direto no desenho.

use std::f32::consts::FRAC_PI_2;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Shape, Stroke,
    StrokeKind, Ui, epaint::TextShape, pos2, vec2,
};
use utsim_produto_core::qfd::{Qfd, Sentido};
use utsim_produto_core::{Projeto, TipoRequisito};
use utsim_ui_tema::abertura::Simbolo;

use crate::COR_APP;
use crate::texto::{fx, sx, tx};
use crate::visual::{self, AMARELO, VERDE, VERMELHO, chip, cor_serie, tinta};

/// Um item da legenda: o desenho do símbolo e o texto.
type ItemLegenda<'a> = (&'a dyn Fn(&egui::Painter, Pos2), &'a str);

/// O que está escolhido para editar no quadro de baixo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sel {
    Necessidade(usize),
    Tecnica(usize),
}

/// O que um clique na avaliação competitiva grava.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Avaliando {
    Concorrente(usize),
    Meta,
}

/// O cabeçalho que está sendo arrastado para mudar a ordem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arrasto {
    Linha(usize),
    Coluna(usize),
}

pub struct Estado {
    sel: Option<Sel>,
    avaliando: Avaliando,
    novo_concorrente: String,
    /// O conflito do telhado sob o ponteiro (acende as duas colunas).
    foco_conflito: Option<(usize, usize)>,
    arrasto: Option<Arrasto>,
    /// O requisito ligado que a pessoa pediu para abrir (o app tira e vai até ele).
    pub abrir_requisito: Option<utsim_produto_core::Id>,
}

/// O requisito ligado a uma linha ou coluna da casa: o código e se está aprovado (aí o
/// texto só muda por pedido de mudança).
type Ligados = std::collections::HashMap<utsim_produto_core::Id, (String, bool)>;

impl Default for Estado {
    fn default() -> Self {
        Estado {
            sel: None,
            avaliando: Avaliando::Concorrente(0),
            novo_concorrente: String::new(),
            foco_conflito: None,
            arrasto: None,
            abrir_requisito: None,
        }
    }
}

// A geometria da casa, em pontos.
const W_NEC: f32 = 250.0;
const W_PESO: f32 = 46.0;
const C: f32 = 46.0;
const H_SENT: f32 = 26.0;
const H_NOME: f32 = 150.0;
const R: f32 = 34.0;
const PASSO_AV: f32 = 26.0;
const H_ALVO: f32 = 30.0;
const H_IMP: f32 = 26.0;
const H_BARRA: f32 = 74.0;
const H_ORDEM: f32 = 26.0;
const H_DIF: f32 = 28.0;

/// Desenha um símbolo de relação (9 ●, 3 ○, 1 △) no centro dado.
fn simbolo_relacao(p: &egui::Painter, c: Pos2, f: u8, cor: Color32) {
    match f {
        9 => {
            p.circle_filled(c, 9.0, cor);
        }
        3 => {
            p.circle_stroke(c, 8.0, Stroke::new(2.4, cor));
        }
        1 => {
            let t = [c + vec2(0.0, -8.0), c + vec2(8.0, 6.0), c + vec2(-8.0, 6.0)];
            p.add(Shape::closed_line(t.to_vec(), Stroke::new(2.0, cor)));
        }
        _ => {}
    }
}

/// Desenha uma correlação do telhado.
fn simbolo_correlacao(p: &egui::Painter, c: Pos2, v: i8) {
    match v {
        2 => {
            p.circle_filled(c, 7.0, VERDE);
        }
        1 => {
            p.circle_stroke(c, 6.0, Stroke::new(2.0, VERDE));
        }
        -1 => {
            p.line_segment(
                [c + vec2(-6.0, 0.0), c + vec2(6.0, 0.0)],
                Stroke::new(2.6, VERMELHO),
            );
        }
        -2 => {
            let s = Stroke::new(2.6, VERMELHO);
            p.line_segment([c + vec2(-6.0, -3.5), c + vec2(6.0, -3.5)], s);
            p.line_segment([c + vec2(-6.0, 3.5), c + vec2(6.0, 3.5)], s);
        }
        _ => {}
    }
}

/// Desenha a seta do sentido de melhoria.
fn simbolo_sentido(p: &egui::Painter, c: Pos2, s: Sentido, cor: Color32) {
    match s {
        Sentido::Aumentar => {
            let t = vec![c + vec2(0.0, -7.0), c + vec2(7.0, 5.0), c + vec2(-7.0, 5.0)];
            p.add(Shape::convex_polygon(t, cor, Stroke::NONE));
        }
        Sentido::Diminuir => {
            let t = vec![
                c + vec2(0.0, 7.0),
                c + vec2(-7.0, -5.0),
                c + vec2(7.0, -5.0),
            ];
            p.add(Shape::convex_polygon(t, cor, Stroke::NONE));
        }
        Sentido::Alvo => {
            p.circle_stroke(c, 7.0, Stroke::new(1.8, cor));
            p.circle_filled(c, 3.0, cor);
        }
    }
}

/// Texto cortado com reticências para caber na largura.
fn cortar(ui: &Ui, texto: &str, fonte: &FontId, largura: f32) -> String {
    let caber = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_string(), fonte.clone(), Color32::WHITE)
            .size()
            .x
            <= largura
    };
    if caber(texto) {
        return texto.to_string();
    }
    let mut s: Vec<char> = texto.chars().collect();
    while !s.is_empty() {
        s.pop();
        let t: String = s.iter().collect::<String>() + "…";
        if caber(&t) {
            return t;
        }
    }
    "…".into()
}

impl Estado {
    pub fn ui(&mut self, ui: &mut Ui, p: &mut Projeto) -> super::Msg {
        crate::widgets::titulo(ui, tx("qfd-titulo"), tx("qfd-explicacao"));
        // Num projeto, a casa e os requisitos são a mesma informação: o título do requisito
        // ligado é o texto que vale na linha ou na coluna.
        let com_requisitos = p.ferramenta.is_none();
        if com_requisitos {
            p.puxar_requisitos_para_a_casa();
        }
        let soltos = p.soltos_na_casa();
        let ligados: Ligados = p
            .requisitos
            .iter()
            .map(|r| (r.id, (r.codigo.clone(), r.estado.congelado())))
            .collect();
        let mut levar = false;
        let clientes: Vec<_> = p
            .requisitos
            .iter()
            .filter(|r| r.tipo == TipoRequisito::Cliente)
            .filter(|r| !p.qfd.necessidades.iter().any(|n| n.requisito == Some(r.id)))
            .map(|r| (r.id, r.titulo.clone()))
            .collect();
        let q = &mut p.qfd;
        if q.concorrentes.is_empty() {
            q.concorrentes.push(tx("qfd-nosso_produto").to_string());
        }
        q.ajustar();

        if q.necessidades.is_empty() && q.tecnicas.is_empty() {
            let mut botoes = vec![tx("qfd-nova_necessidade"), tx("qfd-exemplo")];
            if !clientes.is_empty() {
                botoes.insert(0, tx("qfd-trazer_requisitos"));
            }
            let b = visual::estado_vazio(
                ui,
                Simbolo::Planilha,
                tx("qfd-vazio_titulo"),
                tx("qfd-vazio_texto"),
                &botoes,
            );
            match b.map(|k| botoes[k]) {
                Some(x) if x == tx("qfd-trazer_requisitos") => trazer(q, clientes),
                Some(x) if x == tx("qfd-nova_necessidade") => {
                    q.adicionar_necessidade("", 3, None);
                    self.sel = Some(Sel::Necessidade(0));
                }
                Some(_) => exemplo(q),
                None => {}
            }
            return None;
        }

        // A barra de cima: o que acrescentar e quem está sendo avaliado.
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(format!("+ {}", tx("qfd-nova_necessidade")))
                .clicked()
            {
                q.adicionar_necessidade("", 3, None);
                self.sel = Some(Sel::Necessidade(q.necessidades.len() - 1));
            }
            if ui.button(format!("+ {}", tx("qfd-nova_tecnica"))).clicked() {
                q.adicionar_tecnica("");
                self.sel = Some(Sel::Tecnica(q.tecnicas.len() - 1));
            }
            if com_requisitos
                && ui
                    .add_enabled(
                        !clientes.is_empty(),
                        egui::Button::new(tx("qfd-trazer_requisitos")),
                    )
                    .on_hover_text(tx("qfd-trazer_ajuda"))
                    .on_disabled_hover_text(tx("qfd-trazer_sem_requisitos"))
                    .clicked()
            {
                trazer(q, clientes.clone());
            }
            // O caminho de volta: o que nasceu aqui vira requisito.
            if com_requisitos {
                let n = soltos.0 + soltos.1;
                let rotulo = if n > 0 {
                    format!("{} ({n})", tx("qfd-levar"))
                } else {
                    tx("qfd-levar").to_string()
                };
                if ui
                    .add_enabled(n > 0, egui::Button::new(rotulo))
                    .on_hover_text(tx("qfd-levar_ajuda"))
                    .on_disabled_hover_text(tx("qfd-levar_nada"))
                    .clicked()
                {
                    levar = true;
                }
            }
            ui.separator();
            ui.label(RichText::new(tx("qfd-avaliando")).weak());
            for (k, nome) in q.concorrentes.iter().enumerate() {
                let sel = self.avaliando == Avaliando::Concorrente(k);
                if chip(ui, nome, sel, cor_serie(k)).clicked() {
                    self.avaliando = Avaliando::Concorrente(k);
                }
            }
            if chip(
                ui,
                tx("qfd-meta"),
                self.avaliando == Avaliando::Meta,
                Color32::WHITE,
            )
            .clicked()
            {
                self.avaliando = Avaliando::Meta;
            }
            let r = ui.add_sized(
                [130.0, 22.0],
                egui::TextEdit::singleline(&mut self.novo_concorrente)
                    .hint_text(tx("qfd-concorrente_dica")),
            );
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui
                .small_button("+")
                .on_hover_text(tx("qfd-novo_concorrente"))
                .clicked()
                || enter)
                && !self.novo_concorrente.trim().is_empty()
            {
                q.adicionar_concorrente(self.novo_concorrente.trim());
                self.avaliando = Avaliando::Concorrente(q.concorrentes.len() - 1);
                self.novo_concorrente.clear();
            }
        });
        ui.add_space(6.0);

        egui::ScrollArea::horizontal()
            .id_salt("casa")
            .show(ui, |ui| {
                self.casa(ui, q);
            });
        ui.add_space(8.0);
        ui.label(RichText::new(tx("qfd-dica_cliques")).weak().small());
        self.foco_conflito = alertas(ui, q);
        ui.add_space(10.0);
        self.editor(ui, q, com_requisitos.then_some(&ligados));
        if !com_requisitos {
            return None;
        }
        // O que foi escrito aqui vai para o requisito ligado.
        p.empurrar_a_casa_para_os_requisitos();
        if levar {
            let f = p.casa_para_requisitos();
            return Some(Ok(fx(
                "qfd-levado",
                &[
                    ("clientes", (f.clientes as i64).into()),
                    ("tecnicos", (f.tecnicos as i64).into()),
                ],
            )));
        }
        None
    }

    /// A linha que diz a que requisito a linha ou a coluna está ligada, com o atalho para
    /// abri-lo. Devolve se o requisito está aprovado.
    fn ligacao(
        &mut self,
        ui: &mut Ui,
        requisito: Option<utsim_produto_core::Id>,
        ligados: Option<&Ligados>,
    ) {
        let Some(ligados) = ligados else {
            return;
        };
        ui.horizontal(
            |ui| match requisito.and_then(|r| ligados.get(&r).map(|l| (r, l))) {
                Some((id, (codigo, aprovado))) => {
                    ui.label(
                        RichText::new(fx("qfd-ligado", &[("codigo", sx(codigo.clone()))]))
                            .small()
                            .weak(),
                    );
                    if ui
                        .add(egui::Button::new(RichText::new(tx("vis-abrir")).small()).small())
                        .clicked()
                    {
                        self.abrir_requisito = Some(id);
                    }
                    if *aprovado {
                        ui.label(RichText::new(tx("req-congelado")).small().color(AMARELO));
                    }
                }
                None => {
                    ui.label(RichText::new(tx("qfd-solto")).small().weak());
                }
            },
        );
    }

    /// A casa inteira.
    fn casa(&mut self, ui: &mut Ui, q: &mut Qfd) {
        let t_n = q.tecnicas.len();
        let n_n = q.necessidades.len();
        let n_c = q.concorrentes.len();
        let w_mat = C * t_n.max(1) as f32;
        let h_telhado = w_mat / 2.0 + 22.0;
        let w_av = PASSO_AV * 5.0 + 30.0;
        let largura = W_NEC + W_PESO + w_mat + 22.0 + w_av + 10.0;
        let altura = h_telhado
            + H_SENT
            + H_NOME
            + R * n_n as f32
            + H_ALVO
            + H_IMP
            + H_BARRA
            + H_ORDEM
            + H_DIF
            + 6.0;
        let (area, _) = ui.allocate_exact_size(vec2(largura, altura), Sense::hover());
        let p = ui.painter_at(area.expand(2.0));
        let visuals = ui.visuals().clone();
        let fraco = visuals.weak_text_color();
        let texto = visuals.text_color();
        let linha = Stroke::new(1.0, visuals.widgets.noninteractive.bg_stroke.color);
        let fonte = FontId::proportional(13.5);
        let pequena = FontId::proportional(11.5);

        let x0 = area.left() + W_NEC + W_PESO;
        let base = area.top() + h_telhado;
        let y_sent = base;
        let y_nome = y_sent + H_SENT;
        let y_mat = y_nome + H_NOME;
        let y_fim_mat = y_mat + R * n_n as f32;
        let xb = x0 + w_mat + 22.0;
        let cx = |t: usize| x0 + (t as f32 + 0.5) * C;
        let ponteiro = ui.input(|i| i.pointer.hover_pos());
        let col_foco = ponteiro.and_then(|m| {
            (m.x >= x0 && m.x < x0 + w_mat && m.y >= y_sent && m.y < y_fim_mat)
                .then(|| ((m.x - x0) / C) as usize)
        });
        let conflito = self.foco_conflito;
        let em_conflito = |t: usize| conflito.is_some_and(|(a, b)| a == t || b == t);
        let lin_foco = ponteiro.and_then(|m| {
            (m.y >= y_mat && m.y < y_fim_mat && m.x >= area.left() && m.x < xb + w_av)
                .then(|| ((m.y - y_mat) / R) as usize)
        });

        // Fundo da casa: as paredes.
        let casa = Rect::from_min_max(pos2(x0, y_sent), pos2(x0 + w_mat, y_fim_mat));
        p.rect_filled(casa, CornerRadius::ZERO, tinta(10));

        // O telhado.
        if t_n > 0 {
            let topo = pos2(x0 + w_mat / 2.0, base - w_mat / 2.0);
            p.add(Shape::convex_polygon(
                vec![pos2(x0, base), topo, pos2(x0 + w_mat, base)],
                tinta(16),
                Stroke::new(1.4, tinta(150)),
            ));
            for a in 0..t_n {
                for b in a + 1..t_n {
                    let c = pos2(
                        x0 + (a + b + 1) as f32 * C / 2.0,
                        base - (b - a) as f32 * C / 2.0,
                    );
                    let h = C / 2.0;
                    let losango = vec![
                        c + vec2(0.0, -h),
                        c + vec2(h, 0.0),
                        c + vec2(0.0, h),
                        c + vec2(-h, 0.0),
                    ];
                    let r = Rect::from_center_size(c, vec2(C * 0.7, C * 0.7));
                    let resp = ui.interact(r, ui.id().with(("cor", a, b)), Sense::click());
                    let foco = col_foco == Some(a) || col_foco == Some(b);
                    p.add(Shape::closed_line(losango.clone(), linha));
                    if resp.hovered() {
                        p.add(Shape::convex_polygon(losango, tinta(70), Stroke::NONE));
                    } else if foco {
                        p.add(Shape::convex_polygon(losango, tinta(24), Stroke::NONE));
                    }
                    if q.correlacao(a, b) < 0 {
                        let forte = conflito == Some((a, b));
                        p.add(Shape::closed_line(
                            vec![
                                c + vec2(0.0, -h + 3.0),
                                c + vec2(h - 3.0, 0.0),
                                c + vec2(0.0, h - 3.0),
                                c + vec2(-h + 3.0, 0.0),
                            ],
                            Stroke::new(if forte { 2.6 } else { 1.6 }, VERMELHO),
                        ));
                    }
                    simbolo_correlacao(&p, c, q.correlacao(a, b));
                    let resp = resp.on_hover_text(fx(
                        "qfd-correlacao_entre",
                        &[("a", sx(nome_tec(q, a))), ("b", sx(nome_tec(q, b)))],
                    ));
                    if resp.clicked() {
                        q.ciclar_correlacao(a, b);
                    }
                }
            }
            p.text(
                topo + vec2(0.0, -4.0),
                Align2::CENTER_BOTTOM,
                tx("qfd-correlacoes"),
                pequena.clone(),
                fraco,
            );
        }

        // Cabeçalho da esquerda.
        let cab = Rect::from_min_max(pos2(area.left(), y_sent), pos2(x0 - 2.0, y_mat));
        p.rect_filled(cab, CornerRadius::same(8), tinta(28));
        p.text(
            pos2(area.left() + 12.0, y_mat - 12.0),
            Align2::LEFT_BOTTOM,
            tx("qfd-necessidade"),
            FontId::proportional(14.0),
            texto,
        );
        p.text(
            pos2(area.left() + W_NEC + W_PESO / 2.0, y_mat - 12.0),
            Align2::CENTER_BOTTOM,
            tx("qfd-peso"),
            pequena.clone(),
            fraco,
        );
        p.text(
            pos2(area.left() + 12.0, y_sent + 12.0),
            Align2::LEFT_TOP,
            tx("qfd-legenda_titulo"),
            pequena.clone(),
            fraco,
        );
        // A legenda dentro do quadro: relações, correlações e sentido.
        {
            let x = area.left() + 22.0;
            let linha_leg = |y: f32, itens: &[ItemLegenda]| {
                let mut xx = x;
                for (desenho, rot) in itens {
                    desenho(&p, pos2(xx, y));
                    let g = p.layout_no_wrap(rot.to_string(), pequena.clone(), texto);
                    let w = g.size().x;
                    p.galley(pos2(xx + 14.0, y - g.size().y / 2.0), g, texto);
                    xx += 14.0 + w + 16.0;
                }
            };
            let y0 = y_sent + 44.0;
            linha_leg(
                y0,
                &[
                    (&|p, c| simbolo_relacao(p, c, 9, COR_APP), tx("qfd-forte")),
                    (&|p, c| simbolo_relacao(p, c, 3, COR_APP), tx("qfd-media")),
                    (
                        &|p, c| simbolo_relacao(p, c, 1, COR_APP),
                        tx("qfd-fraca_rel"),
                    ),
                ],
            );
            linha_leg(
                y0 + 28.0,
                &[
                    (&|p, c| simbolo_correlacao(p, c, 2), "++"),
                    (&|p, c| simbolo_correlacao(p, c, 1), "+"),
                    (&|p, c| simbolo_correlacao(p, c, -1), "−"),
                    (&|p, c| simbolo_correlacao(p, c, -2), "−−"),
                ],
            );
            linha_leg(
                y0 + 56.0,
                &[
                    (
                        &|p, c| simbolo_sentido(p, c, Sentido::Aumentar, COR_APP),
                        tx("qfd-aumentar"),
                    ),
                    (
                        &|p, c| simbolo_sentido(p, c, Sentido::Alvo, COR_APP),
                        tx("qfd-no_alvo"),
                    ),
                    (
                        &|p, c| simbolo_sentido(p, c, Sentido::Diminuir, COR_APP),
                        tx("qfd-diminuir"),
                    ),
                ],
            );
        }

        let soltas = q.tecnicas_soltas();
        let ranking = q.ranking();
        let tem_importancia = q.importancia().iter().any(|x| *x > 0.0);
        // Sentido e nomes das características técnicas.
        for t in 0..t_n {
            let col = Rect::from_min_max(
                pos2(x0 + t as f32 * C, y_sent),
                pos2(x0 + (t + 1) as f32 * C, y_mat),
            );
            let sel = self.sel == Some(Sel::Tecnica(t));
            if sel {
                p.rect_filled(col, CornerRadius::ZERO, tinta(70));
            } else if em_conflito(t) {
                p.rect_filled(
                    col,
                    CornerRadius::ZERO,
                    Color32::from_rgba_unmultiplied(255, 115, 107, 40),
                );
            } else if col_foco == Some(t) {
                p.rect_filled(col, CornerRadius::ZERO, tinta(32));
            }
            let rs = Rect::from_min_size(pos2(col.left(), y_sent), vec2(C, H_SENT));
            let resp = ui.interact(rs, ui.id().with(("sent", t)), Sense::click());
            simbolo_sentido(
                &p,
                rs.center(),
                q.tecnicas[t].sentido,
                if resp.hovered() {
                    Color32::WHITE
                } else {
                    COR_APP
                },
            );
            if resp.on_hover_text(tx("qfd-sentido_ajuda")).clicked() {
                q.tecnicas[t].sentido = q.tecnicas[t].sentido.proximo();
            }
            let rn = Rect::from_min_max(pos2(col.left(), y_nome), col.max);
            let resp = ui.interact(rn, ui.id().with(("tec", t)), Sense::click_and_drag());
            let tec = &q.tecnicas[t];
            let nome = if tec.nome.trim().is_empty() {
                tx("qfd-sem_nome").to_string()
            } else if tec.unidade.is_empty() {
                tec.nome.clone()
            } else {
                format!("{} ({})", tec.nome, tec.unidade)
            };
            let nome = cortar(ui, &nome, &fonte, H_NOME - 14.0);
            let cor = if soltas.contains(&t) { AMARELO } else { texto };
            let g = ui.painter().layout_no_wrap(nome, fonte.clone(), cor);
            let pos = pos2(col.center().x - g.size().y / 2.0, y_mat - 8.0);
            p.add(TextShape::new(pos, g, cor).with_angle(-FRAC_PI_2));
            let resp = if soltas.contains(&t) {
                resp.on_hover_text(tx("qfd-solta"))
            } else {
                resp.on_hover_text(tx("qfd-clique_editar"))
            };
            if resp.clicked() {
                self.sel = Some(Sel::Tecnica(t));
            }
            self.arrastar(ui, &resp, Arrasto::Coluna(t));
            p.line_segment(
                [pos2(col.left(), y_sent), pos2(col.left(), y_fim_mat)],
                linha,
            );
        }
        if t_n > 0 {
            p.line_segment(
                [pos2(x0 + w_mat, y_sent), pos2(x0 + w_mat, y_fim_mat)],
                linha,
            );
        }

        // Cabeçalho da avaliação competitiva.
        let cab_av = Rect::from_min_max(pos2(xb, y_sent), pos2(xb + w_av, y_mat));
        p.rect_filled(cab_av, CornerRadius::same(8), tinta(18));
        p.text(
            pos2(cab_av.center().x, y_sent + 10.0),
            Align2::CENTER_TOP,
            tx("qfd-avaliacao"),
            pequena.clone(),
            fraco,
        );
        for (k, nome) in q.concorrentes.iter().enumerate() {
            let y = y_sent + 36.0 + k as f32 * 18.0;
            if y > y_mat - 40.0 {
                break;
            }
            p.circle_filled(pos2(xb + 14.0, y), 5.0, cor_serie(k));
            p.text(
                pos2(xb + 26.0, y),
                Align2::LEFT_CENTER,
                cortar(ui, nome, &pequena, w_av - 34.0),
                pequena.clone(),
                texto,
            );
        }
        for k in 1..=5 {
            let x = xb + 15.0 + (k - 1) as f32 * PASSO_AV;
            p.text(
                pos2(x, y_mat - 8.0),
                Align2::CENTER_BOTTOM,
                k.to_string(),
                pequena.clone(),
                fraco,
            );
        }

        // As linhas: necessidade, peso, relações e avaliação.
        let fracas = q.necessidades_fracas();
        let mut pontos: Vec<Vec<Option<Pos2>>> = vec![Vec::new(); n_c];
        for n in 0..n_n {
            let y = y_mat + n as f32 * R;
            let lin = Rect::from_min_max(pos2(area.left(), y), pos2(xb + w_av, y + R));
            let sel = self.sel == Some(Sel::Necessidade(n));
            if sel {
                p.rect_filled(lin, CornerRadius::ZERO, tinta(60));
            } else if lin_foco == Some(n) {
                p.rect_filled(lin, CornerRadius::ZERO, tinta(24));
            } else if n % 2 == 1 {
                p.rect_filled(lin, CornerRadius::ZERO, Color32::from_white_alpha(5));
            }
            p.line_segment([pos2(area.left(), y), pos2(xb + w_av, y)], linha);
            // O texto.
            let rt = Rect::from_min_size(pos2(area.left(), y), vec2(W_NEC, R));
            let resp = ui.interact(rt, ui.id().with(("nec", n)), Sense::click_and_drag());
            let nec = &q.necessidades[n];
            let txt = if nec.texto.trim().is_empty() {
                tx("qfd-sem_nome").to_string()
            } else {
                nec.texto.clone()
            };
            let mut x_txt = area.left() + 12.0;
            let fraca = fracas.contains(&n) && t_n > 0;
            if fraca {
                p.circle_filled(pos2(x_txt + 5.0, y + R / 2.0), 6.5, AMARELO);
                p.text(
                    pos2(x_txt + 5.0, y + R / 2.0),
                    Align2::CENTER_CENTER,
                    "!",
                    FontId::proportional(11.0),
                    Color32::BLACK,
                );
                x_txt += 18.0;
            }
            let cortado = cortar(ui, &txt, &fonte, W_NEC - (x_txt - area.left()) - 8.0);
            p.text(
                pos2(x_txt, y + R / 2.0),
                Align2::LEFT_CENTER,
                cortado,
                fonte.clone(),
                texto,
            );
            let resp = if fraca {
                resp.on_hover_text(tx("qfd-fraca"))
            } else {
                resp.on_hover_text(tx("qfd-clique_editar"))
            };
            if resp.clicked() {
                self.sel = Some(Sel::Necessidade(n));
            }
            self.arrastar(ui, &resp, Arrasto::Linha(n));
            // O peso: clique soma, botão direito subtrai.
            let rp = Rect::from_min_size(pos2(area.left() + W_NEC, y), vec2(W_PESO, R));
            let resp = ui.interact(rp, ui.id().with(("peso", n)), Sense::click());
            let peso = q.necessidades[n].peso.clamp(1, 5);
            p.rect_filled(
                Rect::from_center_size(rp.center(), vec2(30.0, 22.0)),
                CornerRadius::same(11),
                tinta(25 + 45 * (peso - 1)),
            );
            p.text(
                rp.center(),
                Align2::CENTER_CENTER,
                peso.to_string(),
                FontId::proportional(14.0),
                Color32::WHITE,
            );
            let resp = resp.on_hover_text(tx("qfd-peso_ajuda"));
            if resp.clicked() {
                q.necessidades[n].peso = peso % 5 + 1;
            }
            if resp.secondary_clicked() {
                q.necessidades[n].peso = if peso <= 1 { 5 } else { peso - 1 };
            }
            // As relações.
            for t in 0..t_n {
                let rc = Rect::from_min_size(pos2(x0 + t as f32 * C, y), vec2(C, R));
                let resp = ui.interact(rc, ui.id().with(("rel", n, t)), Sense::click());
                let f = q.relacao(n, t);
                // Mapa de calor: peso × força (até 45) acende a célula.
                let calor = f32::from(peso) * f32::from(f) / 45.0;
                if resp.hovered() {
                    p.rect_filled(rc.shrink(2.0), CornerRadius::same(6), tinta(90));
                } else if f > 0 {
                    p.rect_filled(
                        rc.shrink(2.0),
                        CornerRadius::same(5),
                        tinta((12.0 + 70.0 * calor) as u8),
                    );
                }
                simbolo_relacao(
                    &p,
                    rc.center(),
                    f,
                    if resp.hovered() {
                        Color32::WHITE
                    } else {
                        COR_APP
                    },
                );
                let forca = match f {
                    9 => tx("qfd-forte"),
                    3 => tx("qfd-media"),
                    1 => tx("qfd-fraca_rel"),
                    _ => "—",
                };
                let resp = resp.on_hover_text(fx(
                    "qfd-celula",
                    &[
                        ("nec", sx(q.necessidades[n].texto.clone())),
                        ("tec", sx(nome_tec(q, t))),
                        ("forca", sx(forca.to_string())),
                        ("peso", i64::from(peso).into()),
                        ("pontos", (i64::from(peso) * i64::from(f)).into()),
                    ],
                ));
                if resp.clicked() {
                    q.ciclar_relacao(n, t);
                }
                if resp.secondary_clicked() {
                    q.relacao[n][t] = 0;
                }
            }
            // A avaliação: clique na escala grava a nota de quem está sendo avaliado.
            for k in 1..=5u8 {
                let x = xb + 15.0 + f32::from(k - 1) * PASSO_AV;
                let c = pos2(x, y + R / 2.0);
                let rk = Rect::from_center_size(c, vec2(PASSO_AV, R));
                let resp = ui.interact(rk, ui.id().with(("av", n, k)), Sense::click());
                p.circle_filled(c, 2.0, fraco);
                if resp.hovered() {
                    p.circle_stroke(c, 9.0, Stroke::new(1.5, Color32::WHITE));
                }
                if resp.clicked() {
                    match self.avaliando {
                        Avaliando::Concorrente(cc) => {
                            if let Some(v) = q.necessidades[n].avaliacoes.get_mut(cc) {
                                *v = if *v == k { 0 } else { k };
                            }
                        }
                        Avaliando::Meta => {
                            let m = &mut q.necessidades[n].meta;
                            *m = if *m == k { 0 } else { k };
                        }
                    }
                }
            }
            let nec = &q.necessidades[n];
            if (1..=5).contains(&nec.meta) {
                let c = pos2(xb + 15.0 + f32::from(nec.meta - 1) * PASSO_AV, y + R / 2.0);
                let h = 9.0;
                p.add(Shape::closed_line(
                    vec![
                        c + vec2(0.0, -h),
                        c + vec2(h, 0.0),
                        c + vec2(0.0, h),
                        c + vec2(-h, 0.0),
                    ],
                    Stroke::new(1.8, Color32::WHITE),
                ));
            }
            for (k, v) in nec.avaliacoes.iter().enumerate().take(n_c) {
                let pt = (1..=5)
                    .contains(v)
                    .then(|| pos2(xb + 15.0 + f32::from(*v - 1) * PASSO_AV, y + R / 2.0));
                if let Some(pt) = pt {
                    p.circle_filled(pt, if k == 0 { 6.0 } else { 4.5 }, cor_serie(k));
                }
                pontos[k].push(pt);
            }
        }
        // As linhas do perfil de cada concorrente.
        for (k, pts) in pontos.iter().enumerate() {
            for par in pts.windows(2) {
                if let (Some(a), Some(b)) = (par[0], par[1]) {
                    p.line_segment(
                        [a, b],
                        Stroke::new(if k == 0 { 2.2 } else { 1.4 }, cor_serie(k)),
                    );
                }
            }
        }
        p.line_segment(
            [pos2(area.left(), y_fim_mat), pos2(xb + w_av, y_fim_mat)],
            linha,
        );

        // O porão: alvo, importância, barras, ordem e dificuldade.
        let imp = q.importancia();
        let rel = q.importancia_relativa();
        let max_rel = rel.iter().cloned().fold(0.0, f64::max);
        let rotulo = |y: f32, h: f32, t: &str| {
            p.text(
                pos2(x0 - 10.0, y + h / 2.0),
                Align2::RIGHT_CENTER,
                t,
                pequena.clone(),
                fraco,
            );
        };
        let y_alvo = y_fim_mat;
        let y_imp = y_alvo + H_ALVO;
        let y_barra = y_imp + H_IMP;
        let y_ordem = y_barra + H_BARRA;
        let y_dif = y_ordem + H_ORDEM;
        rotulo(y_alvo, H_ALVO, tx("qfd-alvo"));
        rotulo(y_imp, H_IMP, tx("qfd-importancia"));
        rotulo(y_barra, H_BARRA, tx("qfd-importancia_relativa"));
        rotulo(y_ordem, H_ORDEM, tx("qfd-ordem"));
        rotulo(y_dif, H_DIF, tx("qfd-dificuldade"));
        for t in 0..t_n {
            let xc = cx(t);
            let alvo = q.tecnicas[t].alvo.clone();
            let ra = Rect::from_min_size(pos2(x0 + t as f32 * C, y_alvo), vec2(C, H_ALVO));
            let resp = ui.interact(ra, ui.id().with(("alvo", t)), Sense::click());
            p.text(
                ra.center(),
                Align2::CENTER_CENTER,
                if alvo.is_empty() {
                    "—".to_string()
                } else {
                    cortar(ui, &alvo, &pequena, C - 4.0)
                },
                pequena.clone(),
                if alvo.is_empty() { fraco } else { texto },
            );
            let ajuda = if alvo.is_empty() {
                tx("qfd-clique_editar").to_string()
            } else {
                alvo
            };
            if resp.on_hover_text(ajuda).clicked() {
                self.sel = Some(Sel::Tecnica(t));
            }
            p.text(
                pos2(xc, y_imp + H_IMP / 2.0),
                Align2::CENTER_CENTER,
                format!("{:.0}", imp[t]),
                fonte.clone(),
                texto,
            );
            let h = if max_rel > 0.0 {
                (rel[t] / max_rel) as f32 * (H_BARRA - 22.0)
            } else {
                0.0
            };
            let primeiro = ranking[t] <= 3 && tem_importancia && imp[t] > 0.0;
            let barra = Rect::from_min_max(
                pos2(xc - C * 0.3, y_barra + H_BARRA - 4.0 - h),
                pos2(xc + C * 0.3, y_barra + H_BARRA - 4.0),
            );
            p.rect_filled(
                barra,
                CornerRadius::same(4),
                if primeiro { COR_APP } else { tinta(140) },
            );
            p.text(
                pos2(xc, barra.top() - 2.0),
                Align2::CENTER_BOTTOM,
                format!("{:.0} %", rel[t]),
                pequena.clone(),
                if primeiro { Color32::WHITE } else { fraco },
            );
            let ro = pos2(xc, y_ordem + H_ORDEM / 2.0);
            if primeiro {
                p.circle_filled(ro, 10.0, COR_APP);
            } else {
                p.circle_stroke(ro, 10.0, Stroke::new(1.0, tinta(160)));
            }
            p.text(
                ro,
                Align2::CENTER_CENTER,
                ranking[t].to_string(),
                pequena.clone(),
                Color32::WHITE,
            );
            // A dificuldade: cinco pontinhos, clique para trocar.
            let rd = Rect::from_min_size(pos2(x0 + t as f32 * C, y_dif), vec2(C, H_DIF));
            let resp = ui.interact(rd, ui.id().with(("dif", t)), Sense::click());
            let d = q.tecnicas[t].dificuldade;
            for k in 0..5u8 {
                let c = pos2(xc - 16.0 + f32::from(k) * 8.0, rd.center().y);
                if k < d {
                    p.circle_filled(c, 3.3, Color32::from_rgb(240, 150, 185));
                } else {
                    p.circle_stroke(c, 3.0, Stroke::new(1.0, fraco));
                }
            }
            if resp.on_hover_text(tx("qfd-dificuldade_ajuda")).clicked() {
                q.tecnicas[t].dificuldade = (d + 1) % 6;
            }
        }
        let fundo_baixo = Rect::from_min_max(pos2(x0, y_alvo), pos2(x0 + w_mat, y_dif + H_DIF));
        p.rect_stroke(
            fundo_baixo,
            CornerRadius::same(4),
            linha,
            StrokeKind::Inside,
        );

        // Arrastando um cabeçalho: a linha de inserção e, ao soltar, a ordem nova.
        if let (Some(a), Some(pos)) = (self.arrasto, ui.ctx().pointer_interact_pos()) {
            let grossa = Stroke::new(3.0, COR_APP);
            let (de, vao) = match a {
                Arrasto::Coluna(de) => {
                    let g = (((pos.x - x0) / C).round().max(0.0) as usize).min(t_n);
                    let x = x0 + g as f32 * C;
                    p.line_segment([pos2(x, y_sent), pos2(x, y_fim_mat)], grossa);
                    (de, g)
                }
                Arrasto::Linha(de) => {
                    let g = (((pos.y - y_mat) / R).round().max(0.0) as usize).min(n_n);
                    let y = y_mat + g as f32 * R;
                    p.line_segment([pos2(area.left(), y), pos2(xb + w_av, y)], grossa);
                    (de, g)
                }
            };
            let para = if vao > de { vao - 1 } else { vao };
            if ui.input(|i| i.pointer.any_released()) {
                self.arrasto = None;
                match a {
                    Arrasto::Coluna(_) => {
                        q.mover_tecnica(de, para);
                        if let Some(Sel::Tecnica(s)) = self.sel {
                            self.sel = Some(Sel::Tecnica(nova_posicao(s, de, para)));
                        }
                    }
                    Arrasto::Linha(_) => {
                        q.mover_necessidade(de, para);
                        if let Some(Sel::Necessidade(s)) = self.sel {
                            self.sel = Some(Sel::Necessidade(nova_posicao(s, de, para)));
                        }
                    }
                }
            }
        }
    }

    /// Começa o arrasto de um cabeçalho (o fim e a linha de inserção ficam em [`Self::casa`]).
    fn arrastar(&mut self, ui: &Ui, resp: &egui::Response, a: Arrasto) {
        if resp.drag_started() {
            self.arrasto = Some(a);
        }
        if resp.dragged() || resp.hovered() && self.arrasto.is_none() {
            ui.ctx().set_cursor_icon(if resp.dragged() {
                egui::CursorIcon::Grabbing
            } else {
                egui::CursorIcon::PointingHand
            });
        }
    }

    /// O quadro de edição do que foi escolhido na casa.
    fn editor(&mut self, ui: &mut Ui, q: &mut Qfd, ligados: Option<&Ligados>) {
        let mut tirar = false;
        // Com o requisito ligado aprovado, o texto não muda por aqui.
        let aprovado = |r: Option<utsim_produto_core::Id>| {
            r.and_then(|r| ligados.and_then(|l| l.get(&r)))
                .is_some_and(|(_, a)| *a)
        };
        match self.sel {
            None => {
                ui.label(RichText::new(tx("qfd-dica_editar")).weak());
            }
            Some(sel) => {
                egui::Frame::group(ui.style())
                    .stroke(Stroke::new(1.2, COR_APP))
                    .show(ui, |ui| match sel {
                        Sel::Necessidade(n) if n < q.necessidades.len() => {
                            let nec = &mut q.necessidades[n];
                            ui.strong(tx("qfd-necessidade"));
                            let ligado = nec.requisito;
                            ui.horizontal(|ui| {
                                ui.add_enabled(
                                    !aprovado(ligado),
                                    egui::TextEdit::singleline(&mut nec.texto)
                                        .desired_width(360.0)
                                        .hint_text(tx("qfd-necessidade_dica")),
                                );
                                ui.label(tx("qfd-peso"));
                                ui.add(egui::Slider::new(&mut nec.peso, 1..=5));
                                if utsim_ui_tema::campos::botao_confirmado_com_aviso(
                                    ui,
                                    tx("qfd-tirar"),
                                    tx("qfd-tirar_necessidade_aviso"),
                                    ("necessidade", n),
                                ) {
                                    tirar = true;
                                }
                            });
                            self.ligacao(ui, ligado, ligados);
                        }
                        Sel::Tecnica(t) if t < q.tecnicas.len() => {
                            let tec = &mut q.tecnicas[t];
                            ui.strong(tx("qfd-tecnica"));
                            let ligado = tec.requisito;
                            ui.horizontal(|ui| {
                                ui.add_enabled(
                                    !aprovado(ligado),
                                    egui::TextEdit::singleline(&mut tec.nome)
                                        .desired_width(220.0)
                                        .hint_text(tx("qfd-tecnica_dica")),
                                );
                                ui.label(tx("qfd-unidade"));
                                ui.add_sized(
                                    [60.0, 22.0],
                                    egui::TextEdit::singleline(&mut tec.unidade),
                                );
                                ui.label(tx("qfd-alvo"));
                                ui.add_sized(
                                    [90.0, 22.0],
                                    egui::TextEdit::singleline(&mut tec.alvo),
                                );
                                ui.label(tx("qfd-dificuldade"));
                                ui.add(egui::Slider::new(&mut tec.dificuldade, 0..=5));
                                if utsim_ui_tema::campos::botao_confirmado_com_aviso(
                                    ui,
                                    tx("qfd-tirar"),
                                    tx("qfd-tirar_tecnica_aviso"),
                                    ("tecnica", t),
                                ) {
                                    tirar = true;
                                }
                            });
                            self.ligacao(ui, ligado, ligados);
                        }
                        _ => {}
                    });
            }
        }
        if tirar && let Some(sel) = self.sel {
            match sel {
                Sel::Necessidade(n) => q.remover_necessidade(n),
                Sel::Tecnica(t) => q.remover_tecnica(t),
            }
            self.sel = None;
        }
        // Os concorrentes: renomear e tirar.
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(tx("qfd-concorrentes")).weak());
            let mut tirar_c = None;
            for (k, nome) in q.concorrentes.iter_mut().enumerate() {
                ui.push_id(("conc", k), |ui| {
                    ui.add(
                        egui::TextEdit::singleline(nome)
                            .desired_width(110.0)
                            .text_color(cor_serie(k)),
                    );
                });
                if k > 0
                    && utsim_ui_tema::campos::botao_confirmado_com_aviso(
                        ui,
                        "×",
                        tx("qfd-tirar_concorrente_aviso"),
                        ("concorrente", k),
                    )
                {
                    tirar_c = Some(k);
                }
            }
            if let Some(k) = tirar_c {
                q.remover_concorrente(k);
                self.avaliando = Avaliando::Concorrente(0);
            }
        });
    }
}

/// Onde fica, depois de mover `de` para `para`, quem estava em `s`.
fn nova_posicao(s: usize, de: usize, para: usize) -> usize {
    if s == de {
        para
    } else if de < s && s <= para {
        s - 1
    } else if para <= s && s < de {
        s + 1
    } else {
        s
    }
}

fn nome_tec(q: &Qfd, t: usize) -> String {
    q.tecnicas.get(t).map_or(String::new(), |x| x.nome.clone())
}

/// Uma linha por requisito do cliente que ainda não está na casa.
fn trazer(q: &mut Qfd, clientes: Vec<(utsim_produto_core::Id, String)>) {
    for (id, t) in clientes {
        q.adicionar_necessidade(&t, 3, Some(id));
    }
}

/// Uma casa de exemplo para ver como funciona.
pub fn exemplo(q: &mut Qfd) {
    for (t, p) in [
        (tx("qfd-ex_n1"), 5),
        (tx("qfd-ex_n2"), 4),
        (tx("qfd-ex_n3"), 3),
        (tx("qfd-ex_n4"), 2),
    ] {
        q.adicionar_necessidade(t, p, None);
    }
    for t in [
        tx("qfd-ex_t1"),
        tx("qfd-ex_t2"),
        tx("qfd-ex_t3"),
        tx("qfd-ex_t4"),
    ] {
        q.adicionar_tecnica(t);
    }
    q.tecnicas[0].sentido = Sentido::Diminuir;
    q.tecnicas[1].sentido = Sentido::Aumentar;
    q.tecnicas[3].sentido = Sentido::Diminuir;
    q.tecnicas[0].alvo = "≤ 12".into();
    q.tecnicas[0].dificuldade = 4;
    q.tecnicas[1].dificuldade = 2;
    q.tecnicas[2].dificuldade = 3;
    q.tecnicas[3].dificuldade = 1;
    q.relacao = vec![
        vec![9, 3, 0, 1],
        vec![1, 9, 3, 0],
        vec![0, 3, 9, 0],
        vec![3, 0, 1, 9],
    ];
    // Massa × rigidez: −; rigidez × conforto: ++; massa × custo: +.
    for _ in 0..3 {
        q.ciclar_correlacao(0, 1);
    }
    q.ciclar_correlacao(1, 2);
    q.ciclar_correlacao(0, 3);
    q.ciclar_correlacao(0, 3);
    if q.concorrentes.is_empty() {
        q.adicionar_concorrente(tx("qfd-nosso_produto"));
    }
    q.adicionar_concorrente(tx("qfd-ex_concorrente"));
    for (n, (a, b, m)) in [(3, 4, 5), (4, 3, 4), (2, 4, 4), (3, 3, 3)]
        .into_iter()
        .enumerate()
    {
        let mut av = vec![0; q.concorrentes.len()];
        av[0] = a;
        av[q.concorrentes.len() - 1] = b;
        q.necessidades[n].avaliacoes = av;
        q.necessidades[n].meta = m;
    }
}

/// Os conflitos do telhado num cartão âmbar, um por par. Devolve o par sob o ponteiro.
fn alertas(ui: &mut Ui, q: &Qfd) -> Option<(usize, usize)> {
    let mut foco = None;
    for (a, b) in q.conflitos() {
        let r = egui::Frame::new()
            .fill(Color32::from_rgba_unmultiplied(250, 204, 89, 22))
            .stroke(Stroke::new(1.2, AMARELO))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                    crate::visual::aviso(ui.painter(), r.center(), 16.0);
                    ui.label(fx(
                        "qfd-conflito",
                        &[("a", sx(nome_tec(q, a))), ("b", sx(nome_tec(q, b)))],
                    ));
                });
            });
        if r.response.hovered() {
            foco = Some((a, b));
        }
        ui.add_space(4.0);
    }
    foco
}

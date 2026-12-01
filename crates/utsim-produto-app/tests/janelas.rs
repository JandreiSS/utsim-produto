//! As janelas que o app abre por cima da tela aparecem inteiras desde o primeiro quadro em
//! que são vistas: nada fica fora da janela enquanto ela "assenta".

use eframe::egui::{self, Pos2, RawInput, Rect, Shape, Vec2};
use utsim_idiomas::Idioma;
use utsim_produto_app::App;
use utsim_produto_app::texto::tx;
use utsim_produto_core::Ferramenta;

fn acha(s: &Shape, texto: &str, saida: &mut Vec<Rect>) {
    match s {
        Shape::Text(t) if t.galley.text() == texto => {
            saida.push(t.galley.rect.translate(t.pos.to_vec2()))
        }
        Shape::Vec(v) => v.iter().for_each(|s| acha(s, texto, saida)),
        _ => {}
    }
}

/// Desenha um quadro e devolve, para cada vez que `texto` foi escrito, o retângulo dele e o
/// recorte dentro do qual ele aparece.
fn quadro(app: &mut App, ctx: &egui::Context, texto: &str) -> Vec<(Rect, Rect)> {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 900.0))),
        ..RawInput::default()
    };
    let mut saida = ctx.run_ui(entrada, |ui| app.draw(ui));
    saida.textures_delta.clear();
    let mut v = Vec::new();
    for f in &saida.shapes {
        let mut achados = Vec::new();
        acha(&f.shape, texto, &mut achados);
        v.extend(achados.into_iter().map(|r| (r, f.clip_rect)));
    }
    v
}

/// O "Procurar…" da janela Salvar parecia cortado: a janela crescia aos poucos e, nos
/// primeiros quadros, o botão ficava para fora dela.
#[test]
fn o_salvar_abre_com_o_procurar_inteiro() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    utsim_ui_tema::install(&ctx);
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
        // O Salvar de um projeto e o de um estudo (os rótulos têm larguras diferentes).
        for estudo in [false, true] {
            if estudo {
                app.novo_estudo(Ferramenta::Roteiros, false);
            } else {
                app.novo_em_branco();
            }
            for _ in 0..3 {
                quadro(&mut app, &ctx, "");
            }
            app.salvar();
            assert!(app.novo.is_some());
            let mut vistos = 0;
            for k in 0..8 {
                for (texto, recorte) in quadro(&mut app, &ctx, tx("ab-procurar")) {
                    vistos += 1;
                    assert!(
                        recorte.left() <= texto.left() && texto.right() <= recorte.right(),
                        "{i:?}, estudo {estudo}, quadro {k}: o botão em {:.0}..{:.0} sai da \
                         janela ({:.0}..{:.0})",
                        texto.left(),
                        texto.right(),
                        recorte.left(),
                        recorte.right()
                    );
                }
            }
            assert!(vistos >= 6, "{i:?}: o botão apareceu {vistos} vezes");
            app.novo = None;
        }
    }
    utsim_idiomas::definir_nesta_thread(None);
}

/// A janela "Levar para um projeto" também abre inteira.
#[test]
fn o_levar_abre_com_os_dois_caminhos_inteiros() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    utsim_ui_tema::install(&ctx);
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
        app.novo_estudo(Ferramenta::Qfd, true);
        for _ in 0..3 {
            quadro(&mut app, &ctx, "");
        }
        app.levar = true;
        for chave in ["lev-virar", "lev-juntar"] {
            let mut vistos = 0;
            for k in 0..6 {
                for (texto, recorte) in quadro(&mut app, &ctx, tx(chave)) {
                    vistos += 1;
                    assert!(
                        recorte.left() <= texto.left() && texto.right() <= recorte.right(),
                        "{i:?} {chave}, quadro {k}"
                    );
                }
            }
            assert!(vistos >= 4, "{i:?} {chave}: {vistos}");
        }
    }
    utsim_idiomas::definir_nesta_thread(None);
}

/// A janela do nome de um estudo novo abre inteira, com o Começar e o Cancelar dentro dela.
#[test]
fn o_nome_do_estudo_abre_inteiro() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    utsim_ui_tema::install(&ctx);
    for i in Idioma::TODOS {
        utsim_idiomas::definir_nesta_thread(Some(i));
        let mut app = App::new(Some(dir.path().join("cfg").join("produto.json")));
        for _ in 0..3 {
            quadro(&mut app, &ctx, "");
        }
        app.perguntar_nome_do_estudo(Ferramenta::Simulacao, true);
        for chave in ["ini-comecar", "req-cancelar"] {
            let mut vistos = 0;
            for k in 0..6 {
                for (texto, recorte) in quadro(&mut app, &ctx, tx(chave)) {
                    vistos += 1;
                    assert!(
                        recorte.left() <= texto.left() && texto.right() <= recorte.right(),
                        "{i:?} {chave}, quadro {k}"
                    );
                }
            }
            assert!(vistos >= 4, "{i:?} {chave}: {vistos}");
        }
    }
    utsim_idiomas::definir_nesta_thread(None);
}

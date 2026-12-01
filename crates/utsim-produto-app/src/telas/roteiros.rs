//! Os roteiros (operações por item) e as características críticas.

use eframe::egui::{self, Color32, RichText, Ui};
use utsim_core::Dist;
use utsim_produto_core::roteiros::Problema;
use utsim_produto_core::{Classe, Id, Paralela, Projeto};

use crate::texto::{fx, sx, tx};
use crate::widgets::{self, distribuicao, escolha, titulo};

#[derive(Default)]
pub struct Estado {
    pub item: Option<Id>,
    /// As características esperando a resposta da Qualidade (o app põe antes de desenhar).
    pub aguardando: Vec<Id>,
    /// O pedido de abrir a Qualidade: a característica e o nó (o app tira e pede).
    pub pedir: Option<(Id, String)>,
    /// A operação com a exclusão pedida, à espera da confirmação.
    confirmar_excluir: Option<Id>,
    /// A tela pede para ir a outra (dar nome aos itens na estrutura).
    pub ir_para: Option<crate::app::Tela>,
}

impl Estado {
    pub fn roteiros(&mut self, ui: &mut Ui, p: &mut Projeto) {
        titulo(ui, tx("rot-titulo"), tx("rot-explicacao"));
        if p.itens.is_empty() {
            // Um roteiro é de um item: o primeiro nasce aqui mesmo, para não mandar a
            // pessoa a outra tela antes de começar.
            match crate::visual::estado_vazio(
                ui,
                utsim_ui_tema::abertura::Simbolo::Novo,
                tx("rot-sem_itens_titulo"),
                tx("rot-sem_itens"),
                &[tx("rot-criar_item"), tx("app-ver_exemplo")],
            ) {
                Some(0) => {
                    let id = p.novo_item(
                        tx("est-novo_produto"),
                        utsim_produto_core::TipoItem::Produto,
                    );
                    self.item = Some(id);
                    self.nova_operacao(p, id);
                }
                Some(1) => crate::exemplo::da_ferramenta(p),
                _ => {}
            }
            return;
        }
        if self.item.is_none_or(|i| p.item(i).is_none()) {
            self.item = p.itens.first().map(|i| i.id);
        }
        let item = self.item.expect("há itens");
        ui.horizontal(|ui| {
            ui.label(tx("rot-item"));
            egui::ComboBox::from_id_salt("rot_item")
                .selected_text(p.nome_item(item))
                .width(260.0)
                .show_ui(ui, |ui| {
                    for it in &p.itens {
                        let n = p.roteiro(it.id).len();
                        ui.selectable_value(
                            &mut self.item,
                            Some(it.id),
                            format!("{}  ({n})", p.nome_item(it.id)),
                        );
                    }
                });
            if ui.button(widgets::mais(tx("rot-nova_operacao"))).clicked() {
                self.nova_operacao(p, item);
            }
            // O nome do item muda aqui também: num estudo de roteiros, é o caminho curto.
            if let Some(it) = p.item_mut(item) {
                ui.add_space(8.0);
                ui.label(RichText::new(tx("rot-nome_item")).weak());
                ui.add_sized([180.0, 22.0], egui::TextEdit::singleline(&mut it.nome));
            }
            if ui
                .button(tx("rot-itens"))
                .on_hover_text(tx("rot-itens_ajuda"))
                .clicked()
            {
                self.ir_para = Some(crate::app::Tela::Estrutura);
            }
        });
        ui.add_space(6.0);
        let variantes: Vec<(Id, String)> =
            p.variantes.iter().map(|v| (v.id, v.nome.clone())).collect();
        // Para onde o retrabalho de cada operação pode voltar: as operações que vêm antes
        // dela no caminho de algum fluxo (do mesmo item ou de um componente).
        let mut anteriores: std::collections::HashMap<Id, Vec<(Id, String)>> = Default::default();
        for f in p.fluxos() {
            for (k, op) in f.operacoes.iter().enumerate() {
                let lista = anteriores.entry(op.id).or_default();
                for antes in &f.operacoes[..k] {
                    if !lista.iter().any(|(id, _)| *id == antes.id) {
                        lista.push((
                            antes.id,
                            format!(
                                "{} · {} {}",
                                p.nome_item(antes.item),
                                antes.sequencia,
                                antes.nome
                            ),
                        ));
                    }
                }
            }
        }
        let mut ids: Vec<(u32, Id)> = p
            .operacoes
            .iter()
            .filter(|o| o.item == item)
            .map(|o| (o.sequencia, o.id))
            .collect();
        ids.sort();
        if ids.is_empty() {
            if crate::visual::estado_vazio(
                ui,
                utsim_ui_tema::abertura::Simbolo::Continuar,
                tx("rot-vazio_titulo"),
                tx("rot-vazio"),
                &[tx("rot-nova_operacao")],
            ) == Some(0)
            {
                self.nova_operacao(p, item);
            }
            return;
        }
        let mut remover = None;
        for (_, id) in ids {
            let Some(o) = p.operacoes.iter_mut().find(|o| o.id == id) else {
                continue;
            };
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.push_id(("op", id), |ui| {
                    ui.set_width(640.0);
                    // O título da operação e, à direita, o Excluir, como nas outras telas.
                    ui.horizontal(|ui| {
                        ui.strong(format!("{} · {}", o.sequencia, o.nome));
                        if widgets::excluir(
                            ui,
                            &mut self.confirmar_excluir,
                            id,
                            tx("rot-excluir"),
                            tx("rot-confirmar_excluir"),
                        ) {
                            remover = Some(id);
                        }
                    });
                    egui::Grid::new("op")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            widgets::rotulo(ui, tx("rot-sequencia"), tx("rot-sequencia_ajuda"));
                            ui.horizontal(|ui| {
                                ui.add(crate::widgets::arrasto(&mut o.sequencia).range(0..=99_999));
                                ui.label(tx("rot-nome"));
                                ui.add_sized(
                                    [220.0, 22.0],
                                    egui::TextEdit::singleline(&mut o.nome),
                                );
                            });
                            ui.end_row();
                            widgets::rotulo(ui, tx("rot-recurso"), tx("rot-recurso_ajuda"));
                            ui.horizontal(|ui| {
                                ui.add_sized(
                                    [180.0, 22.0],
                                    egui::TextEdit::singleline(&mut o.recurso)
                                        .hint_text(tx("rot-recurso_dica")),
                                );
                                widgets::rotulo(
                                    ui,
                                    tx("rot-capacidade"),
                                    tx("rot-capacidade_ajuda"),
                                );
                                ui.add(crate::widgets::arrasto(&mut o.capacidade).range(1..=1000));
                            });
                            ui.end_row();
                            widgets::rotulo(ui, tx("rot-tempo"), tx("rot-tempo_ajuda"));
                            distribuicao(ui, "tempo", &mut o.tempo);
                            ui.end_row();
                            widgets::rotulo(ui, tx("rot-setup"), tx("rot-setup_ajuda"));
                            ui.horizontal(|ui| {
                                let mut tem = o.setup.is_some();
                                if ui.checkbox(&mut tem, "").changed() {
                                    o.setup = tem.then_some(Dist::Const(0.0));
                                }
                                if let Some(s) = &mut o.setup {
                                    distribuicao(ui, "setup", s);
                                }
                            });
                            ui.end_row();
                        });
                    // A linha não serial: outros postos para a mesma operação, e o que
                    // volta ou sai depois dela. Fica recolhido enquanto ninguém usa.
                    let usado = !o.paralelas.is_empty() || o.retrabalho > 0.0 || o.refugo > 0.0;
                    egui::CollapsingHeader::new(tx("rot-rede"))
                        .id_salt(("rede", usado))
                        .default_open(usado)
                        .show(ui, |ui| {
                            ui.label(RichText::new(tx("rot-paralelas_ajuda")).small().weak());
                            let mut tirar = None;
                            for (k, par) in o.paralelas.iter_mut().enumerate() {
                                ui.push_id(("par", k), |ui| {
                                    ui.horizontal(|ui| {
                                        ui.add_sized(
                                            [150.0, 22.0],
                                            egui::TextEdit::singleline(&mut par.recurso)
                                                .hint_text(tx("rot-recurso_dica")),
                                        );
                                        ui.label(RichText::new(tx("rot-capacidade")).weak());
                                        ui.add(
                                            crate::widgets::arrasto(&mut par.capacidade)
                                                .range(1..=1000),
                                        );
                                        distribuicao(ui, "tempo_par", &mut par.tempo);
                                        if ui.small_button("×").clicked() {
                                            tirar = Some(k);
                                        }
                                    });
                                });
                            }
                            if let Some(k) = tirar {
                                o.paralelas.remove(k);
                            }
                            if ui.button(widgets::mais(tx("rot-nova_paralela"))).clicked() {
                                o.paralelas.push(Paralela {
                                    recurso: String::new(),
                                    capacidade: 1,
                                    tempo: o.tempo.clone(),
                                });
                            }
                            ui.add_space(4.0);
                            // As frações são guardadas de 0 a 1 e mostradas em porcentagem.
                            let porcento = |ui: &mut Ui, x: &mut f64| {
                                let mut pct = (*x * 100.0 * 10.0).round() / 10.0;
                                ui.add(
                                    crate::widgets::arrasto(&mut pct)
                                        .range(0.0..=95.0)
                                        .speed(0.5)
                                        .suffix(" %"),
                                );
                                *x = pct / 100.0;
                            };
                            ui.horizontal(|ui| {
                                widgets::rotulo(
                                    ui,
                                    tx("rot-retrabalho"),
                                    tx("rot-retrabalho_ajuda"),
                                );
                                porcento(ui, &mut o.retrabalho);
                                if o.retrabalho > 0.0 {
                                    ui.label(RichText::new(tx("rot-volta_para")).weak());
                                    let lista = anteriores.get(&id).cloned().unwrap_or_default();
                                    let atual = o
                                        .volta_para
                                        .and_then(|v| lista.iter().find(|(i, _)| *i == v))
                                        .map_or(tx("rot-volta_esta").to_string(), |(_, n)| {
                                            n.clone()
                                        });
                                    egui::ComboBox::from_id_salt("volta")
                                        .selected_text(atual)
                                        .width(220.0)
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                &mut o.volta_para,
                                                None,
                                                tx("rot-volta_esta"),
                                            );
                                            for (i, n) in &lista {
                                                ui.selectable_value(&mut o.volta_para, Some(*i), n);
                                            }
                                        });
                                }
                            });
                            ui.horizontal(|ui| {
                                widgets::rotulo(ui, tx("rot-refugo"), tx("rot-refugo_ajuda"));
                                porcento(ui, &mut o.refugo);
                            });
                        });
                    if !variantes.is_empty() {
                        egui::CollapsingHeader::new(tx("rot-tempos_variante"))
                            .id_salt("tv")
                            .show(ui, |ui| {
                                for (v, nome) in &variantes {
                                    ui.horizontal(|ui| {
                                        let pos =
                                            o.tempos_variante.iter().position(|(x, _)| x == v);
                                        let mut proprio = pos.is_some();
                                        if ui.checkbox(&mut proprio, nome).changed() {
                                            if proprio {
                                                o.tempos_variante.push((*v, o.tempo.clone()));
                                            } else if let Some(k) = pos {
                                                o.tempos_variante.remove(k);
                                            }
                                        }
                                        if let Some((_, d)) =
                                            o.tempos_variante.iter_mut().find(|(x, _)| x == v)
                                        {
                                            distribuicao(ui, ("tvd", *v), d);
                                        }
                                    });
                                }
                            });
                    }
                });
            });
            ui.add_space(4.0);
        }
        if let Some(id) = remover {
            p.remover_operacao(id);
        }
    }

    /// Uma operação nova no fim do roteiro do item, de 10 em 10.
    fn nova_operacao(&mut self, p: &mut Projeto, item: Id) {
        let n = p.roteiro(item).len() + 1;
        p.nova_operacao(
            item,
            &fx("rot-operacao_n", &[("n", (n as i64).into())]),
            "",
            Dist::Const(1.0),
        );
    }

    /// Uma característica nova, com um nome que ainda não existe.
    fn nova_caracteristica(p: &mut Projeto) {
        let mut n = p.caracteristicas.len() + 1;
        let nome = loop {
            let nome = fx("car-nome_padrao", &[("n", (n as i64).into())]);
            if !p.caracteristicas.iter().any(|c| c.nome == nome) {
                break nome;
            }
            n += 1;
        };
        p.nova_caracteristica(&nome, 0.0, None, None);
    }

    pub fn caracteristicas(&mut self, ui: &mut Ui, p: &mut Projeto) -> super::Msg {
        let msg = None;
        titulo(ui, tx("car-titulo"), tx("car-explicacao"));
        if p.caracteristicas.is_empty() {
            // Com roteiros, o exemplo não cabe (ele traria outros itens): só a primeira.
            let mut botoes = vec![tx("car-nova")];
            if p.itens.is_empty() {
                botoes.push(tx("app-ver_exemplo"));
            }
            match crate::visual::estado_vazio(
                ui,
                utsim_ui_tema::abertura::Simbolo::Planilha,
                tx("car-vazio_titulo"),
                tx("car-vazio"),
                &botoes,
            ) {
                Some(0) => Self::nova_caracteristica(p),
                Some(_) => crate::exemplo::da_ferramenta(p),
                None => {}
            }
            return None;
        }
        if ui.button(widgets::mais(tx("car-nova"))).clicked() {
            Self::nova_caracteristica(p);
        }
        ui.add_space(6.0);
        // O modelo onde abrir os nós na Qualidade (o último gerado ou atualizado).
        let modelo = p
            .modelo
            .clone()
            .map(std::path::PathBuf::from)
            .filter(|m| m.is_file());
        let recursos: Vec<(Id, String)> = p
            .operacoes
            .iter()
            .map(|o| (o.id, o.recurso.trim().to_string()))
            .collect();
        let mut abrir: Option<(Id, String)> = None;
        let itens: Vec<(Id, String)> = p.itens.iter().map(|i| (i.id, p.nome_item(i.id))).collect();
        // (id, nome completo para a lista, nome curto para a caixa fechada: o item já está
        // na coluna ao lado).
        let ops: Vec<(Id, String, String)> = p
            .operacoes
            .iter()
            .map(|o| {
                (
                    o.id,
                    format!("{} · {} {}", p.nome_item(o.item), o.sequencia, o.nome),
                    format!("{} {}", o.sequencia, o.nome),
                )
            })
            .collect();
        let mut tirar = None;
        // O requisito de onde cada característica veio (a especificação que a criou): a
        // coluna só aparece quando há alguma ligada.
        let origens: std::collections::HashMap<Id, (String, String)> = p
            .caracteristicas
            .iter()
            .filter_map(|c| {
                p.origem_da_caracteristica(c.id)
                    .map(|(r, _)| (c.id, (r.codigo.clone(), r.titulo.clone())))
            })
            .collect();
        let com_origem = !origens.is_empty();
        egui::Grid::new(("caracteristicas", com_origem))
            .striped(true)
            .num_columns(if com_origem { 13 } else { 12 })
            .spacing([8.0, 4.0])
            .show(ui, |ui| {
                for h in [
                    "car-requisito",
                    "car-nome",
                    "car-nominal",
                    "car-lie",
                    "car-lse",
                    "car-unidade",
                    "car-classe",
                    "car-item",
                    "car-operacao",
                    "car-desvio",
                    "car-cpk",
                    "",
                    "",
                ] {
                    if h == "car-requisito" && !com_origem {
                        continue;
                    }
                    let r = ui.label(RichText::new(if h.is_empty() { "" } else { tx(h) }).weak());
                    // Cada coluna diz o que é ao passar o ponteiro.
                    let ajuda = match h {
                        "car-requisito" => "car-requisito_ajuda",
                        "car-nominal" => "car-nominal_ajuda",
                        "car-lie" => "car-lie_ajuda",
                        "car-lse" => "car-lse_ajuda",
                        "car-classe" => "car-classe_ajuda",
                        "car-operacao" => "car-operacao_ajuda",
                        "car-desvio" => "car-desvio_ajuda",
                        "car-cpk" => "car-cpk_coluna_ajuda",
                        _ => "",
                    };
                    if !ajuda.is_empty() {
                        r.on_hover_text(tx(ajuda));
                    }
                }
                ui.end_row();
                for (k, c) in p.caracteristicas.iter_mut().enumerate() {
                    if com_origem {
                        match origens.get(&c.id) {
                            Some((codigo, titulo)) => {
                                ui.label(RichText::new(codigo).monospace().weak())
                                    .on_hover_text(titulo);
                            }
                            None => {
                                ui.label(RichText::new("—").weak());
                            }
                        }
                    }
                    ui.push_id(("cn", c.id), |ui| {
                        ui.add_sized([130.0, 22.0], egui::TextEdit::singleline(&mut c.nome))
                    });
                    ui.add(crate::widgets::arrasto(&mut c.nominal).speed(0.01));
                    widgets::numero_opcional(ui, ("cl", c.id), &mut c.lie, 70.0);
                    widgets::numero_opcional(ui, ("cu", c.id), &mut c.lse, 70.0);
                    ui.push_id(("cun", c.id), |ui| {
                        ui.add_sized([50.0, 22.0], egui::TextEdit::singleline(&mut c.unidade))
                    });
                    escolha(
                        ui,
                        ("ccl", c.id),
                        &mut c.classe,
                        &Classe::TODAS,
                        widgets::nome_classe,
                    );
                    let atual = c
                        .item
                        .and_then(|i| itens.iter().find(|(x, _)| *x == i))
                        .map_or("—".to_string(), |(_, n)| n.clone());
                    egui::ComboBox::from_id_salt(("ci", c.id))
                        .selected_text(atual)
                        .width(130.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut c.item, None, "—");
                            for (i, n) in &itens {
                                ui.selectable_value(&mut c.item, Some(*i), n);
                            }
                        });
                    let atual = c
                        .operacao
                        .and_then(|i| ops.iter().find(|(x, _, _)| *x == i))
                        .map_or("—".to_string(), |(_, _, curto)| curto.clone());
                    egui::ComboBox::from_id_salt(("co", c.id))
                        .selected_text(atual)
                        .width(170.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut c.operacao, None, "—");
                            for (i, n, _) in &ops {
                                ui.selectable_value(&mut c.operacao, Some(*i), n);
                            }
                        });
                    ui.add(
                        crate::widgets::arrasto(&mut c.desvio)
                            .speed(0.001)
                            .range(0.0..=f64::MAX),
                    )
                    .on_hover_text(tx("car-desvio_ajuda"));
                    cpk(ui, c, self.aguardando.contains(&c.id));
                    // Abrir o nó da operação na Qualidade.
                    let recurso = c
                        .operacao
                        .and_then(|o| recursos.iter().find(|(x, _)| *x == o))
                        .map(|(_, r)| r.clone())
                        .filter(|r| !r.is_empty());
                    let pode = recurso.is_some() && modelo.is_some();
                    let dica = if recurso.is_none() {
                        tx("int-qualidade_sem_operacao")
                    } else if modelo.is_none() {
                        tx("int-qualidade_sem_modelo")
                    } else {
                        tx("int-qualidade_ajuda")
                    };
                    let r = ui.add_enabled(pode, egui::Button::new(tx("int-qualidade")).small());
                    let r = if pode {
                        r.on_hover_text(dica)
                    } else {
                        r.on_disabled_hover_text(dica)
                    };
                    if r.clicked() {
                        abrir = recurso.map(|r| (c.id, r));
                    }
                    if utsim_ui_tema::campos::botao_confirmado_com_aviso(
                        ui,
                        "×",
                        tx("rot-tirar_caracteristica_aviso"),
                        ("caracteristica", c.id),
                    ) {
                        tirar = Some(k);
                    }
                    ui.end_row();
                }
            });
        if let Some(k) = tirar
            && let Some(id) = p.caracteristicas.get(k).map(|c| c.id)
        {
            p.remover_caracteristica(id);
        }
        if modelo.is_some() && abrir.is_some() {
            self.pedir = abrir;
        }
        for c in &p.caracteristicas {
            for prob in c.problemas() {
                let prob = tx(match prob {
                    Problema::SemNome => "car-prob_sem_nome",
                    Problema::LimitesInvertidos => "car-prob_limites",
                    Problema::NominalFora => "car-prob_nominal",
                });
                ui.colored_label(
                    Color32::from_rgb(250, 204, 89),
                    fx(
                        "car-problema",
                        &[
                            ("nome", sx(c.nome.clone())),
                            ("problema", sx(prob.to_string())),
                        ],
                    ),
                );
            }
        }
        msg
    }
}

/// A célula do Cpk: o do último estudo que voltou da Qualidade, na cor do nível (verde de
/// 1,33 para cima, amarelo de 1,00 a 1,33, vermelho abaixo), com o histórico ao passar o
/// ponteiro; ou "aguardando" enquanto a Qualidade está aberta.
fn cpk(ui: &mut Ui, c: &utsim_produto_core::Caracteristica, aguardando: bool) {
    use utsim_produto_core::roteiros::NivelCpk;
    let dec = |x: Option<f64>| {
        x.map_or("—".to_string(), |x| {
            utsim_idiomas::marca_decimal(&format!("{x:.2}"))
        })
    };
    if aguardando {
        ui.label(RichText::new(tx("car-cpk_aguardando")).weak().italics())
            .on_hover_text(tx("car-cpk_aguardando_ajuda"));
        return;
    }
    let Some(e) = c.ultimo_estudo() else {
        ui.label(RichText::new("—").weak())
            .on_hover_text(tx("car-cpk_ajuda"));
        return;
    };
    let cor = match e.nivel() {
        Some(NivelCpk::Capaz) => crate::visual::VERDE,
        Some(NivelCpk::Justo) => crate::visual::AMARELO,
        Some(NivelCpk::Incapaz) => crate::visual::VERMELHO,
        None => Color32::GRAY,
    };
    let r = ui
        .scope(|ui| crate::visual::pilula(ui, &format!("Cpk {}", dec(e.cpk)), cor))
        .response;
    let mut linhas = vec![tx("car-cpk_historico").to_string()];
    for e in c.capacidade.iter().rev().take(8) {
        linhas.push(format!(
            "{} · Cp {} · Cpk {} · Pp {} · Ppk {}{}",
            e.data,
            dec(e.cp),
            dec(e.cpk),
            dec(e.pp),
            dec(e.ppk),
            e.n.map_or(String::new(), |n| format!(" · n {n}")),
        ));
    }
    r.on_hover_text(linhas.join("\n"));
}

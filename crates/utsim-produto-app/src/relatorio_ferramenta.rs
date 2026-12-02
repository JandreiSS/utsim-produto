//! O relatório de cada ferramenta, em HTML e PDF, com o gerador da família
//! (`utsim_ferramentas::relatorios`): os requisitos com a rastreabilidade, a casa da
//! qualidade, as fases, a estrutura com a explosão, os roteiros com as características e a
//! linha com o resultado da simulação. Os textos saem na língua de agora.
//!
//! ```text
//! <pasta>/relatorios/<ferramenta>-<AAAAMMDD-HHMMSS>.html   (e .pdf)
//! ```

use std::path::{Path, PathBuf};

use utsim_core::Dist;
use utsim_ferramentas::relatorios::{Block, Cover, Document, Kpi, Tone, html, pdf};
use utsim_produto_core::qfd::Sentido;
use utsim_produto_core::{Ferramenta, Id, Projeto, TipoItem};

use crate::app::Tela;
use crate::texto::{fx, sx, tx};
use crate::widgets;
use crate::{COR, ICONE, TITULO};

/// A ferramenta cujo relatório a tela pede (`None`: a tela não tem relatório próprio).
pub fn da_tela(t: Tela) -> Option<Ferramenta> {
    Some(match t {
        Tela::Requisitos | Tela::Rastreabilidade | Tela::Mudancas => Ferramenta::Requisitos,
        Tela::Qfd => Ferramenta::Qfd,
        Tela::Fases => Ferramenta::Fases,
        Tela::Estrutura | Tela::Variantes => Ferramenta::Estrutura,
        Tela::Roteiros | Tela::Caracteristicas => Ferramenta::Roteiros,
        Tela::Simulacao => Ferramenta::Simulacao,
        Tela::Fmea => Ferramenta::Fmea,
        Tela::Inicio | Tela::Visao | Tela::Diario => return None,
    })
}

/// O nome do arquivo de cada relatório (sem acento, igual em todas as línguas).
fn prefixo(f: Ferramenta) -> &'static str {
    match f {
        Ferramenta::Requisitos => "requisitos",
        Ferramenta::Qfd => "casa-da-qualidade",
        Ferramenta::Fases => "fases",
        Ferramenta::Estrutura => "estrutura",
        Ferramenta::Roteiros => "roteiros",
        Ferramenta::Simulacao => "simulacao",
        Ferramenta::Fmea => "fmea",
    }
}

/// Um número com a marca decimal da língua, sem zeros à direita.
fn n(x: f64) -> String {
    let t = format!("{x:.4}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    utsim_idiomas::marca_decimal(if t.is_empty() || t == "-" { "0" } else { t })
}

fn n0(x: f64) -> String {
    format!("{x:.0}")
}

fn n1(x: f64) -> String {
    utsim_idiomas::marca_decimal(&format!("{x:.1}"))
}

fn pct(x: f64) -> String {
    format!("{} %", utsim_idiomas::marca_decimal(&format!("{x:.0}")))
}

/// Os limites de uma especificação ou característica, por extenso.
fn limites(lie: Option<f64>, lse: Option<f64>, unidade: &str) -> String {
    let t = match (lie, lse) {
        (Some(a), Some(b)) => format!("{} – {}", n(a), n(b)),
        (Some(a), None) => format!("≥ {}", n(a)),
        (None, Some(b)) => format!("≤ {}", n(b)),
        (None, None) => return "—".into(),
    };
    format!("{t} {unidade}").trim().to_string()
}

/// Uma distribuição de tempo por extenso: "Triangular (1,5; 2; 3)".
pub fn texto_dist(d: &Dist) -> String {
    let com = |nome: &str, v: &[f64]| {
        format!(
            "{nome} ({})",
            v.iter().map(|x| n(*x)).collect::<Vec<_>>().join("; ")
        )
    };
    match d {
        Dist::Const(x) => n(*x),
        Dist::Uniform { min, max } => com(tx("dist-uniforme"), &[*min, *max]),
        Dist::Triangular { min, mode, max } => com(tx("dist-triangular"), &[*min, *mode, *max]),
        Dist::Normal { mean, sd } => com(tx("dist-normal"), &[*mean, *sd]),
        Dist::Exp { mean } => com(tx("dist-exponencial"), &[*mean]),
        Dist::LogNormal { mean, sd } => com(tx("dist-lognormal"), &[*mean, *sd]),
        outra => com(tx("dist-outra"), &[outra.mean()]),
    }
}

/// O relatório da ferramenta, com a capa.
pub fn documento(p: &Projeto, f: Ferramenta, autor: &str, data: &str) -> Document {
    let titulo = crate::ferramentas::nome(f);
    let nome = if p.nome.trim().is_empty() {
        utsim_ui_tema::texto::tx("documento-sem_nome").to_string()
    } else {
        p.nome.clone()
    };
    let mut doc = Document::new(titulo, &nome);
    doc.app = TITULO.into();
    doc.cover = Some(Cover {
        app: TITULO.into(),
        title: titulo.into(),
        subtitle: nome,
        author: autor.into(),
        date: data.into(),
        source: if p.revisao > 0 {
            fx("rel-revisao", &[("n", (p.revisao as i64).into())])
        } else {
            String::new()
        },
        colour: COR.into(),
        icon_png: ICONE.to_vec(),
    });
    match f {
        Ferramenta::Requisitos => requisitos(&mut doc, p),
        Ferramenta::Qfd => casa(&mut doc, p),
        Ferramenta::Fases => fases(&mut doc, p),
        Ferramenta::Estrutura => estrutura(&mut doc, p),
        Ferramenta::Roteiros => roteiros(&mut doc, p),
        Ferramenta::Simulacao => simulacao(&mut doc, p),
        Ferramenta::Fmea => fmea(&mut doc, p),
    }
    doc
}

/// A FMEA: o retrato e, para cada tipo, as linhas na ordem de agir, com o antes e o depois.
fn fmea(doc: &mut Document, p: &Projeto) {
    use crate::telas::fmea::{nome_ap, nome_tipo};
    use utsim_produto_core::fmea::TipoFmea;
    if p.fmea.is_empty() {
        doc.para(tx("rel-nenhuma"));
        return;
    }
    let r = p.resumo_fmea(None);
    doc.kpis(vec![
        Kpi {
            label: tx("fmea-linhas").into(),
            value: r.linhas.to_string(),
            note: format!("{} / {}", r.avaliadas, r.linhas),
        },
        Kpi {
            label: tx("fmea-ap_alta").into(),
            value: r.alta.to_string(),
            note: String::new(),
        },
        Kpi {
            label: tx("fmea-ap_media").into(),
            value: r.media.to_string(),
            note: String::new(),
        },
        Kpi {
            label: tx("fmea-ap_baixa").into(),
            value: r.baixa.to_string(),
            note: String::new(),
        },
    ]);
    if r.sem_acao > 0 {
        doc.callout(
            Tone::Warn,
            tx("fmea-ap_alta"),
            &fx("fmea-sem_acao", &[("n", (r.sem_acao as i64).into())]),
        );
    }
    if r.criticas_sem_controle > 0 {
        doc.callout(
            Tone::Warn,
            tx("fmea-caracteristica"),
            &fx(
                "fmea-criticas_sem_controle",
                &[("n", (r.criticas_sem_controle as i64).into())],
            ),
        );
    }
    let nota = |x: Option<u8>| x.map_or("—".to_string(), |x| x.to_string());
    for tipo in TipoFmea::TODOS {
        let ordem = p.fmea_ordenada(tipo);
        if ordem.is_empty() {
            continue;
        }
        doc.heading(nome_tipo(tipo));
        let linhas: Vec<Vec<String>> = ordem
            .iter()
            .filter_map(|id| p.linha_fmea(*id))
            .map(|l| {
                vec![
                    l.funcao.clone(),
                    l.modo.clone(),
                    l.efeito.clone(),
                    nota(l.s),
                    l.causa.clone(),
                    nota(l.o),
                    [l.prevencao.trim(), l.deteccao.trim()]
                        .into_iter()
                        .filter(|t| !t.is_empty())
                        .collect::<Vec<_>>()
                        .join("; "),
                    nota(l.d),
                    l.npr().map_or("—".to_string(), |n| n.to_string()),
                    l.ap().map_or("—".to_string(), |a| nome_ap(a).0.to_string()),
                ]
            })
            .collect();
        doc.table(
            nome_tipo(tipo),
            &[
                tx(match tipo {
                    TipoFmea::Projeto => "fmea-funcao",
                    TipoFmea::Processo => "fmea-etapa",
                }),
                tx("fmea-modo"),
                tx("fmea-efeito"),
                "S",
                tx("fmea-causa"),
                "O",
                tx("fmea-controles"),
                "D",
                tx("fmea-npr"),
                tx("fmea-ap"),
            ],
            linhas,
            &[1.6, 1.8, 1.8, 0.35, 1.8, 0.35, 1.8, 0.35, 0.55, 0.8],
        );
        // As ações, só das linhas que têm alguma coisa escrita ou revista.
        let acoes: Vec<Vec<String>> = ordem
            .iter()
            .filter_map(|id| p.linha_fmea(*id))
            .filter(|l| {
                !l.acao.trim().is_empty()
                    || !l.acao_tomada.trim().is_empty()
                    || l.revisao().is_some()
            })
            .map(|l| {
                let depois = l.revisao().map_or("—".to_string(), |r| {
                    format!(
                        "{} {} → {} ({})",
                        tx("fmea-npr"),
                        r.rpn_before,
                        r.rpn_after,
                        nome_ap(r.ap_after).0
                    )
                });
                vec![
                    l.modo.clone(),
                    l.acao.clone(),
                    l.responsavel.clone(),
                    l.prazo.clone(),
                    l.acao_tomada.clone(),
                    depois,
                ]
            })
            .collect();
        if !acoes.is_empty() {
            doc.table(
                tx("fmea-passo_acao"),
                &[
                    tx("fmea-modo"),
                    tx("fmea-acao"),
                    tx("fmea-responsavel"),
                    tx("fmea-prazo"),
                    tx("fmea-acao_tomada"),
                    tx("fmea-passo_depois"),
                ],
                acoes,
                &[1.8, 2.2, 1.0, 0.9, 2.0, 1.6],
            );
        }
    }
    doc.para(tx("fmea-rel_legenda"));
}

/// A árvore dos requisitos em profundidade: `(nível, id)`.
fn arvore(p: &Projeto, pai: Option<Id>, nivel: usize, saida: &mut Vec<(usize, Id)>) {
    if nivel > 32 {
        return;
    }
    for id in p.filhos(pai) {
        saida.push((nivel, id));
        arvore(p, Some(id), nivel + 1, saida);
    }
}

fn requisitos(doc: &mut Document, p: &Projeto) {
    if p.requisitos.is_empty() {
        doc.para(tx("rel-nenhuma"));
        return;
    }
    let l = p.lacunas();
    doc.kpis(vec![
        Kpi {
            label: tx("app-requisitos").into(),
            value: l.total.to_string(),
            note: String::new(),
        },
        Kpi {
            label: tx("regra-verificados").into(),
            value: pct(100.0 * l.cobertura()),
            note: format!("{} / {}", l.verificados.len(), l.total),
        },
        Kpi {
            label: tx("ras-falta_spec").into(),
            value: l.sem_especificacao.len().to_string(),
            note: String::new(),
        },
        Kpi {
            label: tx("ras-falta_verif").into(),
            value: l.sem_verificacao.len().to_string(),
            note: String::new(),
        },
    ]);
    if !l.com_falha.is_empty() {
        doc.callout(
            Tone::Danger,
            tx("resultado-falhou"),
            &fx("ras-com_falha", &[("n", (l.com_falha.len() as i64).into())]),
        );
    }
    // A lista, na ordem e com o recuo da árvore.
    doc.heading(tx("req-titulo"));
    let mut ordem = Vec::new();
    arvore(p, None, 0, &mut ordem);
    let linhas: Vec<Vec<String>> = ordem
        .iter()
        .filter_map(|(nivel, id)| p.requisito(*id).map(|r| (nivel, r)))
        .map(|(nivel, r)| {
            vec![
                r.codigo.clone(),
                format!("{}{}", "· ".repeat(*nivel), r.titulo),
                widgets::nome_tipo_req(r.tipo).into(),
                widgets::nome_prioridade(r.prioridade).into(),
                widgets::nome_estado(r.estado).into(),
                format!("v{}", r.versao),
            ]
        })
        .collect();
    doc.table(
        tx("req-titulo"),
        &[
            tx("rel-codigo"),
            tx("req-campo_titulo"),
            tx("req-campo_tipo"),
            tx("req-campo_prioridade"),
            tx("req-campo_situacao"),
            tx("rel-versao"),
        ],
        linhas,
        &[0.8, 3.4, 1.0, 1.1, 1.0, 0.5],
    );
    // A rastreabilidade: cada especificação com a característica e o que a prova.
    doc.heading(tx("ras-titulo"));
    let verificacoes = |vs: Vec<&utsim_produto_core::requisitos::Verificacao>| {
        vs.iter()
            .map(|v| {
                format!(
                    "{} · {}",
                    widgets::nome_metodo(v.metodo),
                    widgets::nome_resultado(v.resultado)
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    };
    let mut linhas = Vec::new();
    for r in &p.requisitos {
        let do_todo: Vec<_> = r
            .verificacoes
            .iter()
            .filter(|v| v.especificacao.is_none())
            .collect();
        if r.especificacoes.is_empty() {
            linhas.push(vec![
                format!("{} {}", r.codigo, r.titulo),
                tx("ras-falta_spec").into(),
                "—".into(),
                verificacoes(do_todo),
            ]);
            continue;
        }
        for (k, e) in r.especificacoes.iter().enumerate() {
            let mut vs: Vec<_> = r
                .verificacoes
                .iter()
                .filter(|v| v.especificacao == Some(e.id))
                .collect();
            let falta = vs.is_empty();
            if k == 0 {
                vs.extend(do_todo.iter().copied());
            }
            let car = e
                .caracteristica
                .and_then(|c| p.caracteristicas.iter().find(|x| x.id == c))
                .map_or("—".to_string(), |c| {
                    match c.ultimo_estudo().and_then(|s| s.cpk) {
                        Some(k) => format!(
                            "{} (Cpk {})",
                            c.nome,
                            utsim_idiomas::marca_decimal(&format!("{k:.2}"))
                        ),
                        None => c.nome.clone(),
                    }
                });
            let mut prova = verificacoes(vs);
            if falta {
                prova = if prova.is_empty() {
                    tx("ras-falta_verif").to_string()
                } else {
                    format!("{}; {prova}", tx("ras-falta_verif"))
                };
            }
            linhas.push(vec![
                if k == 0 {
                    format!("{} {}", r.codigo, r.titulo)
                } else {
                    String::new()
                },
                format!(
                    "{} {}",
                    e.descricao,
                    match (e.alvo, limites(e.lie, e.lse, &e.unidade)) {
                        (Some(a), l) if l == "—" => format!("= {} {}", n(a), e.unidade),
                        (_, l) => l,
                    }
                )
                .trim()
                .to_string(),
                car,
                prova,
            ]);
        }
    }
    doc.table(
        tx("ras-titulo"),
        &[
            tx("ras-requisito"),
            tx("ras-especificacao"),
            tx("ras-caracteristica"),
            tx("ras-verificacao"),
        ],
        linhas,
        &[2.2, 2.4, 1.6, 1.6],
    );
    if !p.mudancas.is_empty() {
        doc.heading(tx("pm-titulo"));
        doc.table(
            tx("pm-titulo"),
            &[
                tx("rel-codigo"),
                tx("req-campo_titulo"),
                tx("req-campo_situacao"),
                tx("pm-motivo"),
            ],
            p.mudancas
                .iter()
                .map(|m| {
                    vec![
                        m.codigo.clone(),
                        m.titulo.clone(),
                        widgets::nome_pedido(m.estado).into(),
                        m.motivo.clone(),
                    ]
                })
                .collect(),
            &[0.8, 2.6, 1.0, 3.0],
        );
    }
}

fn casa(doc: &mut Document, p: &Projeto) {
    let mut q = p.qfd.clone();
    q.ajustar();
    if q.necessidades.is_empty() && q.tecnicas.is_empty() {
        doc.para(tx("rel-nenhuma"));
        return;
    }
    let simbolo = |f: u8| match f {
        9 => "● 9",
        3 => "○ 3",
        1 => "△ 1",
        _ => "",
    };
    let nome_tec = |t: usize| {
        let nome = q.tecnicas[t].nome.trim();
        if nome.is_empty() {
            tx("qfd-sem_nome").to_string()
        } else {
            nome.to_string()
        }
    };
    // A matriz: uma linha por necessidade, uma coluna por característica técnica.
    doc.heading(tx("qfd-titulo"));
    let mut cabecalho: Vec<String> = vec![tx("qfd-necessidade").into(), tx("qfd-peso").into()];
    cabecalho.extend((0..q.tecnicas.len()).map(nome_tec));
    let mut larguras = vec![3.0, 0.6];
    larguras.extend(std::iter::repeat_n(1.0, q.tecnicas.len()));
    let linhas: Vec<Vec<String>> = q
        .necessidades
        .iter()
        .enumerate()
        .map(|(k, nec)| {
            let mut l = vec![nec.texto.clone(), nec.peso.to_string()];
            l.extend((0..q.tecnicas.len()).map(|t| simbolo(q.relacao(k, t)).to_string()));
            l
        })
        .collect();
    let cab: Vec<&str> = cabecalho.iter().map(String::as_str).collect();
    doc.table(tx("qfd-titulo"), &cab, linhas, &larguras);
    doc.para(tx("rel-qfd_legenda"));
    // O que sai da casa: a importância e a ordem de cada característica técnica.
    if !q.tecnicas.is_empty() {
        doc.heading(tx("qfd-tecnica"));
        let (imp, rel, ordem) = (q.importancia(), q.importancia_relativa(), q.ranking());
        doc.table(
            tx("qfd-tecnica"),
            &[
                tx("qfd-ordem"),
                tx("qfd-tecnica"),
                tx("rel-sentido"),
                tx("qfd-alvo"),
                tx("qfd-importancia"),
                tx("qfd-importancia_relativa"),
                tx("qfd-dificuldade"),
            ],
            {
                let mut v: Vec<(usize, Vec<String>)> = q
                    .tecnicas
                    .iter()
                    .enumerate()
                    .map(|(t, tec)| {
                        (
                            ordem[t],
                            vec![
                                ordem[t].to_string(),
                                nome_tec(t),
                                tx(match tec.sentido {
                                    Sentido::Aumentar => "qfd-aumentar",
                                    Sentido::Alvo => "qfd-no_alvo",
                                    Sentido::Diminuir => "qfd-diminuir",
                                })
                                .to_string(),
                                format!("{} {}", tec.alvo, tec.unidade).trim().to_string(),
                                n(imp[t]),
                                pct(rel[t]),
                                if tec.dificuldade == 0 {
                                    "—".into()
                                } else {
                                    tec.dificuldade.to_string()
                                },
                            ],
                        )
                    })
                    .collect();
                v.sort_by_key(|(o, _)| *o);
                v.into_iter().map(|(_, l)| l).collect()
            },
            &[0.6, 2.4, 1.0, 1.0, 1.0, 1.2, 0.9],
        );
    }
    // O telhado: só os pares com correlação.
    let mut pares = Vec::new();
    for a in 0..q.tecnicas.len() {
        for b in a + 1..q.tecnicas.len() {
            let c = q.correlacao(a, b);
            if c != 0 {
                let s = match c {
                    2 => "++",
                    1 => "+",
                    -1 => "−",
                    _ => "−−",
                };
                pares.push(format!("{} × {}: {s}", nome_tec(a), nome_tec(b)));
            }
        }
    }
    if !pares.is_empty() {
        doc.heading(tx("qfd-correlacoes"));
        doc.bullets(pares);
    }
    for (a, b) in q.conflitos() {
        doc.callout(
            Tone::Warn,
            tx("qfd-correlacoes"),
            &fx(
                "qfd-conflito",
                &[("a", sx(nome_tec(a))), ("b", sx(nome_tec(b)))],
            ),
        );
    }
    // A avaliação competitiva, quando alguém deu nota.
    if q.necessidades
        .iter()
        .any(|x| x.meta > 0 || x.avaliacoes.iter().any(|a| *a > 0))
    {
        doc.heading(tx("qfd-avaliacao"));
        let mut cab: Vec<String> = vec![tx("qfd-necessidade").into()];
        cab.extend(q.concorrentes.iter().cloned());
        cab.push(tx("qfd-meta").into());
        let nota = |x: u8| {
            if x == 0 {
                "—".to_string()
            } else {
                x.to_string()
            }
        };
        let linhas = q
            .necessidades
            .iter()
            .map(|nec| {
                let mut l = vec![nec.texto.clone()];
                l.extend(nec.avaliacoes.iter().map(|a| nota(*a)));
                l.push(nota(nec.meta));
                l
            })
            .collect();
        let mut larguras = vec![3.0];
        larguras.extend(std::iter::repeat_n(1.0, q.concorrentes.len() + 1));
        let cab: Vec<&str> = cab.iter().map(String::as_str).collect();
        doc.table(tx("qfd-avaliacao"), &cab, linhas, &larguras);
    }
}

fn fases(doc: &mut Document, p: &Projeto) {
    let m = &p.fases;
    if m.fases.is_empty() {
        doc.para(tx("rel-nenhuma"));
        return;
    }
    doc.heading(tx("fas-titulo"));
    doc.table(
        tx("fas-titulo"),
        &[
            tx("rel-fase"),
            tx("fas-objetivo"),
            tx("rel-situacao"),
            tx("rel-pronto"),
            tx("fas-inicio"),
            tx("fas-fim"),
        ],
        m.fases
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let estado = if m.concluido() || i < m.atual {
                    tx("fas-concluida")
                } else if m.encerrado && i == m.atual {
                    tx("fas-projeto_parado")
                } else if i == m.atual {
                    tx("fas-em_andamento")
                } else {
                    tx("fas-a_fazer")
                };
                vec![
                    format!("{}. {}", i + 1, f.nome),
                    f.objetivo.clone(),
                    estado.into(),
                    pct(100.0 * m.progresso(i)),
                    f.inicio_previsto.clone(),
                    f.fim_previsto.clone(),
                ]
            })
            .collect(),
        &[1.6, 2.6, 1.1, 0.7, 0.9, 0.9],
    );
    // Cada fase com o que entrega e o que confere.
    for (i, f) in m.fases.iter().enumerate() {
        if f.entregas.is_empty() && f.checklist.is_empty() && f.aprovadores.is_empty() {
            continue;
        }
        doc.heading(&fx(
            "fas-fase_titulo",
            &[("n", ((i + 1) as i64).into()), ("nome", sx(f.nome.clone()))],
        ));
        let marca = |b: bool| if b { "✓" } else { "✗" };
        let mut itens = Vec::new();
        for e in &f.entregas {
            itens.push(format!(
                "{} {}",
                marca(e.feita),
                fx("fas-pend_entrega", &[("nome", sx(e.nome.clone()))])
            ));
        }
        for c in &f.checklist {
            itens.push(format!(
                "{} {}",
                marca(c.ok),
                fx("fas-pend_checklist", &[("nome", sx(c.texto.clone()))])
            ));
        }
        for a in &f.aprovadores {
            itens.push(format!(
                "{} {}",
                marca(a.aprovou == Some(true)),
                fx("fas-pend_aprovador", &[("nome", sx(a.nome.clone()))])
            ));
        }
        doc.bullets(itens);
    }
    doc.heading(tx("fas-linha_do_tempo"));
    if m.decisoes.is_empty() {
        doc.para(tx("fas-sem_decisoes"));
    } else {
        doc.table(
            tx("fas-linha_do_tempo"),
            &[
                tx("rel-data"),
                tx("rel-fase"),
                tx("rel-decisao"),
                tx("rel-quem"),
                tx("fas-justificativa"),
            ],
            m.decisoes
                .iter()
                .map(|d| {
                    vec![
                        d.data.clone(),
                        m.fases
                            .get(d.fase)
                            .map_or_else(|| (d.fase + 1).to_string(), |f| f.nome.clone()),
                        widgets::nome_decisao(d.decisao).into(),
                        d.quem.clone(),
                        d.justificativa.clone(),
                    ]
                })
                .collect(),
            &[0.9, 1.4, 0.9, 1.0, 2.6],
        );
    }
}

fn estrutura(doc: &mut Document, p: &Projeto) {
    if p.itens.is_empty() {
        doc.para(tx("rel-nenhuma"));
        return;
    }
    doc.heading(tx("est-titulo"));
    doc.table(
        tx("est-titulo"),
        &[
            tx("est-codigo"),
            tx("est-nome"),
            tx("est-tipo"),
            tx("est-unidade"),
            tx("rel-componentes"),
        ],
        p.itens
            .iter()
            .map(|i| {
                vec![
                    i.codigo.clone(),
                    i.nome.clone(),
                    widgets::nome_tipo_item(i.tipo).into(),
                    i.unidade.clone(),
                    i.componentes.len().to_string(),
                ]
            })
            .collect(),
        &[0.9, 3.0, 1.2, 0.7, 0.9],
    );
    // A explosão de cada produto, e de cada variante dele.
    for prod in p.itens.iter().filter(|i| i.tipo == TipoItem::Produto) {
        let variantes: Vec<_> = p
            .variantes
            .iter()
            .filter(|v| v.produto == prod.id)
            .collect();
        let mut casos: Vec<(String, Option<&utsim_produto_core::Variante>)> =
            vec![(p.nome_item(prod.id), None)];
        for v in variantes {
            casos.push((format!("{} · {}", prod.nome, v.nome), Some(v)));
        }
        for (titulo, v) in casos {
            let linhas: Vec<Vec<String>> = p
                .explodir(prod.id, v)
                .iter()
                .map(|l| {
                    let unidade = p.item(l.item).map_or("", |i| i.unidade.as_str());
                    vec![
                        format!("{}{}", "· ".repeat(l.nivel), p.nome_item(l.item)),
                        l.nivel.to_string(),
                        format!("{} {unidade}", n(l.quantidade)),
                    ]
                })
                .collect();
            doc.heading(&format!("{}: {titulo}", tx("rel-explosao")));
            doc.table(
                &titulo,
                &[tx("rel-item"), tx("rel-nivel"), tx("rel-quantidade")],
                linhas,
                &[4.0, 0.6, 1.2],
            );
        }
    }
    if !p.variantes.is_empty() {
        let total: f64 = p.variantes.iter().map(|v| v.demanda.max(0.0)).sum();
        doc.heading(tx("var-titulo"));
        doc.table(
            tx("var-titulo"),
            &[
                tx("var-nome"),
                tx("var-produto"),
                tx("var-demanda"),
                tx("var-trocas"),
            ],
            p.variantes
                .iter()
                .map(|v| {
                    let mut trocas: Vec<String> = v
                        .trocas
                        .iter()
                        .map(|t| {
                            format!(
                                "{} → {}",
                                p.nome_item(t.de),
                                t.para.map_or_else(
                                    || tx("var-tirar").to_string(),
                                    |x| p.nome_item(x)
                                )
                            )
                        })
                        .collect();
                    trocas.extend(
                        v.extras
                            .iter()
                            .map(|c| format!("+ {} × {}", n(c.quantidade), p.nome_item(c.item))),
                    );
                    vec![
                        v.nome.clone(),
                        p.nome_item(v.produto),
                        if total > 0.0 {
                            format!(
                                "{} ({})",
                                n(v.demanda),
                                pct(100.0 * v.demanda.max(0.0) / total)
                            )
                        } else {
                            n(v.demanda)
                        },
                        trocas.join("; "),
                    ]
                })
                .collect(),
            &[1.4, 2.0, 1.0, 3.2],
        );
    }
}

fn roteiros(doc: &mut Document, p: &Projeto) {
    if p.operacoes.is_empty() && p.caracteristicas.is_empty() {
        doc.para(tx("rel-nenhuma"));
        return;
    }
    for item in &p.itens {
        let ops = p.roteiro(item.id);
        if ops.is_empty() {
            continue;
        }
        doc.heading(&format!("{}: {}", tx("rot-titulo"), p.nome_item(item.id)));
        doc.table(
            &p.nome_item(item.id),
            &[
                tx("rot-sequencia"),
                tx("rot-nome"),
                tx("rot-recurso"),
                tx("rot-capacidade"),
                tx("rot-tempo"),
                tx("rot-setup"),
                tx("rot-rede"),
            ],
            ops.iter()
                .map(|o| {
                    // As estações em paralelo, o retrabalho e o refugo, numa célula.
                    let mut rede: Vec<String> = o
                        .paralelas
                        .iter()
                        .filter(|x| !x.recurso.trim().is_empty())
                        .map(|x| format!("+ {} ({})", x.recurso.trim(), texto_dist(&x.tempo)))
                        .collect();
                    if o.retrabalho > 0.0 {
                        rede.push(format!(
                            "{} {}",
                            tx("rot-retrabalho"),
                            pct(100.0 * o.retrabalho)
                        ));
                    }
                    if o.refugo > 0.0 {
                        rede.push(format!("{} {}", tx("rot-refugo"), pct(100.0 * o.refugo)));
                    }
                    vec![
                        o.sequencia.to_string(),
                        o.nome.clone(),
                        o.recurso.clone(),
                        o.capacidade.to_string(),
                        texto_dist(&o.tempo),
                        o.setup.as_ref().map_or("—".to_string(), texto_dist),
                        if rede.is_empty() {
                            "—".to_string()
                        } else {
                            rede.join("; ")
                        },
                    ]
                })
                .collect(),
            &[0.7, 2.0, 1.4, 0.8, 2.0, 1.2, 2.2],
        );
    }
    if !p.caracteristicas.is_empty() {
        doc.heading(tx("car-titulo"));
        doc.table(
            tx("car-titulo"),
            &[
                tx("car-nome"),
                tx("car-nominal"),
                tx("rel-limites"),
                tx("car-classe"),
                tx("car-operacao"),
                tx("car-cpk"),
                tx("car-requisito"),
            ],
            p.caracteristicas
                .iter()
                .map(|c| {
                    vec![
                        c.nome.clone(),
                        n(c.nominal),
                        limites(c.lie, c.lse, &c.unidade),
                        widgets::nome_classe(c.classe).into(),
                        c.operacao
                            .and_then(|o| p.operacao(o))
                            .map_or("—".to_string(), |o| {
                                format!("{} · {} {}", p.nome_item(o.item), o.sequencia, o.nome)
                            }),
                        c.ultimo_estudo()
                            .and_then(|e| e.cpk)
                            .map_or("—".to_string(), |k| {
                                utsim_idiomas::marca_decimal(&format!("{k:.2}"))
                            }),
                        p.origem_da_caracteristica(c.id)
                            .map_or("—".to_string(), |(r, _)| r.codigo.clone()),
                    ]
                })
                .collect(),
            &[2.0, 0.9, 1.4, 0.9, 2.4, 0.7, 0.9],
        );
    }
}

fn simulacao(doc: &mut Document, p: &Projeto) {
    let rede = match p.rede() {
        Ok(r) => r,
        Err(e) => {
            doc.callout(Tone::Warn, tx("sim-falta_titulo"), &crate::texto::erro(&e));
            return;
        }
    };
    let cfg = p.simulacao.clone().unwrap_or_default();
    let linha = &rede.linha;
    let cargas = rede.cargas(cfg.intervalo);
    doc.heading(tx("sim-linha"));
    let mut cab: Vec<String> = vec![tx("sim-recurso").into(), tx("sim-capacidade").into()];
    cab.extend(
        linha
            .fluxos
            .iter()
            .map(|f| fx("sim-tempo_de", &[("nome", sx(f.nome.clone()))])),
    );
    cab.push(tx("rel-carga").into());
    let mut larguras = vec![2.0, 0.9];
    larguras.extend(std::iter::repeat_n(1.2, linha.fluxos.len()));
    larguras.push(1.0);
    let cab_ref: Vec<&str> = cab.iter().map(String::as_str).collect();
    doc.table(
        tx("sim-linha"),
        &cab_ref,
        linha
            .recursos
            .iter()
            .zip(&cargas)
            .enumerate()
            .map(|(e, (r, c))| {
                let mut l = vec![r.nome.clone(), r.capacidade.to_string()];
                l.extend(
                    (0..linha.fluxos.len()).map(|k| crate::telas::simulacao::tempos(&rede, e, k)),
                );
                l.push(pct(100.0 * c));
                l
            })
            .collect(),
        &larguras,
    );
    doc.para(tx("sim-carga_ajuda"));
    // A montagem em paralelo: o que se junta em cada item, nas quantidades da estrutura.
    if rede.tem_juncao() {
        doc.heading(tx("rel-juncao"));
        doc.para(tx("sim-juncao_ajuda"));
        let mut linhas: Vec<Vec<String>> = Vec::new();
        for (t, trecho) in rede.trechos.iter().enumerate() {
            let filhos = rede.filhos(t);
            if filhos.is_empty() {
                continue;
            }
            let itens: Vec<String> = filhos
                .iter()
                .map(|c| {
                    let filho = &rede.trechos[*c];
                    format!("{} × {}", filho.quantidade, filho.nome)
                })
                .collect();
            let antes_de = trecho
                .passos
                .first()
                .map_or(tx("sim-saida").to_string(), |x| {
                    linha.recursos[rede.grupos[x.grupo].estacoes[0]]
                        .nome
                        .clone()
                });
            let l = vec![
                linha.fluxos[trecho.fluxo].nome.clone(),
                trecho.nome.clone(),
                itens.join(" + "),
                antes_de,
            ];
            if !linhas.contains(&l) {
                linhas.push(l);
            }
        }
        doc.table(
            tx("rel-juncao"),
            &[
                tx("sim-col_fluxo"),
                tx("rel-juncao_item"),
                tx("rel-juncao_recebe"),
                tx("rel-juncao_antes"),
            ],
            linhas,
            &[1.4, 1.6, 2.6, 1.4],
        );
    }
    doc.heading(tx("sim-corrida"));
    doc.kv(vec![
        (tx("sim-intervalo").into(), n(cfg.intervalo)),
        (tx("sim-duracao").into(), n(cfg.duracao)),
        (tx("sim-aquecimento").into(), n(cfg.aquecimento)),
        (tx("sim-replicacoes").into(), cfg.replicacoes.to_string()),
    ]);
    doc.para(tx("sim-unidade_tempo"));
    // O resultado da última corrida feita no app.
    let Some(r) = &p.resultado else {
        doc.callout(Tone::Info, tx("sim-resultado"), tx("rel-sem_corrida"));
        return;
    };
    doc.heading(tx("sim-resultado"));
    if p.corrida_desatualizada() {
        doc.callout(Tone::Warn, tx("sim-resultado"), tx("sim-res_para_tras"));
    }
    let gargalo = r.gargalo();
    doc.kpis(vec![
        Kpi {
            label: tx("sim-kpi_saida").into(),
            value: n0(r.produzidos),
            note: fx(
                "sim-kpi_saida_det",
                &[
                    ("chegaram", sx(n0(r.chegaram))),
                    ("min", sx(n(r.produzidos_min))),
                    ("max", sx(n(r.produzidos_max))),
                ],
            ),
        },
        Kpi {
            label: tx("sim-kpi_cadencia").into(),
            value: r.intervalo_de_saida().map_or("—".to_string(), n1),
            note: String::new(),
        },
        Kpi {
            label: tx("sim-kpi_atravessamento").into(),
            value: n1(r.atravessamento),
            note: fx(
                "sim-kpi_atravessamento_det",
                &[("max", sx(n1(r.atravessamento_maximo)))],
            ),
        },
        Kpi {
            label: tx("sim-kpi_gargalo").into(),
            value: gargalo.map_or("—".to_string(), |g| g.nome.clone()),
            note: gargalo.map_or(String::new(), |g| {
                fx(
                    "sim-ocupacao",
                    &[("pct", sx(format!("{:.0}", 100.0 * g.ocupacao)))],
                )
            }),
        },
    ]);
    if r.refugados > 0.0 {
        doc.kv(vec![(
            tx("sim-kpi_refugo").into(),
            format!(
                "{} ({})",
                n0(r.refugados),
                fx(
                    "sim-kpi_refugo_det",
                    &[("pct", sx(n1(100.0 * r.refugados / r.chegaram.max(1.0))))]
                )
            ),
        )]);
    }
    if r.pecas_refugadas > 0.0 {
        doc.kv(vec![(
            tx("sim-kpi_repostas").into(),
            format!("{} ({})", n0(r.pecas_refugadas), tx("sim-kpi_repostas_det")),
        )]);
    }
    if r.saturada()
        && let Some(g) = gargalo
    {
        doc.callout(
            Tone::Danger,
            tx("sim-kpi_gargalo"),
            &fx("sim-saturada", &[("recurso", sx(g.nome.clone()))]),
        );
    }
    doc.table(
        tx("sim-resultado"),
        &[
            tx("sim-recurso"),
            tx("sim-col_ocupacao"),
            tx("sim-col_fila"),
            tx("sim-col_fila_max"),
            tx("sim-col_espera"),
            tx("sim-col_atendidos"),
        ],
        r.recursos
            .iter()
            .map(|x| {
                vec![
                    x.nome.clone(),
                    pct(100.0 * x.ocupacao),
                    n1(x.fila_media),
                    n(x.fila_maxima),
                    n1(x.espera),
                    n0(x.atendidos),
                ]
            })
            .collect(),
        &[2.0, 1.0, 1.0, 1.0, 1.0, 1.0],
    );
    if !r.fluxos.is_empty() {
        doc.table(
            tx("sim-por_fluxo"),
            &[
                tx("sim-col_fluxo"),
                tx("sim-col_produzidos"),
                tx("sim-kpi_atravessamento"),
            ],
            r.fluxos
                .iter()
                .map(|f| vec![f.nome.clone(), n0(f.produzidos), n1(f.atravessamento)])
                .collect(),
            &[2.4, 1.0, 1.4],
        );
    }
    doc.blocks.push(Block::Space(6.0));
    doc.para(&fx(
        "sim-resultado_explicacao",
        &[("n", (r.replicacoes as i64).into())],
    ));
}

/// Grava o HTML e o PDF em `<pasta>/relatorios/<ferramenta>-<momento>`. Arquivos novos
/// (nada é escrito por cima): um segundo relatório no mesmo segundo ganha `-2`, `-3`…
/// Devolve o caminho do HTML.
pub fn gravar(
    pasta: &Path,
    f: Ferramenta,
    doc: &Document,
    emitido: &str,
    momento: &str,
) -> Result<PathBuf, utsim_pasta::Error> {
    let t = crate::relatorio::modelo();
    let livre = crate::relatorio::nome_livre(
        &pasta.join(crate::relatorio::RELATORIOS),
        &format!("{}-{momento}", prefixo(f)),
    );
    let h = livre.with_extension("html");
    utsim_pasta::write_new(&h, html::render(doc, &t, emitido).as_bytes())?;
    utsim_pasta::write_new(&livre.with_extension("pdf"), &pdf::render(doc, &t, emitido))?;
    Ok(h)
}

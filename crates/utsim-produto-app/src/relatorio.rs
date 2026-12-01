//! O relatório de um portão (D2): a fase, as entregas, o checklist, os aprovadores com as
//! assinaturas, as pendências e as decisões já tomadas, em HTML e PDF, com o mesmo gerador
//! dos outros apps (`utsim_ferramentas::relatorios`). Os textos saem na língua de agora.
//!
//! ```text
//! <Projeto>/relatorios/portao-<fase>-<AAAAMMDD-HHMMSS>.html   (e .pdf)
//! ```

use std::path::{Path, PathBuf};

use utsim_ferramentas::relatorios::{Block, Cover, Document, Template, Tone, html, pdf};
use utsim_produto_core::Projeto;
use utsim_produto_core::assinaturas::{self, Selado, Situacao};
use utsim_produto_core::fases::Pendencia;

use crate::texto::{fx, sx, tx};
use crate::{COR, ICONE, TITULO};

pub const RELATORIOS: &str = "relatorios";

fn sim_nao(b: bool) -> String {
    tx(if b { "rel-sim" } else { "rel-nao" }).to_string()
}

fn situacao(s: Option<&Selado>, p: &Projeto) -> String {
    match s.map(|s| assinaturas::situacao(s, &p.fases)) {
        None => "—".into(),
        Some(Situacao::Valida) => tx("fas-assinada").into(),
        Some(Situacao::MudouDepois) => tx("fas-assinada_mudou").into(),
        Some(Situacao::Invalida) => tx("fas-assinatura_invalida").into(),
    }
}

/// O documento do portão da fase `i`. `None` se a fase não existe.
pub fn portao(
    p: &Projeto,
    i: usize,
    selos: &[Selado],
    autor: &str,
    data: &str,
) -> Option<Document> {
    let m = &p.fases;
    let f = m.fases.get(i)?;
    let titulo = fx(
        "fas-fase_titulo",
        &[("n", ((i + 1) as i64).into()), ("nome", sx(f.nome.clone()))],
    );
    let titulo = fx("rel-titulo", &[("fase", sx(titulo))]);
    let mut doc = Document::new(&titulo, &p.nome);
    doc.app = TITULO.into();
    doc.cover = Some(Cover {
        app: TITULO.into(),
        title: titulo.clone(),
        subtitle: p.nome.clone(),
        author: autor.into(),
        date: data.into(),
        source: fx("rel-revisao", &[("n", (p.revisao as i64).into())]),
        colour: COR.into(),
        icon_png: ICONE.to_vec(),
    });

    let estado = if m.concluido() || i < m.atual {
        tx("fas-concluida")
    } else if m.encerrado && i == m.atual {
        tx("fas-projeto_parado")
    } else if i == m.atual {
        tx("fas-em_andamento")
    } else {
        tx("fas-a_fazer")
    };
    doc.heading(tx("rel-fase"));
    doc.kv(vec![
        (tx("rel-projeto").into(), p.nome.clone()),
        (tx("fas-objetivo").into(), f.objetivo.clone()),
        (tx("fas-inicio").into(), f.inicio_previsto.clone()),
        (tx("fas-fim").into(), f.fim_previsto.clone()),
        (tx("rel-situacao").into(), estado.into()),
    ]);

    // As pendências do portão.
    let pend = m.pendencias(i);
    if pend.is_empty() {
        doc.blocks.push(Block::Callout {
            tone: Tone::Ok,
            title: tx("fas-portao").into(),
            text: tx("fas-sem_pendencias").into(),
        });
    } else {
        doc.blocks.push(Block::Callout {
            tone: Tone::Warn,
            title: tx("fas-portao").into(),
            text: fx("fas-pendencias", &[("n", (pend.len() as i64).into())]),
        });
        doc.blocks.push(Block::Bullets(
            pend.iter()
                .map(|x| match x {
                    Pendencia::Entrega(n) => fx("fas-pend_entrega", &[("nome", sx(n.clone()))]),
                    Pendencia::Checklist(n) => fx("fas-pend_checklist", &[("nome", sx(n.clone()))]),
                    Pendencia::Aprovador(n) => fx("fas-pend_aprovador", &[("nome", sx(n.clone()))]),
                })
                .collect(),
        ));
    }

    doc.heading(tx("fas-entregas"));
    if f.entregas.is_empty() {
        doc.para(tx("rel-nenhuma"));
    } else {
        doc.table(
            tx("fas-entregas"),
            &[
                tx("rel-entrega"),
                tx("rel-responsavel"),
                tx("rel-onde"),
                tx("rel-feita"),
            ],
            f.entregas
                .iter()
                .map(|e| {
                    vec![
                        e.nome.clone(),
                        e.responsavel.clone(),
                        e.documento.clone(),
                        sim_nao(e.feita),
                    ]
                })
                .collect(),
            &[2.0, 1.2, 2.0, 0.6],
        );
    }

    doc.heading(tx("fas-checklist"));
    if f.checklist.is_empty() {
        doc.para(tx("rel-nenhuma"));
    } else {
        doc.table(
            tx("fas-checklist"),
            &[tx("rel-item"), tx("rel-ok")],
            f.checklist
                .iter()
                .map(|c| vec![c.texto.clone(), sim_nao(c.ok)])
                .collect(),
            &[4.0, 0.6],
        );
    }

    doc.heading(tx("fas-aprovadores"));
    if f.aprovadores.is_empty() {
        doc.para(tx("rel-nenhuma"));
    } else {
        doc.table(
            tx("fas-aprovadores"),
            &[
                tx("rel-nome"),
                tx("fas-aprovou"),
                tx("rel-data"),
                tx("rel-assinatura"),
            ],
            f.aprovadores
                .iter()
                .map(|a| {
                    vec![
                        a.nome.clone(),
                        a.aprovou.map_or("—".into(), sim_nao),
                        a.data.clone(),
                        situacao(assinaturas::do_aprovador(selos, m.id_fase(i), &a.nome), p),
                    ]
                })
                .collect(),
            &[2.0, 0.8, 1.0, 1.2],
        );
    }

    doc.heading(tx("rel-decisoes"));
    let decisoes: Vec<_> = m.decisoes.iter().filter(|d| d.fase == i).collect();
    if decisoes.is_empty() {
        doc.para(tx("fas-sem_decisoes"));
    } else {
        doc.table(
            tx("rel-decisoes"),
            &[
                tx("rel-data"),
                tx("rel-decisao"),
                tx("rel-quem"),
                tx("fas-justificativa"),
                tx("rel-assinatura"),
            ],
            decisoes
                .iter()
                .map(|d| {
                    vec![
                        d.data.clone(),
                        crate::widgets::nome_decisao(d.decisao).into(),
                        d.quem.clone(),
                        d.justificativa.clone(),
                        situacao(assinaturas::da_decisao(selos, d, m), p),
                    ]
                })
                .collect(),
            &[0.9, 0.8, 1.0, 2.4, 1.0],
        );
    }

    // Linhas para assinar no papel, uma por aprovador.
    let nomes: Vec<String> = f
        .aprovadores
        .iter()
        .map(|a| a.nome.trim().to_string())
        .filter(|n| !n.is_empty())
        .collect();
    if !nomes.is_empty() {
        doc.blocks.push(Block::Space(18.0));
        doc.blocks.push(Block::Signatures(nomes));
    }
    doc.para(tx("rel-aviso_assinatura"));
    Some(doc)
}

pub fn modelo() -> Template {
    Template {
        company: TITULO.into(),
        colour: COR.into(),
        footer: tx("rel-rodape").into(),
        ..Template::default()
    }
}

/// O caminho (sem extensão) de um relatório novo em `dir`: `nome`, ou `nome-2`, `nome-3`…
/// quando já há um com esse nome (dois relatórios no mesmo segundo).
pub fn nome_livre(dir: &Path, nome: &str) -> PathBuf {
    (1..100)
        .map(|k| {
            if k == 1 {
                dir.join(nome)
            } else {
                dir.join(format!("{nome}-{k}"))
            }
        })
        .find(|b| !b.with_extension("html").exists() && !b.with_extension("pdf").exists())
        .unwrap_or_else(|| dir.join(nome))
}

/// Grava o HTML e o PDF do documento em `<pasta>/relatorios/portao-<fase>-<momento>`.
/// Arquivos novos (ninguém escreve por cima do de outra pessoa). Devolve o caminho do HTML.
pub fn gravar(
    pasta: &Path,
    fase: usize,
    doc: &Document,
    emitido: &str,
    momento: &str,
) -> Result<PathBuf, utsim_pasta::Error> {
    let t = modelo();
    let base = nome_livre(
        &pasta.join(RELATORIOS),
        &format!("portao-{:02}-{momento}", fase + 1),
    );
    let h = base.with_extension("html");
    utsim_pasta::write_new(&h, html::render(doc, &t, emitido).as_bytes())?;
    utsim_pasta::write_new(&base.with_extension("pdf"), &pdf::render(doc, &t, emitido))?;
    Ok(h)
}

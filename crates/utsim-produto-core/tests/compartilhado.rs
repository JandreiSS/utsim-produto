//! O diário de operações (várias pessoas na mesma pasta) e as assinaturas dos portões.

use utsim_diario::{Chave, Problema};
use utsim_produto_core::assinaturas::{self, Aprovacao, Papel, Situacao};
use utsim_produto_core::diario::{self, Compartilhado};
use utsim_produto_core::{Decisao, Erro, ModeloFases, Projeto, TipoItem, TipoRequisito, pasta};

fn projeto() -> Projeto {
    let mut p = Projeto::novo("Bicicleta", ModeloFases::padrao());
    p.novo_requisito(TipoRequisito::Cliente, "Leve");
    p.novo_requisito(TipoRequisito::Tecnico, "Quadro rígido");
    p.novo_item("Bicicleta", TipoItem::Produto);
    p.qfd.adicionar_necessidade("Leve", 5, None);
    p.qfd.adicionar_tecnica("Massa");
    p
}

fn chave(n: u8) -> Chave {
    Chave::de_semente([n; 32])
}

#[test]
fn diferencas_levam_um_estado_ao_outro() {
    let a = projeto();
    let mut b = a.clone();
    b.requisitos[0].titulo = "Muito leve".into();
    b.requisitos.swap(0, 1);
    b.requisitos.remove(1);
    b.novo_requisito(TipoRequisito::Seguranca, "Freio");
    b.qfd.ciclar_relacao(0, 0);
    b.qfd.adicionar_tecnica("Custo");
    b.modelo = Some("C:/m.ron".into());
    let va = serde_json::to_value(&a).unwrap();
    let vb = serde_json::to_value(&b).unwrap();
    let ops = diario::diferencas(&va, &vb);
    assert!(!ops.is_empty());
    let mut v = va.clone();
    for o in &ops {
        diario::aplicar(&mut v, o);
    }
    assert_eq!(v, vb);
    // E de volta (o campo opcional some).
    let mut w = vb.clone();
    for o in &diario::diferencas(&vb, &va) {
        diario::aplicar(&mut w, o);
    }
    assert_eq!(w, va);
    assert!(diario::diferencas(&va, &va).is_empty());
}

#[test]
fn duas_pessoas_na_mesma_pasta() {
    let dir = tempfile::tempdir().unwrap();
    let raiz = dir.path().join("Bike");
    let (mut ana, mut pa) = Compartilhado::criar(&raiz, &projeto()).unwrap();
    let (mut beto, mut pb) = Compartilhado::abrir(&raiz).unwrap();
    assert!(pa.ids_soltos && pb.ids_soltos);

    // Cada um mexe num requisito diferente, e o Beto cria um item.
    pa.requisitos[0].texto = "Até 12 kg".into();
    let id_a = pa.novo_requisito(TipoRequisito::Regulatorio, "Refletores");
    pb.requisitos[1].texto = "Flexão menor que 2 mm".into();
    let id_b = pb.novo_requisito(TipoRequisito::Qualidade, "Pintura");
    pb.novo_item("Quadro", TipoItem::Peca);
    assert_ne!(id_a, id_b);
    assert!(ana.gravar(&chave(1), "Ana", &pa, 1_000).unwrap());
    assert!(beto.gravar(&chave(2), "Beto", &pb, 2_000).unwrap());
    // Gravar sem mudança não cria lote.
    assert!(!ana.gravar(&chave(1), "Ana", &pa, 1_500).unwrap());

    let pa = ana.atualizar().unwrap().expect("chegou o lote do Beto");
    let pb = beto.atualizar().unwrap().expect("chegou o lote da Ana");
    assert_eq!(pa, pb);
    assert_eq!(pa.requisitos[0].texto, "Até 12 kg");
    assert_eq!(pa.requisitos[1].texto, "Flexão menor que 2 mm");
    assert_eq!(pa.requisitos.len(), 4);
    assert_eq!(pa.itens.len(), 2);
    // Os dois criaram o primeiro regulatório e o primeiro de qualidade: códigos diferentes.
    let mut codigos: Vec<&str> = pa.requisitos.iter().map(|r| r.codigo.as_str()).collect();
    codigos.sort();
    codigos.dedup();
    assert_eq!(codigos.len(), 4);
    // Nada novo: nada a refazer.
    assert!(ana.atualizar().unwrap().is_none());

    // O mesmo campo: quem grava depois ganha, nos dois computadores.
    let mut pa2 = pa.clone();
    let mut pb2 = pb.clone();
    pa2.nome = "Bicicleta urbana".into();
    pb2.nome = "Bicicleta de cidade".into();
    ana.gravar(&chave(1), "Ana", &pa2, 3_000).unwrap();
    beto.gravar(&chave(2), "Beto", &pb2, 4_000).unwrap();
    let pa3 = ana.atualizar().unwrap().unwrap();
    let pb3 = beto.atualizar().unwrap().unwrap();
    assert_eq!(pa3.nome, "Bicicleta de cidade");
    assert_eq!(pa3, pb3);

    // Quem chega depois lê tudo igual.
    let (carla, pc) = Compartilhado::abrir(&raiz).unwrap();
    assert_eq!(pc, pa3);
    assert_eq!(carla.lotes().len(), 4);
    let autores = carla.autores();
    assert_eq!(autores[0].pessoa, "Beto");
    assert_eq!(autores.len(), 2);
    assert_eq!(carla.chaves_de("ana"), vec![chave(1).publica()]);
    assert!(carla.problemas().is_empty());
    // A linha do tempo: o estado depois do primeiro lote.
    assert_eq!(
        carla.projeto_ate(1).unwrap().requisitos[0].texto,
        "Até 12 kg"
    );
}

#[test]
fn lote_mexido_fica_de_fora_e_aparece() {
    let dir = tempfile::tempdir().unwrap();
    let raiz = dir.path().join("Bike");
    let (mut c, mut p) = Compartilhado::criar(&raiz, &projeto()).unwrap();
    p.nome = "Um".into();
    c.gravar(&chave(1), "Ana", &p, 1).unwrap();
    p.descricao = "Dois".into();
    c.gravar(&chave(1), "Ana", &p, 2).unwrap();
    let pasta_ana = raiz
        .join(diario::DIARIO)
        .join(diario::curta(&chave(1).publica()));
    let arq = pasta_ana.join("000001.json");
    let texto = std::fs::read_to_string(&arq).unwrap();
    std::fs::write(&arq, texto.replace("\\\"Um\\\"", "\\\"Outro\\\"")).unwrap();
    // Um arquivo pela metade (sincronização) fica pendente, sem erro.
    std::fs::write(pasta_ana.join("000003.json"), "{\"corpo\": ").unwrap();
    let (c2, p2) = Compartilhado::abrir(&raiz).unwrap();
    assert_ne!(p2.nome, "Outro");
    assert_eq!(p2.descricao, "Dois");
    assert_eq!(c2.pendentes(), 1);
    assert!(
        c2.problemas()
            .iter()
            .any(|x| matches!(x.problema, Problema::HashNaoConfere { .. }))
    );
}

#[test]
fn projeto_antigo_ganha_diario_e_o_app_antigo_recusa() {
    let dir = tempfile::tempdir().unwrap();
    let raiz = dir.path().join("Velho");
    pasta::criar(&raiz, &projeto()).unwrap();
    assert!(!diario::tem_diario(&raiz));
    let (_c, p) = Compartilhado::abrir(&raiz).unwrap();
    assert_eq!(p.requisitos.len(), 2);
    assert!(diario::tem_diario(&raiz));
    // O app de antes (formato 1) não abre mais e não estraga o diário.
    assert!(matches!(pasta::abrir(&raiz), Err(Erro::FormatoNovo(2))));
}

#[test]
fn modelo_para_tras() {
    let mut p = projeto();
    assert!(!p.modelo_desatualizado());
    p.modelo = Some("m.ron".into());
    p.modelo_resumo = Some(p.resumo_simulacao());
    assert!(!p.modelo_desatualizado());
    p.requisitos[0].texto = "não muda a simulação".into();
    assert!(!p.modelo_desatualizado());
    p.novo_item("Roda", TipoItem::Peca);
    assert!(p.modelo_desatualizado());
}

#[test]
fn renumera_codigos_repetidos() {
    let mut p = projeto();
    p.novo_requisito(TipoRequisito::Cliente, "Bonita");
    let c = p.requisitos[0].codigo.clone();
    p.requisitos[2].codigo = c.clone();
    let trocas = p.renumerar_repetidos();
    assert_eq!(trocas.len(), 1);
    assert_eq!(trocas[0].0, c);
    assert_eq!(p.requisitos[0].codigo, c);
    assert_ne!(p.requisitos[2].codigo, c);
    assert!(p.renumerar_repetidos().is_empty());
}

#[test]
fn assinaturas_dos_portoes() {
    let dir = tempfile::tempdir().unwrap();
    let raiz = dir.path();
    let mut p = projeto();
    let f = &p.fases.fases[0];
    let a = Aprovacao {
        projeto: p.nome.clone(),
        fase: 0,
        nome_fase: f.nome.clone(),
        pessoa: "Ana".into(),
        papel: Papel::Aprovador { aprovou: true },
        data: "2026-11-16".into(),
        conteudo: assinaturas::resumo_fase(f),
    };
    assinaturas::assinar(raiz, &chave(1), &a, 10).unwrap();
    let d = Aprovacao {
        pessoa: "Beto".into(),
        papel: Papel::Decisao {
            decisao: Decisao::Seguir,
            justificativa: "ok".into(),
        },
        ..a.clone()
    };
    assinaturas::assinar(raiz, &chave(2), &d, 20).unwrap();
    let s = assinaturas::ler(raiz);
    assert_eq!(s.len(), 2);
    let da_ana = assinaturas::do_aprovador(&s, 0, "ana").unwrap();
    assert_eq!(da_ana.selo.publica, chave(1).publica());
    assert_eq!(assinaturas::situacao(da_ana, &p.fases), Situacao::Valida);
    assert!(assinaturas::do_aprovador(&s, 0, "Beto").is_none());
    let r = utsim_produto_core::fases::RegistroDecisao {
        fase: 0,
        decisao: Decisao::Seguir,
        data: "2026-11-16".into(),
        quem: "Beto".into(),
        justificativa: "ok".into(),
    };
    assert!(assinaturas::da_decisao(&s, &r, &p.fases).is_some());

    // A fase muda depois: a assinatura fica, avisando.
    p.fases.fases[0].checklist[0].ok = !p.fases.fases[0].checklist[0].ok;
    assert_eq!(
        assinaturas::situacao(da_ana, &p.fases),
        Situacao::MudouDepois
    );

    // Um arquivo mexido não confere.
    for e in std::fs::read_dir(raiz.join(assinaturas::ASSINATURAS)).unwrap() {
        let arq = e.unwrap().path();
        let t = std::fs::read_to_string(&arq).unwrap();
        std::fs::write(&arq, t.replace("Ana", "Ane")).unwrap();
    }
    let s = assinaturas::ler(raiz);
    assert_eq!(assinaturas::invalidos(&s), 1);
    assert!(assinaturas::do_aprovador(&s, 0, "Ane").is_none());
}

#[test]
fn campo_de_versao_mais_nova_nao_some() {
    let dir = tempfile::tempdir().unwrap();
    let raiz = dir.path().join("Bike");
    let (mut c, p) = Compartilhado::criar(&raiz, &projeto()).unwrap();
    // Uma versão mais nova grava um campo que esta não conhece.
    let novo = diario::Op::Por {
        c: vec![diario::Passo::Chave("campo_futuro".into())],
        v: serde_json::json!({ "x": 1 }),
    };
    let mut q = p.clone();
    q.nome = "Com campo novo".into();
    c.gravar(&chave(9), "Dani", &q, 1).unwrap();
    let pasta_dani = raiz
        .join(diario::DIARIO)
        .join(diario::curta(&chave(9).publica()));
    // Um lote da versão nova, assinado na cadeia da Dani.
    let (c2, _) = Compartilhado::abrir(&raiz).unwrap();
    let ultimo: utsim_diario::Elo =
        serde_json::from_str(&std::fs::read_to_string(pasta_dani.join("000001.json")).unwrap())
            .unwrap();
    let lote = diario::Lote {
        pessoa: "Dani".into(),
        chave: chave(9).publica(),
        sequencia: 0,
        anterior: String::new(),
        quando: 2,
        ops: vec![novo],
    };
    let elo = utsim_diario::assinar(&chave(9), lote, Some(&ultimo)).unwrap();
    std::fs::write(
        pasta_dani.join("000002.json"),
        serde_json::to_string(&elo).unwrap(),
    )
    .unwrap();
    drop(c2);
    // Quem tem esta versão abre, edita outra coisa e grava: o lote não tira o campo novo.
    let (mut e, mut pe) = Compartilhado::abrir(&raiz).unwrap();
    pe.descricao = "editado".into();
    assert!(e.gravar(&chave(1), "Ana", &pe, 3).unwrap());
    let ultimo_lote = e.lotes().last().unwrap();
    assert!(
        ultimo_lote.ops.iter().all(|o| o.area() != "campo_futuro"),
        "{:?}",
        ultimo_lote.ops
    );
}

/// Uma fase sai ou muda de lugar: a assinatura continua na mesma fase (pela identidade dela,
/// também nos selos de antes, que guardam a posição).
#[test]
fn assinatura_segue_a_fase_quando_outra_sai() {
    let dir = tempfile::tempdir().unwrap();
    let raiz = dir.path();
    let mut p = projeto();
    let f = &p.fases.fases[3];
    let nome = f.nome.clone();
    let a = Aprovacao {
        projeto: p.nome.clone(),
        fase: p.fases.id_fase(3),
        nome_fase: nome.clone(),
        pessoa: "Ana".into(),
        papel: Papel::Aprovador { aprovou: true },
        data: "2026-11-23".into(),
        conteudo: assinaturas::resumo_fase(f),
    };
    assert_eq!(a.fase, 3, "sem identidade ainda, vale a posição");
    assinaturas::assinar(raiz, &chave(1), &a, 10).unwrap();
    let s = assinaturas::ler(raiz);

    p.fases.remover(2).unwrap();
    assert_eq!(p.fases.fases[2].nome, nome);
    let selo = assinaturas::do_aprovador(&s, p.fases.id_fase(2), "Ana").unwrap();
    assert_eq!(assinaturas::situacao(selo, &p.fases), Situacao::Valida);
    assert!(assinaturas::do_aprovador(&s, p.fases.id_fase(3), "Ana").is_none());

    p.fases.mover(2, 3).unwrap();
    assert_eq!(p.fases.fases[3].nome, nome);
    let selo = assinaturas::do_aprovador(&s, p.fases.id_fase(3), "Ana").unwrap();
    assert_eq!(assinaturas::situacao(selo, &p.fases), Situacao::Valida);

    // Uma fase nova não herda a identidade de uma que saiu, nem depois de gravar e abrir.
    let q = Projeto::de_json(&p.para_json()).unwrap();
    let mut m = q.fases;
    let n = m.nova_fase("Pós-venda");
    assert_eq!(m.id_fase(n), 5);
    assert!(assinaturas::do_aprovador(&s, m.id_fase(n), "Ana").is_none());
}

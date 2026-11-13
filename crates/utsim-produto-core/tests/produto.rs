//! O domínio do Desenvolvimento de Produto: requisitos, fases, estrutura, roteiros, QFD e o
//! modelo gerado para a simulação.

use utsim_core::Dist;
use utsim_model::ObjectKind;
use utsim_produto_core::fases::Pendencia;
use utsim_produto_core::requisitos::{Especificacao, EstadoRequisito, Resultado, Verificacao};
use utsim_produto_core::simulacao::{self, Config};
use utsim_produto_core::{Decisao, ModeloFases, Projeto, TipoItem, TipoRequisito, Troca, pasta};

/// Uma bicicleta com duas variantes (aro 26 e aro 29), três peças e três recursos.
fn bicicleta() -> Projeto {
    let mut p = Projeto::novo("Bicicleta urbana", ModeloFases::padrao());
    let bike = p.novo_item("Bicicleta", TipoItem::Produto);
    let quadro = p.novo_item("Quadro", TipoItem::Peca);
    let roda26 = p.novo_item("Roda 26", TipoItem::Montagem);
    let roda29 = p.novo_item("Roda 29", TipoItem::Montagem);
    let raio = p.novo_item("Raio", TipoItem::Comprado);
    p.adicionar_componente(bike, quadro, 1.0).unwrap();
    p.adicionar_componente(bike, roda26, 2.0).unwrap();
    p.adicionar_componente(roda26, raio, 32.0).unwrap();
    p.adicionar_componente(roda29, raio, 36.0).unwrap();
    let v26 = p.nova_variante("Aro 26", bike);
    let v29 = p.nova_variante("Aro 29", bike);
    p.variantes
        .iter_mut()
        .find(|v| v.id == v29)
        .unwrap()
        .trocas
        .push(Troca {
            de: roda26,
            para: Some(roda29),
        });
    p.variantes
        .iter_mut()
        .find(|v| v.id == v26)
        .unwrap()
        .demanda = 3.0;
    let solda = p.nova_operacao(quadro, "Soldar quadro", "Solda", Dist::Const(5.0));
    p.nova_operacao(roda26, "Montar roda 26", "Rodas", Dist::Const(3.0));
    p.nova_operacao(roda29, "Montar roda 29", "Rodas", Dist::Const(4.0));
    p.nova_operacao(
        bike,
        "Montagem final",
        "Montagem",
        Dist::Triangular {
            min: 6.0,
            mode: 8.0,
            max: 12.0,
        },
    );
    let c = p.nova_caracteristica("comprimento quadro", 500.0, Some(498.0), Some(502.0));
    p.caracteristicas
        .iter_mut()
        .find(|x| x.id == c)
        .unwrap()
        .operacao = Some(solda);
    p
}

#[test]
fn codigos_e_hierarquia_dos_requisitos() {
    let mut p = Projeto::novo("X", ModeloFases::padrao());
    let a = p.novo_requisito(TipoRequisito::Cliente, "Leve");
    let b = p.novo_requisito(TipoRequisito::Cliente, "Barata");
    let t = p.novo_requisito(TipoRequisito::Tecnico, "Massa < 12 kg");
    assert_eq!(p.requisito(a).unwrap().codigo, "RC-001");
    assert_eq!(p.requisito(b).unwrap().codigo, "RC-002");
    assert_eq!(p.requisito(t).unwrap().codigo, "RT-001");
    p.definir_pai(t, Some(a)).unwrap();
    assert_eq!(p.filhos(Some(a)), vec![t]);
    assert_eq!(p.filhos(None), vec![a, b]);
    // Um ciclo é recusado.
    assert!(p.definir_pai(a, Some(t)).is_err());
    assert!(p.definir_pai(a, Some(a)).is_err());
}

#[test]
fn requisito_aprovado_so_muda_com_pedido_aprovado() {
    let mut p = Projeto::novo("X", ModeloFases::padrao());
    let r = p.novo_requisito(TipoRequisito::Seguranca, "Freio");
    assert_eq!(
        p.registrar_alteracao(r, "Ana", "2026-11-13", "texto", None)
            .unwrap(),
        2
    );
    p.requisito_mut(r).unwrap().estado = EstadoRequisito::Aprovado;
    assert!(
        p.registrar_alteracao(r, "Ana", "2026-11-13", "outro", None)
            .is_err()
    );
    let pm = p.novo_pedido_mudanca("Freio a disco", "Ana", "2026-11-13");
    p.mudancas[0].requisitos.push(r);
    assert_eq!(p.mudancas[0].codigo, "PM-001");
    p.decidir_pedido(pm, true, "Bruno", "2026-11-14").unwrap();
    let req = p.requisito(r).unwrap();
    assert_eq!(req.versao, 3);
    assert_eq!(req.estado, EstadoRequisito::Proposto);
    assert_eq!(req.historico.last().unwrap().pedido, Some(pm));
    // Decidido uma vez só.
    assert!(p.decidir_pedido(pm, false, "Bruno", "2026-11-14").is_err());
}

#[test]
fn rastreabilidade() {
    let mut p = Projeto::novo("X", ModeloFases::padrao());
    let a = p.novo_requisito(TipoRequisito::Tecnico, "Massa");
    let b = p.novo_requisito(TipoRequisito::Tecnico, "Cor");
    let e = p.novo_id();
    p.requisito_mut(a)
        .unwrap()
        .especificacoes
        .push(Especificacao {
            id: e,
            descricao: "massa".into(),
            lse: Some(12.0),
            ..Default::default()
        });
    let l = p.lacunas();
    assert_eq!(l.sem_especificacao, vec![b]);
    assert_eq!(l.sem_verificacao, vec![(a, e)]);
    assert_eq!(l.cobertura(), 0.0);
    let v = p.novo_id();
    p.requisito_mut(a).unwrap().verificacoes.push(Verificacao {
        id: v,
        especificacao: Some(e),
        descricao: "balança".into(),
        resultado: Resultado::Passou,
        ..Default::default()
    });
    let l = p.lacunas();
    assert!(l.sem_verificacao.is_empty());
    assert_eq!(l.verificados, vec![a]);
    assert_eq!(l.cobertura(), 0.5);
}

#[test]
fn portoes_das_fases() {
    let mut f = ModeloFases::padrao();
    assert_eq!(f.fases.len(), 5);
    assert_eq!(f.pendencias(0).len(), 2);
    assert!(f.decidir(Decisao::Seguir, "Ana", "2026-11-13", "").is_err());
    assert!(f.decidir(Decisao::Voltar, "Ana", "2026-11-13", "").is_err());
    f.decidir(Decisao::Segurar, "Ana", "2026-11-13", "falta cliente")
        .unwrap();
    for c in &mut f.fases[0].checklist {
        c.ok = true;
    }
    f.fases[0].aprovadores.push(Default::default());
    f.fases[0].aprovadores[0].nome = "Diretoria".into();
    assert_eq!(
        f.pendencias(0),
        vec![Pendencia::Aprovador("Diretoria".into())]
    );
    f.fases[0].aprovadores[0].aprovou = Some(true);
    assert_eq!(f.progresso(0), 1.0);
    f.decidir(Decisao::Seguir, "Ana", "2026-11-14", "ok")
        .unwrap();
    assert_eq!(f.atual, 1);
    f.decidir(Decisao::Voltar, "Ana", "2026-11-15", "rever")
        .unwrap();
    assert_eq!(f.atual, 0);
    f.decidir(Decisao::Parar, "Ana", "2026-11-16", "sem mercado")
        .unwrap();
    assert!(f.encerrado && !f.concluido());
    assert!(
        f.decidir(Decisao::Segurar, "Ana", "2026-11-16", "")
            .is_err()
    );
    assert_eq!(f.decisoes.len(), 4);
}

#[test]
fn explosao_e_variantes() {
    let p = bicicleta();
    let bike = p.itens[0].id;
    let raio = p.itens[4].id;
    let t = p.totais(bike, None);
    assert_eq!(t[&raio], 64.0);
    let v29 = p.variantes[1].clone();
    let t = p.totais(bike, Some(&v29));
    assert_eq!(t[&raio], 72.0);
    let ex = p.explodir(bike, None);
    assert_eq!(ex[0].nivel, 0);
    assert_eq!(ex.iter().map(|l| l.nivel).max(), Some(2));
}

#[test]
fn bom_recusa_ciclo_e_quantidade_invalida() {
    let mut p = bicicleta();
    let bike = p.itens[0].id;
    let quadro = p.itens[1].id;
    assert!(p.adicionar_componente(quadro, bike, 1.0).is_err());
    assert!(p.adicionar_componente(bike, quadro, 0.0).is_err());
    assert!(p.adicionar_componente(bike, bike, 1.0).is_err());
    p.adicionar_componente(bike, quadro, 1.0).unwrap();
    assert_eq!(p.itens[0].componentes[0].quantidade, 2.0);
    // Tirar um item limpa as referências.
    p.remover_item(quadro);
    assert!(p.itens[0].componentes.iter().all(|c| c.item != quadro));
    assert!(p.operacoes.iter().all(|o| o.item != quadro));
    assert!(p.caracteristicas[0].operacao.is_none());
}

#[test]
fn modelo_gerado_roda() {
    let p = bicicleta();
    let (m, avisos) = p.gerar_modelo(&Config::default()).unwrap();
    assert!(avisos.is_empty(), "{avisos:?}");
    let nomes: Vec<&str> = m.objects.iter().map(|o| o.name.as_str()).collect();
    assert_eq!(
        nomes,
        [
            "Chegada",
            "Fila Solda",
            "Solda",
            "Fila Rodas",
            "Rodas",
            "Fila Montagem",
            "Montagem",
            "Saída"
        ]
    );
    assert_eq!(m.item_types.len(), 2);
    let rodas = m.objects.iter().find(|o| o.name == "Rodas").unwrap();
    let ObjectKind::Processor {
        recipe: Some(r), ..
    } = &rodas.kind
    else {
        panic!("rodas sem receita");
    };
    assert_eq!(r.times[0].time, Dist::Const(3.0));
    assert_eq!(r.times[1].time, Dist::Const(4.0));
    let solda = m.objects.iter().find(|o| o.name == "Solda").unwrap();
    let c = &solda.quality.as_ref().unwrap().characteristics[0];
    assert_eq!(c.name, "comprimento_quadro");
    assert_eq!((c.lsl, c.usl), (Some(498.0), Some(502.0)));
    // Roda e chega gente na saída.
    let mut m = m;
    m.run.replications = 1;
    m.run.stop_time = 2000.0;
    let rel = m.run_replications().unwrap().remove(0);
    let saida = rel.blocks.iter().find(|b| b.name == "Saída").unwrap();
    assert!(saida.input > 50, "saíram {}", saida.input);
}

#[test]
fn exportar_e_atualizar_arquivo() {
    let dir = tempfile::tempdir().unwrap();
    let ron = dir.path().join("bike.ron");
    let mut p = bicicleta();
    simulacao::exportar(&p, &Config::default(), &ron).unwrap();
    let m = utsim_model::Model::load(&ron).unwrap();
    assert_eq!(m.objects.len(), 8);
    // Muda um tempo e atualiza: o leiaute fica, o tempo muda.
    let mut texto = std::fs::read_to_string(&ron).unwrap();
    texto = format!("// meu comentário\n{texto}");
    std::fs::write(
        &ron,
        texto.replace("position: (8.0, 0.0, 0.0)", "position: (8.0, 5.0, 0.0)"),
    )
    .unwrap();
    p.operacoes[0].tempo = Dist::Const(7.0);
    simulacao::atualizar_arquivo(&p, &ron).unwrap();
    let texto = std::fs::read_to_string(&ron).unwrap();
    assert!(texto.starts_with("// meu comentário\n"));
    let m = utsim_model::Model::load(&ron).unwrap();
    let solda = m.objects.iter().find(|o| o.name == "Solda").unwrap();
    assert_eq!(solda.position, [8.0, 5.0, 0.0]);
    let ObjectKind::Processor {
        recipe: Some(r), ..
    } = &solda.kind
    else {
        panic!()
    };
    assert_eq!(r.times[0].time, Dist::Const(7.0));
}

#[test]
fn sem_produto_nao_gera() {
    let p = Projeto::novo("vazio", ModeloFases::padrao());
    assert!(p.gerar_modelo(&Config::default()).is_err());
}

#[test]
fn pasta_e_revisoes() {
    let dir = tempfile::tempdir().unwrap();
    let pasta_p = dir.path().join("Bike");
    let mut p = bicicleta();
    pasta::criar(&pasta_p, &p).unwrap();
    assert!(pasta::criar(&pasta_p, &p).is_err());
    assert!(pasta::e_projeto(&pasta_p));
    assert_eq!(pasta::gravar_revisao(&pasta_p, &mut p).unwrap(), 1);
    p.nome = "Bike 2".into();
    assert_eq!(pasta::gravar_revisao(&pasta_p, &mut p).unwrap(), 2);
    assert_eq!(pasta::revisoes(&pasta_p), vec![1, 2]);
    assert_eq!(
        pasta::abrir_revisao(&pasta_p, 1).unwrap().nome,
        "Bicicleta urbana"
    );
    let lido = pasta::abrir(&pasta_p).unwrap();
    assert_eq!(lido, p);
    // Um formato mais novo é recusado.
    let novo = p
        .para_json()
        .replacen("\"formato\": 1", "\"formato\": 99", 1);
    assert!(Projeto::de_json(&novo).is_err());
}

#[test]
fn qfd_importancia() {
    use utsim_produto_core::qfd::{CaracteristicaTecnica, Necessidade};
    let mut q = utsim_produto_core::Qfd::default();
    q.necessidades.push(Necessidade {
        texto: "Leve".into(),
        peso: 5,
        requisito: None,
    });
    q.necessidades.push(Necessidade {
        texto: "Barata".into(),
        peso: 3,
        requisito: None,
    });
    q.tecnicas.push(CaracteristicaTecnica {
        nome: "Massa".into(),
        ..Default::default()
    });
    q.tecnicas.push(CaracteristicaTecnica {
        nome: "Custo".into(),
        ..Default::default()
    });
    q.ajustar();
    q.relacao[0][0] = 9;
    q.relacao[1][1] = 9;
    q.relacao[1][0] = 1;
    assert_eq!(q.importancia(), vec![48.0, 27.0]);
    assert!(q.necessidades_fracas().is_empty());
    q.relacao[1][1] = 1;
    assert_eq!(q.necessidades_fracas(), vec![1]);
    let r = q.importancia_relativa();
    assert!((r.iter().sum::<f64>() - 100.0).abs() < 1e-9);
}

#[test]
fn ids_nunca_repetem() {
    let mut p = bicicleta();
    let maior = p.itens.iter().map(|i| i.id).max().unwrap();
    p.proximo_id = 1;
    assert!(p.novo_id() > maior);
}

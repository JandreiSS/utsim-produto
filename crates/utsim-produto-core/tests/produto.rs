//! O domínio do UTSim Produto: requisitos, fases, estrutura, roteiros, QFD e o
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
    simulacao::exportar(&p, &Config::default(), &ron, Some(&dir.path().join("Bike"))).unwrap();
    let m0 = utsim_model::Model::load(&ron).unwrap();
    assert_eq!(m0.product.as_ref().unwrap().project, "Bike");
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
    p.revisao = 4;
    simulacao::atualizar_arquivo(&p, &ron, Some(&dir.path().join("Bike"))).unwrap();
    let texto = std::fs::read_to_string(&ron).unwrap();
    assert!(texto.starts_with("// meu comentário\n"));
    let m = utsim_model::Model::load(&ron).unwrap();
    let solda = m.objects.iter().find(|o| o.name == "Solda").unwrap();
    assert_eq!(solda.position, [8.0, 5.0, 0.0]);
    assert_eq!(m.product.as_ref().unwrap().revision, 4);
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
    let mut q = utsim_produto_core::Qfd::default();
    q.adicionar_necessidade("Leve", 5, None);
    q.adicionar_necessidade("Barata", 3, None);
    q.adicionar_tecnica("Massa");
    q.adicionar_tecnica("Custo");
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

#[test]
fn qfd_telhado_concorrentes_e_remocao() {
    let mut q = utsim_produto_core::Qfd::default();
    q.adicionar_necessidade("Leve", 5, None);
    q.adicionar_tecnica("Massa");
    q.adicionar_tecnica("Rigidez");
    q.adicionar_tecnica("Custo");
    q.adicionar_concorrente("Nós");
    q.adicionar_concorrente("A");
    assert_eq!(q.necessidades[0].avaliacoes, vec![0, 0]);
    // O telhado é simétrico e cicla ++ + − −−.
    q.ciclar_correlacao(2, 0);
    assert_eq!(q.correlacao(0, 2), 2);
    q.ciclar_correlacao(0, 1);
    q.ciclar_correlacao(0, 1);
    q.ciclar_correlacao(0, 1);
    assert_eq!(q.correlacao(1, 0), -1);
    assert_eq!(q.conflitos(), vec![(0, 1)]);
    q.ciclar_relacao(0, 2);
    assert_eq!(q.relacao(0, 2), 1);
    assert_eq!(q.tecnicas_soltas(), vec![0, 1]);
    // Tirar a do meio leva junto a coluna da relação e do telhado.
    q.remover_tecnica(1);
    assert_eq!(q.tecnicas.len(), 2);
    assert_eq!(q.correlacao(0, 1), 2);
    assert_eq!(q.relacao(0, 1), 1);
    assert!(q.conflitos().is_empty());
    assert_eq!(q.ranking(), vec![2, 1]);
    q.remover_concorrente(0);
    assert_eq!(q.necessidades[0].avaliacoes.len(), 1);
    q.remover_necessidade(0);
    assert!(q.relacao.is_empty());
}

#[test]
fn mover_fases_requisitos_e_componentes() {
    let mut f = ModeloFases::padrao();
    assert!(f.pode_trocar_modelo());
    assert!(f.mover(0, 2).is_err());
    f.mover(4, 2).unwrap();
    assert_eq!(f.fases[2].nome, "Lançamento");
    let mut p = bicicleta();
    let a = p.novo_requisito(TipoRequisito::Cliente, "A");
    let b = p.novo_requisito(TipoRequisito::Cliente, "B");
    let c = p.novo_requisito(TipoRequisito::Tecnico, "C");
    p.definir_pai(c, Some(a)).unwrap();
    // B vai para antes de C: fica abaixo de A também.
    p.mover_antes(b, c).unwrap();
    assert_eq!(p.filhos(Some(a)), vec![b, c]);
    assert!(p.mover_antes(a, b).is_err());
    let bike = p.itens[0].id;
    let quadro = p.itens[1].id;
    let roda = p.itens[2].id;
    p.mover_componente(bike, roda, quadro).unwrap();
    assert!(p.itens[0].componentes.iter().all(|x| x.item != quadro));
    assert!(p.itens[2].componentes.iter().any(|x| x.item == quadro));
    assert!(p.mover_componente(roda, quadro, quadro).is_err());
}

#[test]
fn caminho_relativo_do_projeto() {
    use std::path::Path;
    use utsim_produto_core::simulacao::caminho_relativo;
    assert_eq!(
        caminho_relativo(Path::new("/a/b"), Path::new("/a/b/P")),
        "P"
    );
    assert_eq!(
        caminho_relativo(Path::new("/a/m"), Path::new("/a/P")),
        "../P"
    );
    assert_eq!(caminho_relativo(Path::new("/a/P"), Path::new("/a/P")), ".");
}

#[test]
fn do_modelo_volta_ao_projeto_e_ao_item() {
    let dir = tempfile::tempdir().unwrap();
    let pasta_p = dir.path().join("Bike");
    let p = bicicleta();
    pasta::criar(&pasta_p, &p).unwrap();
    let modelos = dir.path().join("modelos");
    std::fs::create_dir_all(&modelos).unwrap();
    let ron = modelos.join("bike.ron");
    simulacao::exportar(&p, &Config::default(), &ron, Some(&pasta_p)).unwrap();
    let (achada, rev) = simulacao::projeto_do_modelo(&ron).unwrap().unwrap();
    assert_eq!(rev, 0);
    assert!(pasta::e_projeto(&achada), "{}", achada.display());
    // O nó "Solda" é o roteiro do quadro.
    let quadro = p.itens[1].id;
    assert_eq!(p.item_do_recurso("Solda"), Some(quadro));
    assert_eq!(p.item_do_recurso("Nada"), None);
}

#[test]
fn qfd_reordenar_linhas_e_colunas() {
    let mut q = utsim_produto_core::Qfd::default();
    q.adicionar_necessidade("Leve", 5, None);
    q.adicionar_necessidade("Barata", 3, None);
    q.adicionar_tecnica("Massa");
    q.adicionar_tecnica("Rigidez");
    q.adicionar_tecnica("Custo");
    q.adicionar_concorrente("Nós");
    q.necessidades[0].avaliacoes[0] = 4;
    q.ciclar_relacao(0, 0); // Leve × Massa = 1
    q.ciclar_relacao(1, 2); // Barata × Custo = 1
    q.ciclar_relacao(1, 2); // = 3
    q.ciclar_correlacao(0, 1); // Massa × Rigidez = ++
    q.ciclar_correlacao(1, 2);
    q.ciclar_correlacao(1, 2);
    q.ciclar_correlacao(1, 2); // Rigidez × Custo = −
    let imp: Vec<(String, f64)> = q
        .tecnicas
        .iter()
        .map(|t| t.nome.clone())
        .zip(q.importancia())
        .collect();

    // A linha vai inteira, com a relação e as notas.
    q.mover_necessidade(0, 1);
    assert_eq!(q.necessidades[1].texto, "Leve");
    assert_eq!(q.necessidades[1].avaliacoes, vec![4]);
    assert_eq!(q.relacao(1, 0), 1);
    assert_eq!(q.relacao(0, 2), 3);

    // A coluna vai inteira, e o telhado continua entre os mesmos pares.
    q.mover_tecnica(0, 2); // Rigidez, Custo, Massa
    let nomes: Vec<&str> = q.tecnicas.iter().map(|t| t.nome.as_str()).collect();
    assert_eq!(nomes, ["Rigidez", "Custo", "Massa"]);
    assert_eq!(q.relacao(1, 2), 1);
    assert_eq!(q.relacao(0, 1), 3);
    assert_eq!(q.correlacao(2, 0), 2);
    assert_eq!(q.correlacao(0, 1), -1);
    assert_eq!(q.conflitos(), vec![(0, 1)]);
    let depois: Vec<(String, f64)> = q
        .tecnicas
        .iter()
        .map(|t| t.nome.clone())
        .zip(q.importancia())
        .collect();
    for par in &imp {
        assert!(depois.contains(par));
    }
    // Fora do alcance não faz nada.
    q.mover_tecnica(5, 0);
    q.mover_necessidade(0, 9);
    assert_eq!(q.tecnicas[0].nome, "Rigidez");
}

#[test]
fn capacidade_que_volta_da_qualidade() {
    use utsim_produto_core::roteiros::{NivelCpk, estudo_da_caracteristica, estudos_da_resposta};
    // A forma do estudo (como a Qualidade responde hoje), com os números à brasileira.
    let dados = serde_json::json!({
        "estudo": "Solda",
        "aplicacoes": [
            { "titulo": "Pareto dos defeitos", "ferramenta": "pareto",
              "indicadores": [{ "nome": "Total", "valor": "40", "nota": "" }] },
            { "titulo": "Capacidade de diametro", "ferramenta": "capacidade",
              "indicadores": [
                { "nome": "Cp", "valor": "1,62", "nota": "" },
                { "nome": "Cpk", "valor": "1,41", "nota": "IC 1,30 a 1,52" },
                { "nome": "Pp", "valor": "—", "nota": "" },
                { "nome": "Ppk", "valor": "1.234,5", "nota": "" }
              ] }
        ]
    });
    let e = estudos_da_resposta(&dados, "2026-11-16");
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].cp, Some(1.62));
    assert_eq!(e[0].cpk, Some(1.41));
    assert_eq!(e[0].pp, None);
    assert_eq!(e[0].ppk, Some(1234.5));
    assert_eq!(e[0].nivel(), Some(NivelCpk::Capaz));
    // A forma direta, por característica.
    let dados = serde_json::json!({ "caracteristicas": [
        { "nome": "comprimento", "n": 125, "media": 10.01, "cp": 1.1, "cpk": 0.92 },
        { "nome": "diametro", "cpk": 1.2 }
    ]});
    let e = estudos_da_resposta(&dados, "2026-11-16");
    assert_eq!(e.len(), 2);
    let d = estudo_da_caracteristica(&e, "Diâmetro").unwrap();
    assert_eq!(d.nivel(), Some(NivelCpk::Justo));
    let c = estudo_da_caracteristica(&e, "comprimento").unwrap();
    assert_eq!((c.n, c.nivel()), (Some(125), Some(NivelCpk::Incapaz)));
    assert!(estudos_da_resposta(&serde_json::json!({}), "x").is_empty());
}

/// Excluir qualquer coisa que o app deixa criar não deixa nada apontando para o que sumiu.
#[test]
fn excluir_limpa_as_referencias() {
    let mut p = bicicleta();
    let bike = p.itens[0].id;
    let quadro = p.itens[1].id;
    let car = p.caracteristicas[0].id;
    let solda = p.operacoes[0].id;
    let v26 = p.variantes[0].id;

    // Requisito: filhos, pedidos de mudança e a casa da qualidade.
    let a = p.novo_requisito(TipoRequisito::Cliente, "Leve");
    let t = p.novo_requisito(TipoRequisito::Tecnico, "Massa < 12 kg");
    p.definir_pai(t, Some(a)).unwrap();
    let ped = p.novo_pedido_mudanca("Mudar a massa", "Ana", "2026-11-19");
    p.mudancas
        .iter_mut()
        .find(|m| m.id == ped)
        .unwrap()
        .requisitos = vec![a, t];
    p.qfd.adicionar_necessidade("Leve", 4, Some(a));
    p.requisito_mut(t)
        .unwrap()
        .especificacoes
        .push(Especificacao {
            id: 9001,
            item: Some(quadro),
            caracteristica: Some(car),
            ..Default::default()
        });
    assert!(p.remover_requisito(a));
    assert!(!p.remover_requisito(a), "a segunda vez não acha nada");
    assert!(p.requisito(a).is_none());
    assert_eq!(p.requisito(t).unwrap().pai, None);
    assert_eq!(p.mudancas[0].requisitos, vec![t]);
    assert_eq!(p.qfd.necessidades[0].requisito, None);

    // Característica: a especificação fica sem ela.
    p.remover_caracteristica(car);
    assert!(p.caracteristicas.is_empty());
    assert_eq!(
        p.requisito(t).unwrap().especificacoes[0].caracteristica,
        None
    );

    // Variante: as operações perdem o tempo dela.
    p.operacoes[0].tempos_variante.push((v26, Dist::Const(7.0)));
    p.remover_variante(v26);
    assert!(p.variantes.iter().all(|v| v.id != v26));
    assert!(p.operacoes.iter().all(|o| o.tempos_variante.is_empty()));

    // Operação: as características dela ficam sem operação.
    let c2 = p.nova_caracteristica("diâmetro", 30.0, None, None);
    p.caracteristicas
        .iter_mut()
        .find(|c| c.id == c2)
        .unwrap()
        .operacao = Some(solda);
    p.remover_operacao(solda);
    assert!(p.operacoes.iter().all(|o| o.id != solda));
    assert_eq!(p.caracteristicas[0].operacao, None);

    // Item: a especificação fica sem ele.
    p.remover_item(quadro);
    assert_eq!(p.requisito(t).unwrap().especificacoes[0].item, None);
    assert!(p.item(bike).is_some());
}

/// Tirar uma fase adiante: as decisões das fases seguintes acompanham a nova posição; mover
/// uma fase leva junto as decisões dela.
#[test]
fn remover_fase_reindexa_as_decisoes() {
    let mut f = ModeloFases::padrao();
    for i in 0..2 {
        for c in &mut f.fases[i].checklist {
            c.ok = true;
        }
        f.decidir(Decisao::Seguir, "Ana", "2026-11-23", "").unwrap();
    }
    assert_eq!(f.atual, 2);
    f.decidir(Decisao::Voltar, "Ana", "2026-11-23", "rever")
        .unwrap();
    assert_eq!(f.atual, 1);
    // Decisões nas fases 0, 1 e 2 (o "Voltar" ficou na fase 2, adiante da atual).
    assert!(f.remover(1).is_err(), "a fase atual fica");
    assert!(f.remover(2).is_err(), "fase com decisão fica");
    assert!(f.remover(9).is_err());
    let quarta = f.fases[4].nome.clone();
    let tirada = f.remover(3).unwrap();
    assert_eq!(tirada.nome, "Validação");
    assert_eq!(f.fases.len(), 4);
    assert_eq!(f.fases[3].nome, quarta);
    let fases: Vec<_> = f.decisoes.iter().map(|d| d.fase).collect();
    assert_eq!(fases, vec![0, 1, 2]);
    // Mover a fase 2 para o fim leva a decisão dela junto.
    let terceira = f.fases[2].nome.clone();
    f.mover(2, 3).unwrap();
    assert_eq!(f.fases[3].nome, terceira);
    assert_eq!(f.decisoes[2].fase, 3);
    assert_eq!(f.decisoes[2].decisao, Decisao::Voltar);
}

/// Depois de "Parar", dá para reabrir; a reabertura entra na linha do tempo.
#[test]
fn reabrir_depois_de_parar() {
    let mut f = ModeloFases::padrao();
    assert!(
        f.reabrir("Ana", "2026-11-23", "").is_err(),
        "não está encerrado"
    );
    f.decidir(Decisao::Parar, "Ana", "2026-11-23", "sem verba")
        .unwrap();
    assert!(
        f.decidir(Decisao::Segurar, "Ana", "2026-11-23", "")
            .is_err()
    );
    f.reabrir("Bia", "2026-11-24", "verba aprovada").unwrap();
    assert!(!f.encerrado && !f.concluido());
    assert_eq!(f.atual, 0);
    let ultima = f.decisoes.last().unwrap();
    assert_eq!(
        (ultima.decisao, ultima.quem.as_str()),
        (Decisao::Reabrir, "Bia")
    );
    f.decidir(Decisao::Segurar, "Bia", "2026-11-24", "")
        .unwrap();
    assert!(
        f.decidir(Decisao::Reabrir, "Bia", "2026-11-24", "")
            .is_err()
    );
}

/// Um pedido aberto ou rejeitado sai; um aprovado fica no histórico.
#[test]
fn excluir_pedido_de_mudanca() {
    let mut p = bicicleta();
    let a = p.novo_requisito(TipoRequisito::Cliente, "Leve");
    let errado = p.novo_pedido_mudanca("Aberto por engano", "Ana", "2026-11-23");
    let aprovado = p.novo_pedido_mudanca("Mudar a massa", "Ana", "2026-11-23");
    p.mudancas
        .iter_mut()
        .find(|m| m.id == aprovado)
        .unwrap()
        .requisitos = vec![a];
    p.decidir_pedido(aprovado, true, "Bia", "2026-11-23")
        .unwrap();
    p.remover_pedido(errado).unwrap();
    assert!(p.mudancas.iter().all(|m| m.id != errado));
    assert!(p.remover_pedido(errado).is_err(), "já saiu");
    match p.remover_pedido(aprovado) {
        Err(utsim_produto_core::Erro::Aviso(m)) => assert_eq!(m.chave, "pedido_usado"),
        r => panic!("{r:?}"),
    }
    assert_eq!(p.mudancas.len(), 1);
}

/// A corrida da simulação fica no projeto, e só depois que alguém mexe nela.
#[test]
fn a_corrida_fica_no_projeto() {
    let mut p = bicicleta();
    assert!(!p.para_json().contains("\"simulacao\""));
    p.simulacao = Some(Config {
        replicacoes: 12,
        aquecimento: 600.0,
        destino: "C:/modelos/bici.ron".into(),
        ..Config::default()
    });
    let q = Projeto::de_json(&p.para_json()).unwrap();
    assert_eq!(q.simulacao, p.simulacao);
    // Um projeto de antes, sem o campo, abre com os padrões.
    assert_eq!(q.simulacao.unwrap().intervalo, Config::default().intervalo);
}

/// As regras recusam com a chave do texto (o app traduz), e o `Display` dá o português.
#[test]
fn regras_respondem_com_chave() {
    let mut p = bicicleta();
    let bike = p.itens[0].id;
    match p.adicionar_componente(bike, 9999, 1.0) {
        Err(utsim_produto_core::Erro::Aviso(m)) => {
            assert_eq!(m.chave, "item_nao_existe");
            assert_eq!(m.to_string(), "o item #9999 não existe");
        }
        r => panic!("{r:?}"),
    }
    for &c in simulacao::Mensagem::REGRAS {
        let t = simulacao::Mensagem::nova(c, &[]).to_string();
        assert!(!t.is_empty() && t != c, "{c}: {t}");
    }
}

//! A linha não serial: cada variante segue o roteiro dela (desvia e volta a se juntar),
//! estações em paralelo dividem uma fila, e depois de uma operação uma parte pode voltar
//! (retrabalho) ou sair (refugo). O modelo gerado roda no motor e os números batem com a
//! conta.

use utsim_core::Dist;
use utsim_model::ObjectKind;
use utsim_produto_core::simulacao::Config;
use utsim_produto_core::{ModeloFases, Paralela, Projeto, TipoItem, Troca};

fn corrida(intervalo: f64) -> Config {
    Config {
        intervalo,
        duracao: 40_000.0,
        aquecimento: 0.0,
        replicacoes: 3,
        destino: String::new(),
        juncao: false,
    }
}

/// Os nomes dos objetos do modelo, na ordem.
fn nomes(p: &Projeto) -> Vec<String> {
    let (m, _) = p.gerar_modelo(&corrida(10.0)).unwrap();
    m.objects.iter().map(|o| o.name.clone()).collect()
}

/// Uma bicicleta com duas variantes: o aro 26 raia as rodas num posto e o aro 29 em outro.
fn duas_variantes() -> Projeto {
    let mut p = Projeto::novo("Bike", ModeloFases::default());
    let bike = p.novo_item("Bicicleta", TipoItem::Produto);
    let quadro = p.novo_item("Quadro", TipoItem::Peca);
    let roda26 = p.novo_item("Roda 26", TipoItem::Montagem);
    let roda29 = p.novo_item("Roda 29", TipoItem::Montagem);
    p.adicionar_componente(bike, quadro, 1.0).unwrap();
    p.adicionar_componente(bike, roda26, 2.0).unwrap();
    p.nova_operacao(quadro, "Soldar", "Solda", Dist::Const(5.0));
    p.nova_operacao(roda26, "Raiar 26", "Rodas 26", Dist::Const(4.0));
    p.nova_operacao(roda29, "Raiar 29", "Rodas 29", Dist::Const(6.0));
    p.nova_operacao(bike, "Montar", "Montagem", Dist::Const(3.0));
    let a = p.nova_variante("Aro 26", bike);
    let b = p.nova_variante("Aro 29", bike);
    p.variantes.iter_mut().find(|v| v.id == a).unwrap().demanda = 3.0;
    let v = p.variantes.iter_mut().find(|v| v.id == b).unwrap();
    v.demanda = 1.0;
    v.trocas.push(Troca {
        de: roda26,
        para: Some(roda29),
    });
    p
}

#[test]
fn cada_variante_segue_o_roteiro_dela_e_as_duas_se_juntam_na_montagem() {
    let p = duas_variantes();
    let rede = p.rede().unwrap();
    assert!(!rede.em_serie());
    assert!(rede.linha.avisos.is_empty(), "{:?}", rede.linha.avisos);
    // Quatro estações, uma por grupo. O aro 26 não passa pelo posto do 29, nem o contrário.
    let estacoes: Vec<&str> = rede
        .linha
        .recursos
        .iter()
        .map(|r| r.nome.as_str())
        .collect();
    assert_eq!(estacoes, ["Solda", "Rodas 26", "Montagem", "Rodas 29"]);
    let rodas26 = &rede.linha.recursos[1];
    assert!(rodas26.tempos[0].is_some() && rodas26.tempos[1].is_none());
    let caminho = |k: usize| -> Vec<&str> {
        rede.trechos[k]
            .passos
            .iter()
            .map(|x| {
                rede.linha.recursos[rede.grupos[x.grupo].estacoes[0]]
                    .nome
                    .as_str()
            })
            .collect()
    };
    assert_eq!(caminho(0), ["Solda", "Rodas 26", "Montagem"]);
    assert_eq!(caminho(1), ["Solda", "Rodas 29", "Montagem"]);
    // No desenho, os dois postos de roda ficam na mesma camada, entre a solda e a montagem.
    assert_eq!(rede.niveis(), vec![0, 1, 2, 1]);

    // O modelo: a solda manda cada tipo para a fila dele, e as duas filas dão na montagem.
    let (m, _) = p.gerar_modelo(&corrida(10.0)).unwrap();
    let liga = |de: &str, para: &str| m.connections.contains(&(de.to_string(), para.to_string()));
    assert!(liga("Solda", "Fila Rodas 26") && liga("Solda", "Fila Rodas 29"));
    assert!(liga("Rodas 26", "Fila Montagem") && liga("Rodas 29", "Fila Montagem"));
    assert!(
        !liga("Rodas 26", "Fila Rodas 29"),
        "nada de passar pelo posto do outro"
    );
    let solda = m.objects.iter().find(|o| o.name == "Solda").unwrap();
    assert_eq!(
        solda.output,
        utsim_core::OutputRule::ByLabel("rota_1".into())
    );
    assert_eq!(m.item_types[0].labels.get("rota_1"), Some(&1.0));
    assert_eq!(m.item_types[1].labels.get("rota_1"), Some(&2.0));
    // A receita de cada posto de roda só tem o tipo que passa por ele.
    let ObjectKind::Processor {
        recipe: Some(r), ..
    } = &m
        .objects
        .iter()
        .find(|o| o.name == "Rodas 29")
        .unwrap()
        .kind
    else {
        panic!("sem receita");
    };
    assert_eq!(r.times.len(), 1);
    assert_eq!(
        (r.times[0].value, &r.times[0].time),
        (2.0, &Dist::Const(6.0))
    );

    // Rodando: três em cada quatro passam pelo posto do 26, e tudo o que chega sai.
    let r = p.simular(&corrida(10.0)).unwrap();
    let de = |nome: &str| r.recursos.iter().find(|x| x.nome == nome).unwrap();
    let parte26 = de("Rodas 26").atendidos / r.chegaram;
    assert!((0.71..0.79).contains(&parte26), "{parte26}");
    assert!((de("Rodas 26").atendidos + de("Rodas 29").atendidos - r.chegaram).abs() < 3.0);
    assert!(r.produzidos > 0.99 * r.chegaram);
    // A carga estimada só conta quem passa: 0,75 × 4 ÷ 10 e 0,25 × 6 ÷ 10.
    let cargas = rede.cargas(10.0);
    assert!((cargas[1] - 0.30).abs() < 1e-9 && (cargas[3] - 0.15).abs() < 1e-9);
    assert!((de("Rodas 26").ocupacao - 0.30).abs() < 0.03);
    assert!((de("Rodas 29").ocupacao - 0.15).abs() < 0.03);
    assert_eq!(r.fluxos.len(), 2);
    assert!(r.fluxos[1].atravessamento > r.fluxos[0].atravessamento);
}

/// Uma peça com três operações em linha: cortar, soldar e inspecionar.
fn linha_simples() -> Projeto {
    let mut p = Projeto::novo("Quadro", ModeloFases::default());
    let quadro = p.novo_item("Quadro", TipoItem::Produto);
    p.nova_operacao(quadro, "Cortar", "Serra", Dist::Const(2.0));
    p.nova_operacao(quadro, "Soldar", "Solda", Dist::Const(6.0));
    p.nova_operacao(quadro, "Inspecionar", "Inspeção", Dist::Const(1.0));
    p
}

#[test]
fn a_linha_em_serie_sai_como_sempre() {
    let p = linha_simples();
    let rede = p.rede().unwrap();
    assert!(rede.em_serie());
    assert!(!rede.tem_refugo());
    assert_eq!(rede.niveis(), vec![0, 1, 2]);
    assert_eq!(rede.visitas(0), vec![1.0, 1.0, 1.0]);
    assert_eq!(
        nomes(&p),
        [
            "Chegada",
            "Fila Serra",
            "Serra",
            "Fila Solda",
            "Solda",
            "Fila Inspeção",
            "Inspeção",
            "Saída"
        ]
    );
    // Sem desvio, nenhum rótulo de rota nem regra de saída.
    let (m, _) = p.gerar_modelo(&corrida(10.0)).unwrap();
    assert!(m.item_types.iter().all(|t| t.labels.is_empty()));
    assert!(m.objects.iter().all(|o| o.output == Default::default()));
    // Os campos novos não aparecem num roteiro que não os usa, e um projeto de antes abre.
    let json = p.para_json();
    for campo in ["paralelas", "retrabalho", "volta_para", "refugo"] {
        assert!(!json.contains(campo), "{campo}");
    }
    assert_eq!(Projeto::de_json(&json).unwrap(), p);
}

#[test]
fn estacoes_em_paralelo_dividem_a_fila() {
    let mut p = linha_simples();
    // A solda leva 6 e chega um a cada 4: sozinha, não dá conta.
    assert!(p.simular(&corrida(4.0)).unwrap().saturada());
    assert!(p.rede().unwrap().cargas(4.0)[1] > 1.0);
    // Uma segunda solda, mais lenta, em paralelo.
    p.operacoes[1].paralelas.push(Paralela {
        recurso: "Solda 2".into(),
        capacidade: 1,
        tempo: Dist::Const(8.0),
    });
    let rede = p.rede().unwrap();
    assert!(!rede.em_serie());
    assert_eq!(rede.grupos.len(), 3);
    assert_eq!(rede.grupos[1].fila, "Fila Solda");
    assert_eq!(rede.grupos[1].estacoes.len(), 2);
    assert_eq!(
        nomes(&p),
        [
            "Chegada",
            "Fila Serra",
            "Serra",
            "Fila Solda",
            "Solda",
            "Solda 2",
            "Fila Inspeção",
            "Inspeção",
            "Saída"
        ]
    );
    // As duas juntas atendem 1/6 + 1/8 por unidade de tempo: carga de 0,86 com um a cada 4.
    let cargas = rede.cargas(4.0);
    let esperada = (1.0 / 4.0) / (1.0 / 6.0 + 1.0 / 8.0);
    assert!((cargas[1] - esperada).abs() < 1e-9, "{cargas:?}");
    assert_eq!(cargas[1], cargas[2], "a carga é do grupo");
    let r = p.simular(&corrida(4.0)).unwrap();
    assert!(!r.saturada(), "{r:?}");
    let (a, b) = (&r.recursos[1], &r.recursos[2]);
    assert_eq!((a.nome.as_str(), b.nome.as_str()), ("Solda", "Solda 2"));
    assert_eq!(a.fila, "Fila Solda");
    assert_eq!(b.fila, "Fila Solda", "a mesma fila para as duas");
    assert!(a.atendidos > 0.3 * r.chegaram && b.atendidos > 0.3 * r.chegaram);
    assert!((a.atendidos + b.atendidos - r.chegaram).abs() < 5.0);
    assert!(a.ocupacao > 0.7 && b.ocupacao > 0.7, "{a:?} {b:?}");
    // Uma estação em paralelo sem nome não entra; com o nome da própria operação, também não.
    p.operacoes[1].paralelas.push(Paralela {
        recurso: "  ".into(),
        capacidade: 1,
        tempo: Dist::Const(1.0),
    });
    p.operacoes[1].paralelas.push(Paralela {
        recurso: "Solda".into(),
        capacidade: 1,
        tempo: Dist::Const(1.0),
    });
    assert_eq!(p.rede().unwrap().grupos[1].estacoes.len(), 2);
}

#[test]
fn retrabalho_volta_e_refugo_sai() {
    let mut p = linha_simples();
    let solda = p.operacoes[1].id;
    // Na inspeção, 20 % volta para a solda e 10 % vai para o refugo.
    let insp = &mut p.operacoes[2];
    insp.retrabalho = 0.2;
    insp.volta_para = Some(solda);
    insp.refugo = 0.1;
    let rede = p.rede().unwrap();
    assert!(!rede.em_serie() && rede.tem_refugo());
    assert_eq!(rede.trechos[0].passos[2].volta, 1);
    // Cada peça que chega passa 1 vez pela serra e 1 ÷ (1 − 0,2) = 1,25 pela solda e pela
    // inspeção.
    let v = rede.visitas(0);
    assert!((v[0] - 1.0).abs() < 1e-9);
    assert!(
        (v[1] - 1.25).abs() < 1e-9 && (v[2] - 1.25).abs() < 1e-9,
        "{v:?}"
    );
    let cargas = rede.cargas(10.0);
    assert!((cargas[1] - 0.75).abs() < 1e-9, "6 × 1,25 ÷ 10: {cargas:?}");
    // O modelo ganha o desvio depois da inspeção e a saída do refugo.
    assert_eq!(
        nomes(&p),
        [
            "Chegada",
            "Fila Serra",
            "Serra",
            "Fila Solda",
            "Solda",
            "Fila Inspeção",
            "Inspeção",
            "Desvio Inspeção",
            "Saída",
            "Refugo"
        ]
    );
    let (m, _) = p.gerar_modelo(&corrida(10.0)).unwrap();
    let desvio = m
        .objects
        .iter()
        .find(|o| o.name == "Desvio Inspeção")
        .unwrap();
    let utsim_core::OutputRule::Weighted(pesos) = &desvio.output else {
        panic!("sem pesos: {:?}", desvio.output);
    };
    assert_eq!(pesos.len(), 3);
    assert!((pesos[0] - 0.7).abs() < 1e-9 && (pesos[1] - 0.2).abs() < 1e-9);
    let para: Vec<&str> = m
        .connections
        .iter()
        .filter(|(de, _)| de == "Desvio Inspeção")
        .map(|(_, para)| para.as_str())
        .collect();
    assert_eq!(para, ["Saída", "Fila Solda", "Refugo"]);
    // Rodando: 12,5 % das peças sai pelo refugo, e a solda trabalha 1,25 vez por peça.
    let r = p.simular(&corrida(10.0)).unwrap();
    let parte = r.refugados / r.chegaram;
    assert!((0.10..0.15).contains(&parte), "{parte}");
    assert!(
        (r.produzidos + r.refugados - r.chegaram).abs() < 6.0,
        "{r:?}"
    );
    let da_solda = &r.recursos[1];
    assert!((da_solda.atendidos / r.chegaram - 1.25).abs() < 0.05);
    assert!(
        (da_solda.ocupacao - 0.75).abs() < 0.04,
        "{}",
        da_solda.ocupacao
    );
    assert!(!r.saturada());
    // Sem dizer para onde volta, o retrabalho refaz a própria operação.
    p.operacoes[2].volta_para = None;
    let rede = p.rede().unwrap();
    assert_eq!(rede.trechos[0].passos[2].volta, 2);
    let v = rede.visitas(0);
    assert!(
        (v[1] - 1.0).abs() < 1e-9 && (v[2] - 1.25).abs() < 1e-9,
        "{v:?}"
    );
    // Voltar para uma operação que vem depois não existe: refaz a própria.
    let insp = p.operacoes[2].id;
    p.operacoes[0].retrabalho = 0.1;
    p.operacoes[0].volta_para = Some(insp);
    assert_eq!(p.rede().unwrap().trechos[0].passos[0].volta, 0);
    // Excluída a operação de destino, a volta some com ela.
    p.operacoes[2].volta_para = Some(solda);
    p.remover_operacao(solda);
    assert_eq!(p.operacoes[1].volta_para, None);
}

#[test]
fn desvio_demais_ganha_aviso_e_teto() {
    let mut p = linha_simples();
    p.operacoes[1].retrabalho = 0.8;
    p.operacoes[1].refugo = 0.4;
    let rede = p.rede().unwrap();
    assert!(
        rede.linha.avisos.iter().any(|a| a.chave == "desvio_demais"),
        "{:?}",
        rede.linha.avisos
    );
    let passo = &rede.trechos[0].passos[1];
    assert!((passo.retrabalho + passo.refugo - 0.95).abs() < 1e-9);
    // O modelo continua válido e roda (a solda trabalha muito mais por peça).
    assert!(p.gerar_modelo(&corrida(1000.0)).is_ok());
    // Números fora de 0 a 1 não entram como estão.
    p.operacoes[1].retrabalho = -3.0;
    p.operacoes[1].refugo = f64::NAN;
    let rede = p.rede().unwrap();
    assert_eq!(
        (
            rede.trechos[0].passos[1].retrabalho,
            rede.trechos[0].passos[1].refugo
        ),
        (0.0, 0.0)
    );
}

#[test]
fn fluxos_em_ordens_opostas_e_estacao_em_dois_grupos() {
    // Dois produtos que passam pelos mesmos dois postos em ordens opostas.
    let mut p = Projeto::novo("Oficina", ModeloFases::default());
    let a = p.novo_item("Eixo", TipoItem::Produto);
    let b = p.novo_item("Bucha", TipoItem::Produto);
    p.nova_operacao(a, "Tornear", "Torno", Dist::Const(3.0));
    p.nova_operacao(a, "Fresar", "Fresa", Dist::Const(2.0));
    p.nova_operacao(b, "Fresar", "Fresa", Dist::Const(2.0));
    p.nova_operacao(b, "Tornear", "Torno", Dist::Const(3.0));
    let rede = p.rede().unwrap();
    assert!(rede.linha.avisos.is_empty(), "a ordem de cada um é a dele");
    assert!(rede.niveis().iter().all(|n| *n < rede.grupos.len()));
    let r = p.simular(&corrida(10.0)).unwrap();
    assert!(r.produzidos > 0.99 * r.chegaram, "{r:?}");
    assert!(
        (r.recursos[0].atendidos - r.chegaram).abs() < 4.0,
        "todos passam pelo torno"
    );
    // A bucha ganha um segundo torno em paralelo: o torno fica em dois grupos, com duas
    // filas, e o modelo continua válido.
    p.operacoes[3].paralelas.push(Paralela {
        recurso: "Torno 2".into(),
        capacidade: 1,
        tempo: Dist::Const(3.0),
    });
    let rede = p.rede().unwrap();
    assert_eq!(rede.grupos.len(), 3);
    assert_eq!(rede.grupos[2].fila, "Fila Torno (2)");
    let (m, _) = p.gerar_modelo(&corrida(10.0)).unwrap();
    let liga = |de: &str, para: &str| m.connections.contains(&(de.to_string(), para.to_string()));
    assert!(liga("Fila Torno", "Torno") && liga("Fila Torno (2)", "Torno"));
    assert!(liga("Fila Torno (2)", "Torno 2"));
    assert_eq!(m.objects.iter().filter(|o| o.name == "Torno").count(), 1);
    let r = p.simular(&corrida(10.0)).unwrap();
    assert!(r.produzidos > 0.99 * r.chegaram, "{r:?}");
    // Um fluxo não passa duas vezes pela mesma estação: a segunda operação fica de fora,
    // com aviso.
    p.nova_operacao(a, "Tornear de novo", "Torno", Dist::Const(1.0));
    let rede = p.rede().unwrap();
    assert!(
        rede.linha
            .avisos
            .iter()
            .any(|x| x.chave == "passa_duas_vezes")
    );
    assert_eq!(rede.trechos[0].passos.len(), 2);
    // Um recurso com nome reservado não vira modelo.
    p.operacoes[0].recurso = "Refugo".into();
    assert!(p.gerar_modelo(&corrida(10.0)).is_err());
}

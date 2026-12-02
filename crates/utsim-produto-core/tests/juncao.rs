//! A montagem em paralelo: cada componente com roteiro é feito no trecho dele, ao mesmo
//! tempo que os outros, e todos se juntam (nas quantidades da estrutura) antes da primeira
//! operação do item que os recebe. O modelo gerado roda no motor e os números batem com a
//! conta.

use serde_json::json;
use utsim_core::{Dist, OutputRule};
use utsim_model::ObjectKind;
use utsim_produto_core::simulacao::{Config, REFUGO_DE_PECAS};
use utsim_produto_core::{Id, ModeloFases, Projeto, TipoItem, Troca};

fn corrida(intervalo: f64) -> Config {
    Config {
        intervalo,
        duracao: 40_000.0,
        replicacoes: 3,
        juncao: true,
        ..Default::default()
    }
}

/// Os nomes dos objetos do modelo, na ordem.
fn nomes(p: &Projeto, cfg: &Config) -> Vec<String> {
    let (m, _) = p.gerar_modelo(cfg).unwrap();
    m.objects.iter().map(|o| o.name.clone()).collect()
}

fn operacao(p: &mut Projeto, id: Id) -> &mut utsim_produto_core::Operacao {
    p.operacoes.iter_mut().find(|o| o.id == id).unwrap()
}

/// Uma bicicleta: um quadro soldado e duas rodas raiadas, montados no fim. Devolve o
/// projeto e as operações (soldar, raiar, montar).
fn bicicleta() -> (Projeto, [Id; 3]) {
    let mut p = Projeto::novo("Bike", ModeloFases::default());
    let bike = p.novo_item("Bicicleta", TipoItem::Produto);
    let quadro = p.novo_item("Quadro", TipoItem::Peca);
    let roda = p.novo_item("Roda", TipoItem::Montagem);
    p.adicionar_componente(bike, quadro, 1.0).unwrap();
    p.adicionar_componente(bike, roda, 2.0).unwrap();
    let soldar = p.nova_operacao(quadro, "Soldar", "Solda", Dist::Const(5.0));
    let raiar = p.nova_operacao(roda, "Raiar", "Rodas", Dist::Const(4.0));
    let montar = p.nova_operacao(bike, "Montar", "Montagem", Dist::Const(3.0));
    (p, [soldar, raiar, montar])
}

#[test]
fn o_quadro_e_as_duas_rodas_sao_feitos_ao_mesmo_tempo_e_se_juntam_na_montagem() {
    let (p, _) = bicicleta();
    // Sem a montagem em paralelo, é a linha em série de sempre: um trecho só.
    let serie = p.rede_com(false).unwrap();
    assert!(serie.em_serie() && !serie.tem_juncao());
    assert_eq!(serie.trechos.len(), 1);
    assert_eq!(serie.trechos[0].passos.len(), 3);

    // Com ela: o trecho da bicicleta (montar) recebe o do quadro e o das rodas, duas por
    // bicicleta.
    let rede = p.rede_com(true).unwrap();
    assert!(rede.tem_juncao() && !rede.em_serie());
    let resumo: Vec<(&str, Option<usize>, usize, usize)> = rede
        .trechos
        .iter()
        .map(|t| (t.nome.as_str(), t.pai, t.quantidade, t.passos.len()))
        .collect();
    assert_eq!(
        resumo,
        [
            ("Bicicleta", None, 1, 1),
            ("Quadro", Some(0), 1, 1),
            ("Roda", Some(0), 2, 1)
        ]
    );
    assert_eq!(rede.filhos(0), [1, 2]);
    assert_eq!(rede.vezes(), [1.0, 1.0, 2.0]);
    let estacoes: Vec<&str> = rede
        .linha
        .recursos
        .iter()
        .map(|r| r.nome.as_str())
        .collect();
    assert_eq!(estacoes, ["Montagem", "Solda", "Rodas"]);
    // A montagem fica depois da solda e das rodas, que ficam lado a lado.
    assert_eq!(rede.niveis(), [1, 0, 0]);
    // A carga conta as duas rodas: 2 × 4 ÷ 10.
    let cargas = rede.cargas(10.0);
    assert!((cargas[0] - 0.3).abs() < 1e-9 && (cargas[1] - 0.5).abs() < 1e-9);
    assert!((cargas[2] - 0.8).abs() < 1e-9, "{cargas:?}");

    // O modelo: o separador copia o pedido para o quadro e para as rodas (que viram duas
    // na entrada), e o combinador junta 1 quadro e 2 rodas antes da montagem.
    let cfg = corrida(10.0);
    let (m, avisos) = p.gerar_modelo(&cfg).unwrap();
    assert!(avisos.is_empty(), "{avisos:?}");
    let objeto = |nome: &str| m.objects.iter().find(|o| o.name == nome).unwrap();
    let para = |de: &str| -> Vec<&str> {
        m.connections
            .iter()
            .filter(|(a, _)| a == de)
            .map(|(_, b)| b.as_str())
            .collect()
    };
    let de = |ate: &str| -> Vec<&str> {
        m.connections
            .iter()
            .filter(|(_, b)| b == ate)
            .map(|(a, _)| a.as_str())
            .collect()
    };
    assert_eq!(para("Chegada"), ["Separar Bicicleta"]);
    let separar = objeto("Separar Bicicleta");
    let tipo = |nome: &str| serde_json::to_value(&objeto(nome).kind).unwrap();
    assert_eq!(
        tipo("Separar Bicicleta")["Separator"]["mode"],
        json!({ "Split": 3 })
    );
    assert_eq!(separar.output, OutputRule::RoundRobin);
    assert_eq!(
        para("Separar Bicicleta"),
        ["Pedidos Bicicleta", "Entrada Quadro", "Entrada Roda"]
    );
    // Uma unidade: a entrada é uma fila de passagem. Duas: um separador que faz a cópia.
    assert!(matches!(
        objeto("Entrada Quadro").kind,
        ObjectKind::Queue { .. }
    ));
    assert_eq!(
        tipo("Entrada Roda")["Separator"]["mode"],
        json!({ "Split": 2 })
    );
    assert_eq!(para("Entrada Quadro"), ["Fila Solda"]);
    assert_eq!(para("Entrada Roda"), ["Fila Rodas"]);
    assert_eq!(para("Solda"), ["Pronto Quadro"]);
    assert_eq!(para("Rodas"), ["Pronto Roda"]);
    let juntar = tipo("Juntar Bicicleta");
    assert_eq!(juntar["Combiner"]["components"], json!([1, 2]));
    assert_eq!(juntar["Combiner"]["mode"], json!("Join"));
    // A ordem das entradas do combinador é a das portas: o pedido, o quadro, as rodas.
    assert_eq!(
        de("Juntar Bicicleta"),
        ["Pedidos Bicicleta", "Pronto Quadro", "Pronto Roda"]
    );
    assert_eq!(para("Juntar Bicicleta"), ["Fila Montagem"]);
    assert_eq!(para("Montagem"), ["Saída"]);
    // A peça de cada trecho de componente é marcada na entrada.
    assert_eq!(
        objeto("Entrada Roda").on_entry.as_deref(),
        Some("item.peca = 3.0;")
    );
    assert_eq!(m.item_types[0].labels.get("peca"), Some(&1.0));

    // Rodando: tudo o que chega sai montado, as rodas passam duas vezes por bicicleta e a
    // ocupação bate com a conta.
    let r = p.simular(&cfg).unwrap();
    let rec = |nome: &str| r.recursos.iter().find(|x| x.nome == nome).unwrap();
    assert!(r.chegaram > 3000.0);
    assert!(r.produzidos > 0.99 * r.chegaram, "{r:?}");
    let rodas = rec("Rodas").atendidos / r.chegaram;
    assert!((rodas - 2.0).abs() < 0.02, "{rodas}");
    assert!((rec("Solda").atendidos - r.chegaram).abs() < 4.0);
    assert!((rec("Rodas").ocupacao - 0.8).abs() < 0.04);
    assert!((rec("Solda").ocupacao - 0.5).abs() < 0.03);
    assert!((rec("Montagem").ocupacao - 0.3).abs() < 0.03);
    assert_eq!((r.refugados, r.pecas_refugadas), (0.0, 0.0));

    // Em série, a mesma peça passa uma vez só pelas rodas: a montagem em paralelo é que
    // conta as duas.
    let serie = p
        .simular(&Config {
            juncao: false,
            ..cfg
        })
        .unwrap();
    let rodas = serie.recursos.iter().find(|x| x.nome == "Rodas").unwrap();
    assert!((rodas.atendidos - serie.chegaram).abs() < 4.0);
}

#[test]
fn um_componente_so_em_uma_unidade_segue_na_mesma_peca_sem_juncao() {
    // Cadeira ← Estrutura (1): cortar, soldar e montar são uma linha só.
    let mut p = Projeto::novo("Cadeira", ModeloFases::default());
    let cadeira = p.novo_item("Cadeira", TipoItem::Produto);
    let estrutura = p.novo_item("Estrutura", TipoItem::Montagem);
    p.adicionar_componente(cadeira, estrutura, 1.0).unwrap();
    p.nova_operacao(estrutura, "Cortar", "Serra", Dist::Const(3.0));
    p.nova_operacao(estrutura, "Soldar", "Solda", Dist::Const(5.0));
    p.nova_operacao(cadeira, "Montar", "Montagem", Dist::Const(4.0));
    let rede = p.rede_com(true).unwrap();
    assert!(!rede.tem_juncao() && rede.em_serie());
    assert_eq!(rede.trechos.len(), 1);
    let cfg = corrida(10.0);
    let sem = Config {
        juncao: false,
        ..cfg.clone()
    };
    assert_eq!(nomes(&p, &cfg), nomes(&p, &sem));
    assert_eq!(
        p.gerar_modelo(&cfg).unwrap().0,
        p.gerar_modelo(&sem).unwrap().0
    );

    // Duas estruturas por cadeira já pedem a junção, mesmo com um componente só.
    p.itens
        .iter_mut()
        .find(|i| i.id == cadeira)
        .unwrap()
        .componentes[0]
        .quantidade = 2.0;
    let rede = p.rede_com(true).unwrap();
    assert!(rede.tem_juncao());
    assert_eq!(rede.trechos[1].quantidade, 2);
    assert_eq!(rede.trechos[1].passos.len(), 2);
    let r = p.simular(&corrida(20.0)).unwrap();
    let serra = r.recursos.iter().find(|x| x.nome == "Serra").unwrap();
    assert!((serra.atendidos - 2.0 * r.chegaram).abs() < 6.0);
    assert!(r.produzidos > 0.99 * r.chegaram);
}

#[test]
fn dois_trechos_dividem_uma_estacao_cada_um_com_o_tempo_e_o_destino_dele() {
    // O quadro e as rodas são pintados na mesma cabine: 2 no quadro, 1 em cada roda.
    let (mut p, _) = bicicleta();
    let quadro = p.itens[1].id;
    let roda = p.itens[2].id;
    p.nova_operacao(quadro, "Pintar quadro", "Cabine", Dist::Const(2.0));
    p.nova_operacao(roda, "Pintar roda", "Cabine", Dist::Const(1.0));
    let rede = p.rede_com(true).unwrap();
    assert!(
        rede.linha.avisos.is_empty(),
        "cada trecho passa uma vez só pela cabine: {:?}",
        rede.linha.avisos
    );
    let cabine = rede
        .linha
        .recursos
        .iter()
        .position(|r| r.nome == "Cabine")
        .unwrap();
    assert_eq!(
        rede.linha.recursos[cabine].tempos,
        [None, Some(Dist::Const(2.0)), Some(Dist::Const(1.0))]
    );
    // (2 + 2 × 1) ÷ 10.
    assert!((rede.cargas(10.0)[cabine] - 0.4).abs() < 1e-9);

    let cfg = corrida(10.0);
    let (m, _) = p.gerar_modelo(&cfg).unwrap();
    let objeto = |nome: &str| m.objects.iter().find(|o| o.name == nome).unwrap();
    // A receita da cabine é pela peça, e a saída dela pela rota que a entrada do trecho
    // gravou.
    let ObjectKind::Processor {
        recipe: Some(receita),
        ..
    } = &objeto("Cabine").kind
    else {
        panic!("sem receita");
    };
    assert_eq!(receita.label, "peca");
    let tempos: Vec<(f64, &Dist)> = receita.times.iter().map(|t| (t.value, &t.time)).collect();
    assert_eq!(tempos, [(2.0, &Dist::Const(2.0)), (3.0, &Dist::Const(1.0))]);
    let rotulo = format!("rota_{}", cabine + 1);
    assert_eq!(objeto("Cabine").output, OutputRule::ByLabel(rotulo.clone()));
    assert_eq!(
        objeto("Entrada Quadro").on_entry.as_deref(),
        Some(format!("item.peca = 2.0; item.{rotulo} = 1.0;").as_str())
    );
    assert_eq!(
        objeto("Entrada Roda").on_entry.as_deref(),
        Some(format!("item.peca = 3.0; item.{rotulo} = 2.0;").as_str())
    );
    let para: Vec<&str> = m
        .connections
        .iter()
        .filter(|(a, _)| a == "Cabine")
        .map(|(_, b)| b.as_str())
        .collect();
    assert_eq!(para, ["Pronto Quadro", "Pronto Roda"]);

    let r = p.simular(&cfg).unwrap();
    let rec = |nome: &str| r.recursos.iter().find(|x| x.nome == nome).unwrap();
    assert!(r.produzidos > 0.99 * r.chegaram, "{r:?}");
    let pintadas = rec("Cabine").atendidos / r.chegaram;
    assert!((pintadas - 3.0).abs() < 0.03, "{pintadas}");
    assert!(
        (rec("Cabine").ocupacao - 0.4).abs() < 0.03,
        "{}",
        rec("Cabine").ocupacao
    );
}

#[test]
fn a_peca_refugada_num_componente_e_reposta_e_o_produto_nao_se_perde() {
    // Uma em cada cinco rodas raiadas vai para o refugo; outra entra no lugar.
    let (mut p, [_, raiar, _]) = bicicleta();
    operacao(&mut p, raiar).refugo = 0.2;
    let rede = p.rede_com(true).unwrap();
    assert!(rede.tem_refugo_de_pecas() && !rede.tem_refugo());
    // Cada roda pedida passa 1 ÷ 0,8 = 1,25 vez pelo posto.
    assert!((rede.visitas(2)[0] - 1.25).abs() < 1e-9);
    assert!((rede.comecos(2) - 1.25).abs() < 1e-9);
    let cargas = rede.cargas(20.0);
    assert!(
        (cargas[2] - 0.5).abs() < 1e-9,
        "2 × 1,25 × 4 ÷ 20: {cargas:?}"
    );

    let cfg = corrida(20.0);
    let (m, _) = p.gerar_modelo(&cfg).unwrap();
    let para = |de: &str| -> Vec<&str> {
        m.connections
            .iter()
            .filter(|(a, _)| a == de)
            .map(|(_, b)| b.as_str())
            .collect()
    };
    assert_eq!(para("Rodas"), ["Desvio Rodas"]);
    assert_eq!(para("Desvio Rodas"), ["Pronto Roda", "Repor Rodas"]);
    assert_eq!(para("Repor Rodas"), [REFUGO_DE_PECAS, "Fila Rodas"]);
    assert!(m.objects.iter().any(|o| o.name == REFUGO_DE_PECAS));
    assert!(!m.objects.iter().any(|o| o.name == "Refugo"));

    let r = p.simular(&cfg).unwrap();
    assert!(r.produzidos > 0.99 * r.chegaram, "{r:?}");
    assert_eq!(r.refugados, 0.0);
    // 2 rodas × 0,25 refugada por roda boa.
    let parte = r.pecas_refugadas / r.chegaram;
    assert!((0.44..0.56).contains(&parte), "{parte}");
    let rodas = r.recursos.iter().find(|x| x.nome == "Rodas").unwrap();
    assert!((rodas.atendidos / r.chegaram - 2.5).abs() < 0.08);
    assert!((rodas.ocupacao - 0.5).abs() < 0.03);

    // No trecho do produto, o refugo continua sendo a peça que sai da linha.
    let (mut p, [_, _, montar]) = bicicleta();
    operacao(&mut p, montar).refugo = 0.1;
    let rede = p.rede_com(true).unwrap();
    assert!(rede.tem_refugo() && !rede.tem_refugo_de_pecas());
    let r = p.simular(&corrida(10.0)).unwrap();
    let parte = r.refugados / r.chegaram;
    assert!((0.08..0.12).contains(&parte), "{parte}");
    assert_eq!(r.pecas_refugadas, 0.0);
}

#[test]
fn uma_submontagem_refugada_pede_os_componentes_dela_de_novo() {
    // Mesa ← Tampo (1) e Base (1); Base ← Pé (4) e Travessa (1). Uma em cada dez bases
    // soldadas é refugada: a base nova pede outros quatro pés e outra travessa.
    let mut p = Projeto::novo("Mesa", ModeloFases::default());
    let mesa = p.novo_item("Mesa", TipoItem::Produto);
    let tampo = p.novo_item("Tampo", TipoItem::Peca);
    let base = p.novo_item("Base", TipoItem::Montagem);
    let pe = p.novo_item("Pé", TipoItem::Peca);
    let travessa = p.novo_item("Travessa", TipoItem::Peca);
    p.adicionar_componente(mesa, tampo, 1.0).unwrap();
    p.adicionar_componente(mesa, base, 1.0).unwrap();
    p.adicionar_componente(base, pe, 4.0).unwrap();
    p.adicionar_componente(base, travessa, 1.0).unwrap();
    p.nova_operacao(tampo, "Lixar", "Lixadeira", Dist::Const(6.0));
    p.nova_operacao(pe, "Tornear", "Torno", Dist::Const(2.0));
    p.nova_operacao(travessa, "Cortar", "Serra", Dist::Const(3.0));
    let soldar = p.nova_operacao(base, "Soldar base", "Solda", Dist::Const(5.0));
    p.nova_operacao(mesa, "Montar", "Montagem", Dist::Const(4.0));
    operacao(&mut p, soldar).refugo = 0.1;

    let rede = p.rede_com(true).unwrap();
    let nomes_dos_trechos: Vec<(&str, Option<usize>, usize)> = rede
        .trechos
        .iter()
        .map(|t| (t.nome.as_str(), t.pai, t.quantidade))
        .collect();
    assert_eq!(
        nomes_dos_trechos,
        [
            ("Mesa", None, 1),
            ("Tampo", Some(0), 1),
            ("Base", Some(0), 1),
            ("Pé", Some(2), 4),
            ("Travessa", Some(2), 1)
        ]
    );
    // A base começa 1 ÷ 0,9 vez por mesa, e cada começo pede quatro pés.
    let vezes = rede.vezes();
    assert!((rede.comecos(2) - 1.0 / 0.9).abs() < 1e-9);
    assert!((vezes[3] - 4.0 / 0.9).abs() < 1e-9 && (vezes[4] - 1.0 / 0.9).abs() < 1e-9);
    // A base fica depois do pé e da travessa; a montagem, depois da base e do tampo, que
    // fica encostado nela.
    let nivel = |nome: &str| {
        let e = rede
            .linha
            .recursos
            .iter()
            .position(|r| r.nome == nome)
            .unwrap();
        let g = rede
            .grupos
            .iter()
            .position(|g| g.estacoes.contains(&e))
            .unwrap();
        rede.niveis()[g]
    };
    assert_eq!(
        [
            nivel("Torno"),
            nivel("Serra"),
            nivel("Solda"),
            nivel("Lixadeira"),
            nivel("Montagem")
        ],
        [0, 0, 1, 1, 2]
    );

    let cfg = corrida(20.0);
    let (m, _) = p.gerar_modelo(&cfg).unwrap();
    let para = |de: &str| -> Vec<&str> {
        m.connections
            .iter()
            .filter(|(a, _)| a == de)
            .map(|(_, b)| b.as_str())
            .collect()
    };
    // A base reposta recomeça no separador dela, que pede os pés e a travessa de novo.
    assert_eq!(para("Entrada Base"), ["Separar Base"]);
    assert_eq!(
        para("Separar Base"),
        ["Pedidos Base", "Entrada Pé", "Entrada Travessa"]
    );
    assert_eq!(para("Repor Solda"), [REFUGO_DE_PECAS, "Separar Base"]);
    assert_eq!(para("Juntar Base"), ["Fila Solda"]);
    assert_eq!(para("Desvio Solda"), ["Pronto Base", "Repor Solda"]);

    let r = p.simular(&cfg).unwrap();
    let rec = |nome: &str| r.recursos.iter().find(|x| x.nome == nome).unwrap();
    assert!(r.produzidos > 0.985 * r.chegaram, "{r:?}");
    let pes = rec("Torno").atendidos / r.chegaram;
    assert!((pes - 4.0 / 0.9).abs() < 0.12, "{pes}");
    let bases = rec("Solda").atendidos / r.chegaram;
    assert!((bases - 1.0 / 0.9).abs() < 0.04, "{bases}");
    assert!((rec("Lixadeira").atendidos - r.chegaram).abs() < 4.0);
    assert!((r.pecas_refugadas / r.chegaram - 0.111).abs() < 0.03);
    // A carga estimada do torno conta os pés repostos: 4 ÷ 0,9 × 2 ÷ 20.
    let cargas = rede.cargas(20.0);
    let torno = rede
        .linha
        .recursos
        .iter()
        .position(|x| x.nome == "Torno")
        .unwrap();
    assert!((cargas[torno] - 4.0 / 0.9 * 2.0 / 20.0).abs() < 1e-9);
    assert!((rec("Torno").ocupacao - cargas[torno]).abs() < 0.03);
}

#[test]
fn variantes_com_a_mesma_montagem_usam_a_mesma_juncao_e_as_outras_tem_a_delas() {
    // Duas cores da mesma bicicleta: a montagem é a mesma, só o tempo de montar muda.
    let (mut p, [_, _, montar]) = bicicleta();
    let bike = p.itens[0].id;
    let azul = p.nova_variante("Azul", bike);
    let verde = p.nova_variante("Verde", bike);
    operacao(&mut p, montar)
        .tempos_variante
        .push((verde, Dist::Const(3.5)));
    let rede = p.rede_com(true).unwrap();
    assert_eq!(rede.trechos.len(), 6);
    // Os trechos da segunda variante usam os nós da primeira.
    assert_eq!(rede.modelos(), [0, 0, 2, 3, 2, 3]);
    let cfg = corrida(10.0);
    let nomes_do_modelo = nomes(&p, &cfg);
    assert!(
        !nomes_do_modelo.iter().any(|n| n.ends_with("(2)")),
        "{nomes_do_modelo:?}"
    );
    assert_eq!(
        nomes_do_modelo
            .iter()
            .filter(|n| n.starts_with("Juntar"))
            .count(),
        1
    );
    let r = p.simular(&cfg).unwrap();
    assert!(r.produzidos > 0.99 * r.chegaram, "{r:?}");
    assert_eq!(r.fluxos.len(), 2);
    assert!(r.fluxos[0].produzidos > 0.0 && r.fluxos[1].produzidos > 0.0);
    let _ = azul;

    // Uma terceira variante troca a roda por outra, feita em outro posto: a junção dela é
    // outra.
    let roda = p.itens[2].id;
    let roda29 = p.novo_item("Roda 29", TipoItem::Montagem);
    p.nova_operacao(roda29, "Raiar 29", "Rodas 29", Dist::Const(6.0));
    let grande = p.nova_variante("Aro 29", bike);
    p.variantes
        .iter_mut()
        .find(|v| v.id == grande)
        .unwrap()
        .trocas
        .push(Troca {
            de: roda,
            para: Some(roda29),
        });
    let rede = p.rede_com(true).unwrap();
    assert_eq!(rede.trechos.len(), 9);
    assert_eq!(
        rede.modelos()[2],
        2,
        "a terceira variante tem a junção dela"
    );
    let nomes_do_modelo = nomes(&p, &cfg);
    for nome in [
        "Juntar Bicicleta",
        "Juntar Bicicleta (2)",
        "Entrada Quadro",
        "Entrada Quadro (2)",
        "Entrada Roda 29",
    ] {
        assert!(nomes_do_modelo.iter().any(|n| n == nome), "falta {nome}");
    }
    let (m, _) = p.gerar_modelo(&cfg).unwrap();
    // A chegada manda cada tipo para o separador dele.
    let chegada = m.objects.iter().find(|o| o.name == "Chegada").unwrap();
    assert_eq!(chegada.output, OutputRule::ByLabel("rota_0".into()));
    let rota: Vec<Option<&f64>> = m
        .item_types
        .iter()
        .map(|t| t.labels.get("rota_0"))
        .collect();
    assert_eq!(rota, [Some(&1.0), Some(&1.0), Some(&2.0)]);
    let r = p.simular(&cfg).unwrap();
    assert!(r.produzidos > 0.99 * r.chegaram, "{r:?}");
    let rec = |nome: &str| r.recursos.iter().find(|x| x.nome == nome).unwrap();
    // Um terço das bicicletas usa a roda 29, duas por bicicleta.
    let parte = rec("Rodas 29").atendidos / r.chegaram;
    assert!((0.6..0.74).contains(&parte), "{parte}");
    // A solda do quadro atende as três.
    assert!((rec("Solda").atendidos - r.chegaram).abs() < 5.0);
}

#[test]
fn um_item_sem_roteiro_so_agrupa_e_a_quantidade_quebrada_vira_inteira() {
    // Estante ← Kit (2, sem roteiro) ← Prateleira (3): seis prateleiras por estante.
    let mut p = Projeto::novo("Estante", ModeloFases::default());
    let estante = p.novo_item("Estante", TipoItem::Produto);
    let kit = p.novo_item("Kit", TipoItem::Montagem);
    let prateleira = p.novo_item("Prateleira", TipoItem::Peca);
    let lateral = p.novo_item("Lateral", TipoItem::Peca);
    p.adicionar_componente(estante, kit, 2.0).unwrap();
    p.adicionar_componente(kit, prateleira, 3.0).unwrap();
    p.adicionar_componente(estante, lateral, 2.5).unwrap();
    p.nova_operacao(prateleira, "Cortar", "Serra", Dist::Const(1.0));
    p.nova_operacao(lateral, "Furar", "Furadeira", Dist::Const(2.0));
    let montar = p.nova_operacao(estante, "Montar", "Montagem", Dist::Const(5.0));
    let rede = p.rede_com(true).unwrap();
    let trechos: Vec<(&str, usize)> = rede
        .trechos
        .iter()
        .map(|t| (t.nome.as_str(), t.quantidade))
        .collect();
    assert_eq!(trechos, [("Estante", 1), ("Prateleira", 6), ("Lateral", 3)]);
    let avisos: Vec<&str> = rede.linha.avisos.iter().map(|a| a.chave).collect();
    assert_eq!(avisos, ["quantidade_inteira"]);
    assert!(rede.linha.avisos[0].to_string().contains("Lateral"));

    // O retrabalho da montagem pedia para voltar ao corte da prateleira, que agora é de
    // outro trecho: refaz a própria montagem, com aviso.
    let cortar = p.operacoes[0].id;
    let op = operacao(&mut p, montar);
    op.retrabalho = 0.1;
    op.volta_para = Some(cortar);
    let serie = p.rede_com(false).unwrap();
    assert_eq!(serie.trechos[0].passos[2].volta, 0);
    assert!(serie.linha.avisos.is_empty());
    let rede = p.rede_com(true).unwrap();
    assert_eq!(rede.trechos[0].passos[0].volta, 0);
    assert!(
        rede.linha
            .avisos
            .iter()
            .any(|a| a.chave == "volta_outro_trecho")
    );
    let r = p.simular(&corrida(20.0)).unwrap();
    assert!(r.produzidos > 0.99 * r.chegaram, "{r:?}");
    let serra = r.recursos.iter().find(|x| x.nome == "Serra").unwrap();
    assert!((serra.atendidos / r.chegaram - 6.0).abs() < 0.1);
}

#[test]
fn o_produto_sem_roteiro_junta_os_componentes_e_sai() {
    let mut p = Projeto::novo("Par", ModeloFases::default());
    let par = p.novo_item("Par de luvas", TipoItem::Produto);
    let luva = p.novo_item("Luva", TipoItem::Peca);
    let etiqueta = p.novo_item("Etiqueta", TipoItem::Peca);
    p.adicionar_componente(par, luva, 2.0).unwrap();
    p.adicionar_componente(par, etiqueta, 1.0).unwrap();
    p.nova_operacao(luva, "Costurar", "Costura", Dist::Const(3.0));
    p.nova_operacao(etiqueta, "Imprimir", "Impressora", Dist::Const(1.0));
    let cfg = corrida(10.0);
    let (m, _) = p.gerar_modelo(&cfg).unwrap();
    let para = |de: &str| -> Vec<&str> {
        m.connections
            .iter()
            .filter(|(a, _)| a == de)
            .map(|(_, b)| b.as_str())
            .collect()
    };
    assert_eq!(para("Juntar Par de luvas"), ["Saída"]);
    let r = p.simular(&cfg).unwrap();
    assert!(r.produzidos > 0.99 * r.chegaram, "{r:?}");
    let costura = r.recursos.iter().find(|x| x.nome == "Costura").unwrap();
    assert!((costura.atendidos - 2.0 * r.chegaram).abs() < 8.0);
}

#[test]
fn ligar_a_montagem_em_paralelo_deixa_o_resultado_e_o_modelo_para_tras() {
    let (mut p, _) = bicicleta();
    let serie = Config {
        juncao: false,
        ..corrida(10.0)
    };
    // Desligada, a configuração grava como antes (sem o campo) e o resumo é o de sempre.
    let texto = serde_json::to_string(&serie).unwrap();
    assert!(!texto.contains("juncao"), "{texto}");
    let lida: Config = serde_json::from_str(&texto).unwrap();
    assert_eq!(lida, serie);
    let ligada = corrida(10.0);
    let lida: Config = serde_json::from_str(&serde_json::to_string(&ligada).unwrap()).unwrap();
    assert!(lida.juncao);
    assert_ne!(p.resumo_corrida(&serie), p.resumo_corrida(&ligada));

    p.simulacao = Some(serie.clone());
    assert!(!p.montagem_em_paralelo());
    let antes = p.resumo_simulacao();
    p.resultado = Some(p.simular(&serie).unwrap());
    assert!(!p.corrida_desatualizada());
    p.simulacao = Some(ligada);
    assert!(p.montagem_em_paralelo());
    assert!(p.corrida_desatualizada());
    assert_ne!(p.resumo_simulacao(), antes);
    // A rede do projeto segue a configuração guardada.
    assert!(p.rede().unwrap().tem_juncao());

    // Num modelo em série que já existe, os tempos vão como na linha em série e o app
    // avisa que o modelo não tem a junção.
    let (mut m, _) = p.gerar_modelo(&serie).unwrap();
    let avisos = p.atualizar_modelo(&mut m).unwrap();
    assert!(avisos.iter().any(|a| a.chave == "juncao_fora_do_modelo"));
}

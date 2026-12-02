//! A montagem em paralelo num modelo que já existe: os tempos vão por peça, as quantidades
//! da junção também, o leiaute fica, e o modelo atualizado roda no motor com os números do
//! produto. Num modelo sem a junção (ou com outra), o app grava o que dá e avisa.

use serde_json::json;
use utsim_core::{Dist, OutputRule};
use utsim_model::{Model, ObjectKind};
use utsim_produto_core::simulacao::Config;
use utsim_produto_core::{Id, ModeloFases, Projeto, TipoItem};

fn corrida(juncao: bool) -> Config {
    Config {
        intervalo: 20.0,
        duracao: 40_000.0,
        replicacoes: 2,
        juncao,
        ..Default::default()
    }
}

/// Uma bicicleta: um quadro soldado e duas rodas raiadas, montados no fim; o quadro e as
/// rodas passam pela mesma cabine de pintura. Devolve o projeto, os itens (bicicleta,
/// quadro, roda) e as operações (soldar, raiar, pintar roda, montar).
fn bicicleta() -> (Projeto, [Id; 3], [Id; 4]) {
    let mut p = Projeto::novo("Bike", ModeloFases::default());
    let bike = p.novo_item("Bicicleta", TipoItem::Produto);
    let quadro = p.novo_item("Quadro", TipoItem::Peca);
    let roda = p.novo_item("Roda", TipoItem::Montagem);
    p.adicionar_componente(bike, quadro, 1.0).unwrap();
    p.adicionar_componente(bike, roda, 2.0).unwrap();
    let soldar = p.nova_operacao(quadro, "Soldar", "Solda", Dist::Const(5.0));
    p.nova_operacao(quadro, "Pintar quadro", "Cabine", Dist::Const(2.0));
    let raiar = p.nova_operacao(roda, "Raiar", "Rodas", Dist::Const(4.0));
    let pintar = p.nova_operacao(roda, "Pintar roda", "Cabine", Dist::Const(1.0));
    let montar = p.nova_operacao(bike, "Montar", "Montagem", Dist::Const(3.0));
    p.simulacao = Some(corrida(true));
    (p, [bike, quadro, roda], [soldar, raiar, pintar, montar])
}

fn operacao(p: &mut Projeto, id: Id) -> &mut utsim_produto_core::Operacao {
    p.operacoes.iter_mut().find(|o| o.id == id).unwrap()
}

fn tipo(m: &Model, nome: &str) -> serde_json::Value {
    serde_json::to_value(&m.objects.iter().find(|o| o.name == nome).unwrap().kind).unwrap()
}

fn objeto<'a>(m: &'a Model, nome: &str) -> &'a utsim_model::ObjectDef {
    m.objects.iter().find(|o| o.name == nome).unwrap()
}

/// Quantas peças o nó atendeu, por chegada, na média das replicações.
fn por_chegada(m: &Model, no: &str) -> f64 {
    let corridas = m.run_replications().unwrap();
    let total = |nome: &str| -> f64 {
        corridas
            .iter()
            .map(|r| r.block(nome).unwrap().output as f64)
            .sum()
    };
    total(no) / total("Chegada")
}

#[test]
fn os_tempos_e_as_quantidades_da_juncao_vao_para_o_modelo_e_o_leiaute_fica() {
    let (mut p, [bike, _, _], [soldar, raiar, pintar, _]) = bicicleta();
    let (mut m, _) = p.gerar_modelo(&corrida(true)).unwrap();
    // Quem usa o simulador arruma o leiaute e põe uma equipe: isso fica.
    let posicao = [42.0, 7.0, 0.0];
    m.objects
        .iter_mut()
        .find(|o| o.name == "Rodas")
        .unwrap()
        .position = posicao;
    m.objects
        .iter_mut()
        .find(|o| o.name == "Juntar Bicicleta")
        .unwrap()
        .position = [1.0, 2.0, 0.0];

    // O produto muda: tempos novos, a pintura da roda mais lenta e três rodas.
    operacao(&mut p, soldar).tempo = Dist::Const(6.0);
    operacao(&mut p, raiar).tempo = Dist::Const(3.0);
    operacao(&mut p, pintar).tempo = Dist::Const(1.5);
    p.itens
        .iter_mut()
        .find(|i| i.id == bike)
        .unwrap()
        .componentes[1]
        .quantidade = 3.0;
    let avisos = p.atualizar_modelo(&mut m).unwrap();
    assert!(avisos.is_empty(), "{avisos:?}");

    // Os tempos: direto no processador, ou na receita por peça na estação dividida.
    assert_eq!(
        tipo(&m, "Solda")["Processor"]["process"],
        json!({ "Const": 6.0 })
    );
    assert_eq!(
        tipo(&m, "Rodas")["Processor"]["process"],
        json!({ "Const": 3.0 })
    );
    let receita = &tipo(&m, "Cabine")["Processor"]["recipe"];
    assert_eq!(receita["label"], json!("peca"));
    assert_eq!(
        receita["times"],
        json!([
            { "value": 2.0, "time": { "Const": 2.0 } },
            { "value": 3.0, "time": { "Const": 1.5 } }
        ])
    );
    // As quantidades da junção: três cópias na entrada da roda, três rodas no combinador.
    assert_eq!(
        tipo(&m, "Entrada Roda")["Separator"]["mode"],
        json!({ "Split": 3 })
    );
    assert_eq!(
        tipo(&m, "Juntar Bicicleta")["Combiner"]["components"],
        json!([1, 3])
    );
    // O leiaute fica.
    assert_eq!(objeto(&m, "Rodas").position, posicao);
    assert_eq!(objeto(&m, "Juntar Bicicleta").position, [1.0, 2.0, 0.0]);
    // E o modelo atualizado é o que seria gerado agora, fora o leiaute.
    let (mut gerado, _) = p.gerar_modelo(&corrida(true)).unwrap();
    for o in &mut gerado.objects {
        o.position = objeto(&m, &o.name).position;
    }
    assert_eq!(gerado, m);

    // Rodando o modelo atualizado: três rodas por bicicleta passam pelo posto e pela cabine.
    let rodas = por_chegada(&m, "Rodas");
    assert!((rodas - 3.0).abs() < 0.03, "{rodas}");
    let pintadas = por_chegada(&m, "Cabine");
    assert!((pintadas - 4.0).abs() < 0.04, "{pintadas}");
}

#[test]
fn as_fracoes_dos_desvios_vao_para_o_modelo_com_e_sem_juncao() {
    // Com a junção: refugo na roda (reposta) e retrabalho na montagem.
    let (mut p, _, [_, raiar, _, montar]) = bicicleta();
    operacao(&mut p, raiar).refugo = 0.1;
    operacao(&mut p, montar).retrabalho = 0.05;
    let (mut m, _) = p.gerar_modelo(&corrida(true)).unwrap();
    operacao(&mut p, raiar).refugo = 0.2;
    operacao(&mut p, montar).retrabalho = 0.1;
    let avisos = p.atualizar_modelo(&mut m).unwrap();
    assert!(avisos.is_empty(), "{avisos:?}");
    let pesos = |m: &Model, nome: &str| match &objeto(m, nome).output {
        OutputRule::Weighted(w) => w.clone(),
        outra => panic!("{nome}: {outra:?}"),
    };
    let rodas = pesos(&m, "Desvio Rodas");
    assert!((rodas[0] - 0.8).abs() < 1e-9 && (rodas[1] - 0.2).abs() < 1e-9);
    let montagem = pesos(&m, "Desvio Montagem");
    assert!((montagem[0] - 0.9).abs() < 1e-9 && (montagem[1] - 0.1).abs() < 1e-9);
    // Cada roda boa custa 1 ÷ 0,8 = 1,25 passagem; duas por bicicleta.
    let raiadas = por_chegada(&m, "Rodas");
    assert!((raiadas - 2.5).abs() < 0.08, "{raiadas}");

    // Sem a junção, a mesma coisa na linha em série.
    let (mut p, _, [_, raiar, _, _]) = bicicleta();
    p.simulacao = Some(corrida(false));
    operacao(&mut p, raiar).refugo = 0.1;
    let (mut m, _) = p.gerar_modelo(&corrida(false)).unwrap();
    operacao(&mut p, raiar).refugo = 0.3;
    let avisos = p.atualizar_modelo(&mut m).unwrap();
    assert!(
        avisos.iter().all(|a| a.chave == "passa_duas_vezes"),
        "{avisos:?}"
    );
    let rodas = pesos(&m, "Desvio Rodas");
    assert!((rodas[0] - 0.7).abs() < 1e-9 && (rodas[1] - 0.3).abs() < 1e-9);
}

#[test]
fn uma_juncao_que_mudou_de_forma_fica_como_estava_e_o_app_avisa() {
    // Uma roda só por bicicleta: a entrada deixa de copiar (vira uma fila de passagem), o
    // que o modelo não sabe trocar sem mexer nas ligações.
    let (mut p, [bike, _, _], [_, raiar, _, _]) = bicicleta();
    let (mut m, _) = p.gerar_modelo(&corrida(true)).unwrap();
    let antes_juntar = tipo(&m, "Juntar Bicicleta");
    p.itens
        .iter_mut()
        .find(|i| i.id == bike)
        .unwrap()
        .componentes[1]
        .quantidade = 1.0;
    operacao(&mut p, raiar).tempo = Dist::Const(2.5);
    let avisos = p.atualizar_modelo(&mut m).unwrap();
    let diferentes: Vec<String> = avisos
        .iter()
        .filter(|a| a.chave == "juncao_diferente")
        .map(|a| a.args[0].1.clone())
        .collect();
    assert_eq!(diferentes, ["Entrada Roda"]);
    assert!(avisos[0].to_string().contains("Entrada Roda"));
    // Nada da junção muda (meia junção trocada deixaria rodas sobrando), mas os tempos sim.
    assert_eq!(tipo(&m, "Juntar Bicicleta"), antes_juntar);
    assert_eq!(
        tipo(&m, "Entrada Roda")["Separator"]["mode"],
        json!({ "Split": 2 })
    );
    assert_eq!(
        tipo(&m, "Rodas")["Processor"]["process"],
        json!({ "Const": 2.5 })
    );

    // Um componente novo pede uma entrada que o modelo não tem.
    let (mut p, [bike, _, _], _) = bicicleta();
    let (mut m, _) = p.gerar_modelo(&corrida(true)).unwrap();
    let selim = p.novo_item("Selim", TipoItem::Peca);
    p.adicionar_componente(bike, selim, 1.0).unwrap();
    p.nova_operacao(selim, "Costurar", "Costura", Dist::Const(2.0));
    let avisos = p.atualizar_modelo(&mut m).unwrap();
    let chaves: Vec<(&str, String)> = avisos
        .iter()
        .map(|a| {
            (
                a.chave,
                a.args.first().map_or(String::new(), |x| x.1.clone()),
            )
        })
        .collect();
    assert!(
        chaves.contains(&("sem_processador", "Costura".into())),
        "{chaves:?}"
    );
    assert!(chaves.contains(&("juncao_diferente", "Entrada Selim".into())));
    assert!(chaves.contains(&("juncao_diferente", "Separar Bicicleta".into())));
    m.validate().unwrap();
}

#[test]
fn num_modelo_sem_a_juncao_os_tempos_vao_como_na_linha_em_serie() {
    let (mut p, _, [_, raiar, _, _]) = bicicleta();
    // O modelo foi gerado em série; depois a montagem em paralelo foi ligada no produto.
    let (mut m, _) = p.gerar_modelo(&corrida(false)).unwrap();
    operacao(&mut p, raiar).tempo = Dist::Const(3.0);
    let avisos = p.atualizar_modelo(&mut m).unwrap();
    let chaves: Vec<&str> = avisos.iter().map(|a| a.chave).collect();
    // Na linha em série, a mesma peça passa duas vezes pela cabine (o aviso de sempre).
    assert_eq!(chaves, ["juncao_fora_do_modelo", "passa_duas_vezes"]);
    assert_eq!(
        tipo(&m, "Rodas")["Processor"]["process"],
        json!({ "Const": 3.0 })
    );
    // A cabine pinta a mesma peça duas vezes na linha em série: só a primeira conta.
    assert_eq!(
        tipo(&m, "Cabine")["Processor"]["process"],
        json!({ "Const": 2.0 })
    );
    assert!(!m.item_types[0].labels.contains_key("peca"));
    assert!(!m.objects.iter().any(|o| o.name.starts_with("Juntar")));

    // O contrário: o modelo tem a junção e o produto voltou para a linha em série.
    let (mut p, _, [_, raiar, _, _]) = bicicleta();
    let (mut m, _) = p.gerar_modelo(&corrida(true)).unwrap();
    p.simulacao = Some(corrida(false));
    operacao(&mut p, raiar).tempo = Dist::Const(3.5);
    let avisos = p.atualizar_modelo(&mut m).unwrap();
    assert!(avisos.iter().any(|a| a.chave == "juncao_so_no_modelo"));
    assert_eq!(
        tipo(&m, "Rodas")["Processor"]["process"],
        json!({ "Const": 3.5 })
    );
    m.validate().unwrap();
}

#[test]
fn o_arquivo_do_modelo_e_atualizado_com_a_juncao() {
    let dir = tempfile::tempdir().unwrap();
    let ron = dir.path().join("bike.ron");
    let (mut p, _, [_, raiar, _, _]) = bicicleta();
    utsim_produto_core::simulacao::exportar(&p, &corrida(true), &ron, None).unwrap();
    operacao(&mut p, raiar).tempo = Dist::Const(3.25);
    let avisos = utsim_produto_core::simulacao::atualizar_arquivo(&p, &ron, None).unwrap();
    assert!(avisos.is_empty(), "{avisos:?}");
    let texto = std::fs::read_to_string(&ron).unwrap();
    let m = Model::parse_in(&texto, Some(dir.path())).unwrap();
    let ObjectKind::Processor { process, .. } = &objeto(&m, "Rodas").kind else {
        panic!("Rodas não é processador");
    };
    assert_eq!(process, &Dist::Const(3.25));
    assert!(objeto(&m, "Juntar Bicicleta").kind != ObjectKind::Sink);
}

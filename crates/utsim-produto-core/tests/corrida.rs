//! A simulação feita no app (`Projeto::simular`): a linha dos roteiros roda no motor do
//! simulador e devolve produção, atravessamento, ocupação e filas.

use utsim_core::Dist;
use utsim_produto_core::simulacao::Config;
use utsim_produto_core::{ModeloFases, Projeto, TipoItem};

/// Uma linha de dois recursos: a serra folgada e a solda mais carregada.
fn linha() -> Projeto {
    let mut p = Projeto::novo("Bike", ModeloFases::default());
    let bike = p.novo_item("Bicicleta", TipoItem::Produto);
    let quadro = p.novo_item("Quadro", TipoItem::Peca);
    p.adicionar_componente(bike, quadro, 1.0).unwrap();
    p.nova_operacao(quadro, "Cortar", "Serra", Dist::Const(2.0));
    p.nova_operacao(quadro, "Soldar", "Solda", Dist::Const(6.0));
    p
}

fn corrida() -> Config {
    Config {
        intervalo: 10.0,
        duracao: 20_000.0,
        aquecimento: 0.0,
        replicacoes: 3,
        destino: String::new(),
        juncao: false,
    }
}

#[test]
fn a_linha_roda_e_devolve_o_que_cada_recurso_fez() {
    let p = linha();
    let cfg = corrida();
    let r = p.simular(&cfg).unwrap();
    assert_eq!(r.replicacoes, 3);
    assert_eq!(r.janela, 20_000.0);
    // Chegada exponencial de média 10: cerca de 2000 por corrida, e a linha dá conta.
    assert!((1700.0..2300.0).contains(&r.chegaram), "{}", r.chegaram);
    assert!(r.produzidos > 0.97 * r.chegaram, "{r:?}");
    assert!(r.produzidos_min <= r.produzidos && r.produzidos <= r.produzidos_max);
    assert!(!r.saturada());
    // A ocupação medida fica perto da carga (tempo ÷ intervalo): 20 % e 60 %.
    let (serra, solda) = (&r.recursos[0], &r.recursos[1]);
    assert_eq!(
        (serra.nome.as_str(), solda.nome.as_str()),
        ("Serra", "Solda")
    );
    assert!((0.17..0.23).contains(&serra.ocupacao), "{}", serra.ocupacao);
    assert!((0.55..0.65).contains(&solda.ocupacao), "{}", solda.ocupacao);
    assert_eq!(r.gargalo().unwrap().nome, "Solda");
    // Quem passa espera mais na fila do gargalo, e o atravessamento é maior que o processo.
    assert!(solda.espera > serra.espera);
    assert!(solda.fila_maxima >= 1.0);
    assert!(r.atravessamento > 8.0, "{}", r.atravessamento);
    assert!(r.atravessamento_maximo >= r.atravessamento);
    let cadencia = r.intervalo_de_saida().unwrap();
    assert!((9.0..11.5).contains(&cadencia), "{cadencia}");
    // A mesma corrida dá o mesmo resultado.
    assert_eq!(p.simular(&cfg).unwrap(), r);
}

#[test]
fn a_linha_que_nao_da_conta_aparece_como_saturada() {
    let p = linha();
    // Chega um a cada 4 e a solda leva 6: a fila cresce a corrida inteira.
    let cfg = Config {
        intervalo: 4.0,
        ..corrida()
    };
    let r = p.simular(&cfg).unwrap();
    assert!(r.saturada(), "{r:?}");
    let solda = r.gargalo().unwrap();
    assert_eq!(solda.nome, "Solda");
    assert!(solda.ocupacao > 0.98);
    assert!(solda.fila_maxima > 100.0);
    assert!(r.em_processo > 100.0);
    // Com duas soldas, dá conta de novo.
    let mut p2 = p.clone();
    p2.operacoes[1].capacidade = 2;
    let r2 = p2.simular(&cfg).unwrap();
    assert!(!r2.saturada(), "{r2:?}");
    assert!(r2.produzidos > r.produzidos);
}

#[test]
fn o_resultado_fica_para_tras_quando_os_roteiros_ou_a_corrida_mudam() {
    let mut p = linha();
    let cfg = corrida();
    p.simulacao = Some(cfg.clone());
    assert!(!p.corrida_desatualizada(), "sem resultado, nada para trás");
    p.resultado = Some(p.simular(&cfg).unwrap());
    assert!(!p.corrida_desatualizada());
    // O resultado é gravado com o projeto.
    let lido = Projeto::de_json(&p.para_json()).unwrap();
    assert_eq!(lido.resultado, p.resultado);
    // Mudou um tempo: para trás.
    p.operacoes[0].tempo = Dist::Const(3.0);
    assert!(p.corrida_desatualizada());
    p.operacoes[0].tempo = Dist::Const(2.0);
    assert!(!p.corrida_desatualizada());
    // Mudou a corrida: para trás.
    p.simulacao.as_mut().unwrap().intervalo = 8.0;
    assert!(p.corrida_desatualizada());
}

#[test]
fn com_variantes_o_resultado_separa_cada_uma() {
    let mut p = linha();
    let bike = p.itens[0].id;
    let a = p.nova_variante("Aro 26", bike);
    let b = p.nova_variante("Aro 29", bike);
    p.variantes.iter_mut().find(|v| v.id == a).unwrap().demanda = 3.0;
    p.variantes.iter_mut().find(|v| v.id == b).unwrap().demanda = 1.0;
    // A solda demora mais no aro 29.
    p.operacoes[1].tempos_variante.push((b, Dist::Const(8.0)));
    let r = p.simular(&corrida()).unwrap();
    assert_eq!(r.fluxos.len(), 2);
    let (f26, f29) = (&r.fluxos[0], &r.fluxos[1]);
    assert_eq!((f26.nome.as_str(), f29.nome.as_str()), ("Aro 26", "Aro 29"));
    // A demanda é 3 para 1, e a soma das variantes é a saída.
    assert!(f26.produzidos > 2.4 * f29.produzidos, "{r:?}");
    assert!((f26.produzidos + f29.produzidos - r.produzidos).abs() < 1.0);
    assert!(f29.atravessamento > f26.atravessamento);
    // Sem variantes não há o que separar.
    assert!(linha().simular(&corrida()).unwrap().fluxos.is_empty());
    // Sem linha, o erro diz o que falta.
    let vazio = Projeto::novo("Vazio", ModeloFases::default());
    assert!(vazio.simular(&corrida()).is_err());
}

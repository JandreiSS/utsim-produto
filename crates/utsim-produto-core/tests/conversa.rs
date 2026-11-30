//! O estudo que entra num projeto (`Projeto::juntar`) e as ferramentas conversando: a casa da
//! qualidade que leva aos requisitos, a especificação que cria a característica crítica e a
//! evidência que o projeto dá ao checklist dos portões.

use std::collections::HashSet;

use utsim_core::Dist;
use utsim_produto_core::evidencia::Regra;
use utsim_produto_core::juntar::FasesJuntadas;
use utsim_produto_core::ligacoes::{AlvoLido, ler_alvo};
use utsim_produto_core::requisitos::{
    Especificacao, EstadoRequisito, MetodoVerificacao, Resultado, Verificacao,
};
use utsim_produto_core::{
    EstudoCapacidade, Ferramenta, Id, ModeloFases, Projeto, TipoItem, TipoRequisito,
};

fn fases() -> ModeloFases {
    ModeloFases::com(&[
        ("Ideia", "Escopo", &["Cliente-alvo definido"]),
        ("Projeto", "Estrutura", &["Roteiros definidos"]),
    ])
}

/// Todos os ids do projeto, para conferir que nenhum se repete.
fn ids(p: &Projeto) -> Vec<Id> {
    let mut v = Vec::new();
    for r in &p.requisitos {
        v.push(r.id);
        v.extend(r.especificacoes.iter().map(|e| e.id));
        v.extend(r.verificacoes.iter().map(|x| x.id));
    }
    v.extend(p.mudancas.iter().map(|x| x.id));
    v.extend(p.itens.iter().map(|x| x.id));
    v.extend(p.variantes.iter().map(|x| x.id));
    v.extend(p.operacoes.iter().map(|x| x.id));
    v.extend(p.caracteristicas.iter().map(|x| x.id));
    v
}

fn sem_repetidos<T: std::hash::Hash + Eq + Clone>(v: &[T]) -> bool {
    v.iter().cloned().collect::<HashSet<T>>().len() == v.len()
}

/// Um estudo de requisitos: um do cliente, um técnico abaixo dele com especificação e
/// verificação.
fn estudo_requisitos() -> Projeto {
    let mut e = Projeto::estudo(Ferramenta::Requisitos, fases());
    let leve = e.novo_requisito(TipoRequisito::Cliente, "Leve");
    let massa = e.novo_requisito(TipoRequisito::Tecnico, "Massa até 12 kg");
    e.definir_pai(massa, Some(leve)).unwrap();
    let (s, v) = (e.novo_id(), e.novo_id());
    let r = e.requisito_mut(massa).unwrap();
    r.especificacoes.push(Especificacao {
        id: s,
        descricao: "Massa".into(),
        lse: Some(12.0),
        unidade: "kg".into(),
        ..Default::default()
    });
    r.verificacoes.push(Verificacao {
        id: v,
        especificacao: Some(s),
        metodo: MetodoVerificacao::Teste,
        resultado: Resultado::Passou,
        ..Default::default()
    });
    e
}

#[test]
fn o_estudo_de_requisitos_entra_no_projeto_com_as_ligacoes() {
    let mut p = Projeto::novo("Bike", fases());
    let ja = p.novo_requisito(TipoRequisito::Cliente, "Barata");
    let e = estudo_requisitos();
    assert!(e.fases.fases.is_empty(), "estudo de requisitos sem fases");
    let antes = p.requisitos.len();
    let feito = p.juntar(&e);
    assert_eq!(feito.requisitos, 2);
    assert_eq!(feito.total(), 2);
    assert_eq!(feito.fases, FasesJuntadas::Nada);
    assert_eq!(p.requisitos.len(), antes + 2);
    // O que já estava fica igual, com o código dele; o que veio com o mesmo código ganha outro.
    assert_eq!(p.requisito(ja).unwrap().codigo, "RC-001");
    let leve = p.requisitos.iter().find(|r| r.titulo == "Leve").unwrap();
    assert_eq!(leve.codigo, "RC-002");
    let massa = p
        .requisitos
        .iter()
        .find(|r| r.titulo == "Massa até 12 kg")
        .unwrap();
    // A hierarquia e a verificação da especificação continuam ligadas, nos ids novos.
    assert_eq!(massa.pai, Some(leve.id));
    assert_eq!(
        massa.verificacoes[0].especificacao,
        Some(massa.especificacoes[0].id)
    );
    assert!(sem_repetidos(&ids(&p)));
    assert_eq!(p.lacunas().verificados, vec![massa.id]);
    // Juntar o mesmo estudo de novo traz outra cópia, sem repetir id nem código.
    p.juntar(&e);
    assert!(sem_repetidos(&ids(&p)));
    let codigos: Vec<_> = p.requisitos.iter().map(|r| r.codigo.clone()).collect();
    assert!(sem_repetidos(&codigos), "{codigos:?}");
    // O projeto continua sendo um projeto.
    assert_eq!(p.ferramenta, None);
    assert_eq!(p.fases.fases.len(), 2);
}

#[test]
fn a_casa_que_entra_fica_depois_da_que_ja_estava() {
    let mut p = Projeto::novo("Bike", fases());
    p.qfd.concorrentes = vec!["Nós".into(), "Marca A".into()];
    p.qfd.adicionar_necessidade("Barata", 2, None);
    p.qfd.adicionar_tecnica("Custo");
    p.qfd.ciclar_relacao(0, 0);
    let importancia_antes = p.qfd.importancia();

    let mut e = Projeto::estudo(Ferramenta::Qfd, fases());
    e.qfd.concorrentes = vec!["Nosso produto".into(), "Marca B".into(), "Marca A".into()];
    e.qfd.adicionar_necessidade("Leve", 5, None);
    e.qfd.adicionar_necessidade("Resistente", 4, None);
    e.qfd.adicionar_tecnica("Massa");
    e.qfd.adicionar_tecnica("Espessura");
    for _ in 0..3 {
        e.qfd.ciclar_relacao(0, 0); // 9
    }
    e.qfd.ciclar_relacao(1, 1); // 1
    e.qfd.ciclar_correlacao(0, 1);
    e.qfd.necessidades[0].avaliacoes = vec![4, 2, 5];
    let (rel, corr) = (e.qfd.relacao(0, 0), e.qfd.correlacao(0, 1));
    assert_eq!(rel, 9);

    let feito = p.juntar(&e);
    assert_eq!((feito.necessidades, feito.tecnicas), (2, 2));
    assert_eq!(p.qfd.necessidades.len(), 3);
    assert_eq!(p.qfd.tecnicas.len(), 3);
    // As relações e o telhado que vieram estão no bloco novo; o bloco antigo não mudou.
    assert_eq!(p.qfd.relacao(1, 1), rel);
    assert_eq!(p.qfd.relacao(2, 2), 1);
    assert_eq!(p.qfd.correlacao(1, 2), corr);
    assert_eq!(p.qfd.relacao(0, 1), 0);
    assert_eq!(p.qfd.relacao(1, 0), 0);
    assert_eq!(p.qfd.importancia()[0], importancia_antes[0]);
    assert_eq!(p.qfd.importancia()[1], 45.0);
    // Os avaliados casam pelo nome: o nosso é sempre o primeiro, "Marca A" já existia.
    assert_eq!(p.qfd.concorrentes, vec!["Nós", "Marca A", "Marca B"]);
    assert_eq!(p.qfd.necessidades[1].avaliacoes, vec![4, 5, 2]);
    assert_eq!(p.qfd.necessidades[0].avaliacoes.len(), 3);
}

#[test]
fn a_linha_que_entra_continua_simulavel() {
    let mut p = Projeto::novo("Fábrica", fases());
    let antigo = p.novo_item("Cadeira", TipoItem::Produto);
    p.nova_operacao(antigo, "Montar", "Bancada", Dist::Const(5.0));

    let mut e = Projeto::estudo(Ferramenta::Simulacao, fases());
    let bike = e.novo_item("Bicicleta", TipoItem::Produto);
    let quadro = e.novo_item("Quadro", TipoItem::Peca);
    let roda = e.novo_item("Roda 29", TipoItem::Montagem);
    e.adicionar_componente(bike, quadro, 1.0).unwrap();
    let solda = e.nova_operacao(quadro, "Soldar", "Solda", Dist::Const(6.0));
    e.nova_operacao(bike, "Montar", "Montagem", Dist::Const(8.0));
    let v = e.nova_variante("Aro 29", bike);
    e.variantes[0].extras.push(utsim_produto_core::Componente {
        item: roda,
        quantidade: 2.0,
    });
    e.operacoes[0].tempos_variante.push((v, Dist::Const(7.0)));
    let c = e.nova_caracteristica("Comprimento", 500.0, Some(498.0), Some(502.0));
    let car = e.caracteristicas.iter_mut().find(|x| x.id == c).unwrap();
    car.operacao = Some(solda);
    car.item = Some(quadro);
    assert_eq!(e.itens[0].codigo, "IT-001");

    let feito = p.juntar(&e);
    assert_eq!(
        (
            feito.itens,
            feito.variantes,
            feito.operacoes,
            feito.caracteristicas
        ),
        (3, 1, 2, 1)
    );
    assert!(sem_repetidos(&ids(&p)));
    let codigos: Vec<_> = p.itens.iter().map(|i| i.codigo.clone()).collect();
    assert!(sem_repetidos(&codigos), "{codigos:?}");
    // Cada ligação aponta para o item que veio junto, não para o que já estava.
    let bike = p.itens.iter().find(|i| i.nome == "Bicicleta").unwrap();
    let quadro = p.itens.iter().find(|i| i.nome == "Quadro").unwrap();
    let roda = p.itens.iter().find(|i| i.nome == "Roda 29").unwrap();
    assert_eq!(bike.componentes[0].item, quadro.id);
    let var = &p.variantes[0];
    assert_eq!(var.produto, bike.id);
    assert_eq!(var.extras[0].item, roda.id);
    let solda = p.operacoes.iter().find(|o| o.nome == "Soldar").unwrap();
    assert_eq!(solda.item, quadro.id);
    assert_eq!(solda.tempos_variante[0].0, var.id);
    let car = &p.caracteristicas[0];
    assert_eq!((car.operacao, car.item), (Some(solda.id), Some(quadro.id)));
    // A linha do projeto agora tem os dois produtos, e gera o modelo.
    let l = p.linha().unwrap();
    assert_eq!(l.fluxos.len(), 2);
    assert!(l.recursos.iter().any(|r| r.nome == "Solda"));
    assert!(p.gerar_modelo(&Default::default()).is_ok());
}

#[test]
fn as_fases_do_estudo_so_trocam_fases_intocadas() {
    let mut e = Projeto::estudo(Ferramenta::Fases, fases());
    e.fases.fases[0].nome = "Descoberta".into();
    e.fases.fases[0].checklist[0].ok = true;
    // Projeto com as fases como vieram: dão lugar às do estudo.
    let mut p = Projeto::novo("Bike", fases());
    assert!(p.fases.intocado());
    assert_eq!(p.juntar(&e).fases, FasesJuntadas::Trocadas);
    assert_eq!(p.fases.fases[0].nome, "Descoberta");
    // Projeto com trabalho nas fases: ficam como estão.
    let mut p = Projeto::novo("Bike", fases());
    p.fases.fases[0].checklist[0].ok = true;
    assert!(!p.fases.intocado());
    let feito = p.juntar(&e);
    assert_eq!(feito.fases, FasesJuntadas::Mantidas);
    assert_eq!(feito.total(), 0);
    assert_eq!(p.fases.fases[0].nome, "Ideia");
    // Um estudo de outra ferramenta nunca mexe nas fases.
    let mut p = Projeto::novo("Bike", fases());
    assert_eq!(p.juntar(&estudo_requisitos()).fases, FasesJuntadas::Nada);
    assert_eq!(p.fases.fases[0].nome, "Ideia");
}

#[test]
fn o_estudo_vira_projeto() {
    let mut e = estudo_requisitos();
    e.virar_projeto(fases());
    assert_eq!(e.ferramenta, None);
    assert_eq!(e.fases.fases.len(), 2);
    assert_eq!(e.requisitos.len(), 2);
    // Um estudo de fases fica com as fases dele.
    let mut f = Projeto::estudo(Ferramenta::Fases, fases());
    f.fases.fases[0].nome = "Descoberta".into();
    f.virar_projeto(ModeloFases::default());
    assert_eq!(f.fases.fases[0].nome, "Descoberta");
    // O formato não mudou: um projeto de antes (sem o campo) abre igual.
    let json = Projeto::novo("Antigo", fases()).para_json();
    assert!(!json.contains("ferramenta"));
    let lido = Projeto::de_json(&e.para_json()).unwrap();
    assert_eq!(lido, e);
}

#[test]
fn o_alvo_da_casa_vira_limite() {
    assert_eq!(ler_alvo("≤ 12"), Some(AlvoLido::Maximo(12.0)));
    assert_eq!(ler_alvo("<=12,5 kg"), Some(AlvoLido::Maximo(12.5)));
    assert_eq!(ler_alvo(">= 3"), Some(AlvoLido::Minimo(3.0)));
    assert_eq!(ler_alvo("≥0.8"), Some(AlvoLido::Minimo(0.8)));
    assert_eq!(ler_alvo("350 mm"), Some(AlvoLido::Valor(350.0)));
    assert_eq!(ler_alvo("baixo"), None);
    assert_eq!(ler_alvo(""), None);
}

#[test]
fn a_casa_leva_necessidades_e_caracteristicas_aos_requisitos() {
    let mut p = Projeto::novo("Bike", fases());
    let ja = p.novo_requisito(TipoRequisito::Cliente, "Barata");
    p.qfd.adicionar_necessidade("Barata", 2, Some(ja));
    p.qfd.adicionar_necessidade("Leve", 5, None);
    p.qfd.adicionar_necessidade("", 3, None); // linha ainda sem texto: fica de fora
    p.qfd.adicionar_tecnica("Massa");
    p.qfd.adicionar_tecnica("Custo de material");
    p.qfd.tecnicas[0].alvo = "≤ 12".into();
    p.qfd.tecnicas[0].unidade = "kg".into();
    for _ in 0..3 {
        p.qfd.ciclar_relacao(1, 0); // Leve × Massa: 9
    }
    p.qfd.ciclar_relacao(0, 0); // Barata × Massa: 1
    p.qfd.ciclar_relacao(0, 1); // Barata × Custo: 1
    assert_eq!(p.soltos_na_casa(), (1, 2));

    let feito = p.casa_para_requisitos();
    assert_eq!((feito.clientes, feito.tecnicos), (1, 2));
    assert_eq!(p.soltos_na_casa(), (0, 0));
    // "Leve" virou requisito do cliente e a linha ficou ligada a ele.
    let leve = p.qfd.necessidades[1].requisito.unwrap();
    let r = p.requisito(leve).unwrap();
    assert_eq!(
        (r.tipo, r.titulo.as_str()),
        (TipoRequisito::Cliente, "Leve")
    );
    // "Massa" virou requisito técnico abaixo de "Leve" (45 pontos contra 2), com o alvo
    // como limite superior.
    let massa = p.requisito(p.qfd.tecnicas[0].requisito.unwrap()).unwrap();
    assert_eq!(massa.tipo, TipoRequisito::Tecnico);
    assert_eq!(massa.pai, Some(leve));
    assert_eq!(massa.especificacoes[0].lse, Some(12.0));
    assert_eq!(massa.especificacoes[0].unidade, "kg");
    // "Custo" fica abaixo de "Barata" e, sem alvo em número, sem especificação.
    let custo = p.requisito(p.qfd.tecnicas[1].requisito.unwrap()).unwrap();
    assert_eq!(custo.pai, Some(ja));
    assert!(custo.especificacoes.is_empty());
    // Levar de novo não cria nada.
    assert_eq!(p.casa_para_requisitos().clientes, 0);
    assert_eq!(p.requisitos.len(), 4);
    assert!(sem_repetidos(&ids(&p)));

    // O título muda nos dois lados: do requisito para a casa…
    p.requisito_mut(leve).unwrap().titulo = "Leve para carregar".into();
    assert!(p.puxar_requisitos_para_a_casa());
    assert_eq!(p.qfd.necessidades[1].texto, "Leve para carregar");
    assert!(!p.puxar_requisitos_para_a_casa());
    // …e da casa para o requisito,
    p.qfd.tecnicas[0].nome = "Massa total".into();
    p.empurrar_a_casa_para_os_requisitos();
    let massa = p.qfd.tecnicas[0].requisito.unwrap();
    assert_eq!(p.requisito(massa).unwrap().titulo, "Massa total");
    // menos num requisito aprovado, que só muda por pedido de mudança.
    p.requisito_mut(leve).unwrap().estado = EstadoRequisito::Aprovado;
    p.qfd.necessidades[1].texto = "Pesada".into();
    p.empurrar_a_casa_para_os_requisitos();
    assert_eq!(p.requisito(leve).unwrap().titulo, "Leve para carregar");
    p.puxar_requisitos_para_a_casa();
    assert_eq!(p.qfd.necessidades[1].texto, "Leve para carregar");
    // Excluído o requisito, a casa fica com a linha, sem a ligação.
    assert!(p.remover_requisito(massa));
    assert_eq!(p.qfd.tecnicas[0].requisito, None);
    assert_eq!(p.qfd.tecnicas[0].nome, "Massa total");
}

#[test]
fn a_especificacao_cria_a_caracteristica_e_avisa_quando_difere() {
    let mut p = Projeto::novo("Bike", fases());
    let quadro = p.novo_item("Quadro", TipoItem::Peca);
    let r = p.novo_requisito(TipoRequisito::Qualidade, "Quadro na tolerância");
    let s = p.novo_id();
    p.requisito_mut(r)
        .unwrap()
        .especificacoes
        .push(Especificacao {
            id: s,
            descricao: "Comprimento do quadro".into(),
            lie: Some(1048.0),
            lse: Some(1052.0),
            unidade: "mm".into(),
            item: Some(quadro),
            ..Default::default()
        });
    let c = p.caracteristica_da_especificacao(r, s).unwrap();
    let car = p.caracteristicas.iter().find(|x| x.id == c).unwrap();
    assert_eq!(car.nome, "Comprimento do quadro");
    assert_eq!((car.lie, car.lse), (Some(1048.0), Some(1052.0)));
    assert_eq!(car.nominal, 1050.0, "o meio dos limites");
    assert_eq!((car.unidade.as_str(), car.item), ("mm", Some(quadro)));
    assert!(car.problemas().is_empty());
    // As duas ficam ligadas, e a característica sabe de que requisito veio.
    let e = p.requisito(r).unwrap().especificacoes[0].clone();
    assert_eq!(e.caracteristica, Some(c));
    assert_eq!(p.origem_da_caracteristica(c).unwrap().0.id, r);
    assert!(!p.especificacao_difere(&e));
    // Não cria duas vezes.
    assert!(p.caracteristica_da_especificacao(r, s).is_none());
    assert_eq!(p.caracteristicas.len(), 1);

    // O limite muda no requisito: os dois lados diferem até igualar.
    p.requisito_mut(r).unwrap().especificacoes[0].lse = Some(1051.0);
    let e = p.requisito(r).unwrap().especificacoes[0].clone();
    assert!(p.especificacao_difere(&e));
    assert!(p.igualar_caracteristica(r, s));
    let car = p.caracteristicas.iter().find(|x| x.id == c).unwrap();
    assert_eq!(car.lse, Some(1051.0));
    assert_eq!(car.nominal, 1050.0, "o nominal continua dentro: fica");
    assert!(!p.especificacao_difere(&e));
    assert!(!p.igualar_caracteristica(r, s));
}

#[test]
fn o_projeto_da_a_evidencia_do_checklist() {
    let mut p = Projeto::novo("Bike", fases());
    // Projeto vazio: nada a conferir, nada completo.
    for regra in Regra::TODAS {
        let e = p.evidencia(regra);
        assert!(!e.completa(), "{regra:?}: {e:?}");
    }
    // Requisitos do cliente: 1 de 2 aprovados; o rejeitado não conta.
    let a = p.novo_requisito(TipoRequisito::Cliente, "Leve");
    let b = p.novo_requisito(TipoRequisito::Cliente, "Barata");
    let c = p.novo_requisito(TipoRequisito::Cliente, "Voadora");
    p.requisito_mut(a).unwrap().estado = EstadoRequisito::Aprovado;
    p.requisito_mut(c).unwrap().estado = EstadoRequisito::Rejeitado;
    let e = p.evidencia(Regra::RequisitosCliente);
    assert_eq!((e.feito, e.total), (1, 2));
    p.requisito_mut(b).unwrap().estado = EstadoRequisito::Verificado;
    assert!(p.evidencia(Regra::RequisitosCliente).completa());
    // Especificados e verificados seguem a rastreabilidade.
    let s = p.novo_id();
    p.requisito_mut(a)
        .unwrap()
        .especificacoes
        .push(Especificacao {
            id: s,
            lse: Some(12.0),
            ..Default::default()
        });
    assert_eq!(p.evidencia(Regra::Especificados).feito, 1);
    assert_eq!(p.evidencia(Regra::Verificados).feito, 0);
    // Estrutura e roteiros.
    let bike = p.novo_item("Bicicleta", TipoItem::Produto);
    let quadro = p.novo_item("Quadro", TipoItem::Peca);
    let tubo = p.novo_item("Tubo", TipoItem::MateriaPrima);
    assert!(!p.evidencia(Regra::Estrutura).completa());
    p.adicionar_componente(bike, quadro, 1.0).unwrap();
    p.adicionar_componente(quadro, tubo, 2.0).unwrap();
    assert!(p.evidencia(Regra::Estrutura).completa());
    let solda = p.nova_operacao(quadro, "Soldar", "Solda", Dist::Const(6.0));
    let e = p.evidencia(Regra::Roteiros);
    assert_eq!((e.feito, e.total), (1, 2), "matéria-prima não tem roteiro");
    p.nova_operacao(bike, "Montar", "Montagem", Dist::Const(8.0));
    assert!(p.evidencia(Regra::Roteiros).completa());
    // Características completas e com processo capaz.
    let car = p.nova_caracteristica("Comprimento", 500.0, Some(498.0), Some(502.0));
    assert!(
        !p.evidencia(Regra::Caracteristicas).completa(),
        "falta a operação"
    );
    let x = p.caracteristicas.iter_mut().find(|x| x.id == car).unwrap();
    x.operacao = Some(solda);
    x.capacidade.push(EstudoCapacidade {
        cpk: Some(1.1),
        ..Default::default()
    });
    assert!(p.evidencia(Regra::Caracteristicas).completa());
    assert!(
        !p.evidencia(Regra::Capacidade).completa(),
        "Cpk 1,10 é justo"
    );
    p.caracteristicas[0].capacidade.push(EstudoCapacidade {
        cpk: Some(1.5),
        ..Default::default()
    });
    assert!(p.evidencia(Regra::Capacidade).completa());
    // O modelo: gerado e em dia.
    assert!(!p.evidencia(Regra::Modelo).completa());
    p.modelo = Some("bike.ron".into());
    p.modelo_resumo = Some(p.resumo_simulacao());
    assert!(p.evidencia(Regra::Modelo).completa());
    p.operacoes[0].tempo = Dist::Const(9.0);
    assert!(
        !p.evidencia(Regra::Modelo).completa(),
        "o modelo ficou para trás"
    );
    // A regra de um item do checklist é gravada com o projeto e não mexe nas assinaturas.
    let antes = utsim_produto_core::assinaturas::resumo_fase(&p.fases.fases[0]);
    p.fases.fases[0].checklist[0].regra = Some(Regra::RequisitosCliente);
    assert_eq!(
        utsim_produto_core::assinaturas::resumo_fase(&p.fases.fases[0]),
        antes
    );
    let lido = Projeto::de_json(&p.para_json()).unwrap();
    assert_eq!(
        lido.fases.fases[0].checklist[0].regra,
        Some(Regra::RequisitosCliente)
    );
}

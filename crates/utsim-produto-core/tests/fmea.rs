//! A FMEA do produto: o NPR e a prioridade de ação, a ordem de agir, o retrato, as linhas
//! que nascem da estrutura e dos roteiros, a característica crítica que nasce de uma linha,
//! a junção de um estudo e a evidência para o portão.

use utsim_core::Dist;
use utsim_ferramentas::ap::Ap;
use utsim_produto_core::evidencia::Regra;
use utsim_produto_core::fmea::TipoFmea;
use utsim_produto_core::{Classe, Ferramenta, ModeloFases, Projeto, TipoItem, TipoRequisito};

fn projeto() -> Projeto {
    Projeto::novo("Bike", ModeloFases::default())
}

/// Uma linha com as três notas.
fn linha(p: &mut Projeto, tipo: TipoFmea, modo: &str, s: u8, o: u8, d: u8) -> u32 {
    let id = p.nova_linha_fmea(tipo);
    let l = p.linha_fmea_mut(id).unwrap();
    l.modo = modo.into();
    (l.s, l.o, l.d) = (Some(s), Some(o), Some(d));
    id
}

#[test]
fn o_npr_e_a_prioridade_saem_das_tres_notas() {
    let mut p = projeto();
    let id = p.nova_linha_fmea(TipoFmea::Projeto);
    // Sem as três notas não há conta.
    let l = p.linha_fmea_mut(id).unwrap();
    assert_eq!((l.npr(), l.ap()), (None, None));
    assert!(!l.avaliada() && !l.resolvida());
    l.s = Some(10);
    l.o = Some(3);
    assert_eq!(l.npr(), None);
    l.d = Some(4);
    assert_eq!(l.npr(), Some(120));
    // A tabela da família: severidade 10 com ocorrência 3 é média com boa detecção…
    assert_eq!(l.ap(), Some(Ap::Medium));
    // …e alta com detecção 5 ou pior, mesmo com o NPR moderado: a severidade pesa primeiro.
    l.d = Some(5);
    assert_eq!(l.npr(), Some(150));
    assert_eq!(l.ap(), Some(Ap::High));
    assert!(l.critica());
    // Alta sem ação escrita: a linha pede uma, e não conta como resolvida.
    assert!(l.sem_acao() && !l.resolvida());
    l.acao = "Ensaiar três quadros".into();
    assert!(!l.sem_acao() && l.resolvida());
    // Depois da ação, só a ocorrência foi revista: as outras notas continuam valendo.
    assert_eq!(l.revisao(), None);
    l.o2 = Some(1);
    let r = l.revisao().unwrap();
    assert_eq!((r.rpn_before, r.rpn_after), (150, 50));
    assert!(r.improved());
    assert_eq!(l.npr_atual(), Some(50));
    assert_eq!(l.ap_atual(), Some(r.ap_after));
    // A severidade revista para baixo tira a linha das críticas.
    l.s2 = Some(6);
    assert!(!l.critica());
    // Uma linha branda é baixa e já está resolvida sem ação.
    let branda = linha(&mut p, TipoFmea::Projeto, "Risco na pintura", 2, 2, 2);
    let l = p.linha_fmea(branda).unwrap();
    assert_eq!((l.npr(), l.ap()), (Some(8), Some(Ap::Low)));
    assert!(l.resolvida());
    // O formato: uma linha sem nada escrito ocupa pouco, e volta igual.
    let lido = Projeto::de_json(&p.para_json()).unwrap();
    assert_eq!(lido.fmea, p.fmea);
    assert!(
        !projeto().para_json().contains("fmea"),
        "projeto sem FMEA não muda"
    );
}

#[test]
fn a_lista_vem_na_ordem_de_agir_e_o_retrato_conta() {
    let mut p = projeto();
    let branda = linha(&mut p, TipoFmea::Processo, "Risco", 2, 2, 2);
    let sem_nota = p.nova_linha_fmea(TipoFmea::Processo);
    let grave = linha(&mut p, TipoFmea::Processo, "Trinca", 10, 4, 5);
    let media = linha(&mut p, TipoFmea::Processo, "Porosidade", 7, 5, 4);
    let de_projeto = linha(&mut p, TipoFmea::Projeto, "Folga", 9, 2, 2);
    // Alta primeiro, depois a média, a baixa e, no fim, a que ainda não tem nota.
    assert_eq!(
        p.fmea_ordenada(TipoFmea::Processo),
        vec![grave, media, branda, sem_nota]
    );
    assert_eq!(p.fmea_ordenada(TipoFmea::Projeto), vec![de_projeto]);
    let r = p.resumo_fmea(Some(TipoFmea::Processo));
    assert_eq!((r.linhas, r.avaliadas), (4, 3));
    assert_eq!((r.alta, r.media, r.baixa), (1, 1, 1));
    assert_eq!((r.criticas, r.criticas_sem_controle, r.sem_acao), (1, 1, 1));
    assert_eq!(p.resumo_fmea(None).linhas, 5);
    // A ação que derruba a prioridade muda a ordem e o retrato.
    let l = p.linha_fmea_mut(grave).unwrap();
    l.acao = "Trocar o processo de solda".into();
    l.s2 = Some(4);
    l.o2 = Some(2);
    assert_eq!(p.fmea_ordenada(TipoFmea::Processo)[0], media);
    let r = p.resumo_fmea(Some(TipoFmea::Processo));
    assert_eq!((r.alta, r.criticas, r.sem_acao), (0, 0, 0));
    // Excluir tira só a linha pedida.
    assert!(p.remover_linha_fmea(branda));
    assert!(!p.remover_linha_fmea(branda));
    assert_eq!(p.fmea.len(), 4);
}

#[test]
fn as_linhas_nascem_da_estrutura_e_dos_roteiros() {
    let mut p = projeto();
    let bike = p.novo_item("Bicicleta", TipoItem::Produto);
    let quadro = p.novo_item("Quadro", TipoItem::Peca);
    p.novo_item("Tubo", TipoItem::MateriaPrima);
    let solda = p.nova_operacao(quadro, "Soldar quadro", "Solda", Dist::Const(6.0));
    let corte = p.nova_operacao(quadro, "Cortar tubos", "Serra", Dist::Const(2.0));
    p.operacoes
        .iter_mut()
        .find(|o| o.id == corte)
        .unwrap()
        .sequencia = 5;
    p.nova_operacao(bike, "Montar", "Montagem", Dist::Const(8.0));
    // De projeto: uma linha por item fabricado (a matéria-prima fica de fora).
    assert_eq!(p.fmea_dos_itens(), 2);
    let de_projeto: Vec<_> = p
        .fmea
        .iter()
        .filter(|l| l.tipo == TipoFmea::Projeto)
        .map(|l| (l.item, l.funcao.as_str()))
        .collect();
    assert_eq!(
        de_projeto,
        vec![(Some(bike), "Bicicleta"), (Some(quadro), "Quadro")]
    );
    assert_eq!(p.fmea_dos_itens(), 0, "de novo não cria nada");
    // De processo: uma linha por operação, na ordem do roteiro de cada item.
    assert_eq!(p.fmea_das_operacoes(), 3);
    let de_processo: Vec<_> = p
        .fmea
        .iter()
        .filter(|l| l.tipo == TipoFmea::Processo)
        .map(|l| l.funcao.as_str())
        .collect();
    assert_eq!(de_processo, vec!["Montar", "Cortar tubos", "Soldar quadro"]);
    // A linha de uma operação com severidade 9 cria a característica crítica, no posto dela.
    let da_solda = p
        .fmea
        .iter()
        .find(|l| l.operacao == Some(solda))
        .map(|l| l.id)
        .unwrap();
    let l = p.linha_fmea_mut(da_solda).unwrap();
    l.modo = "Cordão com porosidade".into();
    (l.s, l.o, l.d) = (Some(9), Some(4), Some(5));
    assert_eq!(p.resumo_fmea(None).criticas_sem_controle, 1);
    let c = p.caracteristica_da_fmea(da_solda).unwrap();
    let car = p.caracteristicas.iter().find(|x| x.id == c).unwrap();
    assert_eq!(car.nome, "Cordão com porosidade");
    assert_eq!(car.classe, Classe::Critica);
    assert_eq!((car.operacao, car.item), (Some(solda), Some(quadro)));
    assert_eq!(p.linha_fmea(da_solda).unwrap().caracteristica, Some(c));
    assert_eq!(p.resumo_fmea(None).criticas_sem_controle, 0);
    assert!(
        p.caracteristica_da_fmea(da_solda).is_none(),
        "não cria duas"
    );
    // O que some do projeto solta a ligação, e a linha fica com o texto dela.
    p.remover_caracteristica(c);
    assert_eq!(p.linha_fmea(da_solda).unwrap().caracteristica, None);
    p.remover_operacao(solda);
    let l = p.linha_fmea(da_solda).unwrap();
    assert_eq!((l.operacao, l.funcao.as_str()), (None, "Soldar quadro"));
    p.remover_item(quadro);
    assert!(p.fmea.iter().all(|l| l.item != Some(quadro)));
    assert!(
        p.fmea.iter().all(|l| l.operacao != Some(corte)),
        "a operação que saiu com o item"
    );
    assert_eq!(p.fmea.len(), 5, "nenhuma linha se perde");
}

#[test]
fn o_estudo_de_fmea_entra_no_projeto_com_as_ligacoes() {
    // Um estudo só de FMEA: as linhas não têm a que se ligar.
    let mut e = Projeto::estudo(Ferramenta::Fmea, ModeloFases::default());
    linha(&mut e, TipoFmea::Projeto, "Trinca na solda", 10, 3, 4);
    linha(&mut e, TipoFmea::Processo, "Porosidade", 8, 5, 6);
    let mut p = projeto();
    let ja = linha(&mut p, TipoFmea::Projeto, "Folga no guidão", 6, 3, 3);
    let feito = p.juntar(&e);
    assert_eq!((feito.fmea, feito.total()), (2, 2));
    assert_eq!(p.fmea.len(), 3);
    assert_eq!(p.linha_fmea(ja).unwrap().modo, "Folga no guidão");
    let ids: std::collections::HashSet<_> = p.fmea.iter().map(|l| l.id).collect();
    assert_eq!(ids.len(), 3, "ids novos, sem repetir");
    // Um projeto inteiro que entra traz as linhas apontando para o que veio junto.
    let mut origem = projeto();
    let quadro = origem.novo_item("Quadro", TipoItem::Peca);
    let solda = origem.nova_operacao(quadro, "Soldar", "Solda", Dist::Const(6.0));
    let req = origem.novo_requisito(TipoRequisito::Seguranca, "Não quebrar em uso");
    let id = linha(&mut origem, TipoFmea::Processo, "Porosidade", 9, 4, 5);
    let car = origem.caracteristica_da_fmea(id).unwrap();
    let l = origem.linha_fmea_mut(id).unwrap();
    l.operacao = Some(solda);
    l.item = Some(quadro);
    l.requisito = Some(req);
    let mut destino = projeto();
    destino.novo_item("Cadeira", TipoItem::Produto);
    destino.juntar(&origem);
    let l = &destino.fmea[0];
    let quadro = destino
        .itens
        .iter()
        .find(|i| i.nome == "Quadro")
        .unwrap()
        .id;
    assert_eq!(l.item, Some(quadro));
    assert_eq!(l.operacao, Some(destino.operacoes[0].id));
    assert_eq!(l.requisito, Some(destino.requisitos[0].id));
    assert_eq!(l.caracteristica, Some(destino.caracteristicas[0].id));
    // A característica é a que veio junto, com o nome da de origem.
    let nome = |p: &Projeto, id: u32| {
        p.caracteristicas
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.nome.clone())
    };
    assert_eq!(
        nome(&destino, l.caracteristica.unwrap()),
        nome(&origem, car)
    );
    // Excluído o requisito, a linha solta a ligação.
    let req = destino.requisitos[0].id;
    assert!(destino.remover_requisito(req));
    assert_eq!(destino.fmea[0].requisito, None);
}

#[test]
fn a_fmea_da_a_evidencia_do_portao() {
    let mut p = projeto();
    for regra in [Regra::FmeaProjeto, Regra::FmeaProcesso] {
        assert!(!p.evidencia(regra).completa(), "sem linhas, nada feito");
    }
    let grave = linha(&mut p, TipoFmea::Projeto, "Trinca", 10, 3, 5);
    linha(&mut p, TipoFmea::Projeto, "Risco", 2, 2, 2);
    let sem_nota = p.nova_linha_fmea(TipoFmea::Projeto);
    // Três linhas de projeto: a branda está resolvida; a grave pede ação; uma sem nota.
    let e = p.evidencia(Regra::FmeaProjeto);
    assert_eq!((e.feito, e.total), (1, 3));
    p.linha_fmea_mut(grave).unwrap().acao = "Ensaiar".into();
    assert_eq!(p.evidencia(Regra::FmeaProjeto).feito, 2);
    let l = p.linha_fmea_mut(sem_nota).unwrap();
    (l.s, l.o, l.d) = (Some(5), Some(3), Some(3));
    assert!(p.evidencia(Regra::FmeaProjeto).completa());
    // A de processo é contada à parte.
    assert_eq!(p.evidencia(Regra::FmeaProcesso).total, 0);
    linha(&mut p, TipoFmea::Processo, "Porosidade", 7, 3, 3);
    assert!(p.evidencia(Regra::FmeaProcesso).completa());
    assert!(Regra::TODAS.contains(&Regra::FmeaProjeto));
}

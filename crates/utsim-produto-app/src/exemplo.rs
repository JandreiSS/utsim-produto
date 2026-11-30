//! O exemplo da bicicleta, na língua de agora: requisitos com especificações e
//! verificações, estrutura com duas variantes, roteiros, características críticas, a casa
//! da qualidade e entregas na primeira fase. Serve para conhecer o app sem digitar nada.

use utsim_core::Dist;
use utsim_produto_core::fases::{Aprovador, Entrega};
use utsim_produto_core::requisitos::{
    Especificacao, EstadoRequisito, MetodoVerificacao, Prioridade, Resultado, Verificacao,
};
use utsim_produto_core::{Classe, Projeto, TipoItem, TipoRequisito, Troca};

use crate::texto::tx;

/// Acrescenta o exemplo ao projeto (o que já existe fica).
pub fn bicicleta(p: &mut Projeto) {
    // Estrutura.
    let bike = p.novo_item(tx("ex-bicicleta"), TipoItem::Produto);
    let quadro = p.novo_item(tx("ex-quadro"), TipoItem::Peca);
    let roda26 = p.novo_item(tx("ex-roda26"), TipoItem::Montagem);
    let roda29 = p.novo_item(tx("ex-roda29"), TipoItem::Montagem);
    let raio = p.novo_item(tx("ex-raio"), TipoItem::Comprado);
    let tubo = p.novo_item(tx("ex-tubo"), TipoItem::MateriaPrima);
    if let Some(i) = p.item_mut(tubo) {
        i.unidade = "m".into();
    }
    if let Some(i) = p.item_mut(bike) {
        i.cor = Some("#D9467A".into());
    }
    let _ = p.adicionar_componente(bike, quadro, 1.0);
    let _ = p.adicionar_componente(bike, roda26, 2.0);
    let _ = p.adicionar_componente(quadro, tubo, 2.4);
    let _ = p.adicionar_componente(roda26, raio, 32.0);
    let _ = p.adicionar_componente(roda29, raio, 36.0);
    let v26 = p.nova_variante(tx("ex-aro26"), bike);
    let v29 = p.nova_variante(tx("ex-aro29"), bike);
    if let Some(v) = p.variantes.iter_mut().find(|v| v.id == v26) {
        v.demanda = 3.0;
    }
    if let Some(v) = p.variantes.iter_mut().find(|v| v.id == v29) {
        v.demanda = 2.0;
        v.cor = Some("#6EA0F5".into());
        v.trocas.push(Troca {
            de: roda26,
            para: Some(roda29),
        });
    }
    // Roteiros.
    let corte = p.nova_operacao(
        quadro,
        tx("ex-op_corte"),
        tx("ex-rec_serra"),
        Dist::Triangular {
            min: 1.5,
            mode: 2.0,
            max: 3.0,
        },
    );
    let solda = p.nova_operacao(
        quadro,
        tx("ex-op_solda"),
        tx("ex-rec_solda"),
        Dist::Normal { mean: 6.0, sd: 0.6 },
    );
    p.nova_operacao(
        roda26,
        tx("ex-op_raiar"),
        tx("ex-rec_rodas"),
        Dist::Normal { mean: 4.0, sd: 0.4 },
    );
    p.nova_operacao(
        roda29,
        tx("ex-op_raiar"),
        tx("ex-rec_rodas"),
        Dist::Normal { mean: 4.6, sd: 0.4 },
    );
    let montar = p.nova_operacao(
        bike,
        tx("ex-op_montar"),
        tx("ex-rec_montagem"),
        Dist::Triangular {
            min: 7.0,
            mode: 8.0,
            max: 11.0,
        },
    );
    let _ = corte;
    if let Some(o) = p.operacoes.iter_mut().find(|o| o.id == montar) {
        o.capacidade = 2;
        o.setup = Some(Dist::Const(5.0));
    }
    // Características críticas.
    let c1 = p.nova_caracteristica(tx("ex-car_comprimento"), 1050.0, Some(1048.0), Some(1052.0));
    let c2 = p.nova_caracteristica(tx("ex-car_solda"), 3.0, Some(2.5), Some(3.5));
    for c in &mut p.caracteristicas {
        if c.id == c1 {
            c.operacao = Some(solda);
            c.item = Some(quadro);
            c.unidade = "mm".into();
            c.classe = Classe::Critica;
        }
        if c.id == c2 {
            c.operacao = Some(solda);
            c.item = Some(quadro);
            c.unidade = "mm".into();
            c.classe = Classe::Maior;
        }
    }
    // Requisitos.
    let leve = p.novo_requisito(TipoRequisito::Cliente, tx("ex-req_leve"));
    let massa = p.novo_requisito(TipoRequisito::Tecnico, tx("ex-req_massa"));
    let segura = p.novo_requisito(TipoRequisito::Seguranca, tx("ex-req_freio"));
    let norma = p.novo_requisito(TipoRequisito::Regulatorio, tx("ex-req_norma"));
    let quadro_req = p.novo_requisito(TipoRequisito::Qualidade, tx("ex-req_quadro"));
    let _ = p.definir_pai(massa, Some(leve));
    let _ = p.definir_pai(quadro_req, Some(massa));
    let ids: Vec<u32> = (0..5).map(|_| p.novo_id()).collect();
    if let Some(r) = p.requisito_mut(leve) {
        r.prioridade = Prioridade::Deve;
        r.estado = EstadoRequisito::Aprovado;
        r.fonte = tx("ex-fonte_cliente").into();
        r.criterio_aceitacao = tx("ex-criterio_leve").into();
    }
    if let Some(r) = p.requisito_mut(massa) {
        r.prioridade = Prioridade::Deve;
        r.estado = EstadoRequisito::Proposto;
        r.especificacoes.push(Especificacao {
            id: ids[0],
            descricao: tx("ex-spec_massa").into(),
            lse: Some(12.0),
            unidade: "kg".into(),
            item: Some(bike),
            ..Default::default()
        });
        r.verificacoes.push(Verificacao {
            id: ids[1],
            especificacao: Some(ids[0]),
            metodo: MetodoVerificacao::Teste,
            descricao: tx("ex-ver_balanca").into(),
            resultado: Resultado::Passou,
            ..Default::default()
        });
    }
    if let Some(r) = p.requisito_mut(segura) {
        r.prioridade = Prioridade::Deve;
        r.especificacoes.push(Especificacao {
            id: ids[2],
            descricao: tx("ex-spec_freio").into(),
            lse: Some(6.0),
            unidade: "m".into(),
            ..Default::default()
        });
        r.verificacoes.push(Verificacao {
            id: ids[3],
            especificacao: Some(ids[2]),
            metodo: MetodoVerificacao::Teste,
            descricao: tx("ex-ver_pista").into(),
            resultado: Resultado::Falhou,
            ..Default::default()
        });
    }
    if let Some(r) = p.requisito_mut(quadro_req) {
        r.especificacoes.push(Especificacao {
            id: ids[4],
            descricao: tx("ex-car_comprimento").into(),
            alvo: Some(1050.0),
            lie: Some(1048.0),
            lse: Some(1052.0),
            unidade: "mm".into(),
            caracteristica: Some(c1),
            ..Default::default()
        });
    }
    let _ = norma;
    // A casa da qualidade.
    if p.qfd.necessidades.is_empty() && p.qfd.tecnicas.is_empty() {
        crate::telas::qfd::exemplo(&mut p.qfd);
        if let Some(n) = p.qfd.necessidades.first_mut() {
            n.requisito = Some(leve);
        }
    }
    // A primeira fase com entregas e um aprovador.
    if let Some(f) = p.fases.fases.first_mut() {
        f.entregas.push(Entrega {
            nome: tx("ex-entrega_pesquisa").into(),
            responsavel: "Ana".into(),
            feita: true,
            documento: String::new(),
        });
        f.entregas.push(Entrega {
            nome: tx("ex-entrega_caso").into(),
            responsavel: "Bruno".into(),
            ..Default::default()
        });
        if let Some(c) = f.checklist.first_mut() {
            c.ok = true;
        }
        f.aprovadores.push(Aprovador {
            nome: tx("ex-diretoria").into(),
            ..Default::default()
        });
    }
}

/// Preenche um estudo com a parte do exemplo da bicicleta que é da ferramenta dele (num
/// projeto, o exemplo inteiro). O que já existe fica.
pub fn da_ferramenta(p: &mut Projeto) {
    let Some(f) = p.ferramenta else {
        bicicleta(p);
        return;
    };
    // O exemplo inteiro é montado à parte (os ids batem entre si) e só a parte da
    // ferramenta vem para o estudo.
    let mut tudo = Projeto::novo("", crate::app::fases_padrao());
    bicicleta(&mut tudo);
    use utsim_produto_core::Ferramenta as F;
    match f {
        F::Requisitos => {
            p.requisitos = tudo.requisitos;
            // O estudo não tem estrutura nem características: as ligações ficam vazias.
            for e in p.requisitos.iter_mut().flat_map(|r| &mut r.especificacoes) {
                e.item = None;
                e.caracteristica = None;
            }
        }
        F::Qfd => {
            p.qfd = tudo.qfd;
            for n in &mut p.qfd.necessidades {
                n.requisito = None;
            }
        }
        F::Fases => p.fases = tudo.fases,
        F::Estrutura => {
            p.itens = tudo.itens;
            p.variantes = tudo.variantes;
        }
        F::Roteiros | F::Simulacao => {
            p.itens = tudo.itens;
            p.variantes = tudo.variantes;
            p.operacoes = tudo.operacoes;
            p.caracteristicas = tudo.caracteristicas;
        }
    }
    p.proximo_id = p.proximo_id.max(tudo.proximo_id);
    if p.nome.trim().is_empty() {
        p.nome = tx("ex-bicicleta").to_string();
    }
}

//! Juntar um estudo a um projeto: o que foi feito numa ferramenta sozinha entra no projeto
//! sem tirar nada do que já estava lá.
//!
//! Cada coisa que vem ganha um [`Id`] novo no projeto, e as ligações entre elas (o requisito
//! de cima, a especificação que uma verificação prova, o item de uma operação) passam a
//! apontar para os ids novos. Os códigos repetidos (`RC-001`, `IT-001`) ganham o próximo
//! número livre; quem já estava no projeto fica com o seu.

use std::collections::HashMap;

use crate::{Ferramenta, Id, Projeto};

/// O que aconteceu com as fases numa junção.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FasesJuntadas {
    /// O que veio não tinha fases para trazer.
    #[default]
    Nada,
    /// As fases do projeto ainda estavam intocadas e deram lugar às que vieram.
    Trocadas,
    /// O projeto já tinha trabalho nas fases dele: ficaram como estavam.
    Mantidas,
}

/// Quanto entrou no projeto numa junção.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Juntado {
    pub requisitos: usize,
    pub mudancas: usize,
    pub necessidades: usize,
    pub tecnicas: usize,
    pub itens: usize,
    pub variantes: usize,
    pub operacoes: usize,
    pub caracteristicas: usize,
    /// Linhas de FMEA.
    pub fmea: usize,
    pub fases: FasesJuntadas,
}

impl Juntado {
    /// Quantas coisas entraram, de todos os tipos (as fases contam uma vez quando trocadas).
    pub fn total(&self) -> usize {
        self.requisitos
            + self.mudancas
            + self.necessidades
            + self.tecnicas
            + self.itens
            + self.variantes
            + self.operacoes
            + self.caracteristicas
            + self.fmea
            + usize::from(self.fases == FasesJuntadas::Trocadas)
    }
}

impl crate::ModeloFases {
    /// Ninguém trabalhou nestas fases ainda: sem decisão, sem entrega, sem aprovador e sem
    /// item de checklist marcado.
    pub fn intocado(&self) -> bool {
        self.pode_trocar_modelo()
            && self.fases.iter().all(|f| {
                f.entregas.is_empty()
                    && f.aprovadores.is_empty()
                    && f.checklist.iter().all(|c| !c.ok)
                    && f.inicio_previsto.is_empty()
                    && f.fim_previsto.is_empty()
            })
    }
}

impl Projeto {
    /// Traz para este projeto tudo o que `outro` tem (em geral o estudo de uma ferramenta).
    /// Nada do que já está aqui sai ou muda, a não ser as fases ainda intocadas, que dão
    /// lugar às de um estudo de fases.
    pub fn juntar(&mut self, outro: &Projeto) -> Juntado {
        let mut feito = Juntado::default();
        // Um id novo para cada coisa que vem.
        let mut mapa: HashMap<Id, Id> = HashMap::new();
        let mut antigos: Vec<Id> = Vec::new();
        for r in &outro.requisitos {
            antigos.push(r.id);
            antigos.extend(r.especificacoes.iter().map(|e| e.id));
            antigos.extend(r.verificacoes.iter().map(|v| v.id));
        }
        antigos.extend(outro.mudancas.iter().map(|x| x.id));
        antigos.extend(outro.itens.iter().map(|x| x.id));
        antigos.extend(outro.variantes.iter().map(|x| x.id));
        antigos.extend(outro.operacoes.iter().map(|x| x.id));
        antigos.extend(outro.caracteristicas.iter().map(|x| x.id));
        antigos.extend(outro.fmea.iter().map(|x| x.id));
        // Os ids novos ficam reservados antes de qualquer coisa entrar: assim `novo_id` não
        // devolve duas vezes o mesmo.
        let mut reservados: Vec<Id> = Vec::new();
        for id in antigos {
            let novo = loop {
                let n = self.novo_id();
                if !reservados.contains(&n) {
                    break n;
                }
            };
            reservados.push(novo);
            mapa.insert(id, novo);
        }
        let m = |id: Id| mapa.get(&id).copied();
        let mo = |id: Option<Id>| id.and_then(m);

        // Requisitos e pedidos de mudança.
        for r in &outro.requisitos {
            let Some(id) = m(r.id) else { continue };
            let mut r = r.clone();
            r.id = id;
            r.pai = mo(r.pai);
            for e in &mut r.especificacoes {
                e.id = m(e.id).unwrap_or(e.id);
                e.item = mo(e.item);
                e.caracteristica = mo(e.caracteristica);
            }
            for v in &mut r.verificacoes {
                v.id = m(v.id).unwrap_or(v.id);
                v.especificacao = mo(v.especificacao);
            }
            for h in &mut r.historico {
                h.pedido = mo(h.pedido);
            }
            self.requisitos.push(r);
            feito.requisitos += 1;
        }
        for x in &outro.mudancas {
            let Some(id) = m(x.id) else { continue };
            let mut x = x.clone();
            x.id = id;
            x.requisitos = x.requisitos.iter().filter_map(|r| m(*r)).collect();
            self.mudancas.push(x);
            feito.mudancas += 1;
        }

        // Estrutura, variantes, roteiros e características.
        for i in &outro.itens {
            let Some(id) = m(i.id) else { continue };
            let mut i = i.clone();
            i.id = id;
            i.componentes.retain_mut(|c| match m(c.item) {
                Some(n) => {
                    c.item = n;
                    true
                }
                None => false,
            });
            self.itens.push(i);
            feito.itens += 1;
        }
        for v in &outro.variantes {
            let (Some(id), Some(produto)) = (m(v.id), m(v.produto)) else {
                continue;
            };
            let mut v = v.clone();
            v.id = id;
            v.produto = produto;
            v.trocas.retain_mut(|t| match m(t.de) {
                Some(de) => {
                    t.de = de;
                    t.para = mo(t.para);
                    true
                }
                None => false,
            });
            v.extras.retain_mut(|c| match m(c.item) {
                Some(n) => {
                    c.item = n;
                    true
                }
                None => false,
            });
            self.variantes.push(v);
            feito.variantes += 1;
        }
        for o in &outro.operacoes {
            let (Some(id), Some(item)) = (m(o.id), m(o.item)) else {
                continue;
            };
            let mut o = o.clone();
            o.id = id;
            o.item = item;
            o.volta_para = mo(o.volta_para);
            o.tempos_variante = o
                .tempos_variante
                .into_iter()
                .filter_map(|(v, d)| m(v).map(|v| (v, d)))
                .collect();
            self.operacoes.push(o);
            feito.operacoes += 1;
        }
        for c in &outro.caracteristicas {
            let Some(id) = m(c.id) else { continue };
            let mut c = c.clone();
            c.id = id;
            c.item = mo(c.item);
            c.operacao = mo(c.operacao);
            self.caracteristicas.push(c);
            feito.caracteristicas += 1;
        }
        // A FMEA: cada linha com as ligações que vieram junto.
        for l in &outro.fmea {
            let Some(id) = m(l.id) else { continue };
            let mut l = l.clone();
            l.id = id;
            l.item = mo(l.item);
            l.operacao = mo(l.operacao);
            l.requisito = mo(l.requisito);
            l.caracteristica = mo(l.caracteristica);
            self.fmea.push(l);
            feito.fmea += 1;
        }

        // A casa da qualidade: as linhas e as colunas que vêm entram depois das que já
        // estão, com as relações e o telhado delas.
        let (n0, t0) = (self.qfd.necessidades.len(), self.qfd.tecnicas.len());
        let mut de_la = outro.qfd.clone();
        de_la.ajustar();
        if !de_la.necessidades.is_empty() || !de_la.tecnicas.is_empty() {
            self.qfd.ajustar();
            // Os avaliados: o primeiro é sempre o nosso produto; os outros casam pelo nome.
            let mut coluna: Vec<usize> = Vec::new();
            for (k, nome) in de_la.concorrentes.iter().enumerate() {
                let onde = if k == 0 && !self.qfd.concorrentes.is_empty() {
                    0
                } else if let Some(p) = self.qfd.concorrentes.iter().position(|c| c == nome) {
                    p
                } else {
                    self.qfd.concorrentes.push(nome.clone());
                    self.qfd.concorrentes.len() - 1
                };
                coluna.push(onde);
            }
            for n in &de_la.necessidades {
                let mut n = n.clone();
                n.requisito = mo(n.requisito);
                let notas = std::mem::take(&mut n.avaliacoes);
                n.avaliacoes = vec![0; self.qfd.concorrentes.len()];
                for (k, nota) in notas.into_iter().enumerate() {
                    if let Some(&c) = coluna.get(k) {
                        n.avaliacoes[c] = nota;
                    }
                }
                self.qfd.necessidades.push(n);
            }
            self.qfd.tecnicas.extend(de_la.tecnicas.iter().cloned());
            self.qfd.ajustar();
            for n in 0..de_la.necessidades.len() {
                for t in 0..de_la.tecnicas.len() {
                    self.qfd.relacao[n0 + n][t0 + t] = de_la.relacao(n, t);
                }
            }
            for a in 0..de_la.tecnicas.len() {
                for b in a + 1..de_la.tecnicas.len() {
                    self.qfd.correlacao[t0 + a][t0 + b] = de_la.correlacao(a, b);
                }
            }
            feito.necessidades = de_la.necessidades.len();
            feito.tecnicas = de_la.tecnicas.len();
        }

        // As fases: as de um estudo de fases entram se as daqui ainda estão intocadas.
        let traz_fases = !outro.fases.fases.is_empty()
            && (outro.ferramenta == Some(Ferramenta::Fases) || self.fases.fases.is_empty());
        if traz_fases {
            if self.fases.fases.is_empty() || self.fases.intocado() {
                self.fases = outro.fases.clone();
                feito.fases = FasesJuntadas::Trocadas;
            } else {
                feito.fases = FasesJuntadas::Mantidas;
            }
        }

        // O que o projeto ainda não tinha: o nome, a descrição e a corrida.
        if self.nome.trim().is_empty() {
            self.nome = outro.nome.clone();
        }
        if self.descricao.trim().is_empty() {
            self.descricao = outro.descricao.clone();
        }
        if self.simulacao.is_none()
            && let Some(mut c) = outro.simulacao.clone()
        {
            // O destino do modelo é de quem gerou: o projeto escolhe o dele.
            c.destino.clear();
            self.simulacao = Some(c);
        }

        self.renumerar_repetidos();
        self.renumerar_itens_repetidos();
        feito
    }

    /// Dá código novo a um item com o código de outro (o primeiro da lista fica com o dele).
    pub fn renumerar_itens_repetidos(&mut self) -> Vec<(String, String)> {
        let mut trocas = Vec::new();
        for k in 0..self.itens.len() {
            let c = self.itens[k].codigo.clone();
            if !c.is_empty() && self.itens[..k].iter().any(|i| i.codigo == c) {
                let novo = crate::requisitos::proximo_codigo(
                    "IT",
                    self.itens.iter().map(|i| i.codigo.as_str()),
                );
                self.itens[k].codigo = novo.clone();
                trocas.push((c, novo));
            }
        }
        trocas
    }

    /// Faz de um estudo um projeto inteiro: todas as ferramentas, com as fases dadas se ele
    /// não tinha nenhuma.
    pub fn virar_projeto(&mut self, fases: crate::ModeloFases) {
        self.ferramenta = None;
        if self.fases.fases.is_empty() {
            self.fases = fases;
        }
    }
}

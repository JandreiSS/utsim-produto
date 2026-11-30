//! As ferramentas conversando dentro do projeto: o que nasce numa aparece na outra.
//!
//! - **Casa da qualidade → requisitos.** A necessidade escrita na casa vira um requisito do
//!   cliente; a característica técnica vira um requisito técnico, abaixo do requisito da
//!   necessidade que mais pesa nela, com o alvo como especificação. Depois de ligados, o
//!   título do requisito é o texto que vale nos dois lados.
//! - **Requisitos → características críticas.** A especificação em número de um requisito
//!   cria a característica crítica com os mesmos limites; quando os dois lados ficam
//!   diferentes, dá para ver e igualar.

use crate::requisitos::{Especificacao, Requisito};
use crate::{Caracteristica, Id, Projeto, TipoRequisito};

/// O que o alvo de uma característica técnica da casa diz ("≤ 12", ">= 5", "350 mm").
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AlvoLido {
    /// No máximo isto (vira o LSE).
    Maximo(f64),
    /// No mínimo isto (vira o LIE).
    Minimo(f64),
    /// O valor a atingir (vira o alvo).
    Valor(f64),
}

/// Lê o alvo escrito à mão na casa. `None`: não há número para aproveitar.
pub fn ler_alvo(texto: &str) -> Option<AlvoLido> {
    let t = texto.trim();
    let (tipo, resto): (fn(f64) -> AlvoLido, &str) =
        if let Some(r) = t.strip_prefix("≤").or_else(|| t.strip_prefix("<=")) {
            (AlvoLido::Maximo, r)
        } else if let Some(r) = t.strip_prefix("≥").or_else(|| t.strip_prefix(">=")) {
            (AlvoLido::Minimo, r)
        } else if let Some(r) = t.strip_prefix('<') {
            (AlvoLido::Maximo, r)
        } else if let Some(r) = t.strip_prefix('>') {
            (AlvoLido::Minimo, r)
        } else {
            (AlvoLido::Valor, t)
        };
    let numero: String = resto
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | '+'))
        .collect();
    let x: f64 = numero.replace(',', ".").parse().ok()?;
    x.is_finite().then(|| tipo(x))
}

/// Quanto a casa da qualidade levou para os requisitos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevadoDaCasa {
    /// Requisitos do cliente criados (um por necessidade).
    pub clientes: usize,
    /// Requisitos técnicos criados (um por característica técnica).
    pub tecnicos: usize,
}

impl Projeto {
    /// Quantas necessidades e quantas características técnicas da casa têm texto e ainda não
    /// têm requisito.
    pub fn soltos_na_casa(&self) -> (usize, usize) {
        let vivo = |r: Option<Id>| r.is_some_and(|r| self.requisito(r).is_some());
        (
            self.qfd
                .necessidades
                .iter()
                .filter(|n| !n.texto.trim().is_empty() && !vivo(n.requisito))
                .count(),
            self.qfd
                .tecnicas
                .iter()
                .filter(|t| !t.nome.trim().is_empty() && !vivo(t.requisito))
                .count(),
        )
    }

    /// Leva para os requisitos o que nasceu na casa da qualidade e ainda não está lá.
    pub fn casa_para_requisitos(&mut self) -> LevadoDaCasa {
        let mut feito = LevadoDaCasa::default();
        self.qfd.ajustar();
        // As necessidades viram requisitos do cliente.
        for k in 0..self.qfd.necessidades.len() {
            let n = &self.qfd.necessidades[k];
            let texto = n.texto.trim().to_string();
            if texto.is_empty() || n.requisito.is_some_and(|r| self.requisito(r).is_some()) {
                continue;
            }
            let id = self.novo_requisito(TipoRequisito::Cliente, &texto);
            self.qfd.necessidades[k].requisito = Some(id);
            feito.clientes += 1;
        }
        // As características técnicas viram requisitos técnicos, abaixo do requisito da
        // necessidade que mais pesa nelas (peso × relação).
        for k in 0..self.qfd.tecnicas.len() {
            let t = self.qfd.tecnicas[k].clone();
            let nome = t.nome.trim().to_string();
            if nome.is_empty() || t.requisito.is_some_and(|r| self.requisito(r).is_some()) {
                continue;
            }
            let pai = self
                .qfd
                .necessidades
                .iter()
                .enumerate()
                .map(|(n, nec)| (u32::from(nec.peso) * u32::from(self.qfd.relacao(n, k)), nec))
                .filter(|(pontos, nec)| *pontos > 0 && nec.requisito.is_some())
                // O primeiro vence o empate (a ordem da casa).
                .fold(None::<(u32, Id)>, |melhor, (pontos, nec)| match melhor {
                    Some((m, _)) if m >= pontos => melhor,
                    _ => nec.requisito.map(|r| (pontos, r)),
                })
                .map(|(_, r)| r);
            let id = self.novo_requisito(TipoRequisito::Tecnico, &nome);
            let spec = self.novo_id();
            if let Some(r) = self.requisito_mut(id) {
                r.pai = pai;
                let mut e = Especificacao {
                    id: spec,
                    descricao: nome.clone(),
                    unidade: t.unidade.trim().to_string(),
                    ..Default::default()
                };
                match ler_alvo(&t.alvo) {
                    Some(AlvoLido::Maximo(x)) => e.lse = Some(x),
                    Some(AlvoLido::Minimo(x)) => e.lie = Some(x),
                    Some(AlvoLido::Valor(x)) => e.alvo = Some(x),
                    None => {}
                }
                // Sem número no alvo, o requisito fica sem especificação (a rastreabilidade
                // avisa que falta especificar).
                if e.alvo.is_some() || e.lie.is_some() || e.lse.is_some() {
                    r.especificacoes.push(e);
                }
            }
            self.qfd.tecnicas[k].requisito = Some(id);
            feito.tecnicos += 1;
        }
        feito
    }

    /// Deixa a casa igual aos requisitos ligados: o título do requisito é o texto da
    /// necessidade ou o nome da característica técnica. Uma ligação com um requisito que
    /// saiu do projeto é desfeita. Devolve se algo mudou.
    pub fn puxar_requisitos_para_a_casa(&mut self) -> bool {
        let mut mudou = false;
        let titulos: std::collections::HashMap<Id, &str> = self
            .requisitos
            .iter()
            .map(|r| (r.id, r.titulo.as_str()))
            .collect();
        for n in &mut self.qfd.necessidades {
            match n.requisito.map(|r| titulos.get(&r)) {
                Some(Some(t)) if n.texto != **t => {
                    n.texto = t.to_string();
                    mudou = true;
                }
                Some(None) => {
                    n.requisito = None;
                    mudou = true;
                }
                _ => {}
            }
        }
        for t in &mut self.qfd.tecnicas {
            match t.requisito.map(|r| titulos.get(&r)) {
                Some(Some(titulo)) if t.nome != **titulo => {
                    t.nome = titulo.to_string();
                    mudou = true;
                }
                Some(None) => {
                    t.requisito = None;
                    mudou = true;
                }
                _ => {}
            }
        }
        mudou
    }

    /// Leva para os requisitos ligados o que foi escrito na casa (o texto da necessidade, o
    /// nome da característica técnica). Um requisito aprovado não muda por aqui: só por
    /// pedido de mudança.
    pub fn empurrar_a_casa_para_os_requisitos(&mut self) {
        let mut novos: Vec<(Id, String)> = Vec::new();
        for n in &self.qfd.necessidades {
            if let Some(r) = n.requisito {
                novos.push((r, n.texto.clone()));
            }
        }
        for t in &self.qfd.tecnicas {
            if let Some(r) = t.requisito {
                novos.push((r, t.nome.clone()));
            }
        }
        for (id, titulo) in novos {
            if let Some(r) = self.requisito_mut(id)
                && !r.estado.congelado()
                && r.titulo != titulo
            {
                r.titulo = titulo;
            }
        }
    }

    /// O requisito e a especificação que deram origem a uma característica crítica.
    pub fn origem_da_caracteristica(&self, c: Id) -> Option<(&Requisito, &Especificacao)> {
        self.requisitos.iter().find_map(|r| {
            r.especificacoes
                .iter()
                .find(|e| e.caracteristica == Some(c))
                .map(|e| (r, e))
        })
    }

    /// Cria a característica crítica de uma especificação, com os mesmos limites, e liga as
    /// duas. `None`: a especificação não existe ou já tem característica.
    pub fn caracteristica_da_especificacao(
        &mut self,
        requisito: Id,
        especificacao: Id,
    ) -> Option<Id> {
        let r = self.requisito(requisito)?;
        let e = r
            .especificacoes
            .iter()
            .find(|e| e.id == especificacao)?
            .clone();
        if e.caracteristica
            .is_some_and(|c| self.caracteristicas.iter().any(|x| x.id == c))
        {
            return None;
        }
        let nome = if e.descricao.trim().is_empty() {
            r.titulo.clone()
        } else {
            e.descricao.trim().to_string()
        };
        let id = self.nova_caracteristica(&nome, nominal_de(&e), e.lie, e.lse);
        if let Some(c) = self.caracteristicas.iter_mut().find(|c| c.id == id) {
            c.unidade = e.unidade.clone();
            c.item = e.item;
        }
        if let Some(e) = self
            .requisito_mut(requisito)?
            .especificacoes
            .iter_mut()
            .find(|e| e.id == especificacao)
        {
            e.caracteristica = Some(id);
        }
        Some(id)
    }

    /// Se a característica ligada a uma especificação tem limites, nominal ou unidade
    /// diferentes dos dela.
    pub fn especificacao_difere(&self, e: &Especificacao) -> bool {
        let Some(c) = e
            .caracteristica
            .and_then(|c| self.caracteristicas.iter().find(|x| x.id == c))
        else {
            return false;
        };
        difere(e, c)
    }

    /// Põe na característica ligada os limites, o nominal e a unidade da especificação (o
    /// requisito é quem manda). Devolve se mudou.
    pub fn igualar_caracteristica(&mut self, requisito: Id, especificacao: Id) -> bool {
        let Some(e) = self
            .requisito(requisito)
            .and_then(|r| r.especificacoes.iter().find(|e| e.id == especificacao))
            .cloned()
        else {
            return false;
        };
        let Some(c) = e
            .caracteristica
            .and_then(|c| self.caracteristicas.iter_mut().find(|x| x.id == c))
        else {
            return false;
        };
        if !difere(&e, c) {
            return false;
        }
        c.lie = e.lie;
        c.lse = e.lse;
        c.unidade = e.unidade.clone();
        if e.alvo.is_some()
            || c.nominal < e.lie.unwrap_or(f64::MIN)
            || c.nominal > e.lse.unwrap_or(f64::MAX)
        {
            c.nominal = nominal_de(&e);
        }
        true
    }
}

/// O nominal que uma especificação pede: o alvo, o meio dos limites, ou o limite que houver.
fn nominal_de(e: &Especificacao) -> f64 {
    match (e.alvo, e.lie, e.lse) {
        (Some(a), _, _) => a,
        (None, Some(a), Some(b)) => (a + b) / 2.0,
        (None, Some(a), None) => a,
        (None, None, Some(b)) => b,
        (None, None, None) => 0.0,
    }
}

fn difere(e: &Especificacao, c: &Caracteristica) -> bool {
    e.lie != c.lie
        || e.lse != c.lse
        || e.unidade.trim() != c.unidade.trim()
        || e.alvo.is_some_and(|a| a != c.nominal)
}

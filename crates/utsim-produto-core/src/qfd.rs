//! A casa da qualidade (QFD):
//!
//! - as necessidades do cliente (linhas), com peso de 1 a 5;
//! - as características técnicas (colunas), com sentido de melhoria, alvo e dificuldade;
//! - a relação entre elas (0, 1, 3 ou 9) e a importância técnica que sai disso;
//! - o telhado: a correlação entre as características técnicas (de −2 a +2);
//! - a avaliação competitiva: a nota (1 a 5) do nosso produto e dos concorrentes em cada
//!   necessidade, e a meta.

use serde::{Deserialize, Serialize};

/// Para onde a característica técnica deve ir.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sentido {
    Aumentar,
    #[default]
    Alvo,
    Diminuir,
}

impl Sentido {
    /// O próximo no ciclo de clique.
    pub fn proximo(self) -> Sentido {
        match self {
            Sentido::Aumentar => Sentido::Alvo,
            Sentido::Alvo => Sentido::Diminuir,
            Sentido::Diminuir => Sentido::Aumentar,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Necessidade {
    pub texto: String,
    /// Peso de 1 a 5.
    pub peso: u8,
    /// O requisito do cliente ligado, se houver.
    #[serde(default)]
    pub requisito: Option<crate::Id>,
    /// A nota de cada concorrente (na ordem de [`Qfd::concorrentes`]), de 1 a 5; 0: sem nota.
    #[serde(default)]
    pub avaliacoes: Vec<u8>,
    /// A nota que queremos alcançar (0: sem meta).
    #[serde(default)]
    pub meta: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CaracteristicaTecnica {
    pub nome: String,
    #[serde(default)]
    pub unidade: String,
    #[serde(default)]
    pub sentido: Sentido,
    /// O valor-alvo (texto livre: "≤ 12", "350").
    #[serde(default)]
    pub alvo: String,
    /// A dificuldade técnica, de 1 a 5 (0: não avaliada).
    #[serde(default)]
    pub dificuldade: u8,
    /// O requisito técnico ligado, se houver (o título dele é o nome que vale).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requisito: Option<crate::Id>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qfd {
    pub necessidades: Vec<Necessidade>,
    pub tecnicas: Vec<CaracteristicaTecnica>,
    /// `relacao[n][t]`: 0, 1, 3 ou 9.
    #[serde(default)]
    pub relacao: Vec<Vec<u8>>,
    /// `correlacao[a][b]` (com `a < b`): de −2 (forte negativa) a +2 (forte positiva).
    #[serde(default)]
    pub correlacao: Vec<Vec<i8>>,
    /// O nosso produto e os concorrentes da avaliação competitiva (o primeiro é o nosso).
    #[serde(default)]
    pub concorrentes: Vec<String>,
}

/// Os valores aceitos numa célula.
pub const FORCAS: [u8; 4] = [0, 1, 3, 9];
/// O ciclo de clique de uma correlação do telhado.
pub const CORRELACOES: [i8; 5] = [0, 2, 1, -1, -2];

impl Qfd {
    /// Acerta o tamanho das matrizes às listas (o que é novo vale 0).
    pub fn ajustar(&mut self) {
        let t = self.tecnicas.len();
        self.relacao.resize(self.necessidades.len(), Vec::new());
        for linha in &mut self.relacao {
            linha.resize(t, 0);
        }
        self.correlacao.resize(t, Vec::new());
        for linha in &mut self.correlacao {
            linha.resize(t, 0);
        }
        let c = self.concorrentes.len();
        for n in &mut self.necessidades {
            n.avaliacoes.resize(c, 0);
        }
    }

    pub fn relacao(&self, n: usize, t: usize) -> u8 {
        self.relacao
            .get(n)
            .and_then(|l| l.get(t))
            .copied()
            .unwrap_or(0)
    }

    /// Troca a relação pela seguinte do ciclo 0 → 1 → 3 → 9 → 0.
    pub fn ciclar_relacao(&mut self, n: usize, t: usize) {
        self.ajustar();
        if let Some(c) = self.relacao.get_mut(n).and_then(|l| l.get_mut(t)) {
            let k = FORCAS.iter().position(|x| x == c).unwrap_or(0);
            *c = FORCAS[(k + 1) % FORCAS.len()];
        }
    }

    /// A correlação entre duas características técnicas (simétrica; 0 com ela mesma).
    pub fn correlacao(&self, a: usize, b: usize) -> i8 {
        if a == b {
            return 0;
        }
        let (a, b) = (a.min(b), a.max(b));
        self.correlacao
            .get(a)
            .and_then(|l| l.get(b))
            .copied()
            .unwrap_or(0)
    }

    /// Troca a correlação pela seguinte do ciclo 0 → ++ → + → − → −− → 0.
    pub fn ciclar_correlacao(&mut self, a: usize, b: usize) {
        if a == b {
            return;
        }
        self.ajustar();
        let (a, b) = (a.min(b), a.max(b));
        if let Some(c) = self.correlacao.get_mut(a).and_then(|l| l.get_mut(b)) {
            let k = CORRELACOES.iter().position(|x| x == c).unwrap_or(0);
            *c = CORRELACOES[(k + 1) % CORRELACOES.len()];
        }
    }

    pub fn adicionar_necessidade(&mut self, texto: &str, peso: u8, requisito: Option<crate::Id>) {
        self.necessidades.push(Necessidade {
            texto: texto.to_string(),
            peso: peso.clamp(1, 5),
            requisito,
            ..Default::default()
        });
        self.ajustar();
    }

    pub fn remover_necessidade(&mut self, n: usize) {
        if n < self.necessidades.len() {
            self.necessidades.remove(n);
            if n < self.relacao.len() {
                self.relacao.remove(n);
            }
        }
        self.ajustar();
    }

    pub fn adicionar_tecnica(&mut self, nome: &str) {
        self.tecnicas.push(CaracteristicaTecnica {
            nome: nome.to_string(),
            ..Default::default()
        });
        self.ajustar();
    }

    /// Tira a coluna `t` da relação e a linha e a coluna `t` do telhado.
    pub fn remover_tecnica(&mut self, t: usize) {
        if t >= self.tecnicas.len() {
            return;
        }
        self.ajustar();
        self.tecnicas.remove(t);
        for l in &mut self.relacao {
            l.remove(t);
        }
        self.correlacao.remove(t);
        for l in &mut self.correlacao {
            l.remove(t);
        }
    }

    /// Leva a necessidade `de` para a posição `para` (a linha da relação vai junto, e as notas
    /// da avaliação competitiva já moram nela).
    pub fn mover_necessidade(&mut self, de: usize, para: usize) {
        let n = self.necessidades.len();
        if de >= n || para >= n || de == para {
            return;
        }
        self.ajustar();
        let x = self.necessidades.remove(de);
        self.necessidades.insert(para, x);
        let l = self.relacao.remove(de);
        self.relacao.insert(para, l);
    }

    /// Leva a característica técnica `de` para a posição `para`: a coluna da relação e a linha
    /// e a coluna do telhado vão junto, e cada correlação continua entre o mesmo par.
    pub fn mover_tecnica(&mut self, de: usize, para: usize) {
        let t = self.tecnicas.len();
        if de >= t || para >= t || de == para {
            return;
        }
        self.ajustar();
        // A ordem nova: `ordem[k]` é a posição antiga de quem fica em `k`.
        let mut ordem: Vec<usize> = (0..t).collect();
        let x = ordem.remove(de);
        ordem.insert(para, x);
        let antes = self.clone();
        self.tecnicas = ordem.iter().map(|&k| antes.tecnicas[k].clone()).collect();
        for (n, linha) in self.relacao.iter_mut().enumerate() {
            *linha = ordem.iter().map(|&k| antes.relacao(n, k)).collect();
        }
        let mut corr = vec![vec![0i8; t]; t];
        for a in 0..t {
            for b in a + 1..t {
                corr[a][b] = antes.correlacao(ordem[a], ordem[b]);
            }
        }
        self.correlacao = corr;
    }

    pub fn adicionar_concorrente(&mut self, nome: &str) {
        self.concorrentes.push(nome.to_string());
        self.ajustar();
    }

    pub fn remover_concorrente(&mut self, c: usize) {
        if c >= self.concorrentes.len() {
            return;
        }
        self.ajustar();
        self.concorrentes.remove(c);
        for n in &mut self.necessidades {
            n.avaliacoes.remove(c);
        }
    }

    /// A importância de cada característica técnica: soma de peso × relação.
    pub fn importancia(&self) -> Vec<f64> {
        (0..self.tecnicas.len())
            .map(|t| {
                self.necessidades
                    .iter()
                    .enumerate()
                    .map(|(n, nec)| f64::from(nec.peso) * f64::from(self.relacao(n, t)))
                    .sum()
            })
            .collect()
    }

    /// A importância em porcentagem do total.
    pub fn importancia_relativa(&self) -> Vec<f64> {
        let imp = self.importancia();
        let total: f64 = imp.iter().sum();
        imp.iter()
            .map(|x| if total > 0.0 { 100.0 * x / total } else { 0.0 })
            .collect()
    }

    /// A ordem das características técnicas da mais importante para a menos (1 é a primeira).
    pub fn ranking(&self) -> Vec<usize> {
        let imp = self.importancia();
        let mut idx: Vec<usize> = (0..imp.len()).collect();
        idx.sort_by(|a, b| imp[*b].total_cmp(&imp[*a]).then(a.cmp(b)));
        let mut pos = vec![0; imp.len()];
        for (k, i) in idx.into_iter().enumerate() {
            pos[i] = k + 1;
        }
        pos
    }

    /// Necessidades sem nenhuma relação forte ou média (só 0 ou 1): mal atendidas.
    pub fn necessidades_fracas(&self) -> Vec<usize> {
        (0..self.necessidades.len())
            .filter(|&n| (0..self.tecnicas.len()).all(|t| self.relacao(n, t) < 3))
            .collect()
    }

    /// Características técnicas sem relação com nenhuma necessidade.
    pub fn tecnicas_soltas(&self) -> Vec<usize> {
        (0..self.tecnicas.len())
            .filter(|&t| (0..self.necessidades.len()).all(|n| self.relacao(n, t) == 0))
            .collect()
    }

    /// Pares de características em conflito (correlação negativa): melhorar uma piora a outra.
    pub fn conflitos(&self) -> Vec<(usize, usize)> {
        let t = self.tecnicas.len();
        let mut v = Vec::new();
        for a in 0..t {
            for b in a + 1..t {
                if self.correlacao(a, b) < 0 {
                    v.push((a, b));
                }
            }
        }
        v
    }
}

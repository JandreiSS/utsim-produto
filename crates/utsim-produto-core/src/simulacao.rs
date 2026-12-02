//! O produto na simulação: um modelo do UTSim gerado a partir das variantes, da estrutura e
//! dos roteiros, ou os tempos e as características gravados num modelo que já existe.
//!
//! O modelo gerado é a rede que os roteiros pedem:
//!
//! - um tipo de item por variante (ou por produto, sem variantes), na mesma ordem: o tipo
//!   `k` (a partir de 1) é a `k`-ésima variante;
//! - uma fonte "Chegada" com a mistura das variantes pela participação na demanda;
//! - para cada grupo de estações (uma só, ou várias em paralelo), uma fila; para cada
//!   estação, um processador com o nome do recurso;
//! - cada variante segue o roteiro dela: onde os destinos diferem, a porta vem de um rótulo
//!   `rota_<n>` do tipo de item;
//! - o retrabalho e o refugo de uma operação são uma fila de passagem "Desvio" com saída
//!   por pesos;
//! - com a montagem em paralelo ([`Config::juncao`]), cada componente com roteiro é feito
//!   no trecho dele: um separador copia o pedido para cada componente, e um combinador
//!   junta as quantidades da estrutura antes da primeira operação do item que os recebe;
//! - o tempo de cada variante entra numa receita (`recipe`) sobre o rótulo `type` (ou
//!   `peca`, com a montagem em paralelo);
//! - as características com operação vão para `quality.characteristics` do processador,
//!   com LIE e LSE (a Qualidade lê do nó);
//! - uma saída "Saída" e, se houver refugo, as saídas dele.
//!
//! Só campos que o formato do modelo já tem são escritos.

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use serde_json::{Value, json};
use utsim_core::{Dist, ITEM_TYPE_LABEL};
use utsim_model::{CharacteristicDef, Model, ObjectKind, QualityDef, Recipe, RecipeTime};

use crate::{Erro, Id, Operacao, Projeto, TipoItem, Variante};

/// Os parâmetros da corrida do modelo gerado (gravados no projeto, em `simulacao`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Config {
    /// Intervalo médio entre chegadas (exponencial), na unidade de tempo dos roteiros.
    pub intervalo: f64,
    pub duracao: f64,
    pub aquecimento: f64,
    pub replicacoes: u32,
    /// Onde gerar o modelo; vazio: ao lado do projeto, com o nome dele.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub destino: String,
    /// A montagem em paralelo: cada componente com roteiro é feito no trecho dele, ao mesmo
    /// tempo que os outros, e todos se juntam (nas quantidades da estrutura) antes da
    /// primeira operação do item que os recebe. Sem isso, os componentes são feitos um
    /// depois do outro, na mesma peça que anda pela linha.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub juncao: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            intervalo: 10.0,
            duracao: 28_800.0,
            aquecimento: 0.0,
            replicacoes: 5,
            destino: String::new(),
            juncao: false,
        }
    }
}

/// O que passa pela linha: uma variante (ou um produto sem variantes).
#[derive(Clone, Debug)]
pub struct Fluxo {
    pub nome: String,
    pub variante: Option<Id>,
    pub produto: Id,
    pub demanda: f64,
    pub cor: Option<String>,
    pub operacoes: Vec<Operacao>,
}

/// Um recurso da linha e os tempos de cada fluxo nele.
#[derive(Clone, Debug)]
pub struct Recurso {
    pub nome: String,
    pub capacidade: usize,
    pub setup: Option<Dist>,
    /// Por trecho, na ordem de [`Rede::trechos`]: o tempo (`None`: não passa por aqui). Os
    /// primeiros trechos são os dos fluxos, na ordem deles: sem a montagem em paralelo, é
    /// o tempo de cada fluxo.
    pub tempos: Vec<Option<Dist>>,
    /// As operações que caem neste recurso.
    pub operacoes: Vec<Id>,
}

/// A linha que o produto pede, antes de virar modelo.
#[derive(Clone, Debug)]
pub struct Linha {
    pub fluxos: Vec<Fluxo>,
    pub recursos: Vec<Recurso>,
    pub avisos: Vec<Mensagem>,
}

/// O nome da chegada, da saída e da saída do refugo no modelo gerado.
pub const CHEGADA: &str = "Chegada";
pub const SAIDA: &str = "Saída";
pub const REFUGO: &str = "Refugo";
/// A saída das peças refugadas num trecho de componente (outra entra no lugar).
pub const REFUGO_DE_PECAS: &str = "Refugo de componentes";
/// O rótulo que diz de que trecho é a peça, no modelo com a montagem em paralelo.
pub const ROTULO_DA_PECA: &str = "peca";

/// Um grupo de estações que fazem a mesma operação: uma fila e os recursos que ela alimenta
/// (um só, ou vários em paralelo).
#[derive(Clone, Debug, PartialEq)]
pub struct Grupo {
    /// O nome da fila no modelo.
    pub fila: String,
    /// As estações, como índices em [`Linha::recursos`].
    pub estacoes: Vec<usize>,
}

/// Um passo do caminho de um fluxo.
#[derive(Clone, Debug, PartialEq)]
pub struct Passo {
    /// O grupo onde a operação é feita (índice em [`Rede::grupos`]).
    pub grupo: usize,
    pub operacao: Id,
    /// A fração que volta depois deste passo.
    pub retrabalho: f64,
    /// Para que passo do caminho o retrabalho volta (o próprio, se não houver outro).
    pub volta: usize,
    /// A fração que sai da linha depois deste passo.
    pub refugo: f64,
}

/// Um trecho da rede: a linha que faz um item, com um passo por operação. Sem a montagem
/// em paralelo, cada fluxo tem um trecho só. Com ela, cada componente com roteiro tem o
/// trecho dele, e os trechos se juntam antes do primeiro passo do trecho que os recebe.
#[derive(Clone, Debug, PartialEq)]
pub struct Trecho {
    /// O fluxo (índice em [`Linha::fluxos`]).
    pub fluxo: usize,
    /// O item que sai pronto do trecho.
    pub item: Id,
    pub nome: String,
    pub passos: Vec<Passo>,
    /// O trecho que recebe este (índice em [`Rede::trechos`], sempre menor que o deste).
    /// `None`: é o trecho do produto, que vai para a saída.
    pub pai: Option<usize>,
    /// Quantas unidades deste entram em cada unidade do pai.
    pub quantidade: usize,
}

/// A rede que os roteiros pedem: os recursos, os grupos e os trechos de cada fluxo.
#[derive(Clone, Debug)]
pub struct Rede {
    pub linha: Linha,
    pub grupos: Vec<Grupo>,
    /// Primeiro o trecho de cada fluxo, na ordem de [`Linha::fluxos`] (o do produto);
    /// depois os dos componentes, cada um depois do trecho que o recebe.
    pub trechos: Vec<Trecho>,
}

/// Para onde uma peça vai ao sair de um grupo.
#[derive(Clone, Debug, PartialEq)]
struct SaidaDoGrupo {
    segue: String,
    retrabalho: f64,
    volta: String,
    refugo: f64,
    /// Num trecho de componente, a peça refugada é reposta: onde a nova entra.
    repor: Option<String>,
}

impl Rede {
    /// Todos os fluxos passam pelos mesmos grupos na mesma ordem, sem estação em paralelo,
    /// retrabalho, refugo nem junção: a linha em série de sempre.
    pub fn em_serie(&self) -> bool {
        let simples = |t: &Trecho| {
            t.pai.is_none()
                && t.passos
                    .iter()
                    .all(|p| p.retrabalho == 0.0 && p.refugo == 0.0)
        };
        let ordem = |t: &Trecho| t.passos.iter().map(|p| p.grupo).collect::<Vec<_>>();
        self.grupos.iter().all(|g| g.estacoes.len() == 1)
            && self.trechos.iter().all(simples)
            && self
                .trechos
                .windows(2)
                .all(|par| ordem(&par[0]) == ordem(&par[1]))
    }

    /// Se algum trecho de componente se junta a outro (a montagem em paralelo).
    pub fn tem_juncao(&self) -> bool {
        self.trechos.iter().any(|t| t.pai.is_some())
    }

    /// Os trechos que entram neste, na ordem da estrutura.
    pub fn filhos(&self, trecho: usize) -> Vec<usize> {
        (0..self.trechos.len())
            .filter(|t| self.trechos[*t].pai == Some(trecho))
            .collect()
    }

    /// Se algum passo manda produtos para o refugo (a peça sai da linha).
    pub fn tem_refugo(&self) -> bool {
        self.trechos
            .iter()
            .filter(|t| t.pai.is_none())
            .flat_map(|t| &t.passos)
            .any(|p| p.refugo > 0.0)
    }

    /// Se algum trecho de componente refuga peças (outra entra no lugar).
    pub fn tem_refugo_de_pecas(&self) -> bool {
        self.trechos
            .iter()
            .filter(|t| t.pai.is_some())
            .flat_map(|t| &t.passos)
            .any(|p| p.refugo > 0.0)
    }

    /// A camada de cada grupo no desenho: um grupo fica depois de todos os que o antecedem
    /// em algum trecho, e o primeiro grupo de um trecho fica depois do último de cada
    /// trecho que entra nele (o retrabalho não conta).
    pub fn niveis(&self) -> Vec<usize> {
        let n = self.grupos.len();
        let mut pares: Vec<(usize, usize)> = Vec::new();
        for t in &self.trechos {
            pares.extend(t.passos.windows(2).map(|par| (par[0].grupo, par[1].grupo)));
            if let (Some(pai), Some(ultimo)) = (t.pai, t.passos.last())
                && let Some(primeiro) = self.trechos[pai].passos.first()
            {
                pares.push((ultimo.grupo, primeiro.grupo));
            }
        }
        let mut nivel = vec![0usize; n];
        // Caminhos em sentidos opostos fariam as camadas crescer sem parar: o número de
        // voltas e a camada têm teto.
        for _ in 0..n {
            let mut mudou = false;
            for &(a, b) in &pares {
                if a != b && nivel[b] <= nivel[a] && nivel[a] + 1 < n {
                    nivel[b] = nivel[a] + 1;
                    mudou = true;
                }
            }
            if !mudou {
                break;
            }
        }
        // Com a junção, o trecho de um componente fica encostado em quem o recebe: cada
        // grupo vai para a camada mais tardia que os grupos seguintes deixam.
        if self.tem_juncao() {
            for _ in 0..n {
                let mut mudou = false;
                for g in 0..n {
                    let seguintes: Vec<usize> = pares
                        .iter()
                        .filter(|(a, b)| *a == g && *b != g)
                        .map(|(_, b)| nivel[*b])
                        .collect();
                    // Sem ninguém depois, ou com um caminho no sentido contrário: fica.
                    let Some(menor) = seguintes.iter().min() else {
                        continue;
                    };
                    if *menor > nivel[g] + 1 {
                        nivel[g] = menor - 1;
                        mudou = true;
                    }
                }
                if !mudou {
                    break;
                }
            }
        }
        nivel
    }

    /// Os tempos médios de um fluxo numa estação: um por trecho do fluxo que passa por ela
    /// (com a montagem em paralelo, dois componentes podem usar a mesma estação), sem
    /// repetir.
    pub fn tempos_do_fluxo(&self, recurso: usize, fluxo: usize) -> Vec<f64> {
        let mut v: Vec<f64> = Vec::new();
        let Some(r) = self.linha.recursos.get(recurso) else {
            return v;
        };
        for (t, trecho) in self.trechos.iter().enumerate() {
            if trecho.fluxo == fluxo
                && let Some(d) = r.tempos.get(t).and_then(|d| d.as_ref())
            {
                let m = d.mean();
                if !v.iter().any(|x| (*x - m).abs() < 1e-12) {
                    v.push(m);
                }
            }
        }
        v
    }

    /// Quantas vezes, em média, uma peça pedida ao trecho passa por cada passo dele: 1 numa
    /// linha sem desvios, mais com retrabalho. No trecho do produto, menos depois de um
    /// refugo; num trecho de componente, a peça refugada é reposta e a nova começa do
    /// primeiro passo.
    pub fn visitas(&self, trecho: usize) -> Vec<f64> {
        let Some(t) = self.trechos.get(trecho) else {
            return Vec::new();
        };
        let caminho = &t.passos;
        let repoe = t.pai.is_some();
        let mut v = vec![0.0; caminho.len()];
        // As equações de tráfego, por repetição: converge porque de todo passo sai menos
        // do que entra de volta (retrabalho e refugo abaixo de 1).
        for _ in 0..2000 {
            let mut novo = vec![0.0; caminho.len()];
            for (i, x) in novo.iter_mut().enumerate() {
                *x = if i == 0 {
                    1.0
                } else {
                    v[i - 1] * (1.0 - caminho[i - 1].retrabalho - caminho[i - 1].refugo)
                };
                for (m, p) in caminho.iter().enumerate() {
                    if p.retrabalho > 0.0 && p.volta == i {
                        *x += v[m] * p.retrabalho;
                    }
                    if repoe && i == 0 {
                        *x += v[m] * p.refugo;
                    }
                }
            }
            let erro: f64 = novo.iter().zip(&v).map(|(a, b)| (a - b).abs()).sum();
            v = novo;
            if erro < 1e-12 {
                break;
            }
        }
        v
    }

    /// Quantas vezes um trecho começa para cada unidade pedida a ele: 1, mais as peças
    /// repostas depois de um refugo (só num trecho de componente).
    pub fn comecos(&self, trecho: usize) -> f64 {
        let Some(t) = self.trechos.get(trecho) else {
            return 1.0;
        };
        if t.pai.is_none() {
            return 1.0;
        }
        let repostas: f64 = t
            .passos
            .iter()
            .zip(self.visitas(trecho))
            .map(|(p, v)| v * p.refugo)
            .sum();
        1.0 + repostas
    }

    /// Quantas unidades de cada trecho são pedidas para um produto: a quantidade na
    /// estrutura, vezes o que o pai pede, vezes quantas vezes o pai começa (cada começo do
    /// pai consome um jogo de componentes).
    pub fn vezes(&self) -> Vec<f64> {
        let mut v = vec![1.0; self.trechos.len()];
        for t in 0..self.trechos.len() {
            if let Some(pai) = self.trechos[t].pai.filter(|p| *p < t) {
                v[t] = self.trechos[t].quantidade as f64 * v[pai] * self.comecos(pai);
            }
        }
        v
    }

    /// A parte da chegada que é de cada fluxo (soma 1).
    pub fn partes(&self) -> Vec<f64> {
        let fluxos = &self.linha.fluxos;
        let total: f64 = fluxos.iter().map(|f| f.demanda.max(0.0)).sum();
        fluxos
            .iter()
            .map(|f| {
                if total > 0.0 {
                    f.demanda.max(0.0) / total
                } else {
                    1.0 / fluxos.len().max(1) as f64
                }
            })
            .collect()
    }

    /// A carga estimada de cada estação (na ordem de [`Linha::recursos`]): o trabalho que
    /// chega ao grupo dela, com as voltas do retrabalho e as quantidades da junção, sobre o
    /// que as estações do grupo dão conta juntas. Acima de 1, a fila cresce.
    pub fn cargas(&self, intervalo: f64) -> Vec<f64> {
        let mut carga = vec![0.0; self.linha.recursos.len()];
        if !(intervalo.is_finite() && intervalo > 0.0) {
            return carga;
        }
        let partes = self.partes();
        let vezes = self.vezes();
        let visitas: Vec<Vec<f64>> = (0..self.trechos.len()).map(|t| self.visitas(t)).collect();
        for (g, grupo) in self.grupos.iter().enumerate() {
            let mut rho = 0.0;
            for (t, trecho) in self.trechos.iter().enumerate() {
                let passagens: f64 = trecho
                    .passos
                    .iter()
                    .zip(&visitas[t])
                    .filter(|(p, _)| p.grupo == g)
                    .map(|(_, v)| *v)
                    .sum::<f64>()
                    * vezes[t];
                if passagens <= 0.0 {
                    continue;
                }
                // O que o grupo atende deste trecho por unidade de tempo.
                let mut vazao = 0.0;
                let mut instantaneo = false;
                for &e in &grupo.estacoes {
                    let r = &self.linha.recursos[e];
                    match r.tempos[t].as_ref().map(Dist::mean) {
                        Some(x) if x > 0.0 => vazao += r.capacidade.max(1) as f64 / x,
                        Some(_) => instantaneo = true,
                        None => {}
                    }
                }
                if !instantaneo && vazao > 0.0 {
                    rho += partes[trecho.fluxo] / intervalo * passagens / vazao;
                }
            }
            for &e in &grupo.estacoes {
                // Uma estação em dois grupos soma a carga dos dois.
                carga[e] += rho;
            }
        }
        carga
    }

    /// Dois trechos de componente que dão no mesmo: o mesmo item, na mesma quantidade,
    /// pelos mesmos passos, com os mesmos tempos e os mesmos componentes.
    fn iguais(&self, a: usize, b: usize) -> bool {
        let (x, y) = (&self.trechos[a], &self.trechos[b]);
        x.item == y.item
            && x.quantidade == y.quantidade
            && x.passos == y.passos
            && self
                .linha
                .recursos
                .iter()
                .all(|r| r.tempos[a] == r.tempos[b])
            && self.filhos_iguais(a, b)
    }

    fn filhos_iguais(&self, a: usize, b: usize) -> bool {
        let (fa, fb) = (self.filhos(a), self.filhos(b));
        fa.len() == fb.len() && fa.iter().zip(&fb).all(|(x, y)| self.iguais(*x, *y))
    }

    fn casar(&self, a: usize, b: usize, modelo: &mut [usize]) {
        modelo[b] = a;
        for (x, y) in self.filhos(a).into_iter().zip(self.filhos(b)) {
            self.casar(x, y, modelo);
        }
    }

    /// Para cada trecho, o trecho que dá nome aos nós da junção no modelo. Dois fluxos com
    /// a mesma montagem (variantes que só mudam de cor ou de tempo no trecho do produto)
    /// usam os mesmos separadores, combinadores e trechos de componente.
    pub fn modelos(&self) -> Vec<usize> {
        let mut modelo: Vec<usize> = (0..self.trechos.len()).collect();
        let raizes = self.linha.fluxos.len().min(self.trechos.len());
        for r in 0..raizes {
            if self.filhos(r).is_empty() {
                continue;
            }
            let antes = (0..r).find(|&a| {
                modelo[a] == a
                    && self.trechos[a].passos == self.trechos[r].passos
                    && self.filhos_iguais(a, r)
            });
            if let Some(a) = antes {
                self.casar(a, r, &mut modelo);
            }
        }
        modelo
    }
}

/// Um aviso ou um erro da exportação: a chave do texto (`exp-<chave>` em `produto.ftl`) e
/// os valores com nome, para o app mostrar na língua de quem usa. `Display` dá o texto em
/// português.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mensagem {
    pub chave: &'static str,
    pub args: Vec<(&'static str, String)>,
}

impl Mensagem {
    pub fn nova(chave: &'static str, args: &[(&'static str, &str)]) -> Self {
        Self {
            chave,
            args: args.iter().map(|(k, v)| (*k, v.to_string())).collect(),
        }
    }

    /// Todas as chaves, para conferir que as cinco línguas têm cada uma.
    pub const CHAVES: &'static [&'static str] = &[
        "sem_produto",
        "sem_recursos",
        "desvio_demais",
        "quantidade_inteira",
        "volta_outro_trecho",
        "juncao_fora_do_modelo",
        "juncao_so_no_modelo",
        "juncao_diferente",
        "operacao_sem_recurso",
        "passa_duas_vezes",
        "tempo_invalido",
        "caracteristica_repetida",
        "intervalo_zero",
        "demanda_zero",
        "recurso_reservado",
        "tipo_novo",
        "sem_processador",
        "nao_e_processador",
    ];

    /// As chaves das regras do projeto ([`crate::Erro::Aviso`], `err-<chave>`).
    pub const REGRAS: &'static [&'static str] = &[
        "quantidade_zero",
        "item_nao_existe",
        "item_ciclo",
        "componente_fora",
        "requisito_ciclo",
        "requisito_nao_existe",
        "requisito_aprovado",
        "pedido_nao_existe",
        "pedido_decidido",
        "pedido_usado",
        "projeto_encerrado",
        "projeto_aberto",
        "sem_fases",
        "portao_pendencias",
        "primeira_fase",
        "fase_fora",
        "fase_comecou",
        "fase_com_decisao",
    ];

    fn modelo(&self) -> &'static str {
        match self.chave {
            "sem_produto" => {
                "não há produto para simular: crie um item do tipo produto ou uma variante"
            }
            "sem_recursos" => "nenhuma operação com recurso: defina os roteiros antes de simular",
            "desvio_demais" => {
                "{fluxo}: em {operacao}, o retrabalho e o refugo somam mais de 95 %; foram reduzidos para 95 %"
            }
            "quantidade_inteira" => {
                "{fluxo}: {item} entra {quantidade} vezes na estrutura; a junção usa {usada}"
            }
            "volta_outro_trecho" => {
                "{fluxo}: o retrabalho de {operacao} voltaria para a linha de outro componente; com a montagem em paralelo, ele refaz a própria operação"
            }
            "juncao_fora_do_modelo" => {
                "o modelo não tem a montagem em paralelo: os tempos foram gravados como na linha em série; gere o modelo de novo para ter a junção"
            }
            "juncao_so_no_modelo" => {
                "o modelo tem a montagem em paralelo e o produto não: os tempos foram gravados como na linha em série; gere o modelo de novo"
            }
            "juncao_diferente" => {
                "{objeto}: a junção do modelo não é a do produto; as quantidades da junção ficaram como estavam: gere o modelo de novo"
            }
            "operacao_sem_recurso" => {
                "{fluxo}: a operação {operacao} não tem recurso e fica de fora"
            }
            "passa_duas_vezes" => {
                "{fluxo}: passa duas vezes por {recurso}; só a primeira operação conta"
            }
            "tempo_invalido" => "{recurso}: tempo inválido: {erro}",
            "caracteristica_repetida" => "{recurso}: a característica {nome} aparece duas vezes",
            "intervalo_zero" => "o intervalo entre chegadas precisa ser maior que zero",
            "demanda_zero" => "a demanda das variantes soma zero",
            "recurso_reservado" => "o recurso não pode se chamar {recurso}",
            "tipo_novo" => "tipo de item novo no modelo: {tipo}",
            "sem_processador" => "o modelo não tem o processador {recurso}",
            "nao_e_processador" => "{recurso} existe no modelo mas não é um processador",
            "quantidade_zero" => "a quantidade precisa ser maior que zero",
            "item_nao_existe" => "o item #{id} não existe",
            "item_ciclo" => "o item ficaria dentro dele mesmo",
            "componente_fora" => "o componente não está nesse item",
            "requisito_ciclo" => "o requisito ficaria abaixo dele mesmo",
            "requisito_nao_existe" => "o requisito #{id} não existe",
            "requisito_aprovado" => {
                "{codigo} já está aprovado: a alteração precisa de um pedido de mudança aprovado"
            }
            "pedido_nao_existe" => "o pedido #{id} não existe",
            "pedido_decidido" => "{codigo} já foi decidido",
            "pedido_usado" => {
                "{codigo} foi aprovado e está no histórico dos requisitos: fica como registro"
            }
            "projeto_encerrado" => "o projeto já foi encerrado; reabra para decidir de novo",
            "projeto_aberto" => "o projeto não está encerrado",
            "sem_fases" => "não há fases",
            "portao_pendencias" => "o portão tem {n} pendência(s)",
            "primeira_fase" => "já está na primeira fase",
            "fase_fora" => "fase fora da lista",
            "fase_comecou" => "só as fases que ainda não começaram mudam de lugar ou saem",
            "fase_com_decisao" => "a fase tem decisões registradas: fica como registro",
            _ => "{chave}",
        }
    }
}

impl fmt::Display for Mensagem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = self.modelo().replace("{chave}", self.chave);
        for (k, v) in &self.args {
            s = s.replace(&format!("{{{k}}}"), v);
        }
        f.write_str(&s)
    }
}

/// Um nome que serve de rótulo no modelo (sem espaços).
pub fn nome_de_rotulo(s: &str) -> String {
    let t: String = s
        .trim()
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect();
    if t.is_empty() {
        "caracteristica".into()
    } else {
        t
    }
}

/// Nome, variante, produto, demanda e cor de um fluxo, antes dos roteiros.
type BaseFluxo = (String, Option<Id>, Id, f64, Option<String>);

/// Um nó da árvore da montagem: o item, as operações do trecho dele e os componentes com
/// roteiro, cada um com a quantidade.
struct No {
    item: Id,
    ops: Vec<Operacao>,
    filhos: Vec<(No, f64)>,
}

/// Um trecho antes dos passos.
struct Proto {
    fluxo: usize,
    item: Id,
    ops: Vec<Operacao>,
    pai: Option<usize>,
    quantidade: usize,
}

/// Os nós de apoio de um trecho no modelo com a montagem em paralelo.
#[derive(Clone, Default)]
struct Apoio {
    /// Onde a peça de um trecho de componente entra (marca o rótulo da peça e as rotas).
    entrada: Option<String>,
    /// Onde a peça pronta espera pela junção.
    pronto: Option<String>,
    /// O separador que copia o pedido para cada componente, a fila do pedido e o
    /// combinador que junta tudo (só num trecho que recebe componentes).
    separar: Option<String>,
    pedidos: Option<String>,
    juntar: Option<String>,
}

/// Um nome que ainda não foi usado no modelo: `base`, ou `base (2)`, `base (3)`...
fn nome_livre(base: String, usados: &mut BTreeSet<String>) -> String {
    let mut nome = base.clone();
    let mut n = 2;
    while usados.contains(&nome) {
        nome = format!("{base} ({n})");
        n += 1;
    }
    usados.insert(nome.clone());
    nome
}

impl Projeto {
    /// Os fluxos: cada variante, e cada item do tipo produto que não tem variante (um produto
    /// sem variante não some da linha porque outro produto ganhou as dele).
    pub fn fluxos(&self) -> Vec<Fluxo> {
        let mut base: Vec<BaseFluxo> = self
            .variantes
            .iter()
            .map(|v| {
                let cor = v
                    .cor
                    .clone()
                    .or_else(|| self.item(v.produto).and_then(|i| i.cor.clone()));
                (v.nome.clone(), Some(v.id), v.produto, v.demanda, cor)
            })
            .collect();
        base.extend(
            self.itens
                .iter()
                .filter(|i| i.tipo == TipoItem::Produto)
                .filter(|i| !self.variantes.iter().any(|v| v.produto == i.id))
                .map(|i| (i.nome.clone(), None, i.id, 1.0, i.cor.clone())),
        );
        base.into_iter()
            .map(|(nome, variante, produto, demanda, cor)| {
                let var = variante.and_then(|v| self.variante(v));
                let explosao = self.explodir(produto, var);
                // Cada item uma vez; do nível mais fundo para o produto.
                let mut vistos = BTreeSet::new();
                let mut itens: Vec<(usize, usize, Id)> = Vec::new();
                for (ordem, l) in explosao.iter().enumerate() {
                    if vistos.insert(l.item) {
                        itens.push((l.nivel, ordem, l.item));
                    }
                }
                itens.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
                let operacoes = itens
                    .iter()
                    .flat_map(|(_, _, i)| self.roteiro(*i).into_iter().cloned())
                    .collect();
                Fluxo {
                    nome,
                    variante,
                    produto,
                    demanda,
                    cor,
                    operacoes,
                }
            })
            .collect()
    }

    /// A linha: os fluxos e os recursos (cada estação), sem a topologia. Veja [`Projeto::rede`].
    pub fn linha(&self) -> Result<Linha, Erro> {
        self.rede().map(|r| r.linha)
    }

    /// Se a montagem em paralelo está ligada na simulação deste projeto.
    pub fn montagem_em_paralelo(&self) -> bool {
        self.simulacao.as_ref().is_some_and(|c| c.juncao)
    }

    /// A rede que os roteiros pedem, com a montagem como está na simulação do projeto
    /// (veja [`Projeto::rede_com`]).
    pub fn rede(&self) -> Result<Rede, Erro> {
        self.rede_com(self.montagem_em_paralelo())
    }

    /// A árvore da montagem de um item: o roteiro dele e os componentes que têm roteiro.
    fn no_da_montagem(&self, item: Id, variante: Option<&Variante>, nivel: usize) -> No {
        let ops: Vec<Operacao> = self.roteiro(item).into_iter().cloned().collect();
        let mut filhos: Vec<(No, f64)> = Vec::new();
        // Proteção contra um ciclo feito à mão no arquivo.
        if nivel <= 64 {
            for c in self.componentes_em(item, variante) {
                let sub = self.no_da_montagem(c.item, variante, nivel + 1);
                if sub.ops.is_empty() {
                    // Um item sem roteiro só agrupa: os componentes dele sobem.
                    filhos.extend(sub.filhos.into_iter().map(|(n, q)| (n, q * c.quantidade)));
                } else {
                    filhos.push((sub, c.quantidade));
                }
            }
        }
        // Um componente só, uma unidade: é a mesma peça que segue, sem junção.
        if filhos.len() == 1 && (filhos[0].1 - 1.0).abs() < 1e-9 {
            let (filho, _) = filhos.remove(0);
            let mut juntas = filho.ops;
            juntas.extend(ops);
            return No {
                item,
                ops: juntas,
                filhos: filho.filhos,
            };
        }
        No { item, ops, filhos }
    }

    /// A rede que os roteiros pedem: cada fluxo segue o roteiro dele, de grupo em grupo
    /// (uma fila e as estações em paralelo que ela alimenta), com o retrabalho e o refugo
    /// de cada passo.
    ///
    /// Com `juncao`, a montagem é em paralelo: cada componente com roteiro tem o trecho
    /// dele, e os trechos se juntam antes do primeiro passo do item que os recebe. Sem ela,
    /// cada fluxo tem um trecho só, com os componentes um depois do outro.
    pub fn rede_com(&self, juncao: bool) -> Result<Rede, Erro> {
        let fluxos = self.fluxos();
        if fluxos.is_empty() {
            return Err(Erro::Exportacao(Mensagem::nova("sem_produto", &[])));
        }
        let mut avisos = Vec::new();
        let nome_do_item = |id: Id| self.item(id).map_or(String::new(), |i| i.nome.clone());
        // Os trechos, antes dos passos: primeiro o de cada fluxo, depois os componentes.
        let mut protos: Vec<Proto> = fluxos
            .iter()
            .enumerate()
            .map(|(k, f)| Proto {
                fluxo: k,
                item: f.produto,
                ops: f.operacoes.clone(),
                pai: None,
                quantidade: 1,
            })
            .collect();
        if juncao {
            for (k, f) in fluxos.iter().enumerate() {
                let variante = f.variante.and_then(|v| self.variante(v));
                let no = self.no_da_montagem(f.produto, variante, 0);
                protos[k].ops = no.ops;
                // Os componentes, em profundidade: cada um depois do pai.
                let mut pilha: Vec<(No, f64, usize)> = no
                    .filhos
                    .into_iter()
                    .rev()
                    .map(|(n, q)| (n, q, k))
                    .collect();
                while let Some((no, q, pai)) = pilha.pop() {
                    let usada = if q.is_finite() {
                        q.round().clamp(1.0, 500.0) as usize
                    } else {
                        1
                    };
                    if (q - usada as f64).abs() > 1e-9 {
                        avisos.push(Mensagem::nova(
                            "quantidade_inteira",
                            &[
                                ("fluxo", &f.nome),
                                ("item", &nome_do_item(no.item)),
                                ("quantidade", &format!("{q}")),
                                ("usada", &usada.to_string()),
                            ],
                        ));
                    }
                    protos.push(Proto {
                        fluxo: k,
                        item: no.item,
                        ops: no.ops,
                        pai: Some(pai),
                        quantidade: usada,
                    });
                    let este = protos.len() - 1;
                    pilha.extend(no.filhos.into_iter().rev().map(|(n, q)| (n, q, este)));
                }
            }
        }
        let mut recursos: Vec<Recurso> = Vec::new();
        let mut grupos: Vec<Grupo> = Vec::new();
        let mut caminhos: Vec<Vec<Passo>> = Vec::new();
        for (t, proto) in protos.iter().enumerate() {
            let f = &fluxos[proto.fluxo];
            let mut caminho: Vec<Passo> = Vec::new();
            for op in &proto.ops {
                let principal = op.recurso.trim();
                if principal.is_empty() {
                    avisos.push(Mensagem::nova(
                        "operacao_sem_recurso",
                        &[("fluxo", &f.nome), ("operacao", &op.nome)],
                    ));
                    continue;
                }
                // As estações da operação: o recurso dela e os que trabalham em paralelo.
                let mut estacoes: Vec<(&str, usize, &Dist)> =
                    vec![(principal, op.capacidade, op.tempo_em(f.variante))];
                for par in &op.paralelas {
                    let nome = par.recurso.trim();
                    if !nome.is_empty() && !estacoes.iter().any(|(n, _, _)| *n == nome) {
                        estacoes.push((nome, par.capacidade, &par.tempo));
                    }
                }
                // Um trecho passa uma vez só por cada estação: a rota de saída é da peça e
                // não sabe de que passagem se trata.
                let repetida = estacoes.iter().find(|(n, _, _)| {
                    recursos
                        .iter()
                        .any(|r| r.nome == *n && r.tempos[t].is_some())
                });
                if let Some((nome, _, _)) = repetida {
                    avisos.push(Mensagem::nova(
                        "passa_duas_vezes",
                        &[("fluxo", &f.nome), ("recurso", nome)],
                    ));
                    continue;
                }
                let mut indices = Vec::new();
                for (pos, (nome, capacidade, tempo)) in estacoes.iter().enumerate() {
                    let i = match recursos.iter().position(|r| r.nome == *nome) {
                        Some(i) => i,
                        None => {
                            recursos.push(Recurso {
                                nome: nome.to_string(),
                                capacidade: 1,
                                setup: None,
                                tempos: vec![None; protos.len()],
                                operacoes: Vec::new(),
                            });
                            recursos.len() - 1
                        }
                    };
                    let r = &mut recursos[i];
                    r.capacidade = r.capacidade.max((*capacidade).max(1));
                    if pos == 0 && r.setup.is_none() {
                        r.setup = op.setup.clone();
                    }
                    if !r.operacoes.contains(&op.id) {
                        r.operacoes.push(op.id);
                    }
                    r.tempos[t] = Some((*tempo).clone());
                    indices.push(i);
                }
                // O grupo é o conjunto das estações (a ordem em que foram escritas não muda
                // o grupo); a fila leva o nome do recurso da primeira operação que o usou.
                let mut chave = indices.clone();
                chave.sort_unstable();
                let grupo = match grupos.iter().position(|g| {
                    let mut c = g.estacoes.clone();
                    c.sort_unstable();
                    c == chave
                }) {
                    Some(g) => g,
                    None => {
                        let base = format!("Fila {principal}");
                        let mut fila = base.clone();
                        let mut n = 2;
                        while grupos.iter().any(|g| g.fila == fila) {
                            fila = format!("{base} ({n})");
                            n += 1;
                        }
                        grupos.push(Grupo {
                            fila,
                            estacoes: indices,
                        });
                        grupos.len() - 1
                    }
                };
                // As frações de retrabalho e de refugo: de 0 a 1 e, juntas, abaixo de 1
                // (senão nada sairia do passo).
                let limpa = |x: f64| {
                    if x.is_finite() {
                        x.clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                };
                let (mut retrabalho, mut refugo) = (limpa(op.retrabalho), limpa(op.refugo));
                if retrabalho + refugo > 0.95 {
                    avisos.push(Mensagem::nova(
                        "desvio_demais",
                        &[("fluxo", &f.nome), ("operacao", &op.nome)],
                    ));
                    let fator = 0.95 / (retrabalho + refugo);
                    retrabalho *= fator;
                    refugo *= fator;
                }
                caminho.push(Passo {
                    grupo,
                    operacao: op.id,
                    retrabalho,
                    volta: caminho.len(),
                    refugo,
                });
            }
            // Para onde o retrabalho de cada passo volta: a operação pedida, se ela vem
            // antes no mesmo trecho; senão, o próprio passo.
            for i in 0..caminho.len() {
                let pedida = self
                    .operacao(caminho[i].operacao)
                    .and_then(|o| o.volta_para.map(|v| (v, o.nome.as_str())));
                let alvo =
                    pedida.and_then(|(v, _)| caminho[..i].iter().position(|p| p.operacao == v));
                // Com a junção, a operação pedida pode estar no trecho de outro componente:
                // a peça já montada não volta para lá.
                if alvo.is_none()
                    && caminho[i].retrabalho > 0.0
                    && let Some((v, nome)) = pedida
                    && protos.iter().enumerate().any(|(u, outro)| {
                        u != t && outro.fluxo == proto.fluxo && outro.ops.iter().any(|o| o.id == v)
                    })
                {
                    avisos.push(Mensagem::nova(
                        "volta_outro_trecho",
                        &[("fluxo", &f.nome), ("operacao", nome)],
                    ));
                }
                caminho[i].volta = alvo.unwrap_or(i);
            }
            caminhos.push(caminho);
        }
        if recursos.is_empty() {
            return Err(Erro::Exportacao(Mensagem::nova("sem_recursos", &[])));
        }
        for r in &recursos {
            for d in r.tempos.iter().flatten() {
                if let Err(e) = d.validate() {
                    avisos.push(Mensagem::nova(
                        "tempo_invalido",
                        &[("recurso", &r.nome), ("erro", &e.to_string())],
                    ));
                }
            }
        }
        let trechos = protos
            .into_iter()
            .zip(caminhos)
            .map(|(proto, passos)| Trecho {
                fluxo: proto.fluxo,
                item: proto.item,
                nome: nome_do_item(proto.item),
                passos,
                pai: proto.pai,
                quantidade: proto.quantidade,
            })
            .collect();
        Ok(Rede {
            linha: Linha {
                fluxos,
                recursos,
                avisos,
            },
            grupos,
            trechos,
        })
    }

    /// As características medidas num recurso, no formato do modelo.
    fn caracteristicas_do_recurso(
        &self,
        r: &Recurso,
        avisos: &mut Vec<Mensagem>,
    ) -> Vec<CharacteristicDef> {
        let mut nomes = BTreeSet::new();
        let mut saida = Vec::new();
        for c in &self.caracteristicas {
            if !c.operacao.is_some_and(|o| r.operacoes.contains(&o)) {
                continue;
            }
            let nome = nome_de_rotulo(&c.nome);
            if !nomes.insert(nome.clone()) {
                avisos.push(Mensagem::nova(
                    "caracteristica_repetida",
                    &[("recurso", &r.nome), ("nome", &nome)],
                ));
                continue;
            }
            let sd = c.desvio_efetivo();
            let value = if sd > 0.0 {
                Dist::Normal {
                    mean: c.nominal,
                    sd,
                }
            } else {
                Dist::Const(c.nominal)
            };
            saida.push(CharacteristicDef {
                name: nome,
                value,
                drift: 0.0,
                cycle: None,
                shift: None,
                lsl: c.lie,
                usl: c.lse,
            });
        }
        saida
    }

    /// O modelo do UTSim gerado a partir do produto: a rede dos roteiros, com uma fila por
    /// grupo de estações, a rota de cada variante, os desvios de retrabalho e de refugo e,
    /// com a montagem em paralelo, os separadores e os combinadores da junção.
    pub fn gerar_modelo(&self, cfg: &Config) -> Result<(Model, Vec<Mensagem>), Erro> {
        let rede = self.rede_com(cfg.juncao)?;
        let Linha {
            fluxos,
            recursos,
            mut avisos,
        } = rede.linha.clone();
        if !(cfg.intervalo.is_finite() && cfg.intervalo > 0.0) {
            return Err(Erro::Exportacao(Mensagem::nova("intervalo_zero", &[])));
        }
        let dist = |d: &Dist| serde_json::to_value(d).expect("a distribuição vira JSON");
        let varios = fluxos.len() > 1;
        for r in &recursos {
            if [CHEGADA, SAIDA, REFUGO, REFUGO_DE_PECAS].contains(&r.nome.as_str())
                || r.nome.starts_with("Fila ")
                || r.nome.starts_with("Desvio ")
            {
                return Err(Erro::Exportacao(Mensagem::nova(
                    "recurso_reservado",
                    &[("recurso", &r.nome)],
                )));
            }
        }
        // Nomes únicos para os tipos de item.
        let mut nomes_tipos: Vec<String> = Vec::new();
        for f in &fluxos {
            let mut n = f.nome.trim().to_string();
            if n.is_empty() {
                n = "Produto".into();
            }
            let base = n.clone();
            let mut k = 2;
            while nomes_tipos.contains(&n) {
                n = format!("{base} {k}");
                k += 1;
            }
            nomes_tipos.push(n);
        }
        let trechos = &rede.trechos;
        let juncao = rede.tem_juncao();
        // O trecho que dá nome aos nós de apoio de cada um, e os componentes de cada trecho.
        let modelos = rede.modelos();
        let filhos: Vec<Vec<usize>> = (0..trechos.len()).map(|t| rede.filhos(t)).collect();
        // O número da peça de cada trecho: o do tipo de item no trecho do produto; nos
        // componentes, um número próprio, que a entrada do trecho grava no rótulo.
        let codigo = |t: usize| {
            if t < fluxos.len() {
                (t + 1) as f64
            } else {
                (modelos[t] + 1) as f64
            }
        };
        // Os nós de apoio da junção, com nomes que não repetem os dos recursos e das filas.
        let mut usados: BTreeSet<String> = [CHEGADA, SAIDA, REFUGO, REFUGO_DE_PECAS]
            .iter()
            .map(|n| n.to_string())
            .chain(recursos.iter().map(|r| r.nome.clone()))
            .chain(rede.grupos.iter().map(|g| g.fila.clone()))
            .collect();
        let mut apoio: Vec<Apoio> = vec![Apoio::default(); trechos.len()];
        for (t, trecho) in trechos.iter().enumerate() {
            if modelos[t] != t {
                continue;
            }
            let nome = if trecho.nome.trim().is_empty() {
                format!("#{}", trecho.item)
            } else {
                trecho.nome.trim().to_string()
            };
            if trecho.pai.is_some() {
                apoio[t].entrada = Some(nome_livre(format!("Entrada {nome}"), &mut usados));
                apoio[t].pronto = Some(nome_livre(format!("Pronto {nome}"), &mut usados));
            }
            if !filhos[t].is_empty() {
                apoio[t].separar = Some(nome_livre(format!("Separar {nome}"), &mut usados));
                apoio[t].pedidos = Some(nome_livre(format!("Pedidos {nome}"), &mut usados));
                apoio[t].juntar = Some(nome_livre(format!("Juntar {nome}"), &mut usados));
            }
        }
        let entrada = |g: usize| rede.grupos[g].fila.clone();
        // Para onde a peça vai ao sair do último passo do trecho.
        let saida_de = |t: usize| match &apoio[modelos[t]].pronto {
            Some(pronto) if trechos[t].pai.is_some() => pronto.clone(),
            _ => SAIDA.to_string(),
        };
        // Onde o trabalho do trecho começa (depois da junção, se houver).
        let inicio_de = |t: usize| {
            trechos[t]
                .passos
                .first()
                .map_or_else(|| saida_de(t), |p| entrada(p.grupo))
        };
        // Onde uma peça reposta entra: de novo na junção, se o trecho tem componentes.
        let recomeco_de = |t: usize| {
            apoio[modelos[t]]
                .separar
                .clone()
                .unwrap_or_else(|| inicio_de(t))
        };
        // Onde a peça pedida ao trecho entra.
        let entrada_de = |t: usize| {
            apoio[modelos[t]]
                .entrada
                .clone()
                .unwrap_or_else(|| recomeco_de(t))
        };
        // Os rótulos de rota: em cada nó de onde as peças saem para lugares diferentes, o
        // rótulo `rota_<nó>` diz a porta. No trecho do produto, ele é do tipo de item; num
        // trecho de componente, a entrada do trecho grava na peça.
        let mut rotas: Vec<serde_json::Map<String, Value>> =
            vec![serde_json::Map::new(); fluxos.len()];
        let mut rotas_do_trecho: Vec<Vec<(String, usize)>> = vec![Vec::new(); trechos.len()];
        let mut objetos: Vec<Value> = Vec::new();
        let mut ligacoes: Vec<Value> = Vec::new();

        // A chegada: cada fluxo vai para onde o trecho do produto dele começa.
        let mut chegada = json!({ "interarrival": dist(&Dist::Exp { mean: cfg.intervalo }) });
        if varios {
            if fluxos.iter().all(|f| f.demanda <= 0.0) {
                return Err(Erro::Exportacao(Mensagem::nova("demanda_zero", &[])));
            }
            let mix: Vec<Value> = fluxos
                .iter()
                .zip(&nomes_tipos)
                .map(|(f, n)| json!([n, if f.demanda > 0.0 { f.demanda } else { 0.0 }]))
                .collect();
            chegada["item_type_mix"] = json!(mix);
        } else {
            chegada["item_type"] = json!(nomes_tipos[0]);
        }
        let mut destinos: Vec<String> = Vec::new();
        let mut porta_do_fluxo: Vec<usize> = Vec::new();
        for k in 0..fluxos.len() {
            let d = entrada_de(k);
            let porta = destinos.iter().position(|x| *x == d).unwrap_or_else(|| {
                destinos.push(d);
                destinos.len() - 1
            });
            porta_do_fluxo.push(porta);
        }
        let mut obj = json!({
            "name": CHEGADA,
            "kind": { "Source": chegada },
            "position": [0.0, 0.0, 0.0],
        });
        if destinos.len() > 1 {
            obj["output"] = json!({ "ByLabel": "rota_0" });
            for (k, porta) in porta_do_fluxo.iter().enumerate() {
                rotas[k].insert("rota_0".into(), json!((porta + 1) as f64));
            }
        }
        objetos.push(obj);
        for d in &destinos {
            ligacoes.push(json!([CHEGADA, d]));
        }

        // Onde cada grupo fica no leiaute.
        let niveis = rede.niveis();
        let mut faixa_do_nivel: Vec<f64> = vec![0.0; niveis.iter().max().map_or(0, |m| m + 1)];
        let mut lugar: Vec<(f64, f64)> = Vec::new();
        for (g, grupo) in rede.grupos.iter().enumerate() {
            lugar.push((4.0 + 8.0 * niveis[g] as f64, faixa_do_nivel[niveis[g]]));
            faixa_do_nivel[niveis[g]] += 4.0 * grupo.estacoes.len() as f64;
        }
        let x_da_saida = 8.0 * faixa_do_nivel.len() as f64 + 4.0;

        // Cada grupo: a fila e as estações. A saída é de cada estação: as peças que passam
        // por ela seguem direto para o passo seguinte, ou por um desvio (retrabalho, refugo).
        let mut tem_refugo = false;
        let mut tem_refugo_de_pecas = false;
        // Os desvios já criados: o mesmo destino com as mesmas frações usa o mesmo nó.
        let mut desvios: Vec<(SaidaDoGrupo, String)> = Vec::new();
        let mut postas: Vec<usize> = Vec::new();
        for (g, grupo) in rede.grupos.iter().enumerate() {
            let (x, y) = lugar[g];
            objetos.push(json!({
                "name": grupo.fila,
                "kind": { "Queue": {} },
                "position": [x, y, 0.0],
            }));
            for (pos, &e) in grupo.estacoes.iter().enumerate() {
                let r = &recursos[e];
                ligacoes.push(json!([grupo.fila, r.nome]));
                // Uma estação que está em mais de um grupo já foi posta pelo primeiro.
                if postas.contains(&e) {
                    continue;
                }
                postas.push(e);
                // Para onde a peça de cada trecho vai ao sair desta estação.
                let mut saidas: Vec<SaidaDoGrupo> = Vec::new();
                let mut porta: Vec<Option<usize>> = vec![None; trechos.len()];
                for (t, trecho) in trechos.iter().enumerate() {
                    let caminho = &trecho.passos;
                    let Some(i) = caminho
                        .iter()
                        .position(|p| rede.grupos[p.grupo].estacoes.contains(&e))
                    else {
                        continue;
                    };
                    let passo = &caminho[i];
                    let saida = SaidaDoGrupo {
                        segue: caminho
                            .get(i + 1)
                            .map_or_else(|| saida_de(t), |p| entrada(p.grupo)),
                        retrabalho: passo.retrabalho,
                        volta: entrada(caminho[passo.volta].grupo),
                        refugo: passo.refugo,
                        repor: (passo.refugo > 0.0 && trecho.pai.is_some()).then(|| recomeco_de(t)),
                    };
                    let n = saidas.iter().position(|x| *x == saida).unwrap_or_else(|| {
                        saidas.push(saida);
                        saidas.len() - 1
                    });
                    porta[t] = Some(n);
                }
                // Os desvios viram filas de passagem com saída por pesos.
                let mut alvos: Vec<String> = Vec::new();
                let mut novos: Vec<Value> = Vec::new();
                for saida in &saidas {
                    if saida.retrabalho <= 0.0 && saida.refugo <= 0.0 {
                        alvos.push(saida.segue.clone());
                        continue;
                    }
                    if let Some((_, nome)) = desvios.iter().find(|(x, _)| x == saida) {
                        alvos.push(nome.clone());
                        continue;
                    }
                    let base = format!("Desvio {}", r.nome);
                    let mut nome = base.clone();
                    let mut n = 2;
                    while desvios.iter().any(|(_, x)| *x == nome) {
                        nome = format!("{base} ({n})");
                        n += 1;
                    }
                    let mut pesos = vec![1.0 - saida.retrabalho - saida.refugo];
                    ligacoes.push(json!([nome, saida.segue]));
                    if saida.retrabalho > 0.0 {
                        pesos.push(saida.retrabalho);
                        ligacoes.push(json!([nome, saida.volta]));
                    }
                    if saida.refugo > 0.0 {
                        pesos.push(saida.refugo);
                        match &saida.repor {
                            None => {
                                ligacoes.push(json!([nome, REFUGO]));
                                tem_refugo = true;
                            }
                            // A peça refugada sai e uma cópia dela recomeça o trecho.
                            Some(recomeco) => {
                                let repor = nome_livre(format!("Repor {}", r.nome), &mut usados);
                                ligacoes.push(json!([nome, repor]));
                                ligacoes.push(json!([repor, REFUGO_DE_PECAS]));
                                ligacoes.push(json!([repor, recomeco]));
                                novos.push(json!({
                                    "name": repor,
                                    "kind": { "Separator": {
                                        "mode": { "Split": 2 },
                                        "process": dist(&Dist::Const(0.0)),
                                    } },
                                    "output": "RoundRobin",
                                    "position": [x + 6.0, y + 4.0 * pos as f64 + 1.5, 0.0],
                                }));
                                tem_refugo_de_pecas = true;
                            }
                        }
                    }
                    novos.push(json!({
                        "name": nome,
                        "kind": { "Queue": {} },
                        "output": { "Weighted": pesos },
                        "position": [x + 6.0, y + 4.0 * pos as f64, 0.0],
                    }));
                    desvios.push((saida.clone(), nome.clone()));
                    alvos.push(nome);
                }
                // Os tempos: um por peça que passa aqui (os trechos que dão no mesmo têm o
                // mesmo número de peça).
                let mut tempos: Vec<(f64, &Dist)> = Vec::new();
                for (t, d) in r.tempos.iter().enumerate() {
                    if let Some(d) = d
                        && !tempos.iter().any(|(c, _)| *c == codigo(t))
                    {
                        tempos.push((codigo(t), d));
                    }
                }
                let primeiro = tempos
                    .first()
                    .map_or(Dist::Const(0.0), |(_, d)| (*d).clone());
                let mut proc = json!({
                    "capacity": r.capacidade,
                    "process": dist(&primeiro),
                });
                if let Some(s) = &r.setup {
                    proc["setup"] = dist(s);
                }
                // Só as peças que passam por aqui: as outras nunca chegam.
                if (juncao && tempos.len() > 1) || (!juncao && varios) {
                    let linhas: Vec<Value> = tempos
                        .iter()
                        .map(|(c, d)| json!({ "value": c, "time": dist(d) }))
                        .collect();
                    let rotulo = if juncao {
                        ROTULO_DA_PECA
                    } else {
                        ITEM_TYPE_LABEL
                    };
                    proc["recipe"] = json!({ "label": rotulo, "times": linhas });
                }
                let mut obj = json!({
                    "name": r.nome,
                    "kind": { "Processor": proc },
                    "position": [x + 4.0, y + 4.0 * pos as f64, 0.0],
                });
                // Destinos diferentes: o rótulo de rota da estação diz a porta de cada peça.
                if alvos.len() > 1 {
                    let rotulo = format!("rota_{}", e + 1);
                    for (t, p) in porta.iter().enumerate() {
                        let Some(p) = p else { continue };
                        if t < fluxos.len() {
                            rotas[t].insert(rotulo.clone(), json!((p + 1) as f64));
                        } else if modelos[t] == t {
                            rotas_do_trecho[t].push((rotulo.clone(), p + 1));
                        }
                    }
                    obj["output"] = json!({ "ByLabel": rotulo });
                }
                let carac = self.caracteristicas_do_recurso(r, &mut avisos);
                if !carac.is_empty() {
                    obj["quality"] = json!({ "characteristics": carac });
                }
                objetos.push(obj);
                for alvo in &alvos {
                    ligacoes.push(json!([r.nome, alvo]));
                }
                objetos.extend(novos);
            }
        }

        // A junção. Em cada trecho que recebe componentes: o separador copia o pedido (o
        // original espera na fila dos pedidos; cada cópia vai para a entrada de um
        // componente) e o combinador junta o pedido com as peças prontas, nas quantidades
        // da estrutura, antes do primeiro passo. Em cada trecho de componente: a entrada
        // marca a peça (e faz as cópias, se entram várias) e a fila das prontas guarda as
        // que esperam pelas outras.
        let ancora = |t: usize| {
            trechos[t]
                .passos
                .first()
                .map_or((x_da_saida, 0.0), |p| lugar[p.grupo])
        };
        for (t, trecho) in trechos.iter().enumerate() {
            if modelos[t] != t {
                continue;
            }
            let (x, y) = ancora(t);
            if let (Some(entrada), Some(pronto)) = (&apoio[t].entrada, &apoio[t].pronto) {
                let mut script = format!("item.{ROTULO_DA_PECA} = {:.1};", codigo(t));
                for (rotulo, porta) in &rotas_do_trecho[t] {
                    script.push_str(&format!(" item.{rotulo} = {porta}.0;"));
                }
                let kind = if trecho.quantidade > 1 {
                    json!({ "Separator": {
                        "mode": { "Split": trecho.quantidade },
                        "process": dist(&Dist::Const(0.0)),
                    } })
                } else {
                    json!({ "Queue": {} })
                };
                objetos.push(json!({
                    "name": entrada,
                    "kind": kind,
                    "on_entry": script,
                    "position": [x - 2.0, y + 1.5, 0.0],
                }));
                ligacoes.push(json!([entrada, recomeco_de(t)]));
                let (px, py) = trecho.pai.map_or((x_da_saida, 0.0), ancora);
                let ordem = trecho
                    .pai
                    .and_then(|pai| filhos[pai].iter().position(|c| *c == t))
                    .unwrap_or(0);
                objetos.push(json!({
                    "name": pronto,
                    "kind": { "Queue": {} },
                    "position": [px - 3.0, py + 1.5 * (ordem as f64 + 1.0), 0.0],
                }));
            }
            if let (Some(separar), Some(pedidos), Some(juntar)) =
                (&apoio[t].separar, &apoio[t].pedidos, &apoio[t].juntar)
            {
                objetos.push(json!({
                    "name": separar,
                    "kind": { "Separator": {
                        "mode": { "Split": filhos[t].len() + 1 },
                        "process": dist(&Dist::Const(0.0)),
                    } },
                    "output": "RoundRobin",
                    "position": [2.0, y - 3.0, 0.0],
                }));
                objetos.push(json!({
                    "name": pedidos,
                    "kind": { "Queue": {} },
                    "position": [x - 3.0, y - 3.0, 0.0],
                }));
                let quantidades: Vec<usize> =
                    filhos[t].iter().map(|c| trechos[*c].quantidade).collect();
                objetos.push(json!({
                    "name": juntar,
                    "kind": { "Combiner": {
                        "components": quantidades,
                        "mode": "Join",
                        "process": dist(&Dist::Const(0.0)),
                    } },
                    "position": [x - 1.5, y - 1.5, 0.0],
                }));
                // A ordem das ligações é a das portas: no separador, o pedido primeiro e
                // depois um componente por porta; no combinador, igual.
                ligacoes.push(json!([separar, pedidos]));
                for c in &filhos[t] {
                    ligacoes.push(json!([separar, entrada_de(*c)]));
                }
                ligacoes.push(json!([pedidos, juntar]));
                for c in &filhos[t] {
                    ligacoes.push(json!([saida_de(*c), juntar]));
                }
                ligacoes.push(json!([juntar, inicio_de(t)]));
            }
        }

        objetos.push(json!({ "name": SAIDA, "kind": "Sink", "position": [x_da_saida, 0.0, 0.0] }));
        if tem_refugo {
            objetos.push(
                json!({ "name": REFUGO, "kind": "Sink", "position": [x_da_saida, -4.0, 0.0] }),
            );
        }
        if tem_refugo_de_pecas {
            objetos.push(json!({
                "name": REFUGO_DE_PECAS,
                "kind": "Sink",
                "position": [x_da_saida, -8.0, 0.0],
            }));
        }
        let tipos: Vec<Value> = fluxos
            .iter()
            .zip(&nomes_tipos)
            .zip(rotas)
            .enumerate()
            .map(|(k, ((f, n), mut rota))| {
                let mut t = json!({ "name": n });
                if let Some(c) = &f.cor {
                    t["color"] = json!(c);
                }
                if juncao {
                    rota.insert(ROTULO_DA_PECA.into(), json!((k + 1) as f64));
                }
                if !rota.is_empty() {
                    t["labels"] = Value::Object(rota);
                }
                t
            })
            .collect();
        let modelo = json!({
            "format": utsim_model::FORMAT_VERSION,
            "name": self.nome,
            "description": format!(
                "Gerado pelo UTSim Produto a partir de {} (revisão {}).",
                self.nome, self.revisao
            ),
            "run": {
                "stop_time": cfg.duracao,
                "warmup": cfg.aquecimento,
                "replications": cfg.replicacoes.max(1),
            },
            "item_types": tipos,
            "objects": objetos,
            "connections": ligacoes,
        });
        let modelo: Model =
            serde_json::from_value(modelo).map_err(|e| Erro::Modelo(e.to_string()))?;
        modelo.validate().map_err(|e| Erro::Modelo(e.to_string()))?;
        Ok((modelo, avisos))
    }

    /// Grava os tempos, as capacidades, os setups, as receitas, as frações dos desvios e as
    /// características num modelo que já existe, casando cada recurso com o processador de
    /// mesmo nome. O resto do modelo (leiaute, ligações, equipes) fica como está. Devolve os
    /// avisos.
    ///
    /// Com a montagem em paralelo, num modelo gerado com ela (que marca a peça de cada
    /// trecho), os tempos vão por peça e as quantidades da junção também são gravadas, se a
    /// junção do modelo for a mesma do produto. Num modelo sem a junção, os tempos vão como
    /// na linha em série, com um aviso.
    pub fn atualizar_modelo(&self, modelo: &mut Model) -> Result<Vec<Mensagem>, Erro> {
        let pedida = self.rede()?;
        // O modelo foi gerado com a montagem em paralelo: marca a peça de cada trecho.
        let marcado = modelo
            .item_types
            .iter()
            .any(|t| t.labels.contains_key(ROTULO_DA_PECA))
            || modelo.objects.iter().any(|o| {
                o.on_entry
                    .as_deref()
                    .is_some_and(|s| s.contains(&format!("item.{ROTULO_DA_PECA} =")))
            });
        let juncao = pedida.tem_juncao() && marcado;
        let mut aviso_da_juncao = None;
        let rede = if pedida.tem_juncao() && !marcado {
            aviso_da_juncao = Some(Mensagem::nova("juncao_fora_do_modelo", &[]));
            self.rede_com(false)?
        } else {
            if marcado && !pedida.tem_juncao() {
                aviso_da_juncao = Some(Mensagem::nova("juncao_so_no_modelo", &[]));
            }
            pedida
        };
        // O modelo que seria gerado agora: dá os tempos por peça, as quantidades da junção e
        // as frações dos desvios.
        let mut cfg = self.simulacao.clone().unwrap_or_default();
        cfg.juncao = juncao;
        if !(cfg.intervalo.is_finite() && cfg.intervalo > 0.0) {
            cfg.intervalo = 1.0;
        }
        let novo = if juncao {
            Some(self.gerar_modelo(&cfg)?.0)
        } else {
            self.gerar_modelo(&cfg).ok().map(|(m, _)| m)
        };
        let mut avisos: Vec<Mensagem> = aviso_da_juncao.into_iter().collect();
        match (&novo, juncao) {
            (Some(novo), true) => self.gravar_por_peca(modelo, novo, rede, &mut avisos),
            _ => self.gravar_por_tipo(modelo, rede, &mut avisos),
        }
        if let Some(novo) = &novo {
            gravar_desvios(modelo, novo);
        }
        modelo.validate().map_err(|e| Erro::Modelo(e.to_string()))?;
        Ok(avisos)
    }

    /// Os tempos por tipo de item (a linha em série, ou cada variante no roteiro dela): o
    /// número de cada fluxo é a posição do tipo dele no modelo.
    fn gravar_por_tipo(&self, modelo: &mut Model, rede: Rede, avisos: &mut Vec<Mensagem>) {
        let Linha {
            fluxos,
            recursos,
            avisos: da_linha,
        } = rede.linha;
        avisos.extend(da_linha);
        let varios = fluxos.len() > 1;
        // Os tipos de item: os que faltam entram no fim.
        let mut numero = Vec::new();
        for f in &fluxos {
            let n = f.nome.trim().to_string();
            let pos = match modelo.item_types.iter().position(|t| t.name == n) {
                Some(p) => p,
                None => {
                    modelo.item_types.push(utsim_model::ItemTypeDef {
                        name: n.clone(),
                        color: f.cor.clone(),
                        asset: None,
                        labels: Default::default(),
                        text_labels: Default::default(),
                        mass_kg: None,
                    });
                    avisos.push(Mensagem::nova("tipo_novo", &[("tipo", &n)]));
                    modelo.item_types.len() - 1
                }
            };
            numero.push((pos + 1) as f64);
        }
        for r in &recursos {
            let carac = self.caracteristicas_do_recurso(r, avisos);
            let Some(obj) = processador(modelo, &r.nome, avisos) else {
                continue;
            };
            if let ObjectKind::Processor {
                capacity,
                setup,
                process,
                recipe,
                ..
            } = &mut obj.kind
            {
                *capacity = r.capacidade;
                if r.setup.is_some() {
                    *setup = r.setup.clone();
                }
                if let Some(d) = r.tempos.iter().flatten().next() {
                    *process = d.clone();
                }
                *recipe = varios.then(|| Recipe {
                    label: ITEM_TYPE_LABEL.to_string(),
                    times: r
                        .tempos
                        .iter()
                        .zip(&numero)
                        .map(|(d, n)| RecipeTime {
                            value: *n,
                            time: d.clone().unwrap_or(Dist::Const(0.0)),
                        })
                        .collect(),
                });
            }
            gravar_caracteristicas(obj, carac);
        }
    }

    /// Os tempos por peça (a montagem em paralelo), tirados do modelo que seria gerado
    /// agora, e as quantidades da junção, se ela for a mesma do produto.
    fn gravar_por_peca(
        &self,
        modelo: &mut Model,
        novo: &Model,
        rede: Rede,
        avisos: &mut Vec<Mensagem>,
    ) {
        avisos.extend(rede.linha.avisos.iter().cloned());
        // O rótulo da peça de cada tipo; um tipo que falta entra como no modelo novo.
        for t in &novo.item_types {
            match modelo.item_types.iter_mut().find(|x| x.name == t.name) {
                Some(x) => {
                    if let Some(v) = t.labels.get(ROTULO_DA_PECA) {
                        x.labels.insert(ROTULO_DA_PECA.to_string(), *v);
                    }
                }
                None => {
                    modelo.item_types.push(t.clone());
                    avisos.push(Mensagem::nova("tipo_novo", &[("tipo", &t.name)]));
                }
            }
        }
        for r in &rede.linha.recursos {
            let carac = self.caracteristicas_do_recurso(r, avisos);
            let Some(ObjectKind::Processor {
                capacity: c,
                setup: st,
                process: pr,
                recipe: rc,
                ..
            }) = novo
                .objects
                .iter()
                .find(|o| o.name == r.nome)
                .map(|o| &o.kind)
            else {
                continue;
            };
            let Some(obj) = processador(modelo, &r.nome, avisos) else {
                continue;
            };
            if let ObjectKind::Processor {
                capacity,
                setup,
                process,
                recipe,
                ..
            } = &mut obj.kind
            {
                *capacity = *c;
                if st.is_some() {
                    *setup = st.clone();
                }
                *process = pr.clone();
                *recipe = rc.clone();
            }
            gravar_caracteristicas(obj, carac);
        }
        // A junção: as quantidades vão para o modelo só se ele tiver a mesma junção (os
        // mesmos nós, do mesmo tipo, com as mesmas portas e a mesma marca da peça). Se algo
        // mudou, nada da junção é tocado: meia junção trocada deixaria peças sobrando.
        let mut trocas: Vec<(usize, ObjectKind)> = Vec::new();
        let mut diferentes: Vec<String> = Vec::new();
        for o in &novo.objects {
            let da_juncao = o.on_entry.is_some()
                || matches!(
                    o.kind,
                    ObjectKind::Combiner { .. } | ObjectKind::Separator { .. }
                );
            if !da_juncao {
                continue;
            }
            let Some(i) = modelo.objects.iter().position(|x| x.name == o.name) else {
                diferentes.push(o.name.clone());
                continue;
            };
            let x = &modelo.objects[i];
            let mesma_marca = x.on_entry == o.on_entry;
            let igual = match (&o.kind, &x.kind) {
                (
                    ObjectKind::Combiner { components: a, .. },
                    ObjectKind::Combiner { components: b, .. },
                ) => {
                    if a != b {
                        trocas.push((i, o.kind.clone()));
                    }
                    a.len() == b.len()
                }
                (ObjectKind::Separator { mode: a, .. }, ObjectKind::Separator { mode: b, .. }) => {
                    if a == b {
                        true
                    } else if o.on_entry.is_some() {
                        // A entrada de um componente: o número de cópias é a quantidade;
                        // as portas não mudam.
                        trocas.push((i, o.kind.clone()));
                        true
                    } else {
                        false
                    }
                }
                (ObjectKind::Queue { .. }, ObjectKind::Queue { .. }) => true,
                _ => false,
            };
            if !(igual && mesma_marca) {
                diferentes.push(o.name.clone());
            }
        }
        if diferentes.is_empty() {
            for (i, kind) in trocas {
                modelo.objects[i].kind = kind;
            }
        } else {
            for nome in diferentes {
                avisos.push(Mensagem::nova("juncao_diferente", &[("objeto", &nome)]));
            }
        }
    }
}

/// O processador de mesmo nome no modelo, ou o aviso de que ele falta (ou não é um).
fn processador<'a>(
    modelo: &'a mut Model,
    nome: &str,
    avisos: &mut Vec<Mensagem>,
) -> Option<&'a mut utsim_model::ObjectDef> {
    let Some(obj) = modelo.objects.iter_mut().find(|o| o.name == nome) else {
        avisos.push(Mensagem::nova("sem_processador", &[("recurso", nome)]));
        return None;
    };
    if !matches!(obj.kind, ObjectKind::Processor { .. }) {
        avisos.push(Mensagem::nova("nao_e_processador", &[("recurso", nome)]));
        return None;
    }
    Some(obj)
}

/// As características do recurso no nó, guardando a deriva e os ciclos já calibrados.
fn gravar_caracteristicas(obj: &mut utsim_model::ObjectDef, carac: Vec<CharacteristicDef>) {
    if carac.is_empty() {
        return;
    }
    let q = obj
        .quality
        .get_or_insert_with(|| Box::new(QualityDef::default()));
    for c in carac {
        match q.characteristics.iter_mut().find(|x| x.name == c.name) {
            Some(x) => {
                x.value = c.value;
                x.lsl = c.lsl;
                x.usl = c.usl;
            }
            None => q.characteristics.push(c),
        }
    }
}

/// As frações de retrabalho e de refugo nos desvios de mesmo nome e com as mesmas saídas.
fn gravar_desvios(modelo: &mut Model, novo: &Model) {
    for o in &novo.objects {
        let utsim_core::OutputRule::Weighted(pesos) = &o.output else {
            continue;
        };
        if let Some(x) = modelo.objects.iter_mut().find(|x| x.name == o.name)
            && let utsim_core::OutputRule::Weighted(antes) = &mut x.output
            && antes.len() == pesos.len()
        {
            antes.clone_from(pesos);
        }
    }
}

/// O texto RON estável do modelo (o mesmo desenho do editor), com o cabeçalho dado.
pub fn texto_ron(modelo: &Model, cabecalho: &str) -> String {
    let config = ron::ser::PrettyConfig::new()
        .struct_names(true)
        .indentor("    ".to_string())
        .extensions(ron::extensions::Extensions::IMPLICIT_SOME);
    let corpo = ron::ser::to_string_pretty(modelo, config).expect("o modelo vira RON");
    format!("{cabecalho}{corpo}\n")
}

/// As linhas de comentário antes de `Model(`.
pub fn comentarios_iniciais(texto: &str) -> String {
    let mut h = String::new();
    for linha in texto.lines() {
        let t = linha.trim_start();
        if t.starts_with("//") || t.is_empty() {
            h.push_str(linha);
            h.push('\n');
        } else {
            break;
        }
    }
    h
}

/// O caminho de `alvo` visto da pasta `de` (com `..` quando preciso); absoluto quando não
/// há raiz em comum (outro disco).
pub fn caminho_relativo(de: &Path, alvo: &Path) -> String {
    use std::path::Component;
    let a: Vec<Component> = de.components().collect();
    let b: Vec<Component> = alvo.components().collect();
    let comum = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if comum == 0 {
        return alvo.display().to_string();
    }
    let mut partes: Vec<String> = vec!["..".to_string(); a.len() - comum];
    partes.extend(
        b[comum..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    if partes.is_empty() {
        ".".into()
    } else {
        partes.join("/")
    }
}

/// A ligação do modelo com o projeto (decisão P4): a pasta, relativa ao modelo, e a revisão.
fn ligar(modelo: &mut Model, projeto: &Projeto, pasta: Option<&Path>, arquivo: &Path) {
    let Some(pasta) = pasta else { return };
    let de = arquivo.parent().unwrap_or(Path::new("."));
    modelo.product = Some(utsim_model::ProductLink {
        project: caminho_relativo(de, pasta),
        revision: projeto.revisao,
    });
}

/// Gera o modelo e grava em `destino` (`.ron`), substituindo o que houver. Com a pasta do
/// projeto, o modelo guarda de onde veio (`product`).
pub fn exportar(
    projeto: &Projeto,
    cfg: &Config,
    destino: &Path,
    pasta: Option<&Path>,
) -> Result<Vec<Mensagem>, Erro> {
    let (mut modelo, avisos) = projeto.gerar_modelo(cfg)?;
    ligar(&mut modelo, projeto, pasta, destino);
    let cab = format!(
        "// Gerado pelo UTSim Produto: {} (revisão {}).\n",
        projeto.nome, projeto.revisao
    );
    utsim_pasta::write_replace(destino, texto_ron(&modelo, &cab).as_bytes())?;
    Ok(avisos)
}

/// Atualiza o modelo em `caminho` pelos roteiros do projeto e grava por cima, guardando os
/// comentários do começo. Com a pasta do projeto, o modelo guarda de onde veio (`product`).
pub fn atualizar_arquivo(
    projeto: &Projeto,
    caminho: &Path,
    pasta: Option<&Path>,
) -> Result<Vec<Mensagem>, Erro> {
    let texto = utsim_pasta::read_text(caminho)?;
    let mut modelo =
        Model::parse_in(&texto, caminho.parent()).map_err(|e| Erro::Modelo(e.to_string()))?;
    modelo.format = Some(utsim_model::FORMAT_VERSION);
    let avisos = projeto.atualizar_modelo(&mut modelo)?;
    ligar(&mut modelo, projeto, pasta, caminho);
    utsim_pasta::write_replace(
        caminho,
        texto_ron(&modelo, &comentarios_iniciais(&texto)).as_bytes(),
    )?;
    Ok(avisos)
}

/// A pasta do projeto de produto de onde veio o modelo em `caminho` (o campo `product`),
/// já resolvida a partir da pasta do modelo, e a revisão. `None`: o modelo não veio de um
/// projeto.
pub fn projeto_do_modelo(caminho: &Path) -> Result<Option<(std::path::PathBuf, u32)>, Erro> {
    let texto = utsim_pasta::read_text(caminho)?;
    let modelo =
        Model::parse_in(&texto, caminho.parent()).map_err(|e| Erro::Modelo(e.to_string()))?;
    let Some(l) = modelo.product else {
        return Ok(None);
    };
    let p = Path::new(&l.project);
    let pasta = if p.is_absolute() {
        p.to_path_buf()
    } else {
        caminho.parent().unwrap_or(Path::new(".")).join(p)
    };
    Ok(Some((pasta, l.revision)))
}

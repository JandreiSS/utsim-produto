//! O produto na simulação: um modelo do UTSim gerado a partir das variantes, da estrutura e
//! dos roteiros, ou os tempos e as características gravados num modelo que já existe.
//!
//! O modelo gerado é uma linha em série:
//!
//! - um tipo de item por variante (ou por produto, sem variantes), na mesma ordem: o tipo
//!   `k` (a partir de 1) é a `k`-ésima variante;
//! - uma fonte "Chegada" com a mistura das variantes pela participação na demanda;
//! - para cada recurso, uma fila e um processador com o nome do recurso. Os recursos seguem
//!   a ordem das operações (componentes do nível mais fundo primeiro, depois a sequência);
//! - o tempo de cada variante entra numa receita (`recipe`) sobre o rótulo `type`; uma
//!   variante que não passa pelo recurso tem tempo zero nele;
//! - as características com operação vão para `quality.characteristics` do processador,
//!   com LIE e LSE (a Qualidade lê do nó);
//! - uma saída "Saída".
//!
//! Só campos que o formato do modelo já tem são escritos.

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use serde_json::{Value, json};
use utsim_core::{Dist, ITEM_TYPE_LABEL};
use utsim_model::{CharacteristicDef, Model, ObjectKind, QualityDef, Recipe, RecipeTime};

use crate::{Erro, Id, Operacao, Projeto, TipoItem};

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
}

impl Default for Config {
    fn default() -> Self {
        Config {
            intervalo: 10.0,
            duracao: 28_800.0,
            aquecimento: 0.0,
            replicacoes: 5,
            destino: String::new(),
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
    /// Por fluxo, na ordem dos fluxos: o tempo (`None`: não passa por aqui).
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

/// A rede que os roteiros pedem: os recursos, os grupos e o caminho de cada fluxo.
#[derive(Clone, Debug)]
pub struct Rede {
    pub linha: Linha,
    pub grupos: Vec<Grupo>,
    /// O caminho de cada fluxo, na ordem de [`Linha::fluxos`].
    pub caminhos: Vec<Vec<Passo>>,
}

/// Para onde um fluxo vai ao sair de um grupo.
#[derive(Clone, Debug, PartialEq)]
struct SaidaDoGrupo {
    segue: String,
    retrabalho: f64,
    volta: String,
    refugo: f64,
}

impl Rede {
    /// Todos os fluxos passam pelos mesmos grupos na mesma ordem, sem estação em paralelo,
    /// retrabalho nem refugo: a linha em série de sempre.
    pub fn em_serie(&self) -> bool {
        let simples = |c: &Vec<Passo>| c.iter().all(|p| p.retrabalho == 0.0 && p.refugo == 0.0);
        let ordem = |c: &Vec<Passo>| c.iter().map(|p| p.grupo).collect::<Vec<_>>();
        self.grupos.iter().all(|g| g.estacoes.len() == 1)
            && self.caminhos.iter().all(simples)
            && self
                .caminhos
                .windows(2)
                .all(|par| ordem(&par[0]) == ordem(&par[1]))
    }

    /// Se algum passo manda peças para o refugo.
    pub fn tem_refugo(&self) -> bool {
        self.caminhos.iter().flatten().any(|p| p.refugo > 0.0)
    }

    /// A camada de cada grupo no desenho: um grupo fica depois de todos os que o antecedem
    /// em algum caminho (o retrabalho não conta).
    pub fn niveis(&self) -> Vec<usize> {
        let n = self.grupos.len();
        let mut nivel = vec![0usize; n];
        // Caminhos em sentidos opostos fariam as camadas crescer sem parar: o número de
        // voltas e a camada têm teto.
        for _ in 0..n {
            let mut mudou = false;
            for caminho in &self.caminhos {
                for par in caminho.windows(2) {
                    let (a, b) = (par[0].grupo, par[1].grupo);
                    if a != b && nivel[b] <= nivel[a] && nivel[a] + 1 < n {
                        nivel[b] = nivel[a] + 1;
                        mudou = true;
                    }
                }
            }
            if !mudou {
                break;
            }
        }
        nivel
    }

    /// Quantas vezes, em média, uma peça que chega passa por cada passo do caminho do
    /// fluxo: 1 numa linha sem desvios, mais com retrabalho, menos depois de um refugo.
    pub fn visitas(&self, fluxo: usize) -> Vec<f64> {
        let Some(caminho) = self.caminhos.get(fluxo) else {
            return Vec::new();
        };
        let mut v = vec![0.0; caminho.len()];
        // As equações de tráfego, por repetição: converge porque de todo passo sai menos
        // do que entra de volta (retrabalho abaixo de 1).
        for _ in 0..400 {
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
    /// chega ao grupo dela, com as voltas do retrabalho, sobre o que as estações do grupo
    /// dão conta juntas. Acima de 1, a fila cresce.
    pub fn cargas(&self, intervalo: f64) -> Vec<f64> {
        let mut carga = vec![0.0; self.linha.recursos.len()];
        if !(intervalo.is_finite() && intervalo > 0.0) {
            return carga;
        }
        let partes = self.partes();
        for (g, grupo) in self.grupos.iter().enumerate() {
            let mut rho = 0.0;
            for (k, caminho) in self.caminhos.iter().enumerate() {
                let visitas = self.visitas(k);
                let passagens: f64 = caminho
                    .iter()
                    .zip(&visitas)
                    .filter(|(p, _)| p.grupo == g)
                    .map(|(_, v)| *v)
                    .sum();
                if passagens <= 0.0 {
                    continue;
                }
                // O que o grupo atende deste fluxo por unidade de tempo.
                let mut vazao = 0.0;
                let mut instantaneo = false;
                for &e in &grupo.estacoes {
                    let r = &self.linha.recursos[e];
                    match r.tempos[k].as_ref().map(Dist::mean) {
                        Some(t) if t > 0.0 => vazao += r.capacidade.max(1) as f64 / t,
                        Some(_) => instantaneo = true,
                        None => {}
                    }
                }
                if !instantaneo && vazao > 0.0 {
                    rho += partes[k] / intervalo * passagens / vazao;
                }
            }
            for &e in &grupo.estacoes {
                // Uma estação em dois grupos soma a carga dos dois.
                carga[e] += rho;
            }
        }
        carga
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

    /// A rede que os roteiros pedem: cada fluxo segue o roteiro dele, de grupo em grupo
    /// (uma fila e as estações em paralelo que ela alimenta), com o retrabalho e o refugo
    /// de cada passo.
    pub fn rede(&self) -> Result<Rede, Erro> {
        let fluxos = self.fluxos();
        if fluxos.is_empty() {
            return Err(Erro::Exportacao(Mensagem::nova("sem_produto", &[])));
        }
        let mut avisos = Vec::new();
        let mut recursos: Vec<Recurso> = Vec::new();
        let mut grupos: Vec<Grupo> = Vec::new();
        let mut caminhos: Vec<Vec<Passo>> = Vec::new();
        for (k, f) in fluxos.iter().enumerate() {
            let mut caminho: Vec<Passo> = Vec::new();
            for op in &f.operacoes {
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
                // Um fluxo passa uma vez só por cada estação: a rota de saída é por tipo de
                // item e não sabe de que passagem se trata.
                let repetida = estacoes.iter().find(|(n, _, _)| {
                    recursos
                        .iter()
                        .any(|r| r.nome == *n && r.tempos[k].is_some())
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
                                tempos: vec![None; fluxos.len()],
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
                    r.tempos[k] = Some((*tempo).clone());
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
            // antes no caminho deste fluxo; senão, o próprio passo.
            for i in 0..caminho.len() {
                let alvo = self
                    .operacao(caminho[i].operacao)
                    .and_then(|o| o.volta_para)
                    .and_then(|v| caminho[..i].iter().position(|p| p.operacao == v));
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
        Ok(Rede {
            linha: Linha {
                fluxos,
                recursos,
                avisos,
            },
            grupos,
            caminhos,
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
    /// grupo de estações, a rota de cada variante e os desvios de retrabalho e de refugo.
    pub fn gerar_modelo(&self, cfg: &Config) -> Result<(Model, Vec<Mensagem>), Erro> {
        let rede = self.rede()?;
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
            if [CHEGADA, SAIDA, REFUGO].contains(&r.nome.as_str())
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
        // Os rótulos de rota de cada tipo: em cada nó de onde os fluxos saem para lugares
        // diferentes, o rótulo `rota_<nó>` do tipo diz a porta dele.
        let mut rotas: Vec<serde_json::Map<String, Value>> =
            vec![serde_json::Map::new(); fluxos.len()];
        let entrada = |g: usize| rede.grupos[g].fila.clone();
        let mut objetos: Vec<Value> = Vec::new();
        let mut ligacoes: Vec<Value> = Vec::new();

        // A chegada: cada fluxo vai para a fila do primeiro passo dele.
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
        for caminho in &rede.caminhos {
            let d = caminho
                .first()
                .map_or(SAIDA.to_string(), |p| entrada(p.grupo));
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

        // Cada grupo: a fila e as estações. A saída é de cada estação: os fluxos que passam
        // por ela seguem direto para o passo seguinte, ou por um desvio (retrabalho, refugo).
        let niveis = rede.niveis();
        let mut faixa_do_nivel: Vec<f64> = vec![0.0; niveis.iter().max().map_or(0, |m| m + 1)];
        let mut tem_refugo = false;
        // Os desvios já criados: o mesmo destino com as mesmas frações usa o mesmo nó.
        let mut desvios: Vec<(SaidaDoGrupo, String)> = Vec::new();
        let mut postas: Vec<usize> = Vec::new();
        for (g, grupo) in rede.grupos.iter().enumerate() {
            let x = 4.0 + 8.0 * niveis[g] as f64;
            let y = faixa_do_nivel[niveis[g]];
            faixa_do_nivel[niveis[g]] += 4.0 * grupo.estacoes.len() as f64;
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
                // Para onde cada fluxo vai ao sair desta estação.
                let mut saidas: Vec<SaidaDoGrupo> = Vec::new();
                let mut porta: Vec<Option<usize>> = vec![None; fluxos.len()];
                for (k, caminho) in rede.caminhos.iter().enumerate() {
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
                            .map_or(SAIDA.to_string(), |p| entrada(p.grupo)),
                        retrabalho: passo.retrabalho,
                        volta: entrada(caminho[passo.volta].grupo),
                        refugo: passo.refugo,
                    };
                    let n = saidas.iter().position(|x| *x == saida).unwrap_or_else(|| {
                        saidas.push(saida);
                        saidas.len() - 1
                    });
                    porta[k] = Some(n);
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
                        ligacoes.push(json!([nome, REFUGO]));
                        tem_refugo = true;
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
                let primeiro = r
                    .tempos
                    .iter()
                    .flatten()
                    .next()
                    .cloned()
                    .unwrap_or(Dist::Const(0.0));
                let mut proc = json!({
                    "capacity": r.capacidade,
                    "process": dist(&primeiro),
                });
                if let Some(s) = &r.setup {
                    proc["setup"] = dist(s);
                }
                if varios {
                    // Só os tipos que passam por aqui: os outros nunca chegam.
                    let tempos: Vec<Value> = r
                        .tempos
                        .iter()
                        .enumerate()
                        .filter_map(|(k, d)| {
                            d.as_ref()
                                .map(|d| json!({ "value": (k + 1) as f64, "time": dist(d) }))
                        })
                        .collect();
                    proc["recipe"] = json!({ "label": ITEM_TYPE_LABEL, "times": tempos });
                }
                let mut obj = json!({
                    "name": r.nome,
                    "kind": { "Processor": proc },
                    "position": [x + 4.0, y + 4.0 * pos as f64, 0.0],
                });
                // Destinos diferentes: o rótulo de rota da estação diz a porta de cada tipo.
                if alvos.len() > 1 {
                    let rotulo = format!("rota_{}", e + 1);
                    for (k, p) in porta.iter().enumerate() {
                        if let Some(p) = p {
                            rotas[k].insert(rotulo.clone(), json!((p + 1) as f64));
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
        let x = 8.0 * faixa_do_nivel.len() as f64 + 4.0;
        objetos.push(json!({ "name": SAIDA, "kind": "Sink", "position": [x, 0.0, 0.0] }));
        if tem_refugo {
            objetos.push(json!({ "name": REFUGO, "kind": "Sink", "position": [x, -4.0, 0.0] }));
        }
        let tipos: Vec<Value> = fluxos
            .iter()
            .zip(&nomes_tipos)
            .zip(rotas)
            .map(|((f, n), rota)| {
                let mut t = json!({ "name": n });
                if let Some(c) = &f.cor {
                    t["color"] = json!(c);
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

    /// Grava os tempos, as capacidades, os setups, as receitas e as características num
    /// modelo que já existe, casando cada recurso com o processador de mesmo nome. O resto do
    /// modelo (leiaute, ligações, equipes) fica como está. Devolve os avisos.
    pub fn atualizar_modelo(&self, modelo: &mut Model) -> Result<Vec<Mensagem>, Erro> {
        let Linha {
            fluxos,
            recursos,
            mut avisos,
        } = self.linha()?;
        let varios = fluxos.len() > 1;
        // Os tipos de item: os que faltam entram no fim; o número de cada fluxo é a posição
        // do tipo dele no modelo.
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
            let carac = self.caracteristicas_do_recurso(r, &mut avisos);
            let Some(obj) = modelo.objects.iter_mut().find(|o| o.name == r.nome) else {
                avisos.push(Mensagem::nova("sem_processador", &[("recurso", &r.nome)]));
                continue;
            };
            let ObjectKind::Processor {
                capacity,
                setup,
                process,
                recipe,
                ..
            } = &mut obj.kind
            else {
                avisos.push(Mensagem::nova("nao_e_processador", &[("recurso", &r.nome)]));
                continue;
            };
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
            if !carac.is_empty() {
                let q = obj
                    .quality
                    .get_or_insert_with(|| Box::new(QualityDef::default()));
                for c in carac {
                    match q.characteristics.iter_mut().find(|x| x.name == c.name) {
                        // Guarda deriva e ciclos já calibrados no modelo.
                        Some(x) => {
                            x.value = c.value;
                            x.lsl = c.lsl;
                            x.usl = c.usl;
                        }
                        None => q.characteristics.push(c),
                    }
                }
            }
        }
        modelo.validate().map_err(|e| Erro::Modelo(e.to_string()))?;
        Ok(avisos)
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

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
        "fora_de_ordem",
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
            "fora_de_ordem" => {
                "{fluxo}: passa por {recurso} fora da ordem da linha; a linha segue a ordem do primeiro produto"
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

    /// A linha: os fluxos e os recursos na ordem de passagem.
    pub fn linha(&self) -> Result<Linha, Erro> {
        let fluxos = self.fluxos();
        if fluxos.is_empty() {
            return Err(Erro::Exportacao(Mensagem::nova("sem_produto", &[])));
        }
        let mut avisos = Vec::new();
        // A ordem dos recursos: cada recurso novo entra logo depois do anterior do fluxo.
        let mut ordem: Vec<String> = Vec::new();
        for f in &fluxos {
            let mut anterior: Option<usize> = None;
            for op in &f.operacoes {
                let r = op.recurso.trim();
                if r.is_empty() {
                    continue;
                }
                match ordem.iter().position(|x| x == r) {
                    Some(i) => {
                        if anterior.is_some_and(|a| i < a) {
                            avisos.push(Mensagem::nova(
                                "fora_de_ordem",
                                &[("fluxo", &f.nome), ("recurso", r)],
                            ));
                        }
                        anterior = Some(i.max(anterior.unwrap_or(0)));
                    }
                    None => {
                        let pos = anterior.map_or(0, |a| a + 1).min(ordem.len());
                        ordem.insert(pos, r.to_string());
                        anterior = Some(pos);
                    }
                }
            }
        }
        if ordem.is_empty() {
            return Err(Erro::Exportacao(Mensagem::nova("sem_recursos", &[])));
        }
        let mut recursos: Vec<Recurso> = ordem
            .iter()
            .map(|nome| Recurso {
                nome: nome.clone(),
                capacidade: 1,
                setup: None,
                tempos: vec![None; fluxos.len()],
                operacoes: Vec::new(),
            })
            .collect();
        for (k, f) in fluxos.iter().enumerate() {
            for op in &f.operacoes {
                let Some(r) = recursos.iter_mut().find(|r| r.nome == op.recurso.trim()) else {
                    if op.recurso.trim().is_empty() {
                        avisos.push(Mensagem::nova(
                            "operacao_sem_recurso",
                            &[("fluxo", &f.nome), ("operacao", &op.nome)],
                        ));
                    }
                    continue;
                };
                r.capacidade = r.capacidade.max(op.capacidade.max(1));
                if r.setup.is_none() {
                    r.setup = op.setup.clone();
                }
                if !r.operacoes.contains(&op.id) {
                    r.operacoes.push(op.id);
                }
                if r.tempos[k].is_some() {
                    avisos.push(Mensagem::nova(
                        "passa_duas_vezes",
                        &[("fluxo", &f.nome), ("recurso", &r.nome)],
                    ));
                } else {
                    r.tempos[k] = Some(op.tempo_em(f.variante).clone());
                }
            }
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
        Ok(Linha {
            fluxos,
            recursos,
            avisos,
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

    /// O modelo do UTSim gerado a partir do produto.
    pub fn gerar_modelo(&self, cfg: &Config) -> Result<(Model, Vec<Mensagem>), Erro> {
        let Linha {
            fluxos,
            recursos,
            mut avisos,
        } = self.linha()?;
        if !(cfg.intervalo.is_finite() && cfg.intervalo > 0.0) {
            return Err(Erro::Exportacao(Mensagem::nova("intervalo_zero", &[])));
        }
        let dist = |d: &Dist| serde_json::to_value(d).expect("a distribuição vira JSON");
        let varios = fluxos.len() > 1;
        // Nomes únicos para os tipos de item.
        let mut tipos = Vec::new();
        let mut nomes_tipos = Vec::new();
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
            nomes_tipos.push(n.clone());
            let mut t = json!({ "name": n });
            if let Some(c) = &f.cor {
                t["color"] = json!(c);
            }
            tipos.push(t);
        }
        let mut chegada = json!({ "interarrival": dist(&Dist::Exp { mean: cfg.intervalo }) });
        if varios {
            let mix: Vec<Value> = fluxos
                .iter()
                .zip(&nomes_tipos)
                .map(|(f, n)| json!([n, if f.demanda > 0.0 { f.demanda } else { 0.0 }]))
                .collect();
            if fluxos.iter().all(|f| f.demanda <= 0.0) {
                return Err(Erro::Exportacao(Mensagem::nova("demanda_zero", &[])));
            }
            chegada["item_type_mix"] = json!(mix);
        } else {
            chegada["item_type"] = json!(nomes_tipos[0]);
        }
        let reservados = ["Chegada", "Saída"];
        let mut objetos = vec![json!({
            "name": "Chegada",
            "kind": { "Source": chegada },
            "position": [0.0, 0.0, 0.0],
        })];
        let mut anterior = "Chegada".to_string();
        let mut ligacoes: Vec<Value> = Vec::new();
        let mut x = 0.0;
        for r in &recursos {
            if reservados.contains(&r.nome.as_str()) || r.nome.starts_with("Fila ") {
                return Err(Erro::Exportacao(Mensagem::nova(
                    "recurso_reservado",
                    &[("recurso", &r.nome)],
                )));
            }
            let fila = format!("Fila {}", r.nome);
            x += 4.0;
            objetos.push(json!({
                "name": fila,
                "kind": { "Queue": {} },
                "position": [x, 0.0, 0.0],
            }));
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
                let tempos: Vec<Value> = r
                    .tempos
                    .iter()
                    .enumerate()
                    .map(|(k, d)| {
                        json!({
                            "value": (k + 1) as f64,
                            "time": dist(d.as_ref().unwrap_or(&Dist::Const(0.0))),
                        })
                    })
                    .collect();
                proc["recipe"] = json!({ "label": ITEM_TYPE_LABEL, "times": tempos });
            }
            x += 4.0;
            let mut obj = json!({
                "name": r.nome,
                "kind": { "Processor": proc },
                "position": [x, 0.0, 0.0],
            });
            let carac = self.caracteristicas_do_recurso(r, &mut avisos);
            if !carac.is_empty() {
                obj["quality"] = json!({ "characteristics": carac });
            }
            objetos.push(obj);
            ligacoes.push(json!([anterior, fila]));
            ligacoes.push(json!([fila, r.nome]));
            anterior = r.nome.clone();
        }
        x += 4.0;
        objetos.push(json!({ "name": "Saída", "kind": "Sink", "position": [x, 0.0, 0.0] }));
        ligacoes.push(json!([anterior, "Saída"]));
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

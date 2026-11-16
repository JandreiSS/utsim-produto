//! O diário de operações (D6, decisão P5 de `docs/plano_desenvolvimento_produto.md`): várias
//! pessoas editando o mesmo projeto, cada uma no seu computador, numa pasta sincronizada.
//!
//! ```text
//! <Projeto>/
//!   produto.json                     a base: o estado quando o diário começou (formato 2)
//!   diario/<chave16>/<seq>.json      cada gravação de uma pessoa: um elo assinado
//! ```
//!
//! Ninguém reescreve um arquivo de outra pessoa: cada gravação é um [`Lote`] novo, com as
//! [`Op`]erações que levam do estado de antes ao de depois, assinado com a chave ed25519 de
//! quem gravou e encadeado com o lote anterior da mesma chave ([`utsim_diario`]). O estado é a
//! base mais todos os lotes válidos, em ordem de `quando`; quem grava por último num mesmo
//! campo ganha. Duas pessoas mexendo em requisitos diferentes, ou em campos diferentes do
//! mesmo requisito, ficam as duas.
//!
//! As operações são genéricas sobre o JSON do projeto ([`diferencas`] e [`aplicar`]): uma
//! lista de objetos com `id` é tratada por id (inserir, tirar, reordenar, mudar um campo de
//! um), uma lista sem id do mesmo tamanho, posição por posição, e o resto, valor inteiro.
//!
//! Adulterar um arquivo é revelado, nunca impedido: um lote com hash ou assinatura que não
//! confere fica de fora e aparece em [`Compartilhado::problemas`]. Nada disso é assinatura
//! digital com valor legal.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use utsim_diario::{Chave, Elo, Encadeado, Problema};

use crate::{Erro, Projeto, pasta};

/// O formato de `produto.json` de um projeto com diário (o app antigo o recusa).
pub const FORMATO_DIARIO: u32 = 2;
/// A pasta dos lotes, uma subpasta por chave.
pub const DIARIO: &str = "diario";
/// Caracteres da chave pública que nomeiam a pasta e aparecem nas telas.
pub const CURTA: usize = 16;
/// A primeira linha do arquivo da chave, para nunca pegar a chave de outro app.
pub const CABECALHO_CHAVE: &str = "utsim-produto chave ed25519 1";

/// Um passo do caminho até um valor dentro do projeto.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Passo {
    Chave(String),
    Indice(usize),
    /// O elemento de uma lista de objetos com este `id`.
    Id {
        id: Value,
    },
}

/// Uma operação sobre o JSON do projeto.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    /// Põe o valor no caminho (`null` num campo tira o campo).
    Por { c: Vec<Passo>, v: Value },
    /// Insere o objeto na lista do caminho, logo depois do de id `depois` (no começo sem ele).
    Inserir {
        c: Vec<Passo>,
        v: Value,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        depois: Option<Value>,
    },
    /// Tira da lista do caminho o objeto com este id.
    Remover { c: Vec<Passo>, id: Value },
    /// A ordem nova dos objetos da lista (os que não estão nela vão para o fim).
    Ordem { c: Vec<Passo>, ids: Vec<Value> },
}

impl Op {
    /// O primeiro campo do projeto que a operação toca (`requisitos`, `qfd`...).
    pub fn area(&self) -> &str {
        let c = match self {
            Op::Por { c, .. } | Op::Inserir { c, .. } | Op::Remover { c, .. } => c,
            Op::Ordem { c, .. } => c,
        };
        match c.first() {
            Some(Passo::Chave(k)) => k,
            _ => "",
        }
    }
}

/// Uma gravação de uma pessoa: as operações e o elo da cadeia da chave dela.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lote {
    /// O nome de quem gravou (o que a pessoa escreveu na abertura).
    pub pessoa: String,
    /// A chave pública (hex) de quem gravou: é ela que assina.
    pub chave: String,
    pub sequencia: u64,
    pub anterior: String,
    /// Milissegundos desde 1970 (UTC), dados por quem chama.
    pub quando: i64,
    pub ops: Vec<Op>,
}

impl Encadeado for Lote {
    fn autor(&self) -> &str {
        &self.chave
    }
    fn sequencia(&self) -> u64 {
        self.sequencia
    }
    fn anterior(&self) -> &str {
        &self.anterior
    }
    fn encadear(&mut self, sequencia: u64, anterior: String) {
        self.sequencia = sequencia;
        self.anterior = anterior;
    }
}

impl Lote {
    /// A chave curta, para mostrar.
    pub fn chave_curta(&self) -> &str {
        curta(&self.chave)
    }

    /// As áreas do projeto que o lote mexeu, sem repetir.
    pub fn areas(&self) -> Vec<&str> {
        let mut v: Vec<&str> = Vec::new();
        for o in &self.ops {
            let a = o.area();
            if !a.is_empty() && !v.contains(&a) {
                v.push(a);
            }
        }
        v
    }
}

/// Os primeiros [`CURTA`] caracteres de uma chave.
pub fn curta(chave: &str) -> &str {
    chave.get(..CURTA).unwrap_or(chave)
}

// ---------------------------------------------------------------------------------------------
// Diferenças e aplicação

fn id_de(v: &Value) -> Option<&Value> {
    v.as_object()?
        .get("id")
        .filter(|i| i.is_number() || i.is_string())
}

/// Os ids de uma lista de objetos com `id`, todos diferentes; `None` se não é uma.
fn ids(a: &[Value]) -> Option<Vec<&Value>> {
    let mut v = Vec::with_capacity(a.len());
    for x in a {
        let id = id_de(x)?;
        if v.contains(&id) {
            return None;
        }
        v.push(id);
    }
    Some(v)
}

fn com(c: &[Passo], p: Passo) -> Vec<Passo> {
    let mut v = c.to_vec();
    v.push(p);
    v
}

fn dif(c: &[Passo], a: &Value, b: &Value, out: &mut Vec<Op>) {
    if a == b {
        return;
    }
    match (a, b) {
        (Value::Object(ma), Value::Object(mb)) => {
            for (k, vb) in mb {
                match ma.get(k) {
                    Some(va) => dif(&com(c, Passo::Chave(k.clone())), va, vb, out),
                    None => out.push(Op::Por {
                        c: com(c, Passo::Chave(k.clone())),
                        v: vb.clone(),
                    }),
                }
            }
            for k in ma.keys().filter(|k| !mb.contains_key(*k)) {
                out.push(Op::Por {
                    c: com(c, Passo::Chave(k.clone())),
                    v: Value::Null,
                });
            }
        }
        (Value::Array(la), Value::Array(lb)) => {
            if let (Some(ia), Some(ib)) = (ids(la), ids(lb)) {
                for id in &ia {
                    if !ib.contains(id) {
                        out.push(Op::Remover {
                            c: c.to_vec(),
                            id: (*id).clone(),
                        });
                    }
                }
                for (k, (y, id)) in lb.iter().zip(&ib).enumerate() {
                    match ia.iter().position(|i| i == id) {
                        Some(j) => dif(&com(c, Passo::Id { id: (*id).clone() }), &la[j], y, out),
                        None => out.push(Op::Inserir {
                            c: c.to_vec(),
                            v: y.clone(),
                            depois: k.checked_sub(1).map(|p| ib[p].clone()),
                        }),
                    }
                }
                let ca: Vec<&&Value> = ia.iter().filter(|i| ib.contains(i)).collect();
                let cb: Vec<&&Value> = ib.iter().filter(|i| ia.contains(i)).collect();
                if ca != cb {
                    out.push(Op::Ordem {
                        c: c.to_vec(),
                        ids: ib.iter().map(|i| (*i).clone()).collect(),
                    });
                }
            } else if la.len() == lb.len() {
                for (k, (x, y)) in la.iter().zip(lb).enumerate() {
                    dif(&com(c, Passo::Indice(k)), x, y, out);
                }
            } else {
                out.push(Op::Por {
                    c: c.to_vec(),
                    v: b.clone(),
                });
            }
        }
        _ => out.push(Op::Por {
            c: c.to_vec(),
            v: b.clone(),
        }),
    }
}

/// As operações que levam `antes` a `depois` (vazio quando são iguais).
pub fn diferencas(antes: &Value, depois: &Value) -> Vec<Op> {
    let mut out = Vec::new();
    dif(&[], antes, depois, &mut out);
    out
}

fn navegar<'a>(v: &'a mut Value, c: &[Passo]) -> Option<&'a mut Value> {
    let mut v = v;
    for p in c {
        v = match p {
            Passo::Chave(k) => v.as_object_mut()?.get_mut(k)?,
            Passo::Indice(i) => v.as_array_mut()?.get_mut(*i)?,
            Passo::Id { id } => v
                .as_array_mut()?
                .iter_mut()
                .find(|e| id_de(e) == Some(id))?,
        };
    }
    Some(v)
}

/// Aplica a operação. O que não acha mais o seu lugar (um requisito que outra pessoa tirou)
/// é ignorado.
pub fn aplicar(estado: &mut Value, op: &Op) {
    match op {
        Op::Por { c, v } => {
            let Some((ultimo, resto)) = c.split_last() else {
                *estado = v.clone();
                return;
            };
            let Some(pai) = navegar(estado, resto) else {
                return;
            };
            match (ultimo, pai) {
                (Passo::Chave(k), Value::Object(m)) => {
                    if v.is_null() {
                        m.remove(k);
                    } else {
                        m.insert(k.clone(), v.clone());
                    }
                }
                (Passo::Indice(i), Value::Array(l)) => {
                    if let Some(x) = l.get_mut(*i) {
                        *x = v.clone();
                    }
                }
                (Passo::Id { id }, Value::Array(l)) => {
                    if let Some(x) = l.iter_mut().find(|e| id_de(e) == Some(id)) {
                        *x = v.clone();
                    }
                }
                _ => {}
            }
        }
        Op::Inserir { c, v, depois } => {
            let Some(Value::Array(l)) = navegar(estado, c) else {
                return;
            };
            let Some(id) = id_de(v) else { return };
            if let Some(x) = l.iter_mut().find(|e| id_de(e) == Some(id)) {
                *x = v.clone();
                return;
            }
            let pos = match depois {
                None => 0,
                Some(d) => l
                    .iter()
                    .position(|e| id_de(e) == Some(d))
                    .map_or(l.len(), |p| p + 1),
            };
            l.insert(pos, v.clone());
        }
        Op::Remover { c, id } => {
            if let Some(Value::Array(l)) = navegar(estado, c) {
                l.retain(|e| id_de(e) != Some(id));
            }
        }
        Op::Ordem { c, ids } => {
            if let Some(Value::Array(l)) = navegar(estado, c) {
                let mut velhos = std::mem::take(l);
                for id in ids {
                    if let Some(k) = velhos.iter().position(|e| id_de(e) == Some(id)) {
                        l.push(velhos.remove(k));
                    }
                }
                l.append(&mut velhos);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// A pasta

/// Um problema de um lote ou de uma cadeia, para a tela do diário.
#[derive(Clone, Debug, PartialEq)]
pub struct ProblemaLote {
    /// O nome de quem gravou (o do lote, que pode ser falso se o lote não confere).
    pub pessoa: String,
    pub chave: String,
    pub problema: Problema,
}

/// Uma pessoa vista no diário.
#[derive(Clone, Debug, PartialEq)]
pub struct Autor {
    pub pessoa: String,
    pub chave: String,
    pub lotes: usize,
    /// O último `quando`.
    pub ultimo: i64,
}

/// Um projeto com diário aberto por uma pessoa num computador.
pub struct Compartilhado {
    raiz: PathBuf,
    base: Value,
    /// Os elos lidos e válidos de cada chave, já conferidos.
    por_chave: BTreeMap<String, Vec<Elo>>,
    /// Os lotes válidos, em ordem de aplicação.
    lotes: Vec<Lote>,
    vistos: HashSet<PathBuf>,
    /// Arquivos que ainda não deu para ler (chegando pela sincronização).
    pendentes: BTreeSet<PathBuf>,
    problemas: Vec<ProblemaLote>,
    /// O estado depois de todos os lotes.
    estado: Value,
}

impl std::fmt::Debug for Compartilhado {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Compartilhado")
            .field("raiz", &self.raiz)
            .field("lotes", &self.lotes.len())
            .finish()
    }
}

/// Se a pasta tem um projeto com diário.
pub fn tem_diario(raiz: &Path) -> bool {
    raiz.join(DIARIO).is_dir()
        || utsim_pasta::read_text(&raiz.join(pasta::ARQUIVO))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v.get("formato")?.as_u64())
            .is_some_and(|f| f >= u64::from(FORMATO_DIARIO))
}

fn para_valor(p: &Projeto) -> Value {
    let mut v = serde_json::to_value(p).expect("o projeto vira JSON");
    // O formato é da pasta, não uma edição.
    if let Value::Object(m) = &mut v {
        m.remove("formato");
    }
    v
}

fn de_valor(v: &Value) -> Result<Projeto, Erro> {
    let mut v = v.clone();
    if let Value::Object(m) = &mut v {
        m.insert("formato".into(), Value::from(crate::FORMATO));
    }
    let mut p: Projeto = serde_json::from_value(v).map_err(Erro::Json)?;
    p.formato = crate::FORMATO;
    p.ids_soltos = true;
    Ok(p)
}

impl Compartilhado {
    /// Cria a pasta com o projeto e o diário vazio.
    pub fn criar(raiz: &Path, projeto: &Projeto) -> Result<(Compartilhado, Projeto), Erro> {
        let mut base = projeto.clone();
        base.formato = FORMATO_DIARIO;
        utsim_pasta::write_new(&raiz.join(pasta::ARQUIVO), base.para_json().as_bytes())?;
        std::fs::create_dir_all(raiz.join(DIARIO))
            .map_err(|e| utsim_pasta::Error::io(&raiz.join(DIARIO), e))?;
        Compartilhado::abrir(raiz)
    }

    /// Abre a pasta. Um projeto sem diário (o formato 1 das versões anteriores) passa a ter
    /// um: a base vira o estado de agora, no formato 2.
    pub fn abrir(raiz: &Path) -> Result<(Compartilhado, Projeto), Erro> {
        let texto = utsim_pasta::read_text(&raiz.join(pasta::ARQUIVO))?;
        let mut bruto: Value = serde_json::from_str(&texto).map_err(Erro::Json)?;
        let f = bruto.get("formato").and_then(Value::as_u64).unwrap_or(1) as u32;
        if f > FORMATO_DIARIO {
            return Err(Erro::FormatoNovo(f));
        }
        if f < FORMATO_DIARIO {
            let mut p = Projeto::de_json(&texto)?;
            p.formato = FORMATO_DIARIO;
            utsim_pasta::write_replace(&raiz.join(pasta::ARQUIVO), p.para_json().as_bytes())?;
            bruto = serde_json::to_value(&p).map_err(Erro::Json)?;
        }
        if let Value::Object(m) = &mut bruto {
            m.insert("formato".into(), Value::from(crate::FORMATO));
        }
        // A base passa pelo tipo, para ganhar os campos novos com o valor padrão.
        let base_p: Projeto = serde_json::from_value(bruto).map_err(Erro::Json)?;
        let base = para_valor(&base_p);
        let mut c = Compartilhado {
            raiz: raiz.to_path_buf(),
            estado: base.clone(),
            base,
            por_chave: BTreeMap::new(),
            lotes: Vec::new(),
            vistos: HashSet::new(),
            pendentes: BTreeSet::new(),
            problemas: Vec::new(),
        };
        c.ler_novos();
        let p = c.reconstruir()?;
        Ok((c, p))
    }

    pub fn raiz(&self) -> &Path {
        &self.raiz
    }

    /// Os lotes válidos, na ordem em que foram aplicados.
    pub fn lotes(&self) -> &[Lote] {
        &self.lotes
    }

    pub fn problemas(&self) -> &[ProblemaLote] {
        &self.problemas
    }

    pub fn pendentes(&self) -> usize {
        self.pendentes.len()
    }

    /// Quem gravou, com quantos lotes, do mais recente ao mais antigo.
    pub fn autores(&self) -> Vec<Autor> {
        let mut m: HashMap<&str, Autor> = HashMap::new();
        for l in &self.lotes {
            let a = m.entry(&l.chave).or_insert_with(|| Autor {
                pessoa: l.pessoa.clone(),
                chave: l.chave.clone(),
                lotes: 0,
                ultimo: i64::MIN,
            });
            a.lotes += 1;
            if l.quando >= a.ultimo {
                a.ultimo = l.quando;
                a.pessoa = l.pessoa.clone();
            }
        }
        let mut v: Vec<Autor> = m.into_values().collect();
        v.sort_by(|a, b| b.ultimo.cmp(&a.ultimo).then(a.chave.cmp(&b.chave)));
        v
    }

    /// As chaves que gravaram com este nome (para conferir quem assinou um portão).
    pub fn chaves_de(&self, pessoa: &str) -> Vec<String> {
        let p = pessoa.trim().to_lowercase();
        let mut v: Vec<String> = self
            .lotes
            .iter()
            .filter(|l| l.pessoa.trim().to_lowercase() == p)
            .map(|l| l.chave.clone())
            .collect();
        v.sort();
        v.dedup();
        v
    }

    fn arquivos(&self) -> Vec<PathBuf> {
        let mut v = Vec::new();
        let Ok(dirs) = std::fs::read_dir(self.raiz.join(DIARIO)) else {
            return v;
        };
        for d in dirs.flatten() {
            if d.path().is_dir() {
                v.extend(utsim_pasta::json_files(&d.path()));
            }
        }
        v
    }

    /// Lê os arquivos que ainda não viu. Devolve se chegou algum lote válido.
    fn ler_novos(&mut self) -> bool {
        let mut novos: BTreeMap<String, Vec<Elo>> = BTreeMap::new();
        let mut nomes: HashMap<String, String> = HashMap::new();
        for arq in self.arquivos() {
            if self.vistos.contains(&arq) {
                continue;
            }
            let lido = utsim_pasta::read_text(&arq)
                .ok()
                .and_then(|t| serde_json::from_str::<Elo>(&t).ok())
                .and_then(|e| e.ler::<Lote>().ok().map(|l| (e, l)));
            match lido {
                Some((e, l)) => {
                    self.pendentes.remove(&arq);
                    self.vistos.insert(arq);
                    nomes.insert(l.chave.clone(), l.pessoa.clone());
                    novos.entry(l.chave).or_default().push(e);
                }
                None => {
                    self.pendentes.insert(arq);
                }
            }
        }
        if novos.is_empty() {
            return false;
        }
        for (chave, elos) in novos {
            self.por_chave.entry(chave).or_default().extend(elos);
        }
        // Confere de novo cada cadeia inteira (cada uma é pequena) e refaz a lista.
        self.problemas.clear();
        let mut lotes = Vec::new();
        for (chave, elos) in &self.por_chave {
            let c = utsim_diario::conferir::<Lote>(chave, chave, elos);
            let pessoa = c
                .validos
                .last()
                .map(|l| l.pessoa.clone())
                .or_else(|| nomes.get(chave).cloned())
                .unwrap_or_default();
            for p in c.problemas {
                self.problemas.push(ProblemaLote {
                    pessoa: pessoa.clone(),
                    chave: chave.clone(),
                    problema: p,
                });
            }
            lotes.extend(c.validos);
        }
        lotes.sort_by(|a, b| {
            a.quando
                .cmp(&b.quando)
                .then(a.chave.cmp(&b.chave))
                .then(a.sequencia.cmp(&b.sequencia))
        });
        self.lotes = lotes;
        true
    }

    /// Refaz o estado: a base mais todos os lotes, em ordem. Um lote que deixaria o projeto
    /// ilegível (raro: duas pessoas mudando a forma do mesmo valor) é pulado.
    fn reconstruir(&mut self) -> Result<Projeto, Erro> {
        let mut v = self.base.clone();
        for l in &self.lotes {
            for o in &l.ops {
                aplicar(&mut v, o);
            }
        }
        // O estado conhecido é o do tipo (sem campo que esta versão não conhece): as
        // diferenças da próxima gravação são só as edições de quem grava.
        if let Ok(p) = de_valor(&v) {
            self.estado = para_valor(&p);
            return Ok(p);
        }
        let mut v = self.base.clone();
        for l in &self.lotes {
            let mut w = v.clone();
            for o in &l.ops {
                aplicar(&mut w, o);
            }
            if de_valor(&w).is_ok() {
                v = w;
            }
        }
        let p = de_valor(&v)?;
        self.estado = para_valor(&p);
        Ok(p)
    }

    /// Lê o que chegou de outras pessoas. Com algo novo, devolve o projeto refeito.
    pub fn atualizar(&mut self) -> Result<Option<Projeto>, Erro> {
        if !self.ler_novos() {
            return Ok(None);
        }
        self.reconstruir().map(Some)
    }

    /// Grava o que mudou de `projeto` desde o último estado conhecido, como um lote novo
    /// assinado com `chave`. Devolve se havia algo a gravar.
    pub fn gravar(
        &mut self,
        chave: &Chave,
        pessoa: &str,
        projeto: &Projeto,
        quando: i64,
    ) -> Result<bool, Erro> {
        let depois = para_valor(projeto);
        let ops = diferencas(&self.estado, &depois);
        if ops.is_empty() {
            return Ok(false);
        }
        let publica = chave.publica();
        let ultimo = self.por_chave.get(&publica).and_then(|elos| {
            elos.iter()
                .filter_map(|e| e.ler::<Lote>().ok().map(|l| (l.sequencia, e)))
                .max_by_key(|(s, _)| *s)
                .map(|(_, e)| e)
        });
        // Nunca antes do último lote aplicado: a ordem de quem grava é a ordem do diário,
        // mesmo com o relógio de um computador atrasado.
        let quando = self
            .lotes
            .last()
            .map_or(quando, |l| quando.max(l.quando + 1));
        let lote = Lote {
            pessoa: pessoa.to_string(),
            chave: publica.clone(),
            sequencia: 0,
            anterior: String::new(),
            quando,
            ops,
        };
        let elo =
            utsim_diario::assinar(chave, lote, ultimo).map_err(|e| Erro::Regra(e.to_string()))?;
        let lote: Lote = elo.ler().map_err(|e| Erro::Regra(e.to_string()))?;
        let arq = self
            .raiz
            .join(DIARIO)
            .join(curta(&publica))
            .join(format!("{:06}.json", lote.sequencia));
        let texto = serde_json::to_string_pretty(&elo).map_err(Erro::Json)?;
        utsim_pasta::write_new(&arq, texto.as_bytes())?;
        self.vistos.insert(arq);
        self.por_chave.entry(publica).or_default().push(elo);
        self.estado = depois;
        self.lotes.push(lote);
        Ok(true)
    }

    /// O estado conhecido, como projeto (o da última gravação ou atualização).
    pub fn projeto(&self) -> Result<Projeto, Erro> {
        de_valor(&self.estado)
    }

    /// O estado como estava logo depois do lote `k` (0: a base), para a tela do diário.
    pub fn projeto_ate(&self, k: usize) -> Result<Projeto, Erro> {
        let mut v = self.base.clone();
        for l in self.lotes.iter().take(k) {
            for o in &l.ops {
                aplicar(&mut v, o);
            }
        }
        de_valor(&v)
    }
}

/// Lê a chave do arquivo do perfil, criando-a na primeira vez.
pub fn chave_do_perfil(arquivo: &Path) -> Result<Chave, Erro> {
    Chave::carregar_ou_criar(arquivo, CABECALHO_CHAVE).map_err(|e| Erro::Regra(e.to_string()))
}

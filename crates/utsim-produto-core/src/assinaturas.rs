//! As assinaturas dos portões (decisão P6 de `docs/plano_desenvolvimento_produto.md`): cada
//! aprovador sela a sua aprovação, e quem decide um portão sela a decisão, com a chave ed25519
//! do seu perfil (a mesma que assina as gravações do [`crate::diario`]).
//!
//! ```text
//! <Projeto>/assinaturas/<fase>-<chave16>-<quando>.json   um selo (utsim_diario::Selo)
//! ```
//!
//! O selo cobre o resumo da fase (nome, objetivo, entregas e checklist): se alguém mudar a
//! fase depois, a assinatura continua lá, mas aparece como "mudou depois de assinada". A
//! assinatura revela adulteração, não impede, e não tem valor legal.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use utsim_diario::{Chave, Selo};

use crate::fases::{Decisao, Fase, ModeloFases, RegistroDecisao};
use crate::{Erro, diario};

pub const ASSINATURAS: &str = "assinaturas";

/// O que se assina.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "papel", rename_all = "snake_case")]
pub enum Papel {
    /// Um aprovador da fase aprovando (ou não) a passagem pelo portão.
    Aprovador { aprovou: bool },
    /// Quem decidiu o portão.
    Decisao {
        decisao: Decisao,
        justificativa: String,
    },
}

/// O corpo de um selo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aprovacao {
    pub projeto: String,
    /// A identidade da fase ([`ModeloFases::id_fase`]); nos selos de antes dela, a posição,
    /// que é a mesma coisa enquanto nenhuma fase saiu ou mudou de lugar.
    pub fase: usize,
    pub nome_fase: String,
    pub pessoa: String,
    #[serde(flatten)]
    pub papel: Papel,
    pub data: String,
    /// O resumo da fase quando foi assinada ([`resumo_fase`]).
    pub conteudo: String,
}

/// O resumo (SHA-256) do que um aprovador olha numa fase.
pub fn resumo_fase(f: &Fase) -> String {
    // Só o texto e a marca de cada item: ligar um item à evidência do projeto não muda o
    // que o aprovador assinou.
    let checklist: Vec<serde_json::Value> = f
        .checklist
        .iter()
        .map(|c| serde_json::json!({"texto": c.texto, "ok": c.ok}))
        .collect();
    let v = serde_json::json!([f.nome, f.objetivo, f.entregas, checklist]);
    utsim_diario::sha256_hex(v.to_string().as_bytes())
}

/// Um selo lido da pasta.
#[derive(Clone, Debug, PartialEq)]
pub struct Selado {
    pub selo: Selo,
    /// O corpo, quando a assinatura confere.
    pub aprovacao: Option<Aprovacao>,
}

impl Selado {
    pub fn chave_curta(&self) -> &str {
        diario::curta(&self.selo.publica)
    }
}

/// Como está uma assinatura agora.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Situacao {
    Valida,
    /// A fase mudou depois da assinatura.
    MudouDepois,
    /// O arquivo foi mexido: a assinatura não confere.
    Invalida,
}

/// Sela `a` com a chave e grava o selo na pasta. Devolve o selo.
pub fn assinar(raiz: &Path, chave: &Chave, a: &Aprovacao, quando: i64) -> Result<Selo, Erro> {
    let selo = utsim_diario::selar(chave, a, quando).map_err(|e| Erro::Regra(e.to_string()))?;
    let arq = arquivo(raiz, a.fase, &selo.publica, quando);
    let texto = serde_json::to_string_pretty(&selo).map_err(Erro::Json)?;
    utsim_pasta::write_new(&arq, texto.as_bytes())?;
    Ok(selo)
}

fn arquivo(raiz: &Path, fase: usize, publica: &str, quando: i64) -> PathBuf {
    raiz.join(ASSINATURAS).join(format!(
        "{fase:02}-{}-{quando}.json",
        diario::curta(publica)
    ))
}

/// Todos os selos da pasta, do mais antigo ao mais novo. Um arquivo que ainda não dá para
/// ler (chegando pela sincronização) fica de fora até a próxima leitura.
pub fn ler(raiz: &Path) -> Vec<Selado> {
    let mut v: Vec<Selado> = utsim_pasta::json_files(&raiz.join(ASSINATURAS))
        .iter()
        .filter_map(|p| utsim_pasta::read_text(p).ok())
        .filter_map(|t| serde_json::from_str::<Selo>(&t).ok())
        .map(|selo| Selado {
            aprovacao: utsim_diario::conferir_selo(&selo).ok(),
            selo,
        })
        .collect();
    v.sort_by_key(|s| s.selo.quando);
    v
}

/// A situação de um selo diante das fases de agora.
pub fn situacao(s: &Selado, fases: &ModeloFases) -> Situacao {
    let Some(a) = &s.aprovacao else {
        return Situacao::Invalida;
    };
    match fases.indice_da_id(a.fase).and_then(|i| fases.fases.get(i)) {
        Some(f) if resumo_fase(f) == a.conteudo => Situacao::Valida,
        _ => Situacao::MudouDepois,
    }
}

/// A última assinatura de aprovador de `pessoa` na fase de identidade `fase`
/// ([`ModeloFases::id_fase`]).
pub fn do_aprovador<'a>(selados: &'a [Selado], fase: usize, pessoa: &str) -> Option<&'a Selado> {
    let p = pessoa.trim().to_lowercase();
    selados.iter().rev().find(|s| {
        s.aprovacao.as_ref().is_some_and(|a| {
            a.fase == fase
                && a.pessoa.trim().to_lowercase() == p
                && matches!(a.papel, Papel::Aprovador { .. })
        })
    })
}

/// O selo de um registro da linha do tempo (mesma fase, decisão, data, quem e justificativa).
pub fn da_decisao<'a>(
    selados: &'a [Selado],
    r: &RegistroDecisao,
    fases: &ModeloFases,
) -> Option<&'a Selado> {
    let fase = fases.id_fase(r.fase);
    selados.iter().rev().find(|s| {
        s.aprovacao.as_ref().is_some_and(|a| {
            a.fase == fase
                && a.data == r.data
                && a.pessoa == r.quem
                && a.papel
                    == Papel::Decisao {
                        decisao: r.decisao,
                        justificativa: r.justificativa.clone(),
                    }
        })
    })
}

/// Os selos que não conferem (arquivo mexido), para avisar.
pub fn invalidos(selados: &[Selado]) -> usize {
    selados.iter().filter(|s| s.aprovacao.is_none()).count()
}

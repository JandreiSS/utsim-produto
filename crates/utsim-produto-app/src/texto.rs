//! Os textos da janela, nas cinco línguas da família: as chaves de
//! `idiomas/<código>/produto.ftl` (`docs/traducao.md`). As telas não escrevem texto
//! literal: leem `tx("chave")` ou `fx("chave", &[("nome", vx(&valor))])`.

use std::fmt::Display;

use utsim_idiomas::{Catalogo, Valor};

/// Os textos do app nas cinco línguas, embutidos de `idiomas/`.
pub static TEXTOS: Catalogo = utsim_idiomas::catalogo!("produto");

/// O texto de uma chave na língua de agora.
pub fn tx(chave: &'static str) -> &'static str {
    TEXTOS.t(chave)
}

/// O texto de uma chave com valores com nome.
pub fn fx(chave: &str, args: &[(&str, Valor)]) -> String {
    TEXTOS.f(chave, args)
}

/// Um valor: número quando se lê de volta igual (o plural escolhe por ele, e ele sai com a
/// vírgula ou o ponto da língua), senão texto.
pub fn vx(x: &impl Display) -> Valor<'static> {
    let s = x.to_string();
    if let Ok(n) = s.parse::<i64>()
        && n.to_string() == s
    {
        return n.into();
    }
    if let Ok(f) = s.parse::<f64>()
        && f.is_finite()
        && f.to_string() == s
    {
        return f.into();
    }
    s.into()
}

/// Um número já com casas fixas (`{:.4}`), com a marca decimal da língua.
pub fn dx(s: String) -> Valor<'static> {
    utsim_idiomas::marca_decimal(&s).into()
}

/// Um texto como está.
pub fn sx(s: String) -> Valor<'static> {
    s.into()
}

/// Um aviso ou erro da exportação na língua de agora (`exp-<chave>`).
pub fn mensagem(m: &utsim_produto_core::simulacao::Mensagem) -> String {
    com_prefixo("exp", m)
}

/// Uma regra do projeto que recusou a mudança, na língua de agora (`err-<chave>`).
pub fn regra(m: &utsim_produto_core::simulacao::Mensagem) -> String {
    com_prefixo("err", m)
}

fn com_prefixo(prefixo: &str, m: &utsim_produto_core::simulacao::Mensagem) -> String {
    let chave = format!("{prefixo}-{}", m.chave);
    let args: Vec<(&str, Valor)> = m.args.iter().map(|(k, v)| (*k, sx(v.clone()))).collect();
    fx(&chave, &args)
}

/// Um erro do núcleo na língua de agora, quando ele tem texto próprio.
pub fn erro(e: &utsim_produto_core::Erro) -> String {
    match e {
        utsim_produto_core::Erro::Exportacao(m) => mensagem(m),
        utsim_produto_core::Erro::Aviso(m) => regra(m),
        _ => e.to_string(),
    }
}

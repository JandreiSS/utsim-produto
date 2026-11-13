//! On Windows, embeds the icon and the product name in the executable.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/icone/familia/produto.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/icone/familia/produto.ico");
        res.set("ProductName", "UTSim Desenvolvimento de Produto");
        res.set("FileDescription", "UTSim Desenvolvimento de Produto: requisitos, fases e modelagem do produto, da família UTSim");
        res.set("LegalCopyright", "© 2026 Jandrei");
        if let Err(e) = res.compile() {
            println!("cargo:warning=não foi possível embutir o ícone: {e}");
        }
    }
}

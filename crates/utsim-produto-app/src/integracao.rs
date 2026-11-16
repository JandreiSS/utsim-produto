//! A conversa com os outros apps da família (D4 de `docs/plano_desenvolvimento_produto.md`,
//! seção 2 de `docs/plano_integracao_familia.md`):
//!
//! - **Chegar de um nó do simulador.** `--utsim-abrir=<modelo.ron> --utsim-no=<nó>` (ou um
//!   `--utsim-pedido` com `contexto.modelo` e `contexto.no`): o modelo diz de que projeto veio
//!   (`product`), o app abre esse projeto na tela Roteiros, no item cujo roteiro passa pelo
//!   recurso do nó.
//! - **Abrir um projeto direto.** `--utsim-abrir=<pasta | produto.json>` ou um pedido com
//!   `contexto.projeto`.
//! - **Responder.** Com um pedido que pede resposta, o app grava ao fechar se conseguiu
//!   (`concluido`) ou o que impediu (`erro`).
//! - **Ir para a Qualidade.** Uma característica medida numa operação abre o UTSim Qualidade
//!   no processador dela, no último modelo gerado ou atualizado:
//!   `utsim-qualidade --utsim-abrir=<modelo.ron> --utsim-no=<recurso>`.

use std::path::{Path, PathBuf};

/// A ação de pedido que este app atende além de `abrir_modelo` e `editar_no`.
pub const EDITAR_PRODUTO: &str = "editar_produto";

/// O que a linha de comando pediu.
#[derive(Clone, Debug, Default)]
pub struct Chegada {
    /// O modelo de onde veio o pedido, quando veio de um nó.
    pub modelo: Option<PathBuf>,
    /// A pasta do projeto, achada direto ou pelo modelo.
    pub pasta: Option<PathBuf>,
    /// O nó (recurso) do simulador.
    pub no: Option<String>,
    pub pedido: Option<utsim_troca::Pedido>,
    /// O que impediu atender, para a barra de estado e para a resposta.
    pub erro: Option<String>,
}

impl Chegada {
    /// Lê os argumentos (sem o nome do programa).
    pub fn de_args<I: IntoIterator<Item = String>>(args: I) -> Chegada {
        let args: Vec<String> = args.into_iter().collect();
        let mut c = Chegada::default();
        if let Some(caminho) = utsim_troca::caminho_do_pedido(args.iter().cloned()) {
            match utsim_troca::Pedido::ler(&caminho) {
                Ok(p) => {
                    let aceita = [
                        utsim_troca::acao::ABRIR_MODELO,
                        utsim_troca::acao::EDITAR_NO,
                        EDITAR_PRODUTO,
                    ];
                    if !aceita.contains(&p.acao.as_str()) {
                        c.erro = Some(format!("ação desconhecida: {}", p.acao));
                    }
                    c.modelo = p.contexto.modelo.clone();
                    c.no = p.contexto.no.clone();
                    c.pasta = p.contexto.projeto.clone();
                    c.pedido = Some(p);
                }
                Err(e) => c.erro = Some(e.to_string()),
            }
        }
        let mut it = args.iter().peekable();
        while let Some(a) = it.next() {
            let valor = |prefixo: &str, it: &mut std::iter::Peekable<std::slice::Iter<String>>| {
                if let Some(v) = a.strip_prefix(prefixo) {
                    if let Some(v) = v.strip_prefix('=') {
                        return Some(v.to_string());
                    }
                    if v.is_empty() {
                        return it.next_if(|v| !v.starts_with("--")).cloned();
                    }
                }
                None
            };
            if let Some(v) = valor("--utsim-abrir", &mut it) {
                c.abrir_caminho(PathBuf::from(v));
            } else if let Some(v) = valor("--utsim-no", &mut it) {
                c.no = Some(v);
            } else if !a.starts_with("--") {
                c.abrir_caminho(PathBuf::from(a));
            }
        }
        c.resolver();
        c
    }

    fn abrir_caminho(&mut self, p: PathBuf) {
        let ron = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ron"));
        if ron {
            self.modelo = Some(p);
        } else if p.is_file() {
            self.pasta = p.parent().map(Path::to_path_buf);
        } else {
            self.pasta = Some(p);
        }
    }

    /// Sem pasta mas com modelo: a pasta vem do `product` do modelo.
    fn resolver(&mut self) {
        if self.pasta.is_some() {
            return;
        }
        let Some(m) = &self.modelo else { return };
        match utsim_produto_core::simulacao::projeto_do_modelo(m) {
            Ok(Some((pasta, _))) => self.pasta = Some(pasta),
            Ok(None) => {
                self.erro.get_or_insert_with(|| {
                    format!(
                        "{} não veio de um projeto de produto (gere o modelo pelo app)",
                        m.display()
                    )
                });
            }
            Err(e) => {
                self.erro.get_or_insert_with(|| e.to_string());
            }
        }
    }

    pub fn vazia(&self) -> bool {
        self.pasta.is_none()
            && self.modelo.is_none()
            && self.pedido.is_none()
            && self.erro.is_none()
    }
}

/// Grava a resposta do pedido, se ele pediu uma.
pub fn responder(
    pedido: &utsim_troca::Pedido,
    erro: Option<&str>,
    quem: &str,
) -> Option<Result<(), String>> {
    let caminho = pedido.resposta.as_ref()?;
    let estado = if erro.is_some() {
        utsim_troca::Estado::Erro
    } else {
        utsim_troca::Estado::Concluido
    };
    let mut r = utsim_troca::Resposta::nova(
        pedido,
        estado,
        utsim_troca::Origem {
            app: "produto".into(),
            versao: env!("CARGO_PKG_VERSION").into(),
            quem: quem.to_string(),
            quando: crate::config::hoje(),
        },
    );
    r.mensagem = erro.map(str::to_string);
    Some(r.gravar(caminho).map_err(|e| e.to_string()))
}

/// Onde está o UTSim Qualidade: a versão ativa do launcher, depois ao lado deste programa,
/// depois o `PATH`.
fn localizar_qualidade() -> Option<(PathBuf, Vec<String>, PathBuf)> {
    use utsim_launcher_core::install::{Layout, launch_command};
    if let Some(raiz) = Layout::default_root()
        && let Ok(c) = launch_command(&Layout::new(raiz), "qualidade")
    {
        return Some(c);
    }
    let nome = if cfg!(windows) {
        "utsim-qualidade.exe"
    } else {
        "utsim-qualidade"
    };
    let mut dirs = Vec::new();
    if let Some(d) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(Path::to_path_buf))
    {
        dirs.push(d);
    }
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    dirs.into_iter()
        .map(|d| d.join(nome))
        .find(|p| p.is_file())
        .map(|p| {
            let dir = p.parent().map(Path::to_path_buf).unwrap_or_default();
            (p, Vec::new(), dir)
        })
}

/// Os argumentos para abrir a Qualidade no nó do modelo (cada um inteiro, sem shell).
pub fn argumentos_qualidade(padrao: &[String], modelo: &Path, no: &str) -> Vec<String> {
    let mut a = padrao.to_vec();
    a.push(format!("--utsim-abrir={}", modelo.display()));
    a.push(format!("--utsim-no={no}"));
    a
}

/// Abre o UTSim Qualidade no processador `no` do modelo. Não espera.
pub fn abrir_na_qualidade(modelo: &Path, no: &str) -> Result<(), String> {
    let (exe, padrao, dir) =
        localizar_qualidade().ok_or_else(|| crate::texto::tx("int-sem_qualidade").to_string())?;
    std::process::Command::new(&exe)
        .args(argumentos_qualidade(&padrao, modelo, no))
        .current_dir(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{}: {e}", exe.display()))
}

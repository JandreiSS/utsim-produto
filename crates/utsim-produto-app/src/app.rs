//! A janela: a abertura, a barra lateral, as telas e a gravação automática.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, RichText};
use utsim_produto_core::assinaturas::{self, Selado};
use utsim_produto_core::diario::{self, Compartilhado};
use utsim_produto_core::{Ferramenta, ModeloFases, Projeto, estudo, pasta};
use utsim_ui_tema::abertura::{Abertura, Acao, Escolha, Onde, Recente, Rotulos, Simbolo};
use utsim_ui_tema::arquivos::{self, Textos, Tipo};
use utsim_ui_tema::documento::{self, Evento, Guarda, Pedido};

use crate::config::{self, Config};
use crate::ferramentas;
use crate::telas;
use crate::texto::{fx, sx, tx};
use crate::{COR_APP, ICONE, TITULO};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tela {
    Inicio,
    /// Os passos de quem monta um projeto, com o que já tem e o que falta.
    Visao,
    Requisitos,
    Rastreabilidade,
    Mudancas,
    Qfd,
    Fases,
    Estrutura,
    Variantes,
    Roteiros,
    Caracteristicas,
    /// A FMEA de projeto e de processo.
    Fmea,
    Simulacao,
    Diario,
}

/// O passo seguinte no caminho do documento aberto (o botão à direita da barra de baixo).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proximo {
    /// A próxima tela.
    Tela(Tela),
    /// O estudo chegou ao fim das telas dele: levar para um projeto.
    Levar,
    /// Nada a sugerir (o Início, a última fase do caminho).
    Nada,
}

/// A janela "Salvar": o nome do produto e onde criar a pasta do projeto.
#[derive(Clone, Debug, Default)]
pub struct NovoProjeto {
    pub nome: String,
    pub pasta: String,
}

/// A janela que pergunta o nome de um estudo novo, antes de ele abrir.
#[derive(Clone, Debug, PartialEq)]
pub struct NomeEstudo {
    pub ferramenta: Ferramenta,
    /// O estudo vem com o exemplo.
    pub exemplo: bool,
    pub nome: String,
    /// O campo do nome já recebeu o cursor (só no primeiro quadro).
    focado: bool,
}

/// O que espera a resposta de "Salvar / Não salvar / Cancelar".
#[derive(Clone, Debug, PartialEq)]
pub enum Depois {
    /// Começar um projeto em branco.
    Novo,
    /// Abrir o projeto da pasta.
    Abrir(PathBuf),
    /// Começar o estudo de uma ferramenta só, em branco ou com o exemplo, com o nome dado.
    Estudo(Ferramenta, bool, String),
    /// Abrir o estudo do arquivo.
    AbrirEstudo(PathBuf),
}

pub struct App {
    pub config: Config,
    arquivo_config: Option<PathBuf>,
    pub tela: Tela,
    /// A pasta do projeto aberto.
    pub pasta: Option<PathBuf>,
    /// O arquivo do estudo aberto (um estudo salvo não tem pasta nem diário).
    pub arquivo: Option<PathBuf>,
    pub projeto: Option<Projeto>,
    /// O projeto como está no disco (para saber se mudou).
    salvo: Option<Projeto>,
    mudou_em: Option<Instant>,
    /// Os estados gravados antes de cada mudança (Ctrl+Z) e os desfeitos (Ctrl+Y).
    desfazer: Vec<Projeto>,
    refazer: Vec<Projeto>,
    /// A próxima gravação é a de um desfazer/refazer e não mexe nas pilhas.
    sem_pilha: bool,
    pub mensagem: String,
    pub erro: bool,
    pub novo: Option<NovoProjeto>,
    /// Segura o fechar, o novo e o abrir enquanto o projeto nunca foi salvo.
    pub guarda: Guarda<Depois>,
    /// O projeto em branco de quando se começou sem pasta: diferente dele, há o que salvar.
    branco: Option<Projeto>,
    /// A janela "Levar para um projeto" de um estudo está aberta.
    pub levar: bool,
    /// A janela do nome de um estudo novo (aberta por um cartão do Início).
    pub nome_estudo: Option<NomeEstudo>,
    /// O último relatório gravado, para mostrar no explorador com um clique.
    pub ultimo_relatorio: Option<PathBuf>,
    /// O título posto na janela por último.
    titulo_janela: String,
    /// A chave "Salvamento automático": ligada, cada mudança vai para a pasta sozinha;
    /// desligada, só no Salvar. Guardada por projeto na configuração.
    pub automatico: bool,
    /// Com a chave desligada: há mudanças que ainda não foram para a pasta.
    por_gravar: bool,
    /// O salvar que a pergunta do "não salvo" esperava terminou: fechar a janela.
    fechar: bool,
    pub requisitos: telas::requisitos::Estado,
    pub fases: telas::fases::Estado,
    pub qfd: telas::qfd::Estado,
    pub estrutura: telas::estrutura::Estado,
    pub roteiros: telas::roteiros::Estado,
    pub simulacao: telas::simulacao::Estado,
    pub fmea: telas::fmea::Estado,
    /// O pedido de outro app (`--utsim-pedido`), respondido ao fechar, e o que impediu.
    pub pedido: Option<(utsim_troca::Pedido, Option<String>)>,
    /// O diário da pasta aberta (as gravações de cada pessoa).
    pub compartilhado: Option<Compartilhado>,
    /// A chave deste computador, lida do perfil na primeira gravação.
    chave: Option<utsim_diario::Chave>,
    /// As assinaturas dos portões lidas da pasta.
    pub selos: Vec<Selado>,
    /// A última leitura do que outras pessoas gravaram.
    lido_em: Option<Instant>,
    /// Os pedidos de capacidade à Qualidade esperando resposta, com a característica.
    pub aguardando: Vec<(utsim_troca::Pedido, utsim_produto_core::Id)>,
}

/// A largura dos campos da janela "Salvar".
const CAMPO_SALVAR: f32 = 320.0;
/// Quanto esperar depois da última mudança para gravar (cada gravação é um arquivo do
/// diário: esperar uma pausa evita um por tecla).
const ESPERA_GRAVAR: Duration = Duration::from_millis(1500);
/// Quantos estados o Ctrl+Z guarda.
const DESFAZER_MAX: usize = 50;
/// De quanto em quanto tempo ler o que outras pessoas gravaram.
const LER_OUTROS: Duration = Duration::from_secs(3);

/// Milissegundos desde 1970 (UTC).
fn agora_ms() -> i64 {
    utsim_pasta::trava::agora_ms() as i64
}

impl App {
    pub fn new(arquivo_config: Option<PathBuf>) -> App {
        let config = Config::ler(arquivo_config.as_deref());
        if let Some(i) = config
            .idioma
            .as_deref()
            .and_then(utsim_idiomas::Idioma::de_codigo)
        {
            utsim_idiomas::definir(i);
        }
        let mut app = App {
            config,
            arquivo_config,
            tela: Tela::Inicio,
            pasta: None,
            arquivo: None,
            projeto: None,
            salvo: None,
            mudou_em: None,
            desfazer: Vec::new(),
            refazer: Vec::new(),
            sem_pilha: false,
            mensagem: String::new(),
            erro: false,
            novo: None,
            guarda: Guarda::default(),
            branco: None,
            levar: false,
            nome_estudo: None,
            ultimo_relatorio: None,
            titulo_janela: String::new(),
            automatico: false,
            por_gravar: false,
            fechar: false,
            requisitos: Default::default(),
            fases: Default::default(),
            qfd: Default::default(),
            estrutura: Default::default(),
            roteiros: Default::default(),
            simulacao: Default::default(),
            fmea: Default::default(),
            pedido: None,
            compartilhado: None,
            chave: None,
            selos: Vec::new(),
            lido_em: None,
            aguardando: Vec::new(),
        };
        // Sem nome guardado, vale o do usuário do sistema (dá para trocar no Início).
        if app.config.autor.trim().is_empty() {
            app.config.autor = std::env::var("USERNAME")
                .or_else(|_| std::env::var("USER"))
                .unwrap_or_default();
        }
        // O app abre num projeto em branco (dá para montar e salvar depois), no Início, que
        // mostra as ferramentas.
        app.novo_em_branco();
        app.tela = Tela::Inicio;
        app
    }

    /// A ferramenta do estudo aberto (`None`: um projeto, com todas as telas).
    pub fn foco(&self) -> Option<Ferramenta> {
        self.projeto.as_ref().and_then(|p| p.ferramenta)
    }

    /// A tela onde o documento aberto começa: a visão geral do projeto, ou a primeira tela
    /// da ferramenta do estudo.
    pub fn tela_inicial(&self) -> Tela {
        self.foco()
            .and_then(|f| ferramentas::telas(f).first().copied())
            .unwrap_or(Tela::Visao)
    }

    /// Vai para a tela, se ela existe no documento aberto (um estudo só tem as da
    /// ferramenta dele).
    pub fn ir(&mut self, t: Tela) {
        if ferramentas::tem_tela(self.foco(), t) {
            self.tela = t;
        }
    }

    /// O documento está salvo em algum lugar: a pasta do projeto ou o arquivo do estudo.
    pub fn tem_lugar(&self) -> bool {
        self.pasta.is_some() || self.arquivo.is_some()
    }

    /// Onde gravar o que sai do documento (relatórios, o modelo): a pasta do projeto, ou a
    /// pasta onde está o arquivo do estudo.
    pub fn pasta_de_saida(&self) -> Option<PathBuf> {
        self.pasta.clone().or_else(|| {
            self.arquivo
                .as_ref()
                .and_then(|a| a.parent().map(Path::to_path_buf))
        })
    }

    /// Abre a janela que pergunta o nome de um estudo novo. Em branco, o campo vem vazio;
    /// com o exemplo, já vem com o nome dele.
    pub fn perguntar_nome_do_estudo(&mut self, f: Ferramenta, exemplo: bool) {
        self.nome_estudo = Some(NomeEstudo {
            ferramenta: f,
            exemplo,
            nome: if exemplo {
                tx("ex-bicicleta").to_string()
            } else {
                String::new()
            },
            focado: false,
        });
    }

    /// A pessoa confirmou o nome: começa o estudo (com trabalho não salvo aberto, pergunta
    /// antes, como em qualquer troca de documento).
    pub fn confirmar_nome_do_estudo(&mut self) {
        if let Some(n) = self.nome_estudo.take() {
            self.pedir(Depois::Estudo(
                n.ferramenta,
                n.exemplo,
                n.nome.trim().to_string(),
            ));
        }
    }

    /// Começa o estudo de uma ferramenta só, sem arquivo e ainda sem nome.
    pub fn novo_estudo(&mut self, f: Ferramenta, exemplo: bool) {
        self.novo_estudo_com_nome(f, exemplo, "");
    }

    /// Começa o estudo de uma ferramenta só, sem arquivo (o que estava aberto sai da tela).
    /// Com `exemplo`, já vem preenchido com a parte da bicicleta que é dela. O nome dado
    /// vale por cima do nome do exemplo; vazio, o estudo fica sem nome até o Salvar.
    pub fn novo_estudo_com_nome(&mut self, f: Ferramenta, exemplo: bool, nome: &str) {
        self.novo_em_branco();
        let mut p = Projeto::estudo(f, fases_padrao());
        if exemplo {
            crate::exemplo::da_ferramenta(&mut p);
        }
        if !nome.trim().is_empty() {
            p.nome = nome.trim().to_string();
        }
        // O exemplo recém-aberto não é trabalho por salvar: só o que a pessoa mudar nele.
        self.branco = Some(p.clone());
        self.salvo = Some(p.clone());
        self.projeto = Some(p);
        self.tela = self.tela_inicial();
    }

    /// Começa um projeto em branco, sem pasta (o que estava aberto sai da tela).
    pub fn novo_em_branco(&mut self) {
        self.gravar_se_mudou();
        let p = Projeto::novo("", fases_padrao());
        self.branco = Some(p.clone());
        self.salvo = Some(p.clone());
        self.projeto = Some(p);
        self.pasta = None;
        self.arquivo = None;
        self.compartilhado = None;
        self.automatico = false;
        self.por_gravar = false;
        self.selos.clear();
        self.aguardando.clear();
        self.desfazer.clear();
        self.refazer.clear();
        self.requisitos = Default::default();
        self.estrutura = Default::default();
        self.roteiros = Default::default();
        self.fases = Default::default();
        self.qfd = Default::default();
        self.simulacao = Default::default();
        self.fmea = Default::default();
        self.tela = Tela::Visao;
        self.mensagem.clear();
    }

    /// O projeto nunca foi salvo e já tem alguma coisa: fechar agora perderia o trabalho.
    pub fn nao_salvo(&self) -> bool {
        if self.tem_lugar() {
            // Com pasta ou arquivo, só fica algo por salvar com o salvamento automático
            // desligado.
            self.por_gravar || (!self.automatico && self.projeto != self.salvo)
        } else {
            self.projeto.is_some() && self.projeto != self.branco
        }
    }

    /// Liga ou desliga o salvamento automático. Num projeto nunca salvo, ligar abre o Salvar
    /// (para pedir nome e pasta). A escolha fica guardada para este projeto.
    pub fn definir_automatico(&mut self, ligado: bool) {
        let Some(lugar) = self.pasta.clone().or_else(|| self.arquivo.clone()) else {
            if ligado {
                self.salvar();
            }
            return;
        };
        self.automatico = ligado;
        let chave = lugar.display().to_string();
        self.config.sem_automatico.retain(|p| *p != chave);
        if !ligado {
            self.config.sem_automatico.push(chave);
        }
        self.config.gravar(self.arquivo_config.as_deref());
        if ligado {
            // O que ficou esperando vai para a pasta agora.
            self.passo(true);
        }
    }

    /// Salvar (Ctrl+S): com pasta, grava agora; sem pasta, pergunta o nome e onde salvar.
    pub fn salvar(&mut self) {
        if self.tem_lugar() {
            self.passo(true);
            if self.salvo == self.projeto && !self.por_gravar {
                self.avisar(tx("app-gravado_agora"));
                // Quem esperava o salvar (fechar, novo, abrir) segue agora.
                match self.guarda.salvou() {
                    Some(Pedido::Fechar) => self.fechar = true,
                    Some(p) => self.fazer(p),
                    None => {}
                }
            } else {
                self.guarda.cancelar();
            }
        } else {
            self.salvar_como();
        }
    }

    /// Salvar como (Ctrl+Shift+S): abre a janela do nome e da pasta.
    pub fn salvar_como(&mut self) {
        let pasta = self
            .pasta
            .as_ref()
            .or(self.arquivo.as_ref())
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .or_else(arquivos::documentos)
            .map(|d| d.display().to_string())
            .unwrap_or_default();
        let mut nome = self
            .projeto
            .as_ref()
            .map_or(String::new(), |p| p.nome.clone());
        // Um estudo ainda sem nome sugere o da ferramenta.
        if nome.trim().is_empty()
            && let Some(f) = self.foco()
        {
            nome = ferramentas::nome(f).to_string();
        }
        self.novo = Some(NovoProjeto { nome, pasta });
    }

    /// Salva o projeto de agora numa pasta nova (`destino`), com o nome dado, e passa a
    /// trabalhar nela. Vindo de outra pasta ("Salvar como"), as assinaturas, os relatórios e
    /// as revisões vão junto; o diário recomeça do estado de agora.
    pub fn salvar_em(&mut self, destino: &Path, nome: &str) -> bool {
        self.passo(false);
        let Some(mut proj) = self.projeto.clone() else {
            return false;
        };
        proj.nome = nome.trim().to_string();
        if let Err(e) = Compartilhado::criar(destino, &proj) {
            self.falhar(fx(
                "app-nao_salvou",
                &[
                    ("pasta", sx(destino.display().to_string())),
                    ("erro", sx(e.to_string())),
                ],
            ));
            return false;
        }
        if let Some(antiga) = self.pasta.clone() {
            for sub in [
                assinaturas::ASSINATURAS,
                pasta::REVISOES,
                crate::relatorio::RELATORIOS,
            ] {
                copiar_pasta(&antiga.join(sub), &destino.join(sub));
            }
        }
        let (tela, desfazer, refazer) = (
            self.tela,
            std::mem::take(&mut self.desfazer),
            std::mem::take(&mut self.refazer),
        );
        // O que está na tela já foi para a pasta nova: a antiga (ou o rascunho) fica para trás.
        self.salvo = self.projeto.clone();
        self.por_gravar = false;
        if !self.abrir(destino) {
            return false;
        }
        self.tela = tela;
        self.desfazer = desfazer;
        self.refazer = refazer;
        self.avisar(fx(
            "app-salvo_em",
            &[("pasta", sx(destino.display().to_string()))],
        ));
        true
    }

    /// Salva o estudo de agora num arquivo novo (`<nome>.estudo.json`) e passa a trabalhar
    /// nele. Um arquivo que já existe não é passado por cima.
    pub fn salvar_estudo_em(&mut self, arquivo: &Path, nome: &str) -> bool {
        self.passo(false);
        let Some(mut proj) = self.projeto.clone() else {
            return false;
        };
        proj.nome = nome.trim().to_string();
        if let Err(e) = estudo::criar(arquivo, &proj) {
            self.falhar(fx(
                "app-nao_salvou",
                &[
                    ("pasta", sx(arquivo.display().to_string())),
                    ("erro", sx(e.to_string())),
                ],
            ));
            return false;
        }
        self.salvo = Some(proj.clone());
        self.projeto = Some(proj);
        self.arquivo = Some(arquivo.to_path_buf());
        self.pasta = None;
        self.compartilhado = None;
        self.por_gravar = false;
        self.automatico = !self
            .config
            .sem_automatico
            .contains(&arquivo.display().to_string());
        self.lembrar(arquivo);
        self.avisar(fx(
            "app-salvo_em_arquivo",
            &[("arquivo", sx(arquivo.display().to_string()))],
        ));
        true
    }

    /// Abre o estudo de um arquivo. O `produto.json` de dentro da pasta de um projeto abre o
    /// projeto.
    pub fn abrir_estudo(&mut self, a: &Path) -> bool {
        if a.file_name().is_some_and(|n| n == pasta::ARQUIVO)
            && let Some(dir) = a.parent()
            && diario::tem_diario(dir)
        {
            return self.abrir(dir);
        }
        match estudo::abrir(a) {
            Ok(proj) => {
                self.gravar_se_mudou();
                self.novo_em_branco();
                self.branco = None;
                self.salvo = Some(proj.clone());
                self.projeto = Some(proj);
                self.arquivo = Some(a.to_path_buf());
                self.automatico = !self
                    .config
                    .sem_automatico
                    .contains(&a.display().to_string());
                self.lembrar(a);
                self.tela = self.tela_inicial();
                true
            }
            Err(e) => {
                self.falhar(fx(
                    "app-nao_abriu",
                    &[
                        ("pasta", sx(a.display().to_string())),
                        ("erro", sx(e.to_string())),
                    ],
                ));
                false
            }
        }
    }

    /// Faz do estudo aberto um projeto inteiro (todas as ferramentas, com as fases padrão
    /// se ele não tinha fases) e abre o Salvar, que agora pede a pasta do projeto. O arquivo
    /// do estudo fica onde estava.
    pub fn virar_projeto(&mut self) -> bool {
        self.gravar_se_mudou();
        let Some(p) = self.projeto.as_mut().filter(|p| p.ferramenta.is_some()) else {
            return false;
        };
        p.virar_projeto(fases_padrao());
        self.arquivo = None;
        self.branco = None;
        self.salvo = self.projeto.clone();
        self.por_gravar = false;
        self.automatico = false;
        // Voltar a ser estudo pelo Ctrl+Z deixaria um projeto pela metade.
        self.desfazer.clear();
        self.refazer.clear();
        self.tela = Tela::Visao;
        self.avisar(tx("lev-virou"));
        self.salvar_como();
        true
    }

    /// Leva o estudo aberto para o projeto da pasta: abre o projeto e junta nele tudo o que
    /// o estudo tem, sem tirar nada do que já estava lá. O arquivo do estudo fica como está.
    pub fn levar_para(&mut self, pasta: &Path) -> bool {
        let Some(estudo) = self.projeto.clone().filter(|p| p.ferramenta.is_some()) else {
            return false;
        };
        if !self.abrir(pasta) {
            return false;
        }
        let Some(p) = self.projeto.as_mut() else {
            return false;
        };
        let feito = p.juntar(&estudo);
        let nome = p.nome.clone();
        // Abre na ferramenta de onde o estudo veio, para ver o que entrou.
        if let Some(t) = estudo
            .ferramenta
            .and_then(|f| ferramentas::telas(f).first().copied())
        {
            self.tela = t;
        }
        self.avisar(fx(
            "lev-juntado",
            &[
                ("projeto", sx(nome)),
                ("resumo", sx(resumo_juntado(&feito))),
            ],
        ));
        true
    }

    /// Traz para o projeto aberto o estudo de um arquivo.
    pub fn trazer_estudo(&mut self, arquivo: &Path) -> bool {
        let estudo = match estudo::abrir(arquivo) {
            Ok(e) => e,
            Err(e) => {
                self.falhar(fx(
                    "app-nao_abriu",
                    &[
                        ("pasta", sx(arquivo.display().to_string())),
                        ("erro", sx(e.to_string())),
                    ],
                ));
                return false;
            }
        };
        self.gravar_se_mudou();
        let Some(p) = self.projeto.as_mut() else {
            return false;
        };
        let feito = p.juntar(&estudo);
        if feito.total() == 0 && feito.fases != utsim_produto_core::juntar::FasesJuntadas::Mantidas
        {
            self.avisar(tx("lev-vazio"));
            return true;
        }
        self.avisar(fx("lev-trazido", &[("resumo", sx(resumo_juntado(&feito)))]));
        true
    }

    /// Salva em `destino` (a janela "Salvar") e faz o que esperava o salvar: novo ou abrir.
    /// Devolve se o que esperava era fechar a janela. Não salvou, nada segue.
    pub fn salvar_e_seguir(&mut self, destino: &Path, nome: &str) -> bool {
        let salvou = if self.foco().is_some() {
            self.salvar_estudo_em(destino, nome)
        } else {
            self.salvar_em(destino, nome)
        };
        if !salvou {
            self.guarda.cancelar();
            return false;
        }
        match self.guarda.salvou() {
            Some(Pedido::Fechar) => true,
            Some(p) => {
                self.fazer(p);
                false
            }
            None => false,
        }
    }

    /// A resposta à pergunta "Salvar / Não salvar / Cancelar".
    pub fn responder_nao_salvo(&mut self, r: documento::Resposta) {
        match self.guarda.responder(r) {
            Some(Evento::Salvar) => self.salvar(),
            Some(Evento::Seguir(p)) => self.fazer(p),
            None => {}
        }
    }

    /// Faz o que esperava a resposta do "não salvo".
    fn fazer(&mut self, p: Pedido<Depois>) {
        match p {
            Pedido::Fechar => {}
            Pedido::Acao(Depois::Novo) => {
                // O que não foi salvo foi descartado (ou já está na pasta).
                self.por_gravar = false;
                self.salvo = self.projeto.clone();
                self.novo_em_branco();
            }
            Pedido::Acao(Depois::Abrir(pasta)) => {
                self.por_gravar = false;
                self.salvo = self.projeto.clone();
                self.abrir(&pasta);
            }
            Pedido::Acao(Depois::Estudo(f, exemplo, nome)) => {
                self.por_gravar = false;
                self.salvo = self.projeto.clone();
                self.novo_estudo_com_nome(f, exemplo, &nome);
            }
            Pedido::Acao(Depois::AbrirEstudo(arquivo)) => {
                self.por_gravar = false;
                self.salvo = self.projeto.clone();
                self.abrir_estudo(&arquivo);
            }
        }
    }

    /// Pede uma ação que tira o projeto de agora da tela: com trabalho não salvo, pergunta.
    pub fn pedir(&mut self, acao: Depois) {
        if let Some(a) = self.guarda.pedir(self.nao_salvo(), acao) {
            self.fazer(Pedido::Acao(a));
        }
    }

    /// A pasta dos pedidos e respostas trocados com os outros apps (no perfil, nunca na
    /// pasta do projeto).
    pub fn pasta_troca(&self) -> PathBuf {
        self.arquivo_config
            .as_ref()
            .and_then(|c| c.parent().map(|d| d.join("troca")))
            .unwrap_or_else(|| std::env::temp_dir().join("utsim-produto-troca"))
    }

    /// Pede à Qualidade o estudo de capacidade da característica no nó (abre o app).
    pub fn pedir_capacidade(&mut self, id: utsim_produto_core::Id, no: &str) {
        let (Some(pasta), Some(proj)) = (self.pasta.clone(), self.projeto.as_ref()) else {
            return;
        };
        let (Some(c), Some(m)) = (
            proj.caracteristicas.iter().find(|c| c.id == id),
            proj.modelo.as_deref(),
        ) else {
            return;
        };
        let mut ped = crate::integracao::pedido_capacidade(Path::new(m), no, c, &pasta);
        let troca = self.pasta_troca();
        match crate::integracao::pedir_a_qualidade(&mut ped, &troca) {
            Ok(()) => {
                self.aguardando.push((ped, id));
                self.avisar(fx("int-qualidade_aberta", &[("no", sx(no.to_string()))]));
            }
            Err(e) => {
                let _ = std::fs::remove_file(troca.join(ped.nome_arquivo()));
                self.falhar(e);
            }
        }
    }

    /// Lê as respostas da Qualidade que chegaram e guarda cada estudo na característica.
    pub fn colher_respostas(&mut self) {
        let mut prontos = Vec::new();
        for (k, (ped, _)) in self.aguardando.iter().enumerate() {
            match utsim_troca::Resposta::ler(ped) {
                Ok(None) => {}
                Ok(Some(r)) => prontos.push((k, Ok(r))),
                Err(e) => prontos.push((k, Err(e.to_string()))),
            }
        }
        let troca = self.pasta_troca();
        for (k, r) in prontos.into_iter().rev() {
            let (ped, id) = self.aguardando.remove(k);
            let nome = ped.entrada.colunas.first().cloned().unwrap_or_default();
            let quem = sx(nome.clone());
            match r {
                Ok(r) if r.estado == utsim_troca::Estado::Concluido => {
                    // A data do estudo é a da resposta (`AAAA-MM-DD...`).
                    let data: String = r.origem.quando.chars().take(10).collect();
                    let data = if data.len() == 10 { data } else { hoje() };
                    let dados = r.resultado.map(|x| x.dados).unwrap_or_default();
                    let estudos = utsim_produto_core::roteiros::estudos_da_resposta(&dados, &data);
                    // A lista direta traz todas as características do modelo: cada uma
                    // vai para a de mesmo nome.
                    if dados.get("caracteristicas").is_some() {
                        let feitas = self.projeto.as_mut().map_or_else(Vec::new, |p| {
                            utsim_produto_core::roteiros::guardar_por_nome(p, &estudos)
                        });
                        let minha = feitas.iter().find(|(n, _)| *n == nome).or(feitas.first());
                        match minha {
                            Some((n, cpk)) => {
                                let cpk = cpk.map_or("—".to_string(), |x| {
                                    utsim_idiomas::marca_decimal(&format!("{x:.2}"))
                                });
                                let mut m = fx(
                                    "car-cpk_chegou",
                                    &[("nome", sx(n.clone())), ("cpk", sx(cpk))],
                                );
                                if feitas.len() > 1 {
                                    m.push(' ');
                                    m.push_str(&fx(
                                        "car-cpk_outras",
                                        &[("n", ((feitas.len() - 1) as i64).into())],
                                    ));
                                }
                                self.avisar(m);
                            }
                            None => self.avisar(fx("car-cpk_sem_estudo", &[("nome", quem)])),
                        }
                    } else {
                        match utsim_produto_core::roteiros::estudo_da_caracteristica(
                            &estudos, &nome,
                        ) {
                            Some(mut e) => {
                                e.no = ped.contexto.no.clone();
                                let cpk = e.cpk.map_or("—".to_string(), |x| {
                                    utsim_idiomas::marca_decimal(&format!("{x:.2}"))
                                });
                                let c = self.projeto.as_mut().and_then(|p| {
                                    let por_id = p.caracteristicas.iter().position(|c| c.id == id);
                                    let pos = por_id.or_else(|| {
                                        p.caracteristicas.iter().position(|c| c.nome == nome)
                                    })?;
                                    p.caracteristicas.get_mut(pos)
                                });
                                if let Some(c) = c {
                                    c.capacidade.push(e);
                                    self.avisar(fx(
                                        "car-cpk_chegou",
                                        &[("nome", quem), ("cpk", sx(cpk))],
                                    ));
                                }
                            }
                            None => self.avisar(fx("car-cpk_sem_estudo", &[("nome", quem)])),
                        }
                    }
                }
                Ok(r) => self.falhar(fx(
                    "car-cpk_erro",
                    &[("nome", quem), ("erro", sx(r.mensagem.unwrap_or_default()))],
                )),
                Err(e) => self.falhar(fx("car-cpk_erro", &[("nome", quem), ("erro", sx(e))])),
            }
            // Os arquivos da troca são deste app: já foram lidos.
            let _ = std::fs::remove_file(troca.join(ped.nome_arquivo()));
            if let Some(r) = &ped.resposta {
                let _ = std::fs::remove_file(r);
            }
        }
    }

    /// O arquivo da chave de assinatura, ao lado da configuração (nunca na pasta do projeto).
    fn arquivo_chave(&self) -> Option<PathBuf> {
        self.arquivo_config
            .as_ref()
            .and_then(|c| c.parent().map(|d| d.join("produto_chave_assinatura.txt")))
    }

    /// Lê (ou cria) a chave deste computador.
    fn garantir_chave(&mut self) -> Result<(), String> {
        if self.chave.is_some() {
            return Ok(());
        }
        let chave = match self.arquivo_chave() {
            Some(a) => diario::chave_do_perfil(&a).map_err(|e| e.to_string())?,
            None => utsim_diario::Chave::gerar().map_err(|e| e.to_string())?,
        };
        self.chave = Some(chave);
        Ok(())
    }

    /// A chave pública deste computador.
    pub fn minha_chave(&mut self) -> Option<String> {
        self.garantir_chave().ok()?;
        self.chave.as_ref().map(utsim_diario::Chave::publica)
    }

    pub fn avisar(&mut self, m: impl Into<String>) {
        self.mensagem = m.into();
        self.erro = false;
        self.ultimo_relatorio = None;
    }

    pub fn falhar(&mut self, m: impl std::fmt::Display) {
        self.mensagem = m.to_string();
        self.erro = true;
        self.ultimo_relatorio = None;
    }

    fn lembrar(&mut self, p: &Path) {
        utsim_ui_tema::abertura::lembrar(&mut self.config.recentes, p);
        self.config.gravar(self.arquivo_config.as_deref());
    }

    /// Abre o projeto da pasta.
    pub fn abrir(&mut self, p: &Path) -> bool {
        match Compartilhado::abrir(p) {
            Ok((c, proj)) => {
                self.gravar_se_mudou();
                self.compartilhado = Some(c);
                self.selos = assinaturas::ler(p);
                // Os pedidos à Qualidade feitos antes de fechar o app continuam esperando.
                self.aguardando = crate::integracao::pedidos_pendentes(&self.pasta_troca(), p)
                    .into_iter()
                    .filter_map(|(_, ped)| {
                        let nome = ped.entrada.colunas.first()?;
                        let id = proj.caracteristicas.iter().find(|c| &c.nome == nome)?.id;
                        Some((ped, id))
                    })
                    .collect();
                self.lido_em = Some(Instant::now());
                self.salvo = Some(proj.clone());
                self.projeto = Some(proj);
                self.desfazer.clear();
                self.refazer.clear();
                self.pasta = Some(p.to_path_buf());
                self.arquivo = None;
                self.branco = None;
                self.por_gravar = false;
                self.automatico = !self
                    .config
                    .sem_automatico
                    .contains(&p.display().to_string());
                self.lembrar(p);
                self.tela = Tela::Visao;
                self.mensagem.clear();
                true
            }
            Err(e) => {
                self.falhar(fx(
                    "app-nao_abriu",
                    &[
                        ("pasta", sx(p.display().to_string())),
                        ("erro", sx(e.to_string())),
                    ],
                ));
                false
            }
        }
    }

    /// Atende a linha de comando ([`crate::integracao::Chegada`]): abre o projeto e, vindo
    /// de um nó do simulador, mostra o roteiro do item que passa por ele.
    pub fn atender(&mut self, c: &crate::integracao::Chegada) {
        let mut erro = c.erro.clone();
        if let Some(p) = &c.pasta {
            if self.abrir(p) {
                if let Some(no) = &c.no {
                    let item = self.projeto.as_ref().and_then(|p| p.item_do_recurso(no));
                    match item {
                        Some(i) => {
                            self.roteiros.item = Some(i);
                            self.tela = Tela::Roteiros;
                            self.avisar(fx("int-no_aberto", &[("no", sx(no.clone()))]));
                        }
                        None => {
                            let m = fx("int-no_sem_roteiro", &[("no", sx(no.clone()))]);
                            self.falhar(&m);
                            erro.get_or_insert(m);
                        }
                    }
                }
            } else {
                erro.get_or_insert_with(|| self.mensagem.clone());
            }
        }
        if let Some(e) = &c.erro {
            self.falhar(e);
        }
        if let Some(p) = &c.pedido {
            self.pedido = Some((p.clone(), erro));
        }
    }

    /// Responde o pedido de outro app (ao fechar).
    pub fn responder(&mut self) -> Option<Result<(), String>> {
        let (p, erro) = self.pedido.take()?;
        crate::integracao::responder(&p, erro.as_deref(), &self.config.autor)
    }

    /// Cria um projeto na pasta (com as fases padrão na língua de agora).
    pub fn criar(&mut self, p: &Path, nome: &str) -> bool {
        self.criar_com(p, nome, fases_padrao())
    }

    /// Cria um projeto na pasta com o modelo de fases dado.
    pub fn criar_com(&mut self, p: &Path, nome: &str, fases: ModeloFases) -> bool {
        let proj = Projeto::novo(nome, fases);
        match Compartilhado::criar(p, &proj) {
            Ok(_) => self.abrir(p),
            Err(e) => {
                self.falhar(e);
                false
            }
        }
    }

    /// Guarda o estado de antes de uma mudança para o Ctrl+Z.
    fn empilhar(&mut self, antes: Option<Projeto>) {
        if !std::mem::take(&mut self.sem_pilha)
            && let Some(a) = antes
        {
            self.desfazer.push(a);
            if self.desfazer.len() > DESFAZER_MAX {
                self.desfazer.remove(0);
            }
            self.refazer.clear();
        }
    }

    /// Fecha o passo de agora (o que mudou desde o último) e, com o salvamento automático
    /// ligado, grava na pasta. Sem pasta ou com a chave desligada, nada vai para o disco.
    pub fn gravar_se_mudou(&mut self) {
        self.passo(self.automatico);
    }

    /// Fecha o passo do desfazer; com `disco`, grava na pasta o que estiver esperando.
    fn passo(&mut self, disco: bool) {
        if self.projeto.is_none() {
            return;
        }
        let mudou = self.salvo != self.projeto;
        let tem_lugar = self.compartilhado.is_some() || self.arquivo.is_some();
        if !tem_lugar || !disco {
            if mudou {
                let antes = std::mem::replace(&mut self.salvo, self.projeto.clone());
                self.empilhar(antes);
                self.por_gravar |= tem_lugar;
            }
            self.mudou_em = None;
            return;
        }
        if !mudou && !self.por_gravar {
            self.mudou_em = None;
            return;
        }
        // Um estudo é um arquivo só: grava por cima, sem diário.
        if let (Some(a), Some(proj)) = (self.arquivo.clone(), self.projeto.clone()) {
            match estudo::gravar(&a, &proj) {
                Ok(()) => {
                    self.por_gravar = false;
                    self.mudou_em = None;
                    if mudou {
                        let antes = self.salvo.replace(proj);
                        self.empilhar(antes);
                    }
                }
                Err(e) => self.falhar(e),
            }
            return;
        }
        if let Err(e) = self.garantir_chave() {
            self.falhar(e);
            return;
        }
        let (Some(c), Some(chave), Some(proj)) = (
            self.compartilhado.as_mut(),
            self.chave.as_ref(),
            self.projeto.as_ref(),
        ) else {
            return;
        };
        match c.gravar(chave, &self.config.autor, proj, agora_ms()) {
            Ok(_) => {
                self.por_gravar = false;
                self.mudou_em = None;
                if mudou {
                    let antes = self.salvo.replace(proj.clone());
                    self.empilhar(antes);
                }
            }
            Err(e) => self.falhar(e),
        }
    }

    /// Lê o que outras pessoas gravaram (de [`LER_OUTROS`] em [`LER_OUTROS`]). Com algo novo,
    /// o projeto aberto passa a ser o refeito, e os códigos repetidos ganham número novo.
    pub fn ler_outros(&mut self, ctx: Option<&egui::Context>) {
        let Some(pasta) = self.pasta.clone() else {
            return;
        };
        if let (Some(t), Some(ctx)) = (self.lido_em, ctx)
            && t.elapsed() < LER_OUTROS
        {
            ctx.request_repaint_after(LER_OUTROS - t.elapsed());
            return;
        }
        self.colher_respostas();
        // Com uma mudança ainda não gravada, espera a gravação (que vem logo, ou no Salvar).
        if self.projeto != self.salvo || self.por_gravar {
            return;
        }
        self.lido_em = Some(Instant::now());
        self.selos = assinaturas::ler(&pasta);
        let Some(c) = self.compartilhado.as_mut() else {
            return;
        };
        match c.atualizar() {
            Ok(Some(novo)) => {
                let mut atual = novo.clone();
                atual.renumerar_repetidos();
                self.salvo = Some(novo);
                self.projeto = Some(atual);
                // O que outra pessoa gravou não se desfaz daqui.
                self.desfazer.clear();
                self.refazer.clear();
                self.avisar(tx("dia-chegou"));
            }
            Ok(None) => {}
            Err(e) => self.falhar(e),
        }
        if let Some(ctx) = ctx {
            ctx.request_repaint_after(LER_OUTROS);
        }
    }

    /// Sela uma aprovação ou decisão de portão com a chave deste computador.
    pub fn assinar(&mut self, a: &assinaturas::Aprovacao) {
        // Sem pasta (projeto ainda não salvo, ou um estudo) não há onde guardar o selo.
        let Some(pasta) = self.pasta.clone() else {
            return;
        };
        if let Err(e) = self.garantir_chave() {
            self.falhar(e);
            return;
        }
        let Some(chave) = self.chave.as_ref() else {
            return;
        };
        match assinaturas::assinar(&pasta, chave, a, agora_ms()) {
            Ok(_) => {
                self.selos = assinaturas::ler(&pasta);
                self.avisar(tx("fas-assinada_ok"));
            }
            Err(e) => self.falhar(e),
        }
    }

    /// Grava o relatório (HTML e PDF) do portão da fase `i` na pasta do projeto.
    pub fn relatorio_portao(&mut self, i: usize) -> Option<PathBuf> {
        if !self.tem_lugar() {
            self.falhar(utsim_ui_tema::texto::tx("documento-salve_primeiro"));
            return None;
        }
        let (Some(pasta), Some(p)) = (self.pasta_de_saida(), self.projeto.as_ref()) else {
            return None;
        };
        let ms = agora_ms();
        let emitido = config::data_hora_utc(ms);
        let doc = crate::relatorio::portao(p, i, &self.selos, &self.config.autor, &hoje())?;
        let momento = momento_do_arquivo(ms, &emitido);
        match crate::relatorio::gravar(&pasta, i, &doc, &emitido, &momento) {
            Ok(h) => {
                self.avisar(fx(
                    "rel-gravado",
                    &[("arquivo", sx(h.display().to_string()))],
                ));
                self.ultimo_relatorio = Some(h.clone());
                Some(h)
            }
            Err(e) => {
                self.falhar(e);
                None
            }
        }
    }

    /// Grava o relatório (HTML e PDF) da ferramenta da tela aberta, na pasta `relatorios` ao
    /// lado do projeto ou do estudo.
    pub fn relatorio_da_tela(&mut self) -> Option<PathBuf> {
        let f = crate::relatorio_ferramenta::da_tela(self.tela)?;
        if !self.tem_lugar() {
            self.falhar(tx("app-relatorio_salve"));
            return None;
        }
        let (Some(pasta), Some(p)) = (self.pasta_de_saida(), self.projeto.as_ref()) else {
            return None;
        };
        let ms = agora_ms();
        let emitido = config::data_hora_utc(ms);
        let doc = crate::relatorio_ferramenta::documento(p, f, &self.config.autor, &hoje());
        let momento = momento_do_arquivo(ms, &emitido);
        match crate::relatorio_ferramenta::gravar(&pasta, f, &doc, &emitido, &momento) {
            Ok(h) => {
                self.avisar(fx(
                    "rel-gravado",
                    &[("arquivo", sx(h.display().to_string()))],
                ));
                self.ultimo_relatorio = Some(h.clone());
                Some(h)
            }
            Err(e) => {
                self.falhar(e);
                None
            }
        }
    }

    /// Volta o projeto ao estado gravado antes da última mudança (Ctrl+Z). A volta também é
    /// gravada, como qualquer mudança, e pode ser refeita (Ctrl+Y).
    pub fn desfazer(&mut self) -> bool {
        self.gravar_se_mudou();
        let Some(antes) = self.desfazer.pop() else {
            return false;
        };
        if let Some(agora) = self.projeto.replace(antes) {
            self.refazer.push(agora);
        }
        self.depois_de_voltar("app-desfeito");
        true
    }

    /// Refaz o que o último Ctrl+Z desfez.
    pub fn refazer(&mut self) -> bool {
        self.gravar_se_mudou();
        let Some(depois) = self.refazer.pop() else {
            return false;
        };
        if let Some(agora) = self.projeto.replace(depois) {
            self.desfazer.push(agora);
        }
        self.depois_de_voltar("app-refeito");
        true
    }

    fn depois_de_voltar(&mut self, aviso: &'static str) {
        self.sem_pilha = true;
        self.gravar_se_mudou();
        self.sem_pilha = false;
        // As seleções podem apontar para o que sumiu.
        self.requisitos.sel = None;
        self.estrutura.sel = None;
        self.avisar(tx(aviso));
    }

    fn gravar_automatico(&mut self, ctx: &egui::Context) {
        let mudou = match (&self.projeto, &self.salvo) {
            (Some(a), Some(b)) => a != b,
            _ => false,
        };
        if !mudou {
            self.mudou_em = None;
            return;
        }
        let quando = *self.mudou_em.get_or_insert_with(Instant::now);
        if quando.elapsed() >= ESPERA_GRAVAR {
            self.gravar_se_mudou();
        } else {
            ctx.request_repaint_after(ESPERA_GRAVAR);
        }
    }

    /// Grava uma revisão que nunca muda (e o estado atual).
    pub fn gravar_revisao(&mut self) {
        if self.pasta.is_none() {
            self.falhar(if self.foco().is_some() {
                tx("app-so_no_projeto")
            } else {
                utsim_ui_tema::texto::tx("documento-salve_primeiro")
            });
            return;
        }
        let (Some(p), Some(proj)) = (self.pasta.clone(), self.projeto.as_mut()) else {
            return;
        };
        match pasta::escrever_revisao(&p, proj) {
            Ok(n) => {
                self.passo(true);
                self.avisar(fx("app-revisao_gravada", &[("n", (n as i64).into())]));
            }
            Err(e) => self.falhar(e),
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        self.atalhos(ui.ctx());
        if self.projeto.is_some() {
            let situacao = if !self.tem_lugar() || self.nao_salvo() {
                documento::Situacao::NaoSalvo
            } else {
                documento::Situacao::Salvo
            };
            let ligado = self.tem_lugar() && self.automatico;
            let mut clique = None;
            egui::Panel::top("documento").show(ui, |ui| {
                ui.add_space(2.0);
                clique = documento::barra(ui, ligado, situacao);
                ui.add_space(2.0);
            });
            match clique {
                Some(documento::Clique::Salvar) => self.salvar(),
                Some(documento::Clique::SalvarComo) => self.salvar_como(),
                Some(documento::Clique::Automatico(l)) => self.definir_automatico(l),
                None => {}
            }
        }
        egui::Panel::left("navegacao")
            .default_size(utsim_ui_tema::navegacao::LARGURA)
            .resizable(false)
            .show(ui, |ui| self.barra_lateral(ui));
        egui::Panel::bottom("estado").show(ui, |ui| self.barra_estado(ui));
        egui::CentralPanel::default().show(ui, |ui| {
            if self.tela == Tela::Inicio || self.projeto.is_none() {
                self.abertura(ui);
                return;
            }
            let autor = self.config.autor.clone();
            let minha = self.minha_chave();
            let saida = self.pasta_de_saida();
            self.fases.selos = self.selos.clone();
            self.fases.com_pasta = self.pasta.is_some();
            self.roteiros.aguardando = self.aguardando.iter().map(|(_, id)| *id).collect();
            let Some(proj) = self.projeto.as_mut() else {
                return;
            };
            let mut msg: Option<Result<String, String>> = None;
            let mut ir = None;
            let mut salvar = false;
            let mut trazer = false;
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .id_salt(("tela", self.tela as u8))
                .show(ui, |ui| match self.tela {
                    Tela::Inicio => {}
                    Tela::Visao => match telas::visao::ui(ui, proj) {
                        Some(telas::visao::Pedido::Ir(t)) => ir = Some(t),
                        Some(telas::visao::Pedido::TrazerEstudo) => trazer = true,
                        None => {}
                    },
                    Tela::Requisitos => msg = self.requisitos.requisitos(ui, proj, &autor),
                    Tela::Rastreabilidade => {
                        telas::requisitos::rastreabilidade(ui, proj, &mut self.requisitos)
                    }
                    Tela::Mudancas => msg = self.requisitos.mudancas(ui, proj, &autor),
                    Tela::Qfd => msg = self.qfd.ui(ui, proj),
                    Tela::Fases => msg = self.fases.ui(ui, proj, &autor),
                    Tela::Estrutura => msg = self.estrutura.estrutura(ui, proj),
                    Tela::Variantes => self.estrutura.variantes(ui, proj),
                    Tela::Roteiros => self.roteiros.roteiros(ui, proj),
                    Tela::Caracteristicas => msg = self.roteiros.caracteristicas(ui, proj),
                    Tela::Fmea => msg = self.fmea.ui(ui, proj),
                    Tela::Simulacao => {
                        msg = self
                            .simulacao
                            .ui(ui, proj, self.pasta.as_deref(), saida.as_deref())
                    }
                    Tela::Diario => {
                        if let Some(c) = &self.compartilhado {
                            telas::diario::ui(ui, c, minha.as_deref(), &self.selos, &proj.fases);
                        } else if crate::visual::estado_vazio(
                            ui,
                            Simbolo::Continuar,
                            tx("dia-sem_pasta_titulo"),
                            tx("dia-sem_pasta_texto"),
                            &[utsim_ui_tema::texto::tx("documento-salvar")],
                        ) == Some(0)
                        {
                            salvar = true;
                        }
                    }
                });
            if let Some(t) = ir {
                self.ir(t);
            }
            if salvar {
                self.salvar();
            }
            // Uma aprovação ou decisão de portão a selar.
            if let Some(a) = self.fases.assinar.take() {
                self.assinar(&a);
            }
            // O relatório de um portão.
            if let Some(i) = self.fases.relatorio.take() {
                self.relatorio_portao(i);
            }
            // Uma característica a estudar na Qualidade.
            if let Some((id, no)) = self.roteiros.pedir.take() {
                self.pedir_capacidade(id, &no);
            }
            // Pedidos de ir para outra tela (um requisito da rastreabilidade, o que falta
            // para simular).
            // Um requisito ligado, aberto a partir da casa da qualidade.
            if let Some(id) = self.qfd.abrir_requisito.take() {
                self.requisitos.sel = Some(id);
                self.ir(Tela::Requisitos);
            }
            for t in [
                self.requisitos.ir_para.take(),
                self.simulacao.ir_para.take(),
                self.roteiros.ir_para.take(),
                self.estrutura.ir_para.take(),
                self.fases.ir_para.take(),
                self.fmea.ir_para.take(),
            ]
            .into_iter()
            .flatten()
            {
                self.ir(t);
            }
            match msg {
                Some(Ok(m)) => self.avisar(m),
                Some(Err(e)) => self.falhar(e),
                None => {}
            }
            // "Trazer um estudo…": o seletor do sistema e a junção.
            if trazer
                && let Some(a) = arquivos::procurar_com(
                    Tipo::Abrir,
                    tx("ab-escolha_estudo"),
                    &[filtro_estudo()],
                    &self.pasta_dos_estudos(),
                    &textos(),
                )
            {
                self.trazer_estudo(&a);
            }
        });
        if let Some(n) = self.novo.clone() {
            self.janela_novo(ui.ctx(), n);
        }
        if self.levar {
            self.janela_levar(ui.ctx());
        }
        if self.nome_estudo.is_some() {
            self.janela_nome_do_estudo(ui.ctx());
        }
        // Fechar, novo ou abrir com trabalho que nunca foi salvo: pergunta antes.
        match self.guarda.quadro(ui.ctx(), self.nao_salvo()) {
            Some(Evento::Salvar) => self.salvar(),
            Some(Evento::Seguir(p)) => self.fazer(p),
            None => {}
        }
        if std::mem::take(&mut self.fechar) {
            self.guarda.fechar_agora(ui.ctx());
        }
        let titulo = documento::titulo_da_janela(
            TITULO,
            self.projeto.as_ref().map(|p| p.nome.as_str()),
            self.nao_salvo(),
        );
        if titulo != self.titulo_janela {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Title(titulo.clone()));
            self.titulo_janela = titulo;
        }
        self.gravar_automatico(ui.ctx());
        self.ler_outros(Some(ui.ctx()));
    }

    /// O passo seguinte no caminho de quem monta o documento aberto: a próxima tela, levar o
    /// estudo para um projeto (no fim de um estudo), ou nada.
    pub fn proximo_passo(&self) -> Proximo {
        if self.projeto.is_none() || self.tela == Tela::Inicio {
            return Proximo::Nada;
        }
        match self.foco() {
            Some(f) => ferramentas::proxima(f, self.tela).map_or(Proximo::Levar, Proximo::Tela),
            // Num projeto, a ordem dos passos da visão geral.
            None => match self.tela {
                Tela::Visao => Proximo::Tela(Tela::Requisitos),
                Tela::Requisitos | Tela::Rastreabilidade | Tela::Mudancas => {
                    Proximo::Tela(Tela::Qfd)
                }
                Tela::Qfd => Proximo::Tela(Tela::Estrutura),
                Tela::Estrutura | Tela::Variantes => Proximo::Tela(Tela::Roteiros),
                Tela::Roteiros => Proximo::Tela(Tela::Caracteristicas),
                Tela::Caracteristicas => Proximo::Tela(Tela::Fmea),
                Tela::Fmea => Proximo::Tela(Tela::Simulacao),
                Tela::Simulacao => Proximo::Tela(Tela::Fases),
                Tela::Fases | Tela::Diario | Tela::Inicio => Proximo::Nada,
            },
        }
    }

    fn barra_estado(&mut self, ui: &mut egui::Ui) {
        use egui::{Align, Layout};
        let (mut desfazer, mut refazer) = (false, false);
        let mut relatorio = false;
        let mut seguir = false;
        let proximo = self.proximo_passo();
        let altura = ui.spacing().interact_size.y;
        // À direita, o próximo passo; o resto da barra fica à esquerda, no espaço que sobra.
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), altura),
            Layout::right_to_left(Align::Center),
            |ui| {
                match proximo {
                    Proximo::Tela(t) => {
                        let texto = format!(
                            "{} →",
                            fx(
                                "app-proximo",
                                &[("tela", sx(ferramentas::nome_tela(t).to_string()))]
                            )
                        );
                        seguir = ui
                            .add(egui::Button::new(texto).small())
                            .on_hover_text(tx("app-proximo_ajuda"))
                            .clicked();
                    }
                    Proximo::Levar => {
                        seguir = ui
                            .add(egui::Button::new(format!("{} →", tx("lev-titulo"))).small())
                            .on_hover_text(tx("lev-botao_ajuda"))
                            .clicked();
                    }
                    Proximo::Nada => {}
                }
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), altura),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        if self.projeto.is_some() {
                            desfazer = ui
                                .add_enabled(
                                    !self.desfazer.is_empty(),
                                    egui::Button::new(tx("app-desfazer")).small(),
                                )
                                .on_hover_text(tx("app-desfazer_ajuda"))
                                .clicked();
                            refazer = ui
                                .add_enabled(
                                    !self.refazer.is_empty(),
                                    egui::Button::new(tx("app-refazer")).small(),
                                )
                                .on_hover_text(tx("app-refazer_ajuda"))
                                .clicked();
                            ui.separator();
                            // O relatório da ferramenta da tela aberta.
                            if crate::relatorio_ferramenta::da_tela(self.tela).is_some() {
                                relatorio = ui
                                    .add(egui::Button::new(tx("app-relatorio")).small())
                                    .on_hover_text(tx("app-relatorio_ajuda"))
                                    .clicked();
                                ui.separator();
                            }
                        }
                        if let (Some(p), Some(proj)) =
                            (self.pasta.as_ref().or(self.arquivo.as_ref()), &self.projeto)
                        {
                            // "Salvo" ou "Não salvo" fica na barra do documento, em cima, como
                            // na família.
                            let nome = p.file_name().map_or_else(
                                || p.display().to_string(),
                                |n| n.to_string_lossy().into_owned(),
                            );
                            ui.label(RichText::new(nome).weak())
                                .on_hover_text(p.display().to_string());
                            if proj.revisao > 0 {
                                ui.label(
                                    RichText::new(fx(
                                        "app-revisao_n",
                                        &[("n", (proj.revisao as i64).into())],
                                    ))
                                    .weak(),
                                );
                            }
                        }
                        if !self.mensagem.is_empty() {
                            ui.separator();
                            // Um relatório recém-gravado: um clique mostra o arquivo (antes
                            // do aviso, que pode ser comprido).
                            if let Some(h) = &self.ultimo_relatorio
                                && ui
                                    .add(egui::Button::new(tx("ab-mostrar_no_explorador")).small())
                                    .clicked()
                            {
                                let _ = arquivos::mostrar_no_explorador(h);
                            }
                            // O aviso encolhe com reticências se não couber; inteiro, ao
                            // passar o ponteiro.
                            let texto = if self.erro {
                                RichText::new(&self.mensagem).color(ui.visuals().error_fg_color)
                            } else {
                                RichText::new(&self.mensagem)
                            };
                            ui.add(egui::Label::new(texto).truncate())
                                .on_hover_text(&self.mensagem);
                        }
                    },
                );
            },
        );
        if desfazer {
            self.desfazer();
        } else if refazer {
            self.refazer();
        } else if relatorio {
            self.relatorio_da_tela();
        } else if seguir {
            match proximo {
                Proximo::Tela(t) => self.ir(t),
                Proximo::Levar => self.levar = true,
                Proximo::Nada => {}
            }
        }
    }

    fn barra_lateral(&mut self, ui: &mut egui::Ui) {
        use utsim_ui_tema::navegacao::{Barra, Grupo, Item};
        let sem = self.projeto.is_none();
        let motivo = tx("app-abra_um_projeto");
        let it = |t, nome| Item::novo(t, nome).bloqueado_se(sem, motivo);
        let foco = self.foco();
        let todos = [
            Grupo {
                titulo: None,
                itens: vec![
                    Item::novo(Tela::Inicio, tx("app-inicio")),
                    it(Tela::Visao, tx("app-visao")),
                ],
            },
            Grupo {
                titulo: Some(tx("app-grupo_requisitos")),
                itens: vec![
                    it(Tela::Requisitos, tx("app-requisitos")),
                    it(Tela::Rastreabilidade, tx("app-rastreabilidade")),
                    it(Tela::Mudancas, tx("app-mudancas")),
                    it(Tela::Qfd, tx("app-qfd")),
                ],
            },
            Grupo {
                titulo: Some(tx("app-grupo_fases")),
                itens: vec![it(Tela::Fases, tx("app-fases"))],
            },
            Grupo {
                titulo: Some(tx("app-grupo_produto")),
                itens: vec![
                    it(Tela::Estrutura, tx("app-estrutura")),
                    it(Tela::Variantes, tx("app-variantes")),
                    it(Tela::Roteiros, tx("app-roteiros")),
                    it(Tela::Caracteristicas, tx("app-caracteristicas")),
                    it(Tela::Fmea, tx("app-fmea")),
                    // A simulação fecha o grupo do produto: com a FMEA, um grupo só para
                    // ela deixaria o Diário fora da barra numa janela de altura comum.
                    it(Tela::Simulacao, tx("app-simulacao")),
                ],
            },
            Grupo {
                titulo: Some(tx("app-grupo_equipe")),
                itens: vec![it(Tela::Diario, tx("app-diario"))],
            },
        ];
        // Num estudo, a barra mostra só o Início e as telas da ferramenta, na ordem dela.
        let grupos: Vec<Grupo<Tela>> = match foco {
            None => todos.into_iter().collect(),
            Some(f) => {
                let mut todas: Vec<Item<Tela>> = todos.into_iter().flat_map(|g| g.itens).collect();
                let mut da_ferramenta = Vec::new();
                for t in ferramentas::telas(f) {
                    if let Some(k) = todas.iter().position(|i| i.tela == *t) {
                        da_ferramenta.push(todas.remove(k));
                    }
                }
                vec![
                    Grupo {
                        titulo: None,
                        itens: vec![Item::novo(Tela::Inicio, tx("app-inicio"))],
                    },
                    Grupo {
                        titulo: Some(ferramentas::nome(f)),
                        itens: da_ferramenta,
                    },
                ]
            }
        };
        let mut linhas = Vec::new();
        if let Some(p) = &self.projeto {
            linhas.push(if p.nome.trim().is_empty() {
                utsim_ui_tema::texto::tx("documento-sem_nome").to_string()
            } else {
                p.nome.clone()
            });
            match foco {
                Some(_) => linhas.push(tx("app-estudo").to_string()),
                None => {
                    if let Some(f) = p.fases.fases.get(p.fases.atual) {
                        linhas.push(fx("app-fase_atual", &[("fase", sx(f.nome.clone()))]));
                    }
                }
            }
        }
        if !self.config.autor.is_empty() {
            linhas.push(self.config.autor.clone());
        }
        // O pé da barra da família: Gravar revisão, os atalhos e a língua.
        let mut tela = self.tela;
        Barra {
            nome: TITULO,
            cor: COR_APP,
            icone: Some(ICONE),
            linhas: &linhas,
            grupos: &grupos,
        }
        .mostrar_com_pe(ui, &mut tela, |ui| {
            if foco.is_some() {
                if ui
                    .button(tx("lev-botao"))
                    .on_hover_text(tx("lev-botao_ajuda"))
                    .clicked()
                {
                    self.levar = true;
                }
                ui.add_space(4.0);
            }
            if self.pasta.is_some() {
                ui.horizontal(|ui| {
                    if ui
                        .button(tx("app-gravar_revisao"))
                        .on_hover_text(tx("app-gravar_revisao_ajuda"))
                        .clicked()
                    {
                        self.gravar_revisao();
                    }
                    ui.label(RichText::new(tx("app-atalhos")).small().weak())
                        .on_hover_text(tx("app-atalhos_ajuda"));
                });
                ui.add_space(4.0);
            }
            let mut i = utsim_idiomas::atual();
            if utsim_idiomas::seletor(ui, "idioma", &mut i) {
                utsim_idiomas::definir(i);
                self.config.idioma = Some(i.codigo().to_string());
                self.config.gravar(self.arquivo_config.as_deref());
            }
        });
        self.tela = tela;
    }

    /// Os atalhos: Ctrl+S salva, Ctrl+Shift+S é o "Salvar como", Ctrl+R grava uma revisão,
    /// Ctrl+Z desfaz, Ctrl+Y ou Ctrl+Shift+Z refaz, Ctrl+1 a Ctrl+9
    /// trocam de tela na ordem da barra lateral.
    fn atalhos(&mut self, ctx: &egui::Context) {
        if self.projeto.is_none() {
            return;
        }
        use egui::{Key, KeyboardShortcut, Modifiers};
        let como = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
        let gravar = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
        let revisao = KeyboardShortcut::new(Modifiers::COMMAND, Key::R);
        if ctx.input_mut(|i| i.consume_shortcut(&revisao)) {
            self.gravar_revisao();
        } else if ctx.input_mut(|i| i.consume_shortcut(&como)) {
            self.salvar_como();
        } else if ctx.input_mut(|i| i.consume_shortcut(&gravar)) {
            self.salvar();
        }
        // Ctrl+Z e Ctrl+Y valem para o projeto quando nada está sendo digitado (num campo de
        // texto, o Ctrl+Z é o do campo).
        if ctx.memory(|m| m.focused().is_none()) {
            let refazer_y = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
            let refazer_z = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
            let desfazer = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
            if ctx.input_mut(|i| i.consume_shortcut(&refazer_z) || i.consume_shortcut(&refazer_y)) {
                self.refazer();
            } else if ctx.input_mut(|i| i.consume_shortcut(&desfazer)) {
                self.desfazer();
            }
        }
        const TELAS: [(egui::Key, Tela); 9] = [
            (Key::Num1, Tela::Requisitos),
            (Key::Num2, Tela::Rastreabilidade),
            (Key::Num3, Tela::Mudancas),
            (Key::Num4, Tela::Qfd),
            (Key::Num5, Tela::Fases),
            (Key::Num6, Tela::Estrutura),
            (Key::Num7, Tela::Variantes),
            (Key::Num8, Tela::Roteiros),
            (Key::Num9, Tela::Simulacao),
        ];
        for (k, t) in TELAS {
            if ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, k)))
            {
                self.ir(t);
            }
        }
    }

    fn abertura(&mut self, ui: &mut egui::Ui) {
        let acoes = [
            Acao::nova(
                "abrir",
                Simbolo::Abrir,
                tx("ab-abrir"),
                tx("ab-abrir_ajuda"),
            )
            .principal(),
            Acao::nova(
                "abrir_estudo",
                Simbolo::Planilha,
                tx("ab-abrir_estudo"),
                tx("ab-abrir_estudo_ajuda"),
            ),
            Acao::nova("novo", Simbolo::Novo, tx("ab-novo"), tx("ab-novo_ajuda")),
            Acao::nova(
                "continuar",
                Simbolo::Continuar,
                tx("ab-continuar"),
                tx("ab-continuar_ajuda"),
            )
            .bloqueada_se(self.projeto.is_none(), tx("ab-nada_aberto_ainda")),
        ];
        // O título de um estudo é o nome dele, sem o ".estudo" do arquivo.
        let recentes: Vec<Recente> = self
            .config
            .recentes
            .iter()
            .map(|c| {
                let caminho = PathBuf::from(c);
                if estudo::e_estudo(&caminho) {
                    Recente {
                        titulo: estudo::nome_do_arquivo(&caminho),
                        caminho,
                    }
                } else {
                    Recente::de(caminho)
                }
            })
            .collect();
        let aberto = self.pasta.clone().or_else(|| self.arquivo.clone());
        let foco = self.foco();
        let abertura = Abertura {
            nome: TITULO,
            subtitulo: tx("app-subtitulo"),
            cor: COR_APP,
            icone: Some(ICONE),
            acoes: &acoes,
            titulo_recentes: tx("ab-recentes"),
            recentes: &recentes,
            onde: Onde {
                caminho: aberto.as_deref(),
                explicacao: tx("ab-onde_explicacao"),
            },
            rotulos: rotulos(),
        };
        let mut autor = self.config.autor.clone();
        let mut ferramenta = None;
        let escolha = abertura.mostrar(
            ui,
            |ui| {
                // As ferramentas vêm primeiro: cada uma abre sozinha, num estudo.
                ferramenta = ferramentas::cartoes(ui, COR_APP, foco);
            },
            |ui| {
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.label(tx("ab-seu_nome"));
                    ui.add(egui::TextEdit::singleline(&mut autor).desired_width(240.0));
                });
            },
        );
        if autor != self.config.autor {
            self.config.autor = autor;
            self.config.gravar(self.arquivo_config.as_deref());
        }
        match ferramenta {
            // O cartão pergunta o nome antes de abrir o estudo.
            Some(ferramentas::Escolha::EmBranco(f)) => self.perguntar_nome_do_estudo(f, false),
            Some(ferramentas::Escolha::Exemplo(f)) => self.perguntar_nome_do_estudo(f, true),
            None => {}
        }
        match escolha {
            Some(Escolha::Acao("abrir")) => {
                let inicio = self
                    .config
                    .recentes
                    .first()
                    .and_then(|p| Path::new(p).parent().map(|p| p.display().to_string()))
                    .unwrap_or_default();
                if let Some(p) = arquivos::procurar_com(
                    Tipo::Pasta,
                    tx("ab-escolha_pasta"),
                    &[],
                    &inicio,
                    &textos(),
                ) {
                    self.pedir(Depois::Abrir(p));
                }
            }
            Some(Escolha::Acao("abrir_estudo")) => {
                if let Some(p) = arquivos::procurar_com(
                    Tipo::Abrir,
                    tx("ab-escolha_estudo"),
                    &[filtro_estudo()],
                    &self.pasta_dos_estudos(),
                    &textos(),
                ) {
                    self.pedir(Depois::AbrirEstudo(p));
                }
            }
            Some(Escolha::Acao("novo")) => self.pedir(Depois::Novo),
            Some(Escolha::Acao("continuar")) => self.tela = self.tela_inicial(),
            Some(Escolha::Recente(i)) => {
                if let Some(p) = self.config.recentes.get(i).cloned() {
                    let p = PathBuf::from(p);
                    self.pedir(if p.is_dir() {
                        Depois::Abrir(p)
                    } else {
                        Depois::AbrirEstudo(p)
                    });
                }
            }
            Some(Escolha::Esquecer(i)) => {
                if i < self.config.recentes.len() {
                    self.config.recentes.remove(i);
                    self.config.gravar(self.arquivo_config.as_deref());
                }
            }
            Some(Escolha::MostrarPasta(p)) => {
                let _ = arquivos::mostrar_no_explorador(&p);
            }
            Some(Escolha::Acao(_)) | None => {}
        }
    }

    /// Onde o seletor de estudos começa: a pasta do último estudo aberto, ou Documentos.
    fn pasta_dos_estudos(&self) -> String {
        self.config
            .recentes
            .iter()
            .find(|p| estudo::e_estudo(Path::new(p)))
            .and_then(|p| Path::new(p).parent().map(|p| p.display().to_string()))
            .or_else(|| arquivos::documentos().map(|d| d.display().to_string()))
            .unwrap_or_default()
    }

    /// A janela do nome de um estudo novo: o campo, "Começar" e "Cancelar". Enter começa e
    /// Esc cancela.
    fn janela_nome_do_estudo(&mut self, ctx: &egui::Context) {
        let Some(mut n) = self.nome_estudo.clone() else {
            return;
        };
        let mut aberta = true;
        let (mut comecar, mut cancelar) = (false, false);
        let titulo = fx(
            "ini-nome_titulo",
            &[(
                "ferramenta",
                sx(ferramentas::nome(n.ferramenta).to_string()),
            )],
        );
        egui::Window::new(titulo)
            .id(egui::Id::new("nome_do_estudo"))
            .collapsible(false)
            .resizable(false)
            .open(&mut aberta)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(440.0);
                ui.label(tx("ab-nome_do_estudo"));
                let campo = ui.add(
                    egui::TextEdit::singleline(&mut n.nome)
                        .desired_width(f32::INFINITY)
                        .hint_text(tx("vis-nome_dica")),
                );
                if !n.focado {
                    campo.request_focus();
                    n.focado = true;
                }
                comecar = campo.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.label(RichText::new(tx("ini-nome_ajuda")).small().weak());
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    comecar |= ui
                        .add(utsim_ui_tema::widgets::primary(tx("ini-comecar")))
                        .clicked();
                    cancelar = ui.button(tx("req-cancelar")).clicked();
                });
            });
        cancelar |= ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if comecar {
            self.nome_estudo = Some(n);
            self.confirmar_nome_do_estudo();
        } else if cancelar || !aberta {
            self.nome_estudo = None;
        } else {
            self.nome_estudo = Some(n);
        }
    }

    /// A janela "Levar para um projeto": o estudo vira um projeto, ou entra num que existe.
    fn janela_levar(&mut self, ctx: &egui::Context) {
        let mut aberta = true;
        let (mut virar, mut juntar) = (false, false);
        egui::Window::new(tx("lev-titulo"))
            .collapsible(false)
            .resizable(false)
            .open(&mut aberta)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(460.0);
                ui.label(RichText::new(tx("lev-explicacao")).weak());
                ui.add_space(8.0);
                virar = ui
                    .add(utsim_ui_tema::widgets::primary(tx("lev-virar")))
                    .clicked();
                ui.label(RichText::new(tx("lev-virar_ajuda")).small().weak());
                ui.add_space(10.0);
                juntar = ui.button(tx("lev-juntar")).clicked();
                ui.label(RichText::new(tx("lev-juntar_ajuda")).small().weak());
            });
        if virar {
            self.levar = false;
            self.virar_projeto();
        } else if juntar {
            self.levar = false;
            let inicio = self
                .config
                .recentes
                .iter()
                .find(|p| Path::new(p).is_dir())
                .and_then(|p| Path::new(p).parent().map(|p| p.display().to_string()))
                .unwrap_or_default();
            if let Some(p) =
                arquivos::procurar_com(Tipo::Pasta, tx("ab-escolha_pasta"), &[], &inicio, &textos())
            {
                self.levar_para(&p);
            }
        } else if !aberta {
            self.levar = false;
        }
    }

    fn janela_novo(&mut self, ctx: &egui::Context, mut n: NovoProjeto) {
        let mut aberta = true;
        let mut criar = false;
        let estudo = self.foco().is_some();
        let (titulo, rotulo_nome, sera) = if estudo {
            ("ab-salvar_estudo", "ab-nome_do_estudo", "ab-sera_criado")
        } else {
            ("ab-salvar_projeto", "ab-nome_do_produto", "ab-sera_criada")
        };
        egui::Window::new(tx(titulo))
            .collapsible(false)
            .resizable(false)
            .open(&mut aberta)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                // A janela abre já na largura do conteúdo (rótulo, campo e "Procurar…"):
                // deixada por conta do egui, ela cresce aos poucos e o botão aparece
                // cortado nos primeiros quadros.
                let largura = |t: &str| {
                    let fonte = egui::TextStyle::Body.resolve(ui.style());
                    ui.painter()
                        .layout_no_wrap(t.to_string(), fonte, egui::Color32::WHITE)
                        .size()
                        .x
                };
                let esp = ui.spacing().item_spacing.x;
                let rotulos = largura(tx(rotulo_nome)).max(largura(tx("ab-pasta")));
                let botao = largura(tx("ab-procurar")) + 2.0 * ui.spacing().button_padding.x;
                ui.set_min_width(rotulos + esp + CAMPO_SALVAR + esp + botao + 4.0);
                egui::Grid::new("novo_projeto")
                    .num_columns(2)
                    .show(ui, |ui| {
                        ui.label(tx(rotulo_nome));
                        ui.add(egui::TextEdit::singleline(&mut n.nome).desired_width(CAMPO_SALVAR));
                        ui.end_row();
                        ui.label(tx("ab-pasta"));
                        arquivos::campo_com(
                            ui,
                            &mut n.pasta,
                            Tipo::Pasta,
                            tx("ab-escolha_pasta"),
                            &[],
                            CAMPO_SALVAR,
                            &textos(),
                        );
                        ui.end_row();
                    });
                let destino = destino_novo(&n, estudo);
                if let Some(d) = &destino {
                    ui.label(
                        RichText::new(fx(sera, &[("pasta", sx(d.display().to_string()))])).weak(),
                    );
                }
                ui.add_space(6.0);
                criar = ui
                    .add_enabled(
                        destino.is_some(),
                        egui::Button::new(utsim_ui_tema::texto::tx("documento-salvar")),
                    )
                    .clicked();
            });
        if criar && let Some(d) = destino_novo(&n, estudo) {
            self.novo = None;
            if self.salvar_e_seguir(&d, n.nome.trim()) {
                self.guarda.fechar_agora(ctx);
            }
        } else if aberta {
            self.novo = Some(n);
        } else {
            self.novo = None;
            self.guarda.cancelar();
        }
    }
}

/// `AAAAMMDD-HHMMSS` do momento, para o nome do arquivo de um relatório.
fn momento_do_arquivo(ms: i64, emitido: &str) -> String {
    let d: String = emitido.chars().filter(char::is_ascii_digit).collect();
    format!(
        "{}-{}{:02}",
        &d[..8.min(d.len())],
        &d[8.min(d.len())..],
        (ms / 1000).rem_euclid(60)
    )
}

/// Copia uma pasta inteira (assinaturas, relatórios, revisões) no "Salvar como". O que não
/// der para copiar fica para trás: a pasta antiga continua inteira.
fn copiar_pasta(de: &Path, para: &Path) {
    let Ok(itens) = std::fs::read_dir(de) else {
        return;
    };
    if std::fs::create_dir_all(para).is_err() {
        return;
    }
    for e in itens.flatten() {
        let (o, d) = (e.path(), para.join(e.file_name()));
        if o.is_dir() {
            copiar_pasta(&o, &d);
        } else {
            let _ = std::fs::copy(&o, &d);
        }
    }
}

/// O que o "Salvar" vai criar: a pasta do projeto, ou o arquivo do estudo.
fn destino_novo(n: &NovoProjeto, estudo: bool) -> Option<PathBuf> {
    let nome = n.nome.trim();
    if nome.is_empty() || n.pasta.trim().is_empty() {
        return None;
    }
    let pasta = PathBuf::from(n.pasta.trim().trim_matches('"'));
    if estudo {
        return Some(estudo::arquivo_em(&pasta, nome));
    }
    let limpo: String = nome
        .chars()
        .map(|c| if "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .collect();
    Some(pasta.join(limpo))
}

/// O que entrou numa junção, numa linha: "Requisitos: 5; Casa da qualidade: 4 × 4".
pub fn resumo_juntado(f: &utsim_produto_core::juntar::Juntado) -> String {
    use utsim_produto_core::juntar::FasesJuntadas;
    let mut partes: Vec<String> = Vec::new();
    for (n, chave) in [
        (f.requisitos, "app-requisitos"),
        (f.mudancas, "app-mudancas"),
        (f.itens, "app-estrutura"),
        (f.variantes, "app-variantes"),
        (f.operacoes, "app-roteiros"),
        (f.caracteristicas, "app-caracteristicas"),
        (f.fmea, "app-fmea"),
    ] {
        if n > 0 {
            partes.push(format!("{}: {n}", tx(chave)));
        }
    }
    if f.necessidades + f.tecnicas > 0 {
        partes.push(format!(
            "{}: {} × {}",
            tx("app-qfd"),
            f.necessidades,
            f.tecnicas
        ));
    }
    match f.fases {
        FasesJuntadas::Trocadas => partes.push(tx("app-fases").to_string()),
        FasesJuntadas::Mantidas => partes.push(tx("lev-fases_mantidas").to_string()),
        FasesJuntadas::Nada => {}
    }
    partes.join("; ")
}

/// Os arquivos de estudo, no seletor do sistema.
fn filtro_estudo() -> arquivos::Filtro {
    arquivos::Filtro {
        nome: tx("ab-filtro_estudo"),
        extensoes: &["json"],
    }
}

pub fn rotulos() -> Rotulos<'static> {
    Rotulos {
        o_que_fazer: tx("ab-o_que_fazer"),
        onde_salvo: tx("ab-onde_salvo"),
        nada_aberto: tx("ab-nada_aberto"),
        nada_aberto_texto: tx("ab-nada_aberto_texto"),
        aberto_agora: tx("ab-aberto_agora"),
        mostrar_no_explorador: tx("ab-mostrar_no_explorador"),
        abrir: tx("ab-abrir_recente"),
        nao_encontrada: tx("ab-nao_encontrada"),
        tirar_da_lista: tx("ab-tirar_da_lista"),
    }
}

pub fn textos() -> Textos<'static> {
    Textos {
        procurar: tx("ab-procurar"),
        ajuda: tx("ab-procurar_ajuda"),
        dica_pasta: tx("ab-dica_pasta"),
        dica_arquivo: tx("ab-dica_arquivo"),
        todos_os_arquivos: tx("ab-todos_os_arquivos"),
    }
}

/// Liga itens do checklist à evidência do projeto: `(fase, item, regra)`.
fn com_regras(
    mut m: ModeloFases,
    regras: &[(usize, usize, utsim_produto_core::evidencia::Regra)],
) -> ModeloFases {
    for (fase, item, regra) in regras {
        if let Some(c) = m
            .fases
            .get_mut(*fase)
            .and_then(|f| f.checklist.get_mut(*item))
        {
            c.regra = Some(*regra);
        }
    }
    m
}

/// As fases padrão na língua de agora.
pub fn fases_padrao() -> ModeloFases {
    use utsim_produto_core::evidencia::Regra;
    let m = ModeloFases::com(&[
        (
            tx("fase-ideia"),
            tx("fase-ideia_objetivo"),
            &[tx("fase-ideia_c1"), tx("fase-ideia_c2")],
        ),
        (
            tx("fase-conceito"),
            tx("fase-conceito_objetivo"),
            &[tx("fase-conceito_c1"), tx("fase-conceito_c2")],
        ),
        (
            tx("fase-projeto"),
            tx("fase-projeto_objetivo"),
            &[tx("fase-projeto_c1"), tx("fase-projeto_c2")],
        ),
        (
            tx("fase-validacao"),
            tx("fase-validacao_objetivo"),
            &[tx("fase-validacao_c1"), tx("fase-validacao_c2")],
        ),
        (
            tx("fase-lancamento"),
            tx("fase-lancamento_objetivo"),
            &[tx("fase-lancamento_c1"), tx("fase-lancamento_c2")],
        ),
    ]);
    // O que o projeto consegue conferir sozinho fica ligado desde o começo.
    com_regras(
        m,
        &[
            (1, 0, Regra::RequisitosCliente),
            (2, 0, Regra::Estrutura),
            (2, 1, Regra::Roteiros),
            (3, 0, Regra::Verificados),
            (3, 1, Regra::Capacidade),
        ],
    )
}

/// O modelo APQP (cinco fases) na língua de agora.
pub fn fases_apqp() -> ModeloFases {
    use utsim_produto_core::evidencia::Regra;
    let m = ModeloFases::com(&[
        (
            tx("apqp-1"),
            tx("apqp-1_objetivo"),
            &[tx("apqp-1_c1"), tx("apqp-1_c2"), tx("apqp-1_c3")],
        ),
        (
            tx("apqp-2"),
            tx("apqp-2_objetivo"),
            &[tx("apqp-2_c1"), tx("apqp-2_c2"), tx("apqp-2_c3")],
        ),
        (
            tx("apqp-3"),
            tx("apqp-3_objetivo"),
            &[tx("apqp-3_c1"), tx("apqp-3_c2"), tx("apqp-3_c3")],
        ),
        (
            tx("apqp-4"),
            tx("apqp-4_objetivo"),
            &[tx("apqp-4_c1"), tx("apqp-4_c2"), tx("apqp-4_c3")],
        ),
        (
            tx("apqp-5"),
            tx("apqp-5_objetivo"),
            &[tx("apqp-5_c1"), tx("apqp-5_c2")],
        ),
    ]);
    com_regras(
        m,
        &[
            (0, 1, Regra::Caracteristicas),
            (1, 0, Regra::FmeaProjeto),
            (1, 1, Regra::Especificados),
            (1, 2, Regra::Verificados),
            (2, 0, Regra::Roteiros),
            (2, 1, Regra::FmeaProcesso),
            (3, 1, Regra::Capacidade),
        ],
    )
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        utsim_ui_tema::maximizar_no_inicio(ui.ctx());
        self.draw(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.gravar_se_mudou();
        if let Some(Err(e)) = self.responder() {
            eprintln!("resposta do pedido: {e}");
        }
    }
}

/// A data de hoje, para os registros.
pub fn hoje() -> String {
    config::hoje()
}

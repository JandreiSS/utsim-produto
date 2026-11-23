//! A janela: a abertura, a barra lateral, as telas e a gravação automática.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, RichText};
use utsim_produto_core::assinaturas::{self, Selado};
use utsim_produto_core::diario::{self, Compartilhado};
use utsim_produto_core::{ModeloFases, Projeto, pasta};
use utsim_ui_tema::abertura::{Abertura, Acao, Escolha, Onde, Recente, Rotulos, Simbolo};
use utsim_ui_tema::arquivos::{self, Textos, Tipo};

use crate::config::{self, Config};
use crate::telas;
use crate::texto::{fx, sx, tx};
use crate::{COR_APP, ICONE, TITULO};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tela {
    Inicio,
    Requisitos,
    Rastreabilidade,
    Mudancas,
    Qfd,
    Fases,
    Estrutura,
    Variantes,
    Roteiros,
    Caracteristicas,
    Simulacao,
    Diario,
}

/// A janela "novo projeto".
#[derive(Clone, Debug, Default)]
pub struct NovoProjeto {
    pub nome: String,
    pub pasta: String,
    /// Começar com o modelo de fases APQP em vez do padrão.
    pub apqp: bool,
}

pub struct App {
    pub config: Config,
    arquivo_config: Option<PathBuf>,
    pub tela: Tela,
    /// A pasta do projeto aberto.
    pub pasta: Option<PathBuf>,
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
    pub requisitos: telas::requisitos::Estado,
    pub fases: telas::fases::Estado,
    pub qfd: telas::qfd::Estado,
    pub estrutura: telas::estrutura::Estado,
    pub roteiros: telas::roteiros::Estado,
    pub simulacao: telas::simulacao::Estado,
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
        App {
            config,
            arquivo_config,
            tela: Tela::Inicio,
            pasta: None,
            projeto: None,
            salvo: None,
            mudou_em: None,
            desfazer: Vec::new(),
            refazer: Vec::new(),
            sem_pilha: false,
            mensagem: String::new(),
            erro: false,
            novo: None,
            requisitos: Default::default(),
            fases: Default::default(),
            qfd: Default::default(),
            estrutura: Default::default(),
            roteiros: Default::default(),
            simulacao: Default::default(),
            pedido: None,
            compartilhado: None,
            chave: None,
            selos: Vec::new(),
            lido_em: None,
            aguardando: Vec::new(),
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
    }

    pub fn falhar(&mut self, m: impl std::fmt::Display) {
        self.mensagem = m.to_string();
        self.erro = true;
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
                self.lembrar(p);
                self.tela = Tela::Requisitos;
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

    /// Grava agora, se algo mudou.
    pub fn gravar_se_mudou(&mut self) {
        if self.projeto.is_none() || self.salvo == self.projeto {
            self.mudou_em = None;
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
                let antes = self.salvo.replace(proj.clone());
                self.mudou_em = None;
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
        // Com uma mudança ainda não gravada, espera a gravação (que vem logo).
        if self.projeto != self.salvo {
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
        let (Some(pasta), Some(p)) = (self.pasta.clone(), self.projeto.as_ref()) else {
            return None;
        };
        let ms = agora_ms();
        let emitido = config::data_hora_utc(ms);
        let doc = crate::relatorio::portao(p, i, &self.selos, &self.config.autor, &hoje())?;
        // AAAAMMDD-HHMMSS do momento, para o nome do arquivo.
        let d: String = emitido.chars().filter(char::is_ascii_digit).collect();
        let momento = format!(
            "{}-{}{:02}",
            &d[..8.min(d.len())],
            &d[8.min(d.len())..],
            (ms / 1000).rem_euclid(60)
        );
        match crate::relatorio::gravar(&pasta, i, &doc, &emitido, &momento) {
            Ok(h) => {
                self.avisar(fx(
                    "rel-gravado",
                    &[("arquivo", sx(h.display().to_string()))],
                ));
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
        let (Some(p), Some(proj)) = (self.pasta.clone(), self.projeto.as_mut()) else {
            return;
        };
        match pasta::escrever_revisao(&p, proj) {
            Ok(n) => {
                self.gravar_se_mudou();
                self.avisar(fx("app-revisao_gravada", &[("n", (n as i64).into())]));
            }
            Err(e) => self.falhar(e),
        }
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        self.atalhos(ui.ctx());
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
            self.fases.selos = self.selos.clone();
            self.roteiros.aguardando = self.aguardando.iter().map(|(_, id)| *id).collect();
            let Some(proj) = self.projeto.as_mut() else {
                return;
            };
            let mut msg: Option<Result<String, String>> = None;
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .id_salt(("tela", self.tela as u8))
                .show(ui, |ui| match self.tela {
                    Tela::Inicio => {}
                    Tela::Requisitos => msg = self.requisitos.requisitos(ui, proj, &autor),
                    Tela::Rastreabilidade => {
                        telas::requisitos::rastreabilidade(ui, proj, &mut self.requisitos)
                    }
                    Tela::Mudancas => msg = self.requisitos.mudancas(ui, proj, &autor),
                    Tela::Qfd => self.qfd.ui(ui, proj),
                    Tela::Fases => msg = self.fases.ui(ui, proj, &autor),
                    Tela::Estrutura => msg = self.estrutura.estrutura(ui, proj),
                    Tela::Variantes => self.estrutura.variantes(ui, proj),
                    Tela::Roteiros => self.roteiros.roteiros(ui, proj),
                    Tela::Caracteristicas => msg = self.roteiros.caracteristicas(ui, proj),
                    Tela::Simulacao => msg = self.simulacao.ui(ui, proj, self.pasta.as_deref()),
                    Tela::Diario => {
                        if let Some(c) = &self.compartilhado {
                            telas::diario::ui(ui, c, minha.as_deref(), &self.selos, &proj.fases);
                        }
                    }
                });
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
            // Pedidos de ir para outra tela (um requisito da rastreabilidade).
            if let Some(t) = self.requisitos.ir_para.take() {
                self.tela = t;
            }
            match msg {
                Some(Ok(m)) => self.avisar(m),
                Some(Err(e)) => self.falhar(e),
                None => {}
            }
        });
        if let Some(n) = self.novo.clone() {
            self.janela_novo(ui.ctx(), n);
        }
        self.gravar_automatico(ui.ctx());
        self.ler_outros(Some(ui.ctx()));
    }

    fn barra_estado(&mut self, ui: &mut egui::Ui) {
        let (mut desfazer, mut refazer) = (false, false);
        ui.horizontal(|ui| {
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
            }
            if let (Some(p), Some(proj)) = (&self.pasta, &self.projeto) {
                let gravado = self.salvo.as_ref() == Some(proj);
                let nome = p.file_name().map_or_else(
                    || p.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                ui.label(RichText::new(nome).weak())
                    .on_hover_text(p.display().to_string());
                if gravado {
                    ui.colored_label(crate::visual::VERDE, tx("app-gravado"));
                } else {
                    ui.label(tx("app-gravando"));
                }
                if proj.revisao > 0 {
                    ui.label(
                        RichText::new(fx("app-revisao_n", &[("n", (proj.revisao as i64).into())]))
                            .weak(),
                    );
                }
            }
            if !self.mensagem.is_empty() {
                ui.separator();
                if self.erro {
                    ui.colored_label(ui.visuals().error_fg_color, &self.mensagem);
                } else {
                    ui.label(&self.mensagem);
                }
            }
        });
        if desfazer {
            self.desfazer();
        } else if refazer {
            self.refazer();
        }
    }

    fn barra_lateral(&mut self, ui: &mut egui::Ui) {
        use utsim_ui_tema::navegacao::{Barra, Grupo, Item};
        let sem = self.projeto.is_none();
        let motivo = tx("app-abra_um_projeto");
        let it = |t, nome| Item::novo(t, nome).bloqueado_se(sem, motivo);
        let grupos = [
            Grupo {
                titulo: None,
                itens: vec![Item::novo(Tela::Inicio, tx("app-inicio"))],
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
                ],
            },
            Grupo {
                titulo: Some(tx("app-grupo_simulacao")),
                itens: vec![it(Tela::Simulacao, tx("app-simulacao"))],
            },
            Grupo {
                titulo: Some(tx("app-grupo_equipe")),
                itens: vec![it(Tela::Diario, tx("app-diario"))],
            },
        ];
        let mut linhas = Vec::new();
        if let Some(p) = &self.projeto {
            linhas.push(p.nome.clone());
            if let Some(f) = p.fases.fases.get(p.fases.atual) {
                linhas.push(fx("app-fase_atual", &[("fase", sx(f.nome.clone()))]));
            }
        }
        if !self.config.autor.is_empty() {
            linhas.push(self.config.autor.clone());
        }
        Barra {
            nome: TITULO,
            cor: COR_APP,
            icone: Some(ICONE),
            linhas: &linhas,
            grupos: &grupos,
        }
        .mostrar(ui, &mut self.tela);
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            let mut i = utsim_idiomas::atual();
            if utsim_idiomas::seletor(ui, "idioma", &mut i) {
                utsim_idiomas::definir(i);
                self.config.idioma = Some(i.codigo().to_string());
                self.config.gravar(self.arquivo_config.as_deref());
            }
            if self.projeto.is_some() {
                ui.add_space(6.0);
                if ui
                    .button(tx("app-gravar_revisao"))
                    .on_hover_text(tx("app-gravar_revisao_ajuda"))
                    .clicked()
                {
                    self.gravar_revisao();
                }
                ui.label(RichText::new(tx("app-atalhos")).small().weak())
                    .on_hover_text(tx("app-atalhos_ajuda"));
            }
        });
    }

    /// Os atalhos: Ctrl+S grava agora, Ctrl+Shift+S grava uma revisão, Ctrl+1 a Ctrl+9
    /// trocam de tela na ordem da barra lateral.
    fn atalhos(&mut self, ctx: &egui::Context) {
        if self.projeto.is_none() {
            return;
        }
        use egui::{Key, KeyboardShortcut, Modifiers};
        let rev = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
        let gravar = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
        if ctx.input_mut(|i| i.consume_shortcut(&rev)) {
            self.gravar_revisao();
        } else if ctx.input_mut(|i| i.consume_shortcut(&gravar)) {
            self.gravar_se_mudou();
            if self.salvo == self.projeto {
                self.avisar(tx("app-gravado_agora"));
            }
        }
        // Ctrl+Z e Ctrl+Y valem para o projeto quando nada está sendo digitado (num campo de
        // texto, o Ctrl+Z é o do campo).
        if ctx.memory(|m| m.focused().is_none()) {
            let refazer_y = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
            let refazer_z = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
            let desfazer = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
            if ctx.input_mut(|i| i.consume_shortcut(&refazer_z) || i.consume_shortcut(&refazer_y))
            {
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
                self.tela = t;
            }
        }
    }

    fn abertura(&mut self, ui: &mut egui::Ui) {
        let sem_autor = self.config.autor.trim().is_empty();
        let precisa = tx("ab-precisa_nome");
        let acoes = [
            Acao::nova(
                "abrir",
                Simbolo::Abrir,
                tx("ab-abrir"),
                tx("ab-abrir_ajuda"),
            )
            .principal()
            .bloqueada_se(sem_autor, precisa),
            Acao::nova("novo", Simbolo::Novo, tx("ab-novo"), tx("ab-novo_ajuda"))
                .bloqueada_se(sem_autor, precisa),
            Acao::nova(
                "continuar",
                Simbolo::Continuar,
                tx("ab-continuar"),
                tx("ab-continuar_ajuda"),
            )
            .bloqueada_se(self.projeto.is_none(), tx("ab-nada_aberto_ainda")),
        ];
        let recentes: Vec<Recente> = self.config.recentes.iter().map(Recente::de).collect();
        let abertura = Abertura {
            nome: TITULO,
            subtitulo: tx("app-subtitulo"),
            cor: COR_APP,
            icone: Some(ICONE),
            acoes: &acoes,
            titulo_recentes: tx("ab-recentes"),
            recentes: &recentes,
            onde: Onde {
                caminho: self.pasta.as_deref(),
                explicacao: tx("ab-onde_explicacao"),
            },
            rotulos: rotulos(),
        };
        let mut autor = self.config.autor.clone();
        let escolha = abertura.mostrar(
            ui,
            |ui| {
                ui.horizontal(|ui| {
                    ui.label(tx("ab-seu_nome"));
                    ui.add(egui::TextEdit::singleline(&mut autor).desired_width(240.0));
                });
                ui.add_space(12.0);
            },
            |_| {},
        );
        if autor != self.config.autor {
            self.config.autor = autor;
            self.config.gravar(self.arquivo_config.as_deref());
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
                    self.abrir(&p);
                }
            }
            Some(Escolha::Acao("novo")) => {
                let pasta = arquivos::documentos()
                    .map(|d| d.display().to_string())
                    .unwrap_or_default();
                self.novo = Some(NovoProjeto {
                    nome: String::new(),
                    pasta,
                    apqp: false,
                });
            }
            Some(Escolha::Acao("continuar")) => self.tela = Tela::Requisitos,
            Some(Escolha::Recente(i)) => {
                if let Some(p) = self.config.recentes.get(i).cloned() {
                    self.abrir(Path::new(&p));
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

    fn janela_novo(&mut self, ctx: &egui::Context, mut n: NovoProjeto) {
        let mut aberta = true;
        let mut criar = false;
        egui::Window::new(tx("ab-novo"))
            .collapsible(false)
            .resizable(false)
            .open(&mut aberta)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                egui::Grid::new("novo_projeto")
                    .num_columns(2)
                    .show(ui, |ui| {
                        ui.label(tx("ab-nome_do_produto"));
                        ui.add(egui::TextEdit::singleline(&mut n.nome).desired_width(320.0));
                        ui.end_row();
                        ui.label(tx("ab-pasta"));
                        arquivos::campo_com(
                            ui,
                            &mut n.pasta,
                            Tipo::Pasta,
                            tx("ab-escolha_pasta"),
                            &[],
                            320.0,
                            &textos(),
                        );
                        ui.end_row();
                        ui.label(tx("ab-fases"));
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut n.apqp, false, tx("fas-usar_padrao"));
                            ui.selectable_value(&mut n.apqp, true, tx("fas-usar_apqp"))
                                .on_hover_text(tx("fas-apqp_ajuda"));
                        });
                        ui.end_row();
                    });
                let destino = destino_novo(&n);
                if let Some(d) = &destino {
                    ui.label(
                        RichText::new(fx(
                            "ab-sera_criada",
                            &[("pasta", sx(d.display().to_string()))],
                        ))
                        .weak(),
                    );
                }
                ui.add_space(6.0);
                criar = ui
                    .add_enabled(destino.is_some(), egui::Button::new(tx("ab-criar")))
                    .clicked();
            });
        if criar && let Some(d) = destino_novo(&n) {
            self.novo = None;
            let fases = if n.apqp { fases_apqp() } else { fases_padrao() };
            self.criar_com(&d, n.nome.trim(), fases);
        } else if aberta {
            self.novo = Some(n);
        } else {
            self.novo = None;
        }
    }
}

/// A pasta que o "novo projeto" vai criar.
fn destino_novo(n: &NovoProjeto) -> Option<PathBuf> {
    let nome = n.nome.trim();
    if nome.is_empty() || n.pasta.trim().is_empty() {
        return None;
    }
    let limpo: String = nome
        .chars()
        .map(|c| if "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .collect();
    Some(PathBuf::from(n.pasta.trim()).join(limpo))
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

/// As fases padrão na língua de agora.
pub fn fases_padrao() -> ModeloFases {
    ModeloFases::com(&[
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
    ])
}

/// O modelo APQP (cinco fases) na língua de agora.
pub fn fases_apqp() -> ModeloFases {
    ModeloFases::com(&[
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
    ])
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

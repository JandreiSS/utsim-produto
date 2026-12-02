//! A corrida do modelo gerado, sem sair do app: o mesmo motor do simulador roda a linha que
//! os roteiros pedem e devolve o que importa para o produto: quanto sai, quanto demora e
//! quanto cada recurso trabalha e espera.
//!
//! Os números são a média das replicações. O resultado guarda o resumo do que foi simulado
//! ([`Projeto::resumo_corrida`]): quando os roteiros ou a corrida mudam, ele fica para trás.

use serde::{Deserialize, Serialize};
use utsim_core::RunReport;

use crate::simulacao::Config;
use crate::{Erro, Projeto};

/// O que um recurso fez na corrida.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResultadoRecurso {
    pub nome: String,
    pub capacidade: usize,
    /// A fração do tempo trabalhando (processo e setup), de 0 a 1.
    pub ocupacao: f64,
    /// Quantos itens esperavam na fila, em média e no pior momento.
    pub fila_media: f64,
    pub fila_maxima: f64,
    /// O tempo médio de espera na fila.
    pub espera: f64,
    /// Quantos itens passaram pelo recurso, por replicação.
    pub atendidos: f64,
    /// A fila que alimenta o recurso. Estações em paralelo têm a mesma: os números da fila
    /// valem para o grupo.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fila: String,
}

/// O que saiu de um fluxo (uma variante, ou um produto sem variante).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResultadoFluxo {
    pub nome: String,
    /// Quantos saíram, por replicação.
    pub produzidos: f64,
    /// O tempo médio da chegada à saída.
    pub atravessamento: f64,
}

/// O resultado de uma corrida.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Resultado {
    pub replicacoes: u32,
    /// O tempo em que as estatísticas valeram (a duração menos o aquecimento).
    pub janela: f64,
    /// Quantos chegaram e quantos saíram, por replicação (média).
    pub chegaram: f64,
    pub produzidos: f64,
    /// A menor e a maior produção entre as replicações.
    pub produzidos_min: f64,
    pub produzidos_max: f64,
    /// O tempo médio e o maior da chegada à saída.
    pub atravessamento: f64,
    pub atravessamento_maximo: f64,
    /// Quantos saíram pelo refugo, por replicação (média).
    #[serde(default)]
    pub refugados: f64,
    /// Quantas peças de componente foram refugadas e repostas, por replicação (média). Só
    /// com a montagem em paralelo.
    #[serde(default, skip_serializing_if = "zero")]
    pub pecas_refugadas: f64,
    /// Quantos ainda estavam na linha no fim, por replicação (média).
    pub em_processo: f64,
    pub recursos: Vec<ResultadoRecurso>,
    pub fluxos: Vec<ResultadoFluxo>,
    /// O resumo do que foi simulado, para saber se ficou para trás.
    pub resumo: String,
}

impl Resultado {
    /// O recurso mais ocupado (o gargalo medido).
    pub fn gargalo(&self) -> Option<&ResultadoRecurso> {
        self.recursos
            .iter()
            .max_by(|a, b| a.ocupacao.total_cmp(&b.ocupacao))
            .filter(|r| r.ocupacao > 0.0)
    }

    /// O intervalo médio entre saídas (a cadência da linha). `None` se nada saiu.
    pub fn intervalo_de_saida(&self) -> Option<f64> {
        (self.produzidos > 0.0).then(|| self.janela / self.produzidos)
    }

    /// A linha não deu conta da chegada: no fim havia muito mais na linha do que a soma
    /// das capacidades explica (a fila cresceu a corrida inteira).
    pub fn saturada(&self) -> bool {
        self.recursos.iter().any(|r| r.ocupacao >= 0.98)
            && self.produzidos + self.refugados < 0.95 * self.chegaram
    }
}

fn zero(x: &f64) -> bool {
    *x == 0.0
}

fn media(v: impl Iterator<Item = f64>) -> f64 {
    let (soma, n) = v.fold((0.0, 0usize), |(s, n), x| (s + x, n + 1));
    if n == 0 { 0.0 } else { soma / n as f64 }
}

/// Seis casas decimais: o resultado é gravado em JSON com o projeto, e um número curto volta
/// igual da leitura (um com todos os dígitos pode voltar diferente no último).
fn curto(x: f64) -> f64 {
    if x.is_finite() {
        (x * 1e6).round() / 1e6
    } else {
        0.0
    }
}

impl Resultado {
    fn arredondado(mut self) -> Resultado {
        for x in [
            &mut self.janela,
            &mut self.chegaram,
            &mut self.produzidos,
            &mut self.produzidos_min,
            &mut self.produzidos_max,
            &mut self.atravessamento,
            &mut self.atravessamento_maximo,
            &mut self.refugados,
            &mut self.pecas_refugadas,
            &mut self.em_processo,
        ] {
            *x = curto(*x);
        }
        for r in &mut self.recursos {
            for x in [
                &mut r.ocupacao,
                &mut r.fila_media,
                &mut r.fila_maxima,
                &mut r.espera,
                &mut r.atendidos,
            ] {
                *x = curto(*x);
            }
        }
        for f in &mut self.fluxos {
            f.produzidos = curto(f.produzidos);
            f.atravessamento = curto(f.atravessamento);
        }
        self
    }
}

impl Projeto {
    /// O resumo do que uma corrida simula: os roteiros e os parâmetros dela.
    pub fn resumo_corrida(&self, cfg: &Config) -> String {
        let mut v = serde_json::json!([
            self.resumo_simulacao(),
            cfg.intervalo,
            cfg.duracao,
            cfg.aquecimento,
            cfg.replicacoes
        ]);
        // Só entra na conta quando ligada: o resumo de uma corrida antiga continua igual.
        if cfg.juncao
            && let Some(lista) = v.as_array_mut()
        {
            lista.push(serde_json::json!("juncao"));
        }
        utsim_diario::sha256_hex(v.to_string().as_bytes())
    }

    /// Se o resultado guardado já não é o dos roteiros e da corrida de agora.
    pub fn corrida_desatualizada(&self) -> bool {
        let cfg = self.simulacao.clone().unwrap_or_default();
        self.resultado
            .as_ref()
            .is_some_and(|r| r.resumo != self.resumo_corrida(&cfg))
    }

    /// Gera o modelo e roda as replicações. Não grava nada: quem chama guarda o resultado.
    pub fn simular(&self, cfg: &Config) -> Result<Resultado, Erro> {
        let (modelo, _) = self.gerar_modelo(cfg)?;
        let rede = self.rede_com(cfg.juncao)?;
        let corridas = modelo
            .run_replications()
            .map_err(|e| Erro::Modelo(e.to_string()))?;
        // Os nomes dos tipos de item como ficaram no modelo (sem repetir, sem vazio).
        let tipos: Vec<String> = modelo.item_types.iter().map(|t| t.name.clone()).collect();
        Ok(self.resumir(cfg, &rede, &tipos, &corridas))
    }

    fn resumir(
        &self,
        cfg: &Config,
        rede: &crate::simulacao::Rede,
        tipos: &[String],
        corridas: &[RunReport],
    ) -> Resultado {
        let bloco = |r: &RunReport, nome: &str| r.block(nome).cloned();
        let saidas: Vec<f64> = corridas
            .iter()
            .map(|r| bloco(r, "Saída").map_or(0.0, |b| b.input as f64))
            .collect();
        let tempo = |r: &RunReport, medida: &str| {
            bloco(r, "Saída").and_then(|b| b.extra.get(medida).cloned())
        };
        let linha = &rede.linha;
        let recursos = linha
            .recursos
            .iter()
            .enumerate()
            .map(|(e, rec)| {
                // A fila do primeiro grupo em que a estação está.
                let fila = rede
                    .grupos
                    .iter()
                    .find(|g| g.estacoes.contains(&e))
                    .map_or_else(|| format!("Fila {}", rec.nome), |g| g.fila.clone());
                ResultadoRecurso {
                    nome: rec.nome.clone(),
                    capacidade: rec.capacidade,
                    ocupacao: media(corridas.iter().map(|r| {
                        bloco(r, &rec.nome)
                            .and_then(|b| b.utilization())
                            .map_or(0.0, |u| u.work)
                    })),
                    fila_media: media(
                        corridas
                            .iter()
                            .map(|r| bloco(r, &fila).map_or(0.0, |b| b.content_mean)),
                    ),
                    fila_maxima: corridas
                        .iter()
                        .map(|r| bloco(r, &fila).map_or(0.0, |b| b.content_max))
                        .fold(0.0, f64::max),
                    espera: media(
                        corridas
                            .iter()
                            .map(|r| bloco(r, &fila).map_or(0.0, |b| b.staytime.mean)),
                    ),
                    atendidos: media(
                        corridas
                            .iter()
                            .map(|r| bloco(r, &rec.nome).map_or(0.0, |b| b.output as f64)),
                    ),
                    fila: fila.clone(),
                }
            })
            .collect();
        // Com mais de um fluxo, a saída separa o tempo de cada tipo de item.
        let fluxos = if linha.fluxos.len() > 1 {
            linha
                .fluxos
                .iter()
                .enumerate()
                .map(|(k, f)| {
                    let tipo = tipos.get(k).map_or(f.nome.trim(), String::as_str);
                    let medida = format!("time_in_system.{tipo}");
                    let t: Vec<_> = corridas.iter().filter_map(|r| tempo(r, &medida)).collect();
                    ResultadoFluxo {
                        nome: f.nome.clone(),
                        produzidos: media(t.iter().map(|x| x.count as f64)),
                        atravessamento: media(t.iter().filter(|x| x.count > 0).map(|x| x.mean)),
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        let no_sistema: Vec<_> = corridas
            .iter()
            .filter_map(|r| tempo(r, "time_in_system"))
            .collect();
        let chegaram = media(
            corridas
                .iter()
                .map(|r| bloco(r, "Chegada").map_or(0.0, |b| b.output as f64)),
        );
        let produzidos = media(saidas.iter().copied());
        let refugados = media(
            corridas
                .iter()
                .map(|r| bloco(r, crate::simulacao::REFUGO).map_or(0.0, |b| b.input as f64)),
        );
        let pecas_refugadas =
            media(corridas.iter().map(|r| {
                bloco(r, crate::simulacao::REFUGO_DE_PECAS).map_or(0.0, |b| b.input as f64)
            }));
        Resultado {
            replicacoes: corridas.len() as u32,
            janela: media(corridas.iter().map(|r| r.end_time - r.stats_from)),
            chegaram,
            produzidos,
            produzidos_min: saidas
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min)
                .min(produzidos),
            produzidos_max: saidas.iter().copied().fold(0.0, f64::max),
            atravessamento: media(no_sistema.iter().filter(|x| x.count > 0).map(|x| x.mean)),
            atravessamento_maximo: no_sistema.iter().map(|x| x.max).fold(0.0, f64::max),
            refugados,
            pecas_refugadas,
            em_processo: (chegaram - produzidos - refugados).max(0.0),
            recursos,
            fluxos,
            resumo: self.resumo_corrida(cfg),
        }
        .arredondado()
    }
}

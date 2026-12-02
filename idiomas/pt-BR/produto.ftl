## app.rs

app-subtitulo = Desenvolvimento de produto
app-inicio = Início
app-abra_um_projeto = Abra um projeto no Início.
app-grupo_requisitos = Requisitos
app-requisitos = Requisitos
app-rastreabilidade = Rastreabilidade
app-mudancas = Pedidos de mudança
app-qfd = Casa da qualidade
app-grupo_fases = Fases
app-fases = Fases e portões
app-grupo_produto = Produto
app-estrutura = Estrutura
app-variantes = Variantes
app-roteiros = Roteiros
app-caracteristicas = Características
app-grupo_simulacao = Simulação
app-simulacao = Para a simulação
app-fase_atual = Fase: { $fase }
app-nao_abriu = Não foi possível abrir { $pasta }: { $erro }
app-revisao_n = revisão { $n }
app-revisao_gravada = Revisão { $n } gravada.
app-gravar_revisao = Gravar revisão
app-gravar_revisao_ajuda = Guarda uma cópia do projeto como está agora, que nunca muda (na pasta revisoes). Atalho: Ctrl+R.

## abertura

ab-abrir = Abrir projeto
ab-abrir_ajuda = Escolha a pasta de um projeto de produto que já existe.
ab-novo = Novo projeto
ab-novo_ajuda = Comece um projeto em branco. Você salva quando quiser.
ab-continuar = Continuar
ab-continuar_ajuda = Volte ao que está aberto.
ab-nada_aberto_ainda = Nenhum projeto aberto ainda.
ab-precisa_nome = Escreva o seu nome antes.
ab-recentes = Projetos e estudos recentes
ab-onde_explicacao = Um projeto é uma pasta com o arquivo produto.json, as revisões e o diário; ela pode ficar no Google Drive para a equipe ver o mesmo projeto. O estudo de uma ferramenta é um arquivo só.
ab-seu_nome = Seu nome:
ab-escolha_pasta = Escolha a pasta do projeto
ab-nome_do_produto = Nome do produto
ab-pasta = Pasta
ab-sera_criada = Será criada a pasta: { $pasta }
ab-criar = Criar
ab-o_que_fazer = O que você quer fazer?
ab-onde_salvo = Onde fica salvo
ab-nada_aberto = Nada aberto ainda.
ab-nada_aberto_texto = O que você abrir ou criar aparece aqui, para voltar com um clique.
ab-aberto_agora = Aberto agora:
ab-mostrar_no_explorador = Mostrar no explorador
ab-abrir_recente = Abrir
ab-nao_encontrada = não encontrada
ab-tirar_da_lista = Tirar da lista
ab-procurar = Procurar…
ab-procurar_ajuda = Abre o explorador de arquivos para escolher.
ab-dica_pasta = pasta: escreva ou clique em Procurar…
ab-dica_arquivo = arquivo: escreva ou clique em Procurar…
ab-todos_os_arquivos = Todos os arquivos

## fases padrão

fase-ideia = Ideia
fase-ideia_objetivo = Oportunidade e escopo
fase-ideia_c1 = Problema ou oportunidade descrito
fase-ideia_c2 = Cliente-alvo definido
fase-conceito = Conceito
fase-conceito_objetivo = Requisitos e conceito escolhido
fase-conceito_c1 = Requisitos do cliente aprovados
fase-conceito_c2 = Conceito escolhido
fase-projeto = Projeto
fase-projeto_objetivo = Estrutura, especificações e processo
fase-projeto_c1 = Estrutura do produto completa
fase-projeto_c2 = Roteiros definidos
fase-validacao = Validação
fase-validacao_objetivo = Protótipo, testes e processo validados
fase-validacao_c1 = Verificações aprovadas
fase-validacao_c2 = Capacidade do processo conferida
fase-lancamento = Lançamento
fase-lancamento_objetivo = Produção e mercado
fase-lancamento_c1 = Plano de controle liberado
fase-lancamento_c2 = Produção piloto concluída

## listas

tipo-cliente = Cliente
tipo-tecnico = Técnico
tipo-regulatorio = Regulatório
tipo-seguranca = Segurança
tipo-qualidade = Qualidade
prio-deve = Deve ter
prio-deveria = Deveria ter
prio-poderia = Poderia ter
prio-nao_agora = Não agora
estado-rascunho = rascunho
estado-proposto = proposto
estado-aprovado = aprovado
estado-implementado = implementado
estado-verificado = verificado
estado-rejeitado = rejeitado
metodo-teste = Teste
metodo-inspecao = Inspeção
metodo-analise = Análise
metodo-demonstracao = Demonstração
resultado-pendente = pendente
resultado-passou = passou
resultado-falhou = falhou
pedido-aberto = aberto
pedido-aprovado = aprovado
pedido-rejeitado = rejeitado
decisao-seguir = Seguir
decisao-segurar = Segurar
decisao-voltar = Voltar
decisao-parar = Parar
item-produto = Produto
item-montagem = Montagem
item-peca = Peça
item-materia_prima = Matéria-prima
item-comprado = Comprado
classe-critica = Crítica
classe-maior = Maior
classe-menor = Menor
dist-constante = Constante
dist-uniforme = Uniforme
dist-triangular = Triangular
dist-normal = Normal
dist-exponencial = Exponencial
dist-lognormal = Lognormal
dist-outra = Outra
dist-min = mín
dist-max = máx
dist-moda = moda
dist-media = média
dist-desvio = desvio

## requisitos.rs

req-titulo = Requisitos
req-explicacao = O que o produto precisa atender. Comece pelo que o cliente quer; um requisito técnico novo entra abaixo do que estiver escolhido.
req-novo_dica = título do requisito novo
req-adicionar = Adicionar
req-filtro = Mostrar:
req-todos = Todos
req-vazio = Nenhum requisito ainda. Escolha o tipo, escreva o título e clique em Adicionar.
req-escolha = Escolha um requisito na lista.
req-congelado = Aprovado: o texto só muda por um pedido de mudança.
req-campo_titulo = Título
req-campo_tipo = Tipo
req-campo_prioridade = Prioridade
req-campo_pai = Abaixo de
req-sem_pai = (no topo)
req-campo_fonte = Fonte
req-campo_texto = Descrição
req-campo_criterio = Critério de aceitação
req-campo_estado = Estado
req-excluir = Excluir requisito
req-especificacoes = Especificações
req-spec_descricao = Descrição
req-spec_alvo = Alvo
req-spec_lie = LIE
req-spec_lse = LSE
req-spec_unidade = Unidade
req-spec_caracteristica = Característica
req-nova_spec = Nova especificação
req-verificacoes = Verificações
req-ver_descricao = Descrição
req-ver_spec = Verifica
req-ver_todo = o requisito todo
req-ver_data = Data
req-ver_responsavel = Responsável
req-nova_verif = Nova verificação
req-historico = Histórico
req-sem_historico = Nenhuma alteração registrada.
req-resumo_dica = o que mudou
req-registrar = Registrar alteração
req-registrado = Alteração registrada: versão { $versao }.

## pedidos de mudança

pm-titulo = Pedidos de mudança
pm-explicacao = Um requisito aprovado só muda por um pedido aprovado. Aprovar sobe a versão dos requisitos marcados e volta cada um para proposto.
pm-novo_dica = título do pedido
pm-abrir = Abrir pedido
pm-vazio = Nenhum pedido de mudança.
pm-aberto_por = Aberto por { $autor } em { $data }
pm-motivo = Motivo
pm-impacto = Impacto (custo, prazo, processo, fornecedores)
pm-requisitos = Requisitos afetados
pm-aprovar = Aprovar
pm-rejeitar = Rejeitar
pm-decidido = Decidido por { $quem } em { $data }
pm-decisao_registrada = Decisão registrada.

## rastreabilidade

ras-titulo = Rastreabilidade
ras-explicacao = Requisito → especificação → verificação. Clique num requisito para editar.
ras-cobertura = Verificados: { $pct } %
ras-sem_spec = Sem especificação: { $n }
ras-sem_verif = Especificações sem verificação: { $n }
ras-com_falha = Com falha: { $n }
ras-requisito = Requisito
ras-estado = Estado
ras-especificacao = Especificação
ras-verificacao = Verificação
ras-falta_spec = falta especificar
ras-falta_verif = falta verificar

## qfd.rs

qfd-titulo = Casa da qualidade (QFD)
qfd-explicacao = O que o cliente quer (linhas) contra como o produto atende (colunas). Clique no desenho para editar: nas células, no telhado, nas setas, no peso e na avaliação.
qfd-nova_necessidade = Necessidade
qfd-nova_tecnica = Característica técnica
qfd-trazer_requisitos = Trazer requisitos do cliente
qfd-trazer_ajuda = Cria uma linha para cada requisito do cliente que ainda não está na casa.
qfd-exemplo = Ver um exemplo
qfd-vazio_titulo = Monte a casa da qualidade
qfd-vazio_texto = Comece pelas necessidades do cliente, ou traga os requisitos do cliente que você já escreveu. Depois, as características técnicas que atendem a elas.
qfd-nosso_produto = Nosso produto
qfd-avaliando = Avaliando:
qfd-meta = Meta
qfd-concorrente_dica = concorrente
qfd-novo_concorrente = Acrescentar concorrente
qfd-correlacoes = Correlações
qfd-correlacao_entre = { $a } × { $b }: clique para trocar (++, +, −, −−, nenhuma)
qfd-sentido_ajuda = Sentido de melhoria: clique para trocar (aumentar, no alvo, diminuir).
qfd-sem_nome = (sem nome)
qfd-solta = Nenhuma necessidade ligada a esta característica.
qfd-clique_editar = Clique para editar; arraste para mudar a ordem.
qfd-avaliacao = Avaliação competitiva
qfd-peso_ajuda = Peso de 1 a 5: clique soma, botão direito subtrai.
qfd-necessidade = Necessidade do cliente
qfd-necessidade_dica = necessidade
qfd-peso = Peso
qfd-tecnica = Característica técnica
qfd-tecnica_dica = característica
qfd-unidade = Unidade
qfd-alvo = Alvo
qfd-importancia = Importância
qfd-importancia_relativa = Importância relativa
qfd-ordem = Ordem
qfd-dificuldade = Dificuldade
qfd-dificuldade_ajuda = Dificuldade técnica de 0 a 5: clique para trocar.
qfd-fraca = Nenhuma característica técnica atende bem esta necessidade.
qfd-dica_editar = Clique numa necessidade ou numa característica técnica para editar o texto, o alvo e a dificuldade.
qfd-tirar = Tirar
qfd-concorrentes = Produtos avaliados:
qfd-forte = forte (9)
qfd-media = média (3)
qfd-fraca_rel = fraca (1)
qfd-aumentar = aumentar
qfd-no_alvo = no alvo
qfd-diminuir = diminuir
qfd-dica_cliques = Clique troca o símbolo; botão direito numa célula a limpa. Na avaliação, clique na nota de quem está escolhido em "Avaliando".
qfd-celula = { $nec } × { $tec }: { $forca } · peso { $peso } → { $pontos }
qfd-ex_n1 = Leve para carregar
qfd-ex_n2 = Resistente a quedas
qfd-ex_n3 = Confortável de segurar
qfd-ex_n4 = Preço acessível
qfd-ex_t1 = Massa
qfd-ex_t2 = Espessura da parede
qfd-ex_t3 = Raio da pega
qfd-ex_t4 = Custo de material
qfd-ex_concorrente = Concorrente A

## fases.rs

fas-titulo = Fases e portões
fas-explicacao = Cada fase termina num portão. Com as entregas feitas, o checklist completo e os aprovadores de acordo, o portão decide: seguir, segurar, voltar ou parar.
fas-concluida = concluída
fas-em_andamento = em andamento
fas-a_fazer = a fazer
fas-nova_fase = Nova fase
fas-fase_n = Fase { $n }
fas-projeto_concluido = Projeto concluído.
fas-projeto_parado = Projeto parado.
fas-fase_titulo = Fase { $n }: { $nome }
fas-nome = Nome
fas-objetivo = Objetivo
fas-inicio = Início previsto
fas-fim = Fim previsto
fas-entregas = Entregas
fas-entrega_dica = entrega
fas-responsavel = responsável
fas-documento = onde está
fas-nova_entrega = Nova entrega
fas-checklist = Checklist
fas-novo_item = Novo item
fas-aprovadores = Aprovadores
fas-aprovador_dica = nome ou área
fas-aprovou = aprovou
fas-novo_aprovador = Novo aprovador
fas-remover_fase = Excluir fase
fas-portao = Portão
fas-sem_pendencias = Sem pendências: pode seguir.
fas-pendencias = { $n ->
    [one] Falta 1 coisa:
   *[other] Faltam { $n } coisas:
}
fas-pend_entrega = entrega: { $nome }
fas-pend_checklist = checklist: { $nome }
fas-pend_aprovador = aprovação: { $nome }
fas-justificativa = justificativa
fas-seguir_bloqueado = Resolva as pendências do portão antes de seguir.
fas-decisao_registrada = Decisão do portão registrada.
fas-linha_do_tempo = Linha do tempo
fas-sem_decisoes = Nenhuma decisão de portão ainda.

## estrutura.rs

est-titulo = Estrutura do produto
est-explicacao = Os itens e a lista de materiais em vários níveis. Um item novo entra como componente do item escolhido.
est-novo_dica = nome do item novo
est-adicionar = Adicionar item
est-escolha = Escolha um item na lista.
est-codigo = Código
est-nome = Nome
est-tipo = Tipo
est-unidade = Unidade
est-cor = Cor no 3D
est-componentes = Componentes (por unidade)
est-escolha_componente = escolha o componente
est-por_componente = Pôr componente
est-excluir = Excluir item
est-explosao = Explosão (quantidade por unidade do produto)

## variantes

var-titulo = Variantes
var-explicacao = O mesmo produto com opções: componentes trocados, tirados ou a mais. A demanda diz quanto de cada uma entra na simulação.
var-nova_dica = nome da variante
var-adicionar = Adicionar variante
var-sem_produto = Crie antes um item do tipo produto na Estrutura.
var-vazio = Nenhuma variante: a simulação usa cada produto como está. Uma variante é o mesmo produto com um componente trocado, tirado ou a mais.
var-nome = Nome
var-produto = Produto
var-demanda = Demanda
var-pct = { $pct } % da demanda
var-trocas = Trocas
var-tirar = (tirar)
var-nova_troca = Nova troca
var-novo_extra = Componente a mais
var-excluir = Excluir variante

## roteiros.rs

rot-titulo = Roteiros
rot-explicacao = As operações de cada item, na ordem. O recurso vira um processador no modelo do UTSim; recursos com o mesmo nome são o mesmo posto.
rot-sem_itens = Um roteiro é de um item do produto. Crie o primeiro aqui e dê o nome; os outros itens ficam na Estrutura.
rot-item = Item:
rot-nova_operacao = Nova operação
rot-operacao_n = Operação { $n }
rot-vazio = Este item ainda não tem operações. Cada operação tem um recurso (posto ou máquina) e um tempo.
rot-sequencia = Sequência
rot-nome = Nome
rot-recurso = Recurso
rot-recurso_dica = posto ou máquina
rot-capacidade = Capacidade
rot-tempo = Tempo de processo
rot-setup = Setup
rot-tempos_variante = Tempos próprios por variante
rot-excluir = Excluir operação

## características

car-titulo = Características críticas
car-explicacao = Medidas do produto com limites. Ligadas a uma operação, vão para o nó no modelo e a Qualidade lê de lá.
car-nova = Nova característica
car-vazio = Nenhuma característica ainda. Uma característica é uma medida do produto com limites, como um comprimento de 500 ± 2 mm.
car-nome = Nome
car-nominal = Nominal
car-lie = LIE
car-lse = LSE
car-unidade = Unidade
car-classe = Classe
car-item = Item
car-operacao = Operação
car-desvio = Desvio
car-desvio_ajuda = O desvio-padrão esperado do processo. Zero: um oitavo da tolerância (Cp 1,33).
car-problema = { $nome }: { $problema }
car-prob_sem_nome = sem nome
car-prob_limites = o LIE precisa ser menor que o LSE
car-prob_nominal = o nominal está fora dos limites

## simulacao.rs

sim-titulo = Para a simulação
sim-explicacao = Os roteiros viram uma linha: uma fila por posto, um tipo de item por variante e as características nos nós. Cada variante segue o roteiro dela, com as estações em paralelo, o retrabalho e o refugo. Simule aqui mesmo, ou gere o modelo para abrir no UTSim.
sim-linha = A linha
sim-recurso = Recurso
sim-capacidade = Capacidade
sim-tempo_de = Tempo médio: { $nome }
sim-mistura = A chegada mistura as variantes pela demanda. Cada variante segue o roteiro dela: não entra na fila de um recurso por onde não passa.
sim-corrida = A corrida
sim-intervalo = Intervalo médio entre chegadas
sim-duracao = Duração
sim-aquecimento = Aquecimento
sim-replicacoes = Replicações
sim-unidade_tempo = Intervalo, duração e aquecimento ficam na mesma unidade de tempo dos roteiros. O modelo não fixa a unidade: escolha uma (segundos, por exemplo) e use a mesma em tudo.
sim-gerar_titulo = Gerar um modelo novo
sim-gerar = Gerar modelo
sim-gerar_ajuda = Grava um arquivo .ron que o UTSim abre (substitui o arquivo se já existir).
sim-gerado = Modelo gravado em { $arquivo }.
sim-atualizar_titulo = Atualizar um modelo que já existe
sim-atualizar_explicacao = Grava os tempos, as capacidades, os setups e as características nos processadores de mesmo nome. O leiaute e o resto do modelo ficam como estão.
sim-atualizar = Atualizar modelo
sim-atualizado = Modelo atualizado: { $arquivo }.
sim-avisos = Avisos
sim-filtro_ron = Modelo do UTSim (.ron)

## atalhos, exemplo e estados vazios

app-atalhos = Atalhos
app-atalhos_ajuda = Ctrl+S salva. Ctrl+Shift+S salva como. Ctrl+R grava uma revisão. Ctrl+Z desfaz; Ctrl+Y ou Ctrl+Shift+Z refaz. Ctrl+1 a Ctrl+9 trocam de tela, na ordem da barra.
app-gravado_agora = Salvo.
app-carregar_exemplo = Carregar o exemplo da bicicleta
ab-fases = Fases
req-vazio_titulo = Escreva o primeiro requisito
req-vazio_texto = Comece pelo que o cliente quer. Depois, desdobre em requisitos técnicos, regulatórios, de segurança e de qualidade, cada um abaixo do que o originou.
req-primeiro = Primeiro requisito
req-novo_titulo = Novo requisito
req-soltar_topo = Solte aqui para levar ao topo
req-dica_arrastar = Arraste para cima de outro requisito para pô-lo abaixo dele. Com Shift, fica logo antes, no mesmo nível.
req-movido = Requisito movido.
pm-vazio_titulo = Nenhum pedido de mudança
est-vazio_titulo = Monte a estrutura do produto
est-vazio_texto = Crie o produto e os itens que o compõem: montagens, peças, matérias-primas e comprados. Arraste um item para cima de outro para pô-lo como componente.
est-primeiro_produto = Criar o produto
est-novo_produto = Novo produto
est-soltar_aqui = Solte aqui para pôr como componente
est-dica_arrastar = Arraste para cima de outro item para pô-lo como componente dele.
est-posto_em = { $item } entrou em { $pai }.
var-vazio_titulo = Sem variantes
rot-vazio_titulo = Sem operações
rot-sem_itens_titulo = Sem itens
car-vazio_titulo = Sem características
fas-vazio_titulo = Escolha as fases do projeto
fas-vazio_texto = Use o modelo padrão (Ideia, Conceito, Projeto, Validação, Lançamento), o APQP, ou monte o seu fase a fase.
fas-usar_padrao = Modelo padrão
fas-usar_apqp = Modelo APQP
fas-apqp_ajuda = As cinco fases do planejamento avançado da qualidade do produto, com o checklist de cada uma.
fas-trocar_modelo = Trocar o modelo:
fas-dica_arrastar = Arraste uma fase que ainda não começou para mudar a ordem.

## modelo APQP

apqp-1 = Planejar e definir
apqp-1_objetivo = Voz do cliente, metas e plano do programa
apqp-1_c1 = Metas de projeto e de confiabilidade definidas
apqp-1_c2 = Lista preliminar de características especiais
apqp-1_c3 = Plano e cronograma do programa aprovados
apqp-2 = Projeto do produto
apqp-2_objetivo = Desenho, especificações e verificação do projeto
apqp-2_c1 = FMEA de projeto feita
apqp-2_c2 = Desenhos e especificações liberados
apqp-2_c3 = Verificação do projeto concluída
apqp-3 = Projeto do processo
apqp-3_objetivo = Fluxo do processo, leiaute e plano de controle de pré-lançamento
apqp-3_c1 = Fluxograma do processo pronto
apqp-3_c2 = FMEA de processo feita
apqp-3_c3 = Plano de controle de pré-lançamento
apqp-4 = Validação do produto e do processo
apqp-4_objetivo = Lote piloto, capacidade e aprovação da peça
apqp-4_c1 = Lote piloto produzido
apqp-4_c2 = Estudo de capacidade e de medição aprovados
apqp-4_c3 = Aprovação da peça de produção
apqp-5 = Retroalimentação e melhoria
apqp-5_objetivo = Menos variação, cliente satisfeito, lições aprendidas
apqp-5_c1 = Plano de controle de produção em uso
apqp-5_c2 = Lições aprendidas registradas

## exemplo da bicicleta

ex-bicicleta = Bicicleta urbana
ex-quadro = Quadro
ex-roda26 = Roda aro 26
ex-roda29 = Roda aro 29
ex-raio = Raio
ex-tubo = Tubo de alumínio
ex-aro26 = Aro 26
ex-aro29 = Aro 29
ex-op_corte = Cortar tubos
ex-op_solda = Soldar quadro
ex-op_raiar = Raiar roda
ex-op_montar = Montagem final
ex-rec_serra = Serra
ex-rec_solda = Solda
ex-rec_rodas = Rodas
ex-rec_montagem = Montagem
ex-car_comprimento = Comprimento do quadro
ex-car_solda = Cordão de solda
ex-req_leve = Leve para carregar no ombro
ex-req_massa = Massa total até 12 kg
ex-req_freio = Frear com segurança na chuva
ex-req_norma = Atender à norma de bicicletas
ex-req_quadro = Quadro dentro da tolerância
ex-fonte_cliente = Pesquisa com ciclistas urbanos
ex-criterio_leve = 8 de 10 pessoas levantam sem esforço
ex-spec_massa = Massa da bicicleta montada
ex-spec_freio = Distância de frenagem a 25 km/h, pista molhada
ex-ver_balanca = Pesagem em balança calibrada
ex-ver_pista = Ensaio em pista molhada
ex-entrega_pesquisa = Pesquisa de mercado
ex-entrega_caso = Caso de negócio
ex-diretoria = Diretoria
sim-chegada = Chegada
sim-a_cada = a cada { $t }
sim-saida = Saída
sim-carga = carga { $pct } %
sim-gargalo = gargalo
sim-carga_ajuda = A carga é estimada pela média dos tempos, pesada pela demanda, sobre a capacidade e o intervalo entre chegadas. Acima de 100 %, a fila cresce sem parar; a simulação mostra a variação.

## rodada de acabamento

est-arraste_para_ca = Arraste um item da lista para cá
qfd-conflito = { $a } e { $b } puxam para lados opostos: melhorar uma piora a outra.
qfd-legenda_titulo = Símbolos
req-cancelar = Cancelar
req-confirmar_excluir = Excluir este requisito? Os filhos sobem para o topo.
req-contagem = { $spec } espec. · { $ok }/{ $ver } verif.
req-contagem_ajuda = Especificações e verificações que passaram, do total.
req-excluir_ajuda = Pede confirmação antes de excluir.
req-sec_identificacao = Identificação
req-sem_spec = Nenhuma especificação ainda. Diga o requisito em número: alvo, limites e unidade.
req-sem_verif = Nenhuma verificação ainda. Diga como este requisito será provado: teste, inspeção, análise ou demonstração.
req-spec_descricao_dica = o que se mede
req-spec_vazio_ajuda = Alvo, LIE e LSE: deixe vazio o que não se aplica.

## integração e datas

data-dica = AAAA-MM-DD
data-invalida = Data inválida. Use AAAA-MM-DD (ou DD/MM/AAAA).
data-antes = Esta data vem antes de {"{"}limite{"}"}.
est-sec_identificacao = Identificação
est-confirmar_excluir = Excluir este item? Ele sai também das listas, das variantes e dos roteiros.
int-no_aberto = Aberto pelo nó { $no } do simulador: o roteiro do item que passa por ele.
int-no_sem_roteiro = Nenhum roteiro deste projeto passa pelo recurso { $no }.
int-sem_qualidade = O UTSim Qualidade não está instalado neste computador: instale pelo launcher do UTSim.
int-qualidade = Qualidade
int-qualidade_ajuda = Abre o UTSim Qualidade no nó desta operação, no último modelo gerado ou atualizado. Ao fechar, o estudo de capacidade volta com o Cpk.
int-qualidade_sem_operacao = Escolha antes a operação onde a característica é medida.
int-qualidade_sem_modelo = Gere ou atualize antes o modelo na tela Para a simulação.
int-qualidade_aberta = UTSim Qualidade aberto no nó { $no }.

## diário, assinaturas e modelo ligado

app-grupo_equipe = Equipe
app-diario = Diário
dia-chegou = Chegaram mudanças de outras pessoas.
dia-titulo = Diário
dia-explicacao = Várias pessoas podem editar este projeto ao mesmo tempo, cada uma no seu computador, com a pasta no Google Drive. Cada gravação vira um arquivo novo, assinado com a chave de quem gravou; o app junta as gravações de todos a cada poucos segundos. Mudanças no mesmo campo: vale a mais recente.
dia-confere = Tudo confere
dia-resumo = { $lotes } gravações de { $pessoas } pessoas, todas com a assinatura de quem gravou. { $selos } assinaturas de portão.
dia-problemas = Algo não confere
dia-selos_ruins = { $n ->
    [one] Uma assinatura de portão não confere (o arquivo foi mexido).
   *[other] { $n } assinaturas de portão não conferem (os arquivos foram mexidos).
}
dia-problemas_ajuda = Uma gravação que não confere fica de fora do projeto. Isto revela uma alteração feita fora do app, mas não a impede, e não é assinatura com valor legal.
dia-pendentes = { $n ->
    [one] Um arquivo ainda está chegando pela sincronização.
   *[other] { $n } arquivos ainda estão chegando pela sincronização.
}
dia-pessoas = Pessoas
dia-ninguem = Ninguém gravou ainda.
dia-voce = você
dia-n_lotes = { $n ->
    [one] 1 gravação
   *[other] { $n } gravações
}
dia-ultima = última em { $quando }
dia-n_selos = { $n ->
    [one] 1 assinatura de portão
   *[other] { $n } assinaturas de portão
}
dia-sua_chave = A sua chave neste computador começa com { $chave }. Ela fica no seu perfil, nunca na pasta do projeto.
dia-linha = Gravações
dia-sem_lotes = Nenhuma gravação ainda: a primeira mudança cria uma.
dia-n_ops = { $n ->
    [one] 1 mudança
   *[other] { $n } mudanças
}
dia-mais_antigos = e mais { $n } gravações antigas.
dia-area_revisao = Revisão
dia-area_projeto = Projeto
dia-prob_hash = Uma gravação de { $pessoa } foi mexida depois de gravada e ficou de fora.
dia-prob_assinatura = Uma gravação de { $pessoa } tem uma assinatura que não confere e ficou de fora.
dia-prob_autor = Uma gravação em nome de { $pessoa } foi assinada por outra chave e ficou de fora.
dia-prob_corpo = Um arquivo na pasta de { $pessoa } não é uma gravação do app e ficou de fora.
dia-prob_falta = Faltam gravações de { $pessoa } depois da { $n } (a pasta ainda está sincronizando?).
dia-prob_ordem = A gravação { $n } de { $pessoa } não aponta para a anterior.
dia-prob_bifurcacao = { $pessoa } tem duas gravações { $n } diferentes (uma cópia de segurança restaurada?).
fas-assinar = Assinar
fas-assinar_ajuda = Sela a sua aprovação com a chave deste computador. Se a fase mudar depois, a assinatura avisa.
fas-assinada_ok = Assinatura gravada.
fas-assinada = assinada
fas-assinada_mudou = mudou depois
fas-assinatura_invalida = não confere
fas-assinada_ajuda = Assinada por { $quem }, chave { $chave }.
sim-ligado = Modelo ligado: { $arquivo }
sim-ligado_em_dia = Modelo ligado e em dia: { $arquivo }
sim-ligado_pilula = ligado
sim-para_tras_pilula = para trás
sim-para_tras = O modelo { $arquivo } ficou para trás: a estrutura, os roteiros ou as características mudaram depois que ele foi gravado.
sim-atualizar_ligado = Atualizar o modelo ligado
sim-atualizar_ligado_ajuda = Grava os tempos, as capacidades, os setups e as características no modelo, sem mexer no leiaute.
sim-ligado_sumiu = O arquivo do modelo não está mais lá. Gere um novo abaixo.

## capacidade que volta da Qualidade

car-cpk = Cpk
car-cpk_aguardando = aguardando…
car-cpk_aguardando_ajuda = O UTSim Qualidade está aberto no nó desta característica. Faça o estudo de capacidade lá e feche o app: o Cpk volta para cá.
car-cpk_ajuda = Ainda sem estudo de capacidade. O botão Qualidade abre o UTSim Qualidade no nó; ao fechar, o Cp e o Cpk voltam para cá.
car-cpk_historico = Estudos de capacidade (o mais novo primeiro):
car-cpk_chegou = A capacidade de { $nome } voltou da Qualidade: Cpk { $cpk }.
car-cpk_sem_estudo = A Qualidade fechou sem um estudo de capacidade de { $nome }.
car-cpk_erro = A Qualidade não fez o estudo de { $nome }: { $erro }
car-cpk_outras = { $n ->
    [one] Mais uma característica recebeu o Cpk.
   *[other] Mais { $n } características receberam o Cpk.
}

## avisos e erros da exportação (utsim_produto_core::simulacao::Mensagem)
exp-sem_produto = Não há produto para simular: crie um item do tipo produto ou uma variante.
exp-sem_recursos = Nenhuma operação com recurso: defina os roteiros antes de simular.
exp-fora_de_ordem = { $fluxo }: passa por { $recurso } fora da ordem da linha; a linha segue a ordem do primeiro produto.
exp-operacao_sem_recurso = { $fluxo }: a operação { $operacao } não tem recurso e fica de fora.
exp-passa_duas_vezes = { $fluxo }: passa duas vezes por { $recurso }; só a primeira operação conta.
exp-tempo_invalido = { $recurso }: tempo inválido ({ $erro }).
exp-caracteristica_repetida = { $recurso }: a característica { $nome } aparece duas vezes; só a primeira entra.
exp-intervalo_zero = O intervalo entre chegadas precisa ser maior que zero.
exp-demanda_zero = A demanda das variantes soma zero.
exp-recurso_reservado = Um recurso não pode se chamar { $recurso }: troque o nome no roteiro.
exp-tipo_novo = Tipo de item novo no modelo: { $tipo }.
exp-sem_processador = O modelo não tem o processador { $recurso }.
exp-nao_e_processador = { $recurso } existe no modelo, mas não é um processador.

## relatório do portão (relatorio.rs)
rel-botao = Relatório do portão
rel-botao_ajuda = Grava o relatório desta fase (HTML e PDF) na pasta relatorios do projeto.
rel-gravado = Relatório gravado em { $arquivo } (e o PDF ao lado).
rel-titulo = Portão: { $fase }
rel-revisao = Revisão { $n }
rel-fase = Fase
rel-projeto = Projeto
rel-situacao = Situação
rel-nenhuma = Nenhuma.
rel-entrega = Entrega
rel-responsavel = Responsável
rel-onde = Onde está
rel-feita = Feita
rel-item = Item
rel-ok = OK
rel-nome = Nome
rel-data = Data
rel-assinatura = Assinatura
rel-decisoes = Decisões deste portão
rel-decisao = Decisão
rel-quem = Quem
rel-sim = sim
rel-nao = não
rel-aviso_assinatura = A coluna Assinatura mostra os selos do app: revelam uma alteração feita fora dele, mas não são assinatura digital com valor legal.
rel-rodape = Relatório gerado pelo UTSim Produto.
rot-tirar_caracteristica_aviso = Tira a característica e todo o histórico de Cpk dela.
qfd-tirar_necessidade_aviso = Tira a necessidade e todas as relações da linha dela.
qfd-tirar_tecnica_aviso = Tira a característica técnica e todas as relações da coluna dela.
qfd-tirar_concorrente_aviso = Tira o concorrente e todas as notas dele.
qfd-trazer_sem_requisitos = Não há requisitos do cliente no projeto para trazer.
fas-trocar_modelo_aviso = Troca todas as fases; entregas, checklist, aprovadores e datas digitados se perdem.
fas-confirmar_decisao = Registrar a decisão "{ $decisao }"? Ela vai para o diário e não dá para desfazer.
fas-confirmar = Confirmar
fas-cancelar = Cancelar

## excluir e desfazer (app.rs, widgets.rs)
app-desfazer = Desfazer
app-desfazer_ajuda = Desfaz a última mudança no projeto (Ctrl+Z).
app-refazer = Refazer
app-refazer_ajuda = Refaz o que foi desfeito (Ctrl+Y ou Ctrl+Shift+Z).
app-desfeito = Mudança desfeita. Ctrl+Y refaz.
app-refeito = Mudança refeita.
req-excluido = Requisito { $codigo } excluído. Ctrl+Z desfaz.
est-excluido = { $nome } excluído. Ctrl+Z desfaz.

## regras do projeto (utsim_produto_core::Erro::Aviso), reabrir, remover fase e pedido
err-quantidade_zero = A quantidade precisa ser maior que zero.
err-item_nao_existe = O item #{ $id } não existe.
err-item_ciclo = O item ficaria dentro dele mesmo.
err-componente_fora = O componente não está nesse item.
err-requisito_ciclo = O requisito ficaria abaixo dele mesmo.
err-requisito_nao_existe = O requisito #{ $id } não existe.
err-requisito_aprovado = { $codigo } já está aprovado: a alteração precisa de um pedido de mudança aprovado.
err-pedido_nao_existe = O pedido #{ $id } não existe.
err-pedido_decidido = { $codigo } já foi decidido.
err-pedido_usado = { $codigo } foi aprovado e está no histórico dos requisitos: fica como registro.
err-projeto_encerrado = O projeto está encerrado. Reabra para decidir de novo.
err-projeto_aberto = O projeto não está encerrado.
err-sem_fases = Não há fases.
err-portao_pendencias = O portão tem { $n } pendência(s).
err-primeira_fase = Já está na primeira fase.
err-fase_fora = Essa fase não está na lista.
err-fase_comecou = Só as fases que ainda não começaram mudam de lugar ou saem.
err-fase_com_decisao = A fase tem decisões registradas e fica como registro.
decisao-reabrir = Reabrir
fas-reabrir = Reabrir o projeto
fas-reabrir_aviso = Volta para a fase em que o projeto estava, e a reabertura entra na linha do tempo.
fas-reaberto = Projeto reaberto.
fas-removida = Fase { $nome } removida.
pm-excluir = Excluir pedido
pm-excluir_aviso = Apaga o pedido. Um pedido aprovado não sai, porque está no histórico dos requisitos.
pm-excluido = Pedido { $codigo } excluído.

## visão geral, salvar e os campos por tipo de requisito
app-visao = Visão geral
app-nao_salvou = Não foi possível salvar em { $pasta }: { $erro }
app-salvo_em = Salvo em { $pasta }. Daqui em diante o projeto grava sozinho.
app-salvar_ajuda = Salva o projeto (Ctrl+S). Na primeira vez, pergunta o nome e a pasta.
app-salvar_como_ajuda = Salva uma cópia em outra pasta e continua nela (Ctrl+Shift+S).
ab-salvar_projeto = Salvar o projeto
dia-sem_pasta_titulo = O diário começa quando o projeto é salvo
dia-sem_pasta_texto = Depois de salvo numa pasta, cada mudança fica registrada aqui, com quem fez e quando.
sim-falta_titulo = Ainda não dá para simular
pm-requisitos_ajuda = Um pedido de mudança serve para mudar requisitos que já foram aprovados. Só eles aparecem aqui.
pm-sem_aprovados = Nenhum requisito aprovado ainda. Enquanto um requisito não é aprovado, mude direto na tela Requisitos.
vis-titulo = Visão geral
vis-explicacao = Os passos para montar o projeto, na ordem. Comece por onde quiser e salve quando quiser.
vis-nome_dica = ex.: Bicicleta urbana
vis-descricao = Descrição
vis-descricao_dica = para que serve o produto e para quem
vis-passos = Passos do projeto
vis-requisitos = O que o produto precisa atender: o que o cliente quer, normas, segurança e qualidade.
vis-qfd = Liga o que o cliente quer às características técnicas e mostra o que pesa mais.
vis-estrutura = As peças e montagens do produto, com a quantidade de cada uma.
vis-roteiros = Como cada item é feito: as operações, os recursos e os tempos.
vis-caracteristicas = As medidas que importam, com limites, e a operação onde cada uma nasce.
vis-simulacao = Simula a linha para testar a capacidade antes de produzir, e gera o modelo para o UTSim.
vis-fases = Divide o projeto em fases e decide, em cada portão, se segue.
vis-modelo_gerado = modelo gerado
vis-abrir = Abrir
vis-comecar = Começar
vis-quantos = { $n } até agora
vis-vazio = ainda vazio
vis-exemplo_ajuda = Preenche o projeto com um exemplo completo, para conhecer o app sem digitar nada.
tipo-cliente_ajuda = O que o cliente quer, nas palavras dele. Ainda sem números.
tipo-tecnico_ajuda = Como o produto atende um pedido, em termos de engenharia. Costuma ter número: alvo e limites.
tipo-regulatorio_ajuda = O que uma norma ou lei exige. Precisa de evidência de que foi cumprido.
tipo-seguranca_ajuda = O que evita um perigo para quem usa ou fabrica o produto.
tipo-qualidade_ajuda = Um nível de qualidade que o produto ou o processo precisa manter.
req-campo_titulo_ajuda = Uma frase curta que diz o requisito.
req-campo_tipo_ajuda = Cliente: o que ele quer. Técnico: como o produto atende. Regulatório: o que a norma exige. Segurança: o que evita um perigo. Qualidade: um nível a manter.
req-campo_prioridade_ajuda = Deve ter: sem isso o produto não serve. Deveria ter: importante, mas dá para lançar sem. Poderia ter: bom se couber. Não agora: fica para uma próxima versão.
req-campo_atende = Atende a
req-campo_atende_ajuda = O requisito que este traduz em engenharia. Normalmente é um pedido do cliente.
req-fonte_cliente = Quem pediu
req-fonte_cliente_ajuda = De onde veio o pedido: um cliente, uma pesquisa, uma reclamação, a área comercial.
req-fonte_cliente_dica = ex.: pesquisa com 40 ciclistas
req-fonte_norma = Norma ou lei
req-fonte_norma_ajuda = A norma ou lei que exige isto, com o item.
req-fonte_norma_dica = ex.: NBR 14714, item 4.2
req-fonte_perigo = Perigo ou norma
req-fonte_perigo_ajuda = O perigo que este requisito evita, ou a norma de segurança que o exige.
req-fonte_perigo_dica = ex.: queda por quebra do garfo
req-campo_texto_ajuda = O requisito por extenso, com o contexto que alguém de fora precisaria.
req-campo_como_saber = Como saber que foi atendido
req-campo_como_saber_ajuda = O que precisa acontecer para todos concordarem que o requisito foi cumprido.
req-campo_como_saber_dica = ex.: o ciclista levanta a bicicleta com uma mão
req-campo_situacao = Situação
req-campo_situacao_ajuda = Rascunho: ainda escrevendo. Proposto: pronto para avaliar. Aprovado: fica travado e só muda por pedido de mudança. Implementado e verificado: já está no produto e foi provado. Rejeitado: não vai ser feito.
req-especificacoes_opcional = Em números (opcional)
req-especificacoes_ajuda = Diga o requisito em número: o alvo e os limites (LIE é o mínimo aceito, LSE é o máximo). Deixe vazio o que não se aplica.
req-verificacoes_ajuda = Como este requisito será provado: teste, inspeção, análise ou demonstração, e o resultado.
req-mais_detalhes = Mais detalhes
req-campo_pai_ajuda = O requisito de cima na hierarquia. No topo: não depende de outro.
req-campo_origem = Origem
req-campo_origem_ajuda = De onde veio este requisito, se quiser registrar.
req-historico_ajuda = Cada alteração registrada sobe a versão e guarda quem mudou, quando e o quê.

## o caminho do portão, a ajuda dos campos e a operação com Excluir
decisao-seguir_ajuda = Passa para a próxima fase. Só com o portão sem pendências.
decisao-segurar_ajuda = Fica na fase e registra que o portão foi avaliado e ainda falta algo.
decisao-voltar_ajuda = Volta para a fase anterior, para refazer o que não ficou bom.
decisao-parar_ajuda = Encerra o projeto aqui. Dá para reabrir depois.
decisao-reabrir_ajuda = Reabre o projeto na fase em que estava.
fas-nome_ajuda = Como a fase aparece na linha das fases e nos relatórios.
fas-objetivo_ajuda = O que precisa estar resolvido quando esta fase terminar.
fas-passo_entregas = O que entregar
fas-passo_entregas_ajuda = Os documentos, protótipos ou relatórios que a fase produz. Marque cada um quando estiver pronto.
fas-passo_checklist = O que conferir
fas-passo_checklist_ajuda = As perguntas que precisam ter resposta "sim" antes de seguir.
fas-passo_aprovadores = Quem aprova
fas-passo_aprovadores_ajuda = As pessoas ou áreas que precisam concordar. Quem aprova marca "aprovou" e pode assinar.
fas-passo_decidir = Decidir no portão
fas-passo_decidir_ajuda = Com tudo acima pronto, o portão libera o Seguir. As outras saídas valem a qualquer momento.
fas-datas_ajuda = As datas previstas aparecem na linha das fases. Não travam nada.
fas-remover_fase_aviso = Tira a fase do projeto, com as entregas, o checklist e os aprovadores dela.
fas-remover_fase_nao = Só dá para excluir uma fase que ainda não começou e não tem decisão registrada.
fas-justificativa_dica = por que esta decisão (opcional)
fas-portao_passado = O portão desta fase já foi decidido. As decisões estão na linha do tempo, abaixo.
fas-portao_futuro = O portão desta fase abre quando o projeto chegar nela.
est-nome_ajuda = Como o item aparece nas listas, na explosão e no modelo.
est-tipo_ajuda = Produto: o que se vende. Montagem: junta outros itens. Peça: feita aqui. Matéria-prima: o que a peça consome. Comprado: vem pronto de fora.
est-unidade_ajuda = Em que se conta o item: un, kg, m…
est-codigo_ajuda = O código do item, único no projeto. O app sugere um.
est-cor_ajuda = A cor do item na simulação 3D, como #rrggbb. Vazio: a cor padrão.
rot-confirmar_excluir = Excluir esta operação? As características ligadas a ela ficam sem operação.
rot-sequencia_ajuda = A ordem das operações do item: a menor vem primeiro. Use de 10 em 10 para poder encaixar outra depois.
rot-recurso_ajuda = O posto ou a máquina que faz a operação. Operações com o mesmo recurso disputam o mesmo posto na simulação.
rot-capacidade_ajuda = Quantas unidades o recurso atende ao mesmo tempo.
rot-tempo_ajuda = Quanto tempo a operação leva por unidade, como distribuição. Na mesma unidade de tempo da simulação.
rot-setup_ajuda = O tempo de preparar o recurso quando muda o produto. Desmarcado: sem setup.
car-nominal_ajuda = O valor que a medida deveria ter.
car-lie_ajuda = Limite inferior de especificação: abaixo disso, a peça é reprovada. Vazio: não há.
car-lse_ajuda = Limite superior de especificação: acima disso, a peça é reprovada. Vazio: não há.
car-classe_ajuda = O quanto um desvio pesa: crítica afeta a segurança ou a função, maior afeta o uso, menor quase não se nota.
car-operacao_ajuda = A operação onde a medida nasce. É no posto dela que a Qualidade mede.
car-cpk_coluna_ajuda = O último estudo de capacidade que voltou do UTSim Qualidade: verde de 1,33 para cima, amarelo de 1,00 a 1,33, vermelho abaixo de 1,00.

## ferramentas no Início e estudos isolados
ini-ferramentas = Ferramentas
ini-ferramentas_texto = Cada ferramenta abre sozinha, num estudo em branco ou com um exemplo. Você salva quando quiser e pode levar o estudo para um projeto depois.
ini-em_branco = Em branco
ini-em_branco_ajuda = Abre um estudo vazio só desta ferramenta. Antes, pergunta o nome. Nada é gravado até você salvar.
ini-exemplo = Exemplo
ini-exemplo_ajuda = Abre a ferramenta já preenchida com o exemplo da bicicleta, para ver como funciona.
ini-aberta = aberta agora
fer-requisitos = Requisitos
fer-requisitos_texto = Escreva o que o produto precisa atender, diga em número e acompanhe o que já foi provado.
fer-qfd = Casa da qualidade
fer-qfd_texto = Cruze o que o cliente quer com as características técnicas e veja o que pesa mais.
fer-fases = Fases e portões
fer-fases_texto = Divida o trabalho em fases com entregas, checklist e aprovadores, e decida em cada portão.
fer-estrutura = Estrutura do produto
fer-estrutura_texto = Monte a lista de materiais em níveis, com as quantidades e as variantes do produto.
fer-roteiros = Roteiros e características
fer-roteiros_texto = Descreva as operações de cada item, com recursos e tempos, e as medidas críticas com limites.
fer-simulacao = Linha para a simulação
fer-simulacao_texto = Veja a linha que os roteiros pedem, simule para achar o gargalo e gere o modelo do UTSim.
app-estudo = Estudo de uma ferramenta
app-so_no_projeto = As revisões ficam na pasta de um projeto. Isto é o estudo de uma ferramenta, num arquivo só.
app-salvo_em_arquivo = Salvo em { $arquivo }. Daqui em diante o estudo grava sozinho.
app-ver_exemplo = Ver um exemplo
ab-abrir_estudo = Abrir estudo
ab-abrir_estudo_ajuda = Escolha o arquivo de um estudo que já existe (.estudo.json).
ab-escolha_estudo = Escolha o arquivo do estudo
ab-filtro_estudo = Estudo do UTSim Produto (.json)
ab-salvar_estudo = Salvar o estudo
ab-nome_do_estudo = Nome do estudo
ab-sera_criado = Será criado o arquivo: { $pasta }
rot-criar_item = Criar o primeiro item
rot-nome_item = Nome do item
rot-itens = Itens…
rot-itens_ajuda = Abre a Estrutura, onde ficam todos os itens do produto.
car-nome_padrao = Característica { $n }
var-primeira = Criar a primeira variante
var-nome_padrao = Variante 1
pm-vazio_como = Para mudar um requisito aprovado, escreva o título do pedido no campo acima e clique em Abrir pedido.

## do estudo para o projeto e as ferramentas conversando
fas-evidencia = Evidência
fas-evidencia_ajuda = Liga este item a um dado do projeto. O app mostra ao lado quantos já estão; marcar o item continua sendo seu.
regra-nenhuma = Sem evidência do projeto
regra-requisitos_cliente = Requisitos do cliente aprovados
regra-especificados = Requisitos com especificação
regra-verificados = Requisitos verificados
regra-estrutura = Produtos com lista de materiais
regra-roteiros = Itens fabricados com roteiro
regra-caracteristicas = Características completas
regra-capacidade = Características com Cpk de 1,33 ou mais
regra-modelo = Modelo da simulação em dia
ev-contagem = { $regra }: { $feito } de { $total }
ev-nada = { $regra }: o projeto ainda não tem o que conferir
ev-abrir_ajuda = Abre a ferramenta onde isto se resolve.
qfd-levar = Levar para os requisitos
qfd-levar_ajuda = Cria um requisito do cliente para cada necessidade nova e um requisito técnico para cada característica técnica nova, com o alvo como especificação.
qfd-levar_nada = Tudo o que está na casa já está nos requisitos.
qfd-levado = Foram para os requisitos: { $clientes } do cliente e { $tecnicos } técnicos.
qfd-ligado = Requisito { $codigo }
qfd-solto = Ainda não está nos requisitos.
req-na_casa_peso = peso { $peso } para o cliente
req-na_casa_importancia = importância { $pct } %, posição { $ordem }
req-criar_car = Criar
req-criar_car_ajuda = Cria a característica crítica desta especificação, com os mesmos limites, para acompanhar no processo (operação e Cpk).
req-criar_car_sem_numero = Preencha o alvo ou um limite antes.
req-igualar = Igualar
req-igualar_ajuda = A característica ligada está com limites diferentes dos desta especificação. Igualar copia os daqui para ela.
req-car_criada = Característica criada com os limites da especificação. Ela está na tela Características.
req-car_igualada = A característica ficou com os limites da especificação.
ras-caracteristica = Característica
car-requisito = Requisito
car-requisito_ajuda = O requisito cuja especificação criou esta característica.
lev-botao = Levar para um projeto…
lev-botao_ajuda = Faz deste estudo um projeto, ou junta o que está nele a um projeto que já existe.
lev-titulo = Levar para um projeto
lev-explicacao = Um projeto junta todas as ferramentas numa pasta, com revisões e diário. Há dois caminhos:
lev-virar = Virar um projeto
lev-virar_ajuda = Este estudo ganha as outras ferramentas. Em seguida você escolhe o nome e a pasta do projeto. O arquivo do estudo fica onde está.
lev-juntar = Juntar a um projeto que existe…
lev-juntar_ajuda = Escolha a pasta do projeto. O que está neste estudo entra nele, sem tirar nada do que já está lá.
lev-virou = O estudo virou um projeto. Escolha o nome e a pasta para salvar.
lev-juntado = O estudo entrou no projeto { $projeto }. { $resumo }.
lev-trazido = O estudo entrou neste projeto. { $resumo }. Ctrl+Z desfaz.
lev-vazio = O estudo estava vazio: nada entrou.
lev-fases_mantidas = as fases do projeto já tinham trabalho e ficaram como estavam
lev-trazer = Trazer um estudo…
lev-trazer_ajuda = Escolha o arquivo de um estudo (.estudo.json): o que está nele entra neste projeto, sem tirar nada do que já está aqui.

## simular no app e o relatório de cada ferramenta
sim-simular = Simular agora
sim-simular_ajuda = Roda a linha aqui mesmo, com o motor do UTSim e os parâmetros acima. Nada vai para arquivo.
sim-simulando = Simulando…
sim-simulado = Simulação concluída: média de { $n } replicações.
sim-resultado = Resultado da simulação
sim-resultado_explicacao = Média de { $n } replicações. Os tempos estão na unidade dos roteiros.
sim-res_para_tras = Os roteiros ou a corrida mudaram depois desta simulação. Simule de novo para atualizar.
sim-kpi_saida = Saíram por corrida
sim-kpi_saida_det = de { $chegaram } que chegaram; entre { $min } e { $max }
sim-kpi_cadencia = Uma saída a cada
sim-kpi_atravessamento = Tempo de atravessamento
sim-kpi_atravessamento_det = maior: { $max }
sim-kpi_gargalo = Gargalo medido
sim-ocupacao = ocupação { $pct } %
sim-col_ocupacao = Ocupação
sim-col_fila = Fila média
sim-col_fila_max = Fila máxima
sim-col_espera = Espera média
sim-col_atendidos = Atendidos
sim-saturada = A linha não dá conta da chegada: { $recurso } trabalha o tempo todo e a fila cresce até o fim da corrida. Aumente a capacidade dele, reduza o tempo de processo ou aumente o intervalo entre chegadas.
sim-por_fluxo = Por variante
sim-col_fluxo = Variante
sim-col_produzidos = Saíram
sim-estimativa = Estimativa pela média dos tempos
sim-medido = Medido na simulação
app-relatorio = Relatório
app-relatorio_ajuda = Grava o relatório desta ferramenta em HTML e PDF, na pasta relatorios ao lado do projeto ou do estudo.
app-relatorio_salve = Salve antes: o relatório fica na pasta relatorios, ao lado do projeto ou do estudo.
rel-codigo = Código
rel-versao = Versão
rel-qfd_legenda = ● forte (9) · ○ média (3) · △ fraca (1). A importância de cada característica técnica é a soma de peso × relação.
rel-sentido = Sentido
rel-pronto = Pronto
rel-componentes = Componentes
rel-explosao = Explosão
rel-nivel = Nível
rel-quantidade = Quantidade
rel-limites = Limites
rel-carga = Carga estimada
rel-sem_corrida = Nenhuma simulação feita ainda: a tela da simulação tem o botão Simular agora.

## o próximo passo na barra de baixo
app-proximo = Próximo: { $tela }
app-proximo_ajuda = O passo seguinte no caminho de quem monta o projeto. A barra lateral leva a qualquer tela.

## o nome do estudo no começo
ini-nome_titulo = Novo estudo: { $ferramenta }
ini-nome_ajuda = O nome aparece na barra lateral, nos relatórios e no arquivo, quando você salvar. Dá para deixar em branco e dar o nome no Salvar.
ini-comecar = Começar

## FMEA de projeto e de processo
app-fmea = FMEA
fer-fmea = FMEA
fer-fmea_texto = Liste o que pode falhar no produto e no processo, dê as notas e veja onde agir primeiro.
vis-fmea = O que pode falhar no produto e no processo, e o que fazer antes que falhe.
regra-fmea_projeto = Linhas da FMEA de projeto resolvidas
regra-fmea_processo = Linhas da FMEA de processo resolvidas
fmea-titulo = FMEA
fmea-explicacao = O que pode falhar, por quê e o que fazer antes que falhe. Cada linha ganha a severidade (S), a ocorrência (O) e a detecção (D), de 1 a 10, e o app calcula o NPR e a prioridade de ação. A lista vem na ordem de agir.
fmea-npr = NPR
fmea-tipo_projeto = De projeto
fmea-tipo_processo = De processo
fmea-ap_alta = Alta
fmea-ap_media = Média
fmea-ap_baixa = Baixa
fmea-ap_alta_ajuda = Agir é necessário: reduza a ocorrência ou melhore a detecção, ou registre por que os controles de hoje bastam.
fmea-ap_media_ajuda = Vale agir: procure uma ação que reduza a ocorrência ou melhore a detecção.
fmea-ap_baixa_ajuda = Os controles de hoje dão conta. Agir é opcional.
fmea-ap = Prioridade
fmea-prioridade = Prioridade de ação: { $ap }
fmea-nova = Nova linha
fmea-trazer_itens = Trazer os itens da estrutura
fmea-trazer_itens_ajuda = Cria uma linha para cada produto, montagem e peça da estrutura que ainda não tem nenhuma.
fmea-trazer_operacoes = Trazer as operações dos roteiros
fmea-trazer_operacoes_ajuda = Cria uma linha para cada operação dos roteiros que ainda não tem nenhuma.
fmea-trazer_nada = Tudo o que há no projeto já tem linha.
fmea-trazidas = Linhas criadas: { $n }. Escreva em cada uma como pode falhar.
fmea-vazio_titulo = Nenhuma linha ainda
fmea-vazio_projeto = Na FMEA de projeto, cada linha parte de um item e da função dele: o que ele pode deixar de fazer, o que acontece e por quê.
fmea-vazio_processo = Na FMEA de processo, cada linha parte de uma operação: o que pode dar errado nela, o que acontece e por quê.
fmea-sem_nota = Sem nota: { $n }
fmea-sem_acao = Prioridade alta sem ação: { $n }
fmea-criticas_sem_controle = Severidade 9 ou 10 sem característica crítica: { $n }
fmea-sem_modo = (sem modo de falha)
fmea-a_avaliar = a avaliar
fmea-excluir = Excluir linha
fmea-confirmar_excluir = Excluir esta linha da FMEA?
fmea-excluida = Linha excluída. Ctrl+Z desfaz.
fmea-depois_da_acao = Depois da ação: NPR { $antes } → { $depois }
fmea-falta_nota = Dê as três notas (S, O e D) para ver o NPR e a prioridade de ação.
fmea-passo_falha = O que pode falhar
fmea-passo_falha_ajuda = A função ou a etapa, como ela falha e o que acontece quando falha.
fmea-item = Item
fmea-item_ajuda = O item da estrutura que esta linha analisa.
fmea-operacao = Operação
fmea-operacao_ajuda = A operação do roteiro que esta linha analisa.
fmea-funcao = Função
fmea-funcao_ajuda = O que o item precisa fazer.
fmea-funcao_dica = ex.: sustentar o ciclista
fmea-etapa = Etapa
fmea-etapa_ajuda = A etapa do processo.
fmea-etapa_dica = ex.: soldar o quadro
fmea-modo = Modo de falha
fmea-modo_ajuda = Como a função deixa de ser cumprida, ou como a etapa dá errado.
fmea-modo_dica = ex.: trinca na solda
fmea-efeito = Efeito
fmea-efeito_ajuda = O que o cliente ou a etapa seguinte percebe quando falha.
fmea-efeito_dica = ex.: o quadro quebra em uso
fmea-s = Severidade (S)
fmea-s_ajuda = A gravidade do efeito. 1: ninguém percebe. 4 a 6: o cliente fica insatisfeito. 7 e 8: o produto perde a função. 9 e 10: risco à segurança ou descumpre a lei.
fmea-passo_causa = Por quê
fmea-passo_causa_ajuda = A causa da falha e a chance de ela acontecer.
fmea-causa = Causa
fmea-causa_ajuda = O que faz a falha acontecer.
fmea-causa_dica = ex.: cordão de solda fino demais
fmea-o = Ocorrência (O)
fmea-o_ajuda = A chance de a causa acontecer. 1: quase impossível. 4 a 6: de vez em quando. 7 e 8: com frequência. 9 e 10: quase sempre.
fmea-passo_controles = O que já controla
fmea-passo_controles_ajuda = O que existe hoje para a causa não acontecer e para pegar a falha antes do cliente.
fmea-prevencao = Prevenção
fmea-prevencao_ajuda = O que existe hoje para a causa não acontecer.
fmea-deteccao = Detecção
fmea-deteccao_ajuda = O que existe hoje para pegar a falha antes de ela chegar ao cliente.
fmea-d = Detecção (D)
fmea-d_ajuda = A chance de o controle deixar passar. 1: pega sempre. 4 a 6: pega na maioria das vezes. 7 e 8: pega às vezes. 9 e 10: não há controle, ou ele não pega.
fmea-controles = Controles
fmea-passo_acao = O que fazer
fmea-passo_acao_ajuda = A ação que reduz a ocorrência ou melhora a detecção, quem faz e até quando.
fmea-pede_acao = Prioridade alta: escreva a ação recomendada, ou por que os controles de hoje bastam.
fmea-acao = Ação recomendada
fmea-acao_ajuda = O que fazer para a falha acontecer menos ou ser pega antes.
fmea-responsavel = Responsável
fmea-prazo = Prazo
fmea-passo_depois = Depois da ação
fmea-passo_depois_ajuda = O que foi feito e as notas revistas. Deixe em branco a nota que não mudou.
fmea-acao_tomada = Ação tomada
fmea-acao_tomada_ajuda = O que foi feito de fato.
fmea-s2 = S revista
fmea-o2 = O revista
fmea-d2 = D revista
fmea-revista_ajuda = A nota depois da ação. Em branco: a de antes continua valendo.
fmea-ligacoes = Ligações
fmea-requisito = Requisito
fmea-requisito_ajuda = O requisito que deixa de ser atendido quando esta falha acontece.
fmea-caracteristica = Característica
fmea-caracteristica_ajuda = A característica crítica que controla esta falha no processo.
fmea-criar_car = Criar característica
fmea-criar_car_ajuda = Cria a característica crítica que controla esta falha, na operação e no item da linha. O nominal e os limites são preenchidos na tela Características.
fmea-critica_sem_controle = Severidade 9 ou 10: esta falha pede uma característica crítica que a controle.
fmea-car_criada = Característica criada. Preencha o nominal e os limites na tela Características.
fmea-linhas = Linhas
fmea-rel_legenda = NPR = S × O × D. A prioridade de ação olha primeiro a severidade, depois a ocorrência e a detecção; as linhas vêm na ordem de agir.
ex-fmea_f1 = Sustentar o ciclista
ex-fmea_m1 = Trinca na solda do quadro
ex-fmea_e1 = O quadro quebra em uso e o ciclista cai
ex-fmea_c1 = Cordão de solda fino demais
ex-fmea_p1 = Especificação do cordão de 3 mm
ex-fmea_d1 = Ensaio de fadiga no protótipo
ex-fmea_a1 = Ensaiar três quadros até 100 mil ciclos
ex-fmea_f2 = Frear na chuva
ex-fmea_m2 = Frenagem longa em pista molhada
ex-fmea_e2 = A bicicleta não para a tempo
ex-fmea_c2 = Sapata de freio endurece com o frio
ex-fmea_m3 = Cordão com porosidade
ex-fmea_e3 = Solda fraca: o quadro é reprovado no ensaio
ex-fmea_c3 = Tubo com óleo do corte
ex-fmea_p3 = Limpeza dos tubos antes da solda
ex-fmea_d3 = Inspeção visual de todas as peças
ex-fmea_a3 = Lavar os tubos em desengraxante
ex-fmea_t3 = Lavadora instalada antes da solda
ex-fmea_m4 = Tubo cortado fora do comprimento
ex-fmea_c4 = Batente da serra desregulado
ex-fmea_p4 = Conferir o batente a cada troca
ex-fmea_d4 = Gabarito passa-não-passa

## a linha não serial: estações em paralelo, desvios, retrabalho e refugo
rot-rede = Estações em paralelo e desvios
rot-paralelas_ajuda = Uma estação em paralelo é outro posto que faz a mesma operação, com o tempo dele. A peça vai para o que estiver livre, e os postos dividem a mesma fila.
rot-nova_paralela = Estação em paralelo
rot-retrabalho = Retrabalho
rot-retrabalho_ajuda = A parte das peças que volta depois desta operação, para refazer.
rot-volta_para = volta para
rot-volta_esta = esta operação
rot-refugo = Refugo
rot-refugo_ajuda = A parte das peças que sai da linha depois desta operação.
sim-paralelo = em paralelo
sim-volta = volta { $pct } % para { $recurso }
sim-refugo_pct = refugo { $pct } %
sim-kpi_refugo = Refugo por corrida
sim-kpi_refugo_det = { $pct } % do que chegou
sim-mesma_fila = mesma fila
sim-paralela_de = em paralelo com { $recurso }
sim-exemplo_rede = Exemplo com desvios
sim-rede_ajuda = A linha não é em série: cada seta mostra por onde uma variante segue, e a carga conta só quem passa por cada posto, com as voltas do retrabalho.
exp-desvio_demais = { $fluxo }: em { $operacao }, o retrabalho e o refugo somam mais de 95 %; foram reduzidos para 95 %.
exr-cadeira = Cadeira de escritório
exr-estrutura = Estrutura
exr-braco = Braço
exr-assento = Assento
exr-sem_braco = Sem braço
exr-com_braco = Com braço
exr-op_soldar = Soldar estrutura
exr-op_pintar = Pintar
exr-op_injetar = Injetar braço
exr-op_inspecionar = Inspecionar
exr-rec_solda2 = Solda 2
exr-rec_cabine = Cabine de pintura
exr-rec_injetora = Injetora
exr-rec_inspecao = Inspeção

## A montagem em paralelo: os componentes feitos ao mesmo tempo e a junção
sim-montagem = Os componentes são feitos
sim-montagem_serie = um depois do outro
sim-montagem_paralelo = ao mesmo tempo, e se juntam na montagem
sim-montagem_ajuda = Um depois do outro: a mesma peça passa pelo roteiro de cada componente e depois pelo do produto. Ao mesmo tempo: cada componente com roteiro tem a linha dele, nas quantidades da estrutura, e todos se juntam antes da primeira operação do item que os recebe.
sim-junta = junta { $itens }
sim-refugo_repoe = refugo { $pct } %, com reposição
sim-kpi_repostas = Peças repostas por corrida
sim-kpi_repostas_det = componentes refugados e feitos de novo
sim-juncao_ajuda = Montagem em paralelo: cada componente com roteiro tem a linha dele, que começa quando o pedido chega (na chegada, ou no círculo pequeno). O losango marca onde as peças se juntam, nas quantidades da estrutura. A carga conta as quantidades e as peças repostas.
rel-juncao = Montagem em paralelo
rel-juncao_item = Item montado
rel-juncao_recebe = Junta
rel-juncao_antes = Antes de
exp-quantidade_inteira = { $fluxo }: { $item } entra { $quantidade } vezes na estrutura; a junção usa { $usada }.
exp-volta_outro_trecho = { $fluxo }: o retrabalho de { $operacao } voltaria para a linha de outro componente; com a montagem em paralelo, ele refaz a própria operação.

## A montagem em paralelo num modelo que já existe
exp-juncao_fora_do_modelo = O modelo não tem a montagem em paralelo: os tempos foram gravados como na linha em série. Gere o modelo de novo para ter a junção.
exp-juncao_so_no_modelo = O modelo tem a montagem em paralelo e o produto não: os tempos foram gravados como na linha em série. Gere o modelo de novo.
exp-juncao_diferente = { $objeto }: a junção do modelo não é a do produto; as quantidades da junção ficaram como estavam. Gere o modelo de novo.

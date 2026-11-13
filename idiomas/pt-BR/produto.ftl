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
app-aberto = Projeto aberto: { $pasta }
app-nao_abriu = Não foi possível abrir { $pasta }: { $erro }
app-gravado = gravado
app-gravando = gravando…
app-revisao_n = revisão { $n }
app-revisao_gravada = Revisão { $n } gravada.
app-gravar_revisao = Gravar revisão
app-gravar_revisao_ajuda = Guarda uma cópia do projeto como está agora, que nunca muda (na pasta revisoes).

## abertura

ab-abrir = Abrir projeto
ab-abrir_ajuda = Escolha a pasta de um projeto de produto que já existe.
ab-novo = Novo projeto
ab-novo_ajuda = Crie uma pasta nova para um produto, com as fases padrão.
ab-continuar = Continuar
ab-continuar_ajuda = Volte ao projeto aberto.
ab-nada_aberto_ainda = Nenhum projeto aberto ainda.
ab-precisa_nome = Escreva o seu nome antes.
ab-recentes = Projetos recentes
ab-onde_explicacao = Cada projeto é uma pasta com o arquivo produto.json e as revisões. A pasta pode ficar no Google Drive para a equipe ver o mesmo projeto.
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
req-explicacao = O que o produto precisa atender, de onde vem e como se prova. Um requisito novo entra abaixo do escolhido.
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
req-ver_metodo = Método
req-ver_descricao = Descrição
req-ver_spec = Verifica
req-ver_todo = o requisito todo
req-ver_resultado = Resultado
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
ras-cobertura = Verificados: { $pct }%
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
qfd-explicacao = O que o cliente quer (linhas, com peso de 1 a 5) contra as características técnicas (colunas). Clique numa célula para trocar a relação.
qfd-nova_necessidade = Nova necessidade
qfd-nova_tecnica = Nova característica técnica
qfd-trazer_requisitos = Trazer requisitos do cliente
qfd-trazer_ajuda = Cria uma linha para cada requisito do cliente que ainda não está aqui.
qfd-legenda = ● forte (9)   ○ média (3)   fraca (1)   · nenhuma.   ▲ aumentar   ◎ alvo   ▼ diminuir
qfd-vazio = Crie ao menos uma necessidade e uma característica técnica.
qfd-necessidade = Necessidade do cliente
qfd-peso = Peso
qfd-tecnica_dica = característica
qfd-necessidade_dica = necessidade
qfd-fraca = Nenhuma característica técnica atende bem esta necessidade.
qfd-importancia = Importância

## fases.rs

fas-titulo = Fases e portões
fas-explicacao = Cada fase termina num portão. Com as entregas feitas, o checklist completo e os aprovadores de acordo, o portão decide: seguir, segurar, voltar ou parar.
fas-vazio = Nenhuma fase. Crie a primeira.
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
fas-remover_fase = Remover esta fase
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
fas-registrar_decisao = Registrar decisão
fas-decisao_registrada = Decisão do portão registrada.
fas-linha_do_tempo = Linha do tempo
fas-sem_decisoes = Nenhuma decisão de portão ainda.

## estrutura.rs

est-titulo = Estrutura do produto
est-explicacao = Os itens e a lista de materiais em vários níveis. Um item novo entra como componente do item escolhido.
est-novo_dica = nome do item novo
est-adicionar = Adicionar item
est-vazio = Nenhum item ainda. Comece pelo produto.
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
est-nivel = Nível
est-item = Item
est-qtd_por_unidade = Quantidade

## variantes

var-titulo = Variantes
var-explicacao = O mesmo produto com opções: componentes trocados, tirados ou a mais. A demanda diz quanto de cada uma entra na simulação.
var-nova_dica = nome da variante
var-adicionar = Adicionar variante
var-sem_produto = Crie antes um item do tipo produto na Estrutura.
var-vazio = Nenhuma variante: a simulação usa cada produto como está.
var-nome = Nome
var-produto = Produto
var-demanda = Demanda
var-pct = { $pct }% da demanda
var-trocas = Trocas
var-tirar = (tirar)
var-nova_troca = Nova troca
var-novo_extra = Componente a mais
var-excluir = Excluir variante

## roteiros.rs

rot-titulo = Roteiros
rot-explicacao = As operações de cada item, na ordem. O recurso vira um processador no modelo do UTSim; recursos com o mesmo nome são o mesmo posto.
rot-sem_itens = Crie antes os itens na Estrutura.
rot-item = Item:
rot-nova_operacao = Nova operação
rot-operacao_n = Operação { $n }
rot-vazio = Este item ainda não tem operações.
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
car-vazio = Nenhuma característica ainda.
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
sim-explicacao = Os roteiros viram uma linha no UTSim: uma fila e um processador por recurso, um tipo de item por variante e as características nos nós.
sim-linha = A linha
sim-recurso = Recurso
sim-capacidade = Capacidade
sim-tempo_de = Tempo médio: { $nome }
sim-mistura = A chegada mistura as variantes pela demanda. Uma variante que não passa por um recurso tem tempo zero nele.
sim-corrida = A corrida
sim-intervalo = Intervalo médio entre chegadas
sim-duracao = Duração
sim-aquecimento = Aquecimento
sim-replicacoes = Replicações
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

## app.rs

app-subtitulo = Product development
app-inicio = Home
app-abra_um_projeto = Open a project on Home.
app-grupo_requisitos = Requirements
app-requisitos = Requirements
app-rastreabilidade = Traceability
app-mudancas = Change requests
app-qfd = House of quality
app-grupo_fases = Phases
app-fases = Phases and gates
app-grupo_produto = Product
app-estrutura = Structure
app-variantes = Variants
app-roteiros = Routings
app-caracteristicas = Characteristics
app-grupo_simulacao = Simulation
app-simulacao = For the simulation
app-fase_atual = Phase: { $fase }
app-aberto = Project open: { $pasta }
app-nao_abriu = Could not open { $pasta }: { $erro }
app-gravado = saved
app-gravando = saving…
app-revisao_n = revision { $n }
app-revisao_gravada = Revision { $n } saved.
app-gravar_revisao = Save revision
app-gravar_revisao_ajuda = Keeps a copy of the project as it is now, which never changes (in the revisoes folder).

## abertura

ab-abrir = Open project
ab-abrir_ajuda = Choose the folder of an existing product project.
ab-novo = New project
ab-novo_ajuda = Create a new folder for a product, with the default phases.
ab-continuar = Continue
ab-continuar_ajuda = Go back to the open project.
ab-nada_aberto_ainda = No project open yet.
ab-precisa_nome = Enter your name first.
ab-recentes = Recent projects
ab-onde_explicacao = Each project is a folder with the produto.json file and the revisions. The folder can live on Google Drive so the team sees the same project.
ab-seu_nome = Your name:
ab-escolha_pasta = Choose the project folder
ab-nome_do_produto = Product name
ab-pasta = Folder
ab-sera_criada = This folder will be created: { $pasta }
ab-criar = Create
ab-o_que_fazer = What do you want to do?
ab-onde_salvo = Where it is saved
ab-nada_aberto = Nothing open yet.
ab-nada_aberto_texto = Whatever you open or create shows up here, to come back with one click.
ab-aberto_agora = Open now:
ab-mostrar_no_explorador = Show in file explorer
ab-abrir_recente = Open
ab-nao_encontrada = not found
ab-tirar_da_lista = Remove from list
ab-procurar = Browse…
ab-procurar_ajuda = Opens the file explorer to choose.
ab-dica_pasta = folder: type or click Browse…
ab-dica_arquivo = file: type or click Browse…
ab-todos_os_arquivos = All files

## fases padrão

fase-ideia = Idea
fase-ideia_objetivo = Opportunity and scope
fase-ideia_c1 = Problem or opportunity described
fase-ideia_c2 = Target customer defined
fase-conceito = Concept
fase-conceito_objetivo = Requirements and chosen concept
fase-conceito_c1 = Customer requirements approved
fase-conceito_c2 = Concept chosen
fase-projeto = Design
fase-projeto_objetivo = Structure, specifications and process
fase-projeto_c1 = Product structure complete
fase-projeto_c2 = Routings defined
fase-validacao = Validation
fase-validacao_objetivo = Prototype, tests and process validated
fase-validacao_c1 = Verifications passed
fase-validacao_c2 = Process capability checked
fase-lancamento = Launch
fase-lancamento_objetivo = Production and market
fase-lancamento_c1 = Control plan released
fase-lancamento_c2 = Pilot production completed

## listas

tipo-cliente = Customer
tipo-tecnico = Technical
tipo-regulatorio = Regulatory
tipo-seguranca = Safety
tipo-qualidade = Quality
prio-deve = Must have
prio-deveria = Should have
prio-poderia = Could have
prio-nao_agora = Not now
estado-rascunho = draft
estado-proposto = proposed
estado-aprovado = approved
estado-implementado = implemented
estado-verificado = verified
estado-rejeitado = rejected
metodo-teste = Test
metodo-inspecao = Inspection
metodo-analise = Analysis
metodo-demonstracao = Demonstration
resultado-pendente = pending
resultado-passou = passed
resultado-falhou = failed
pedido-aberto = open
pedido-aprovado = approved
pedido-rejeitado = rejected
decisao-seguir = Go
decisao-segurar = Hold
decisao-voltar = Recycle
decisao-parar = Stop
item-produto = Product
item-montagem = Assembly
item-peca = Part
item-materia_prima = Raw material
item-comprado = Purchased
classe-critica = Critical
classe-maior = Major
classe-menor = Minor
dist-constante = Constant
dist-uniforme = Uniform
dist-triangular = Triangular
dist-normal = Normal
dist-exponencial = Exponential
dist-lognormal = Lognormal
dist-outra = Other
dist-min = min
dist-max = max
dist-moda = mode
dist-media = mean
dist-desvio = std dev

## requisitos.rs

req-titulo = Requirements
req-explicacao = What the product must meet, where it comes from and how it is proven. A new requirement goes below the selected one.
req-novo_dica = new requirement title
req-adicionar = Add
req-filtro = Show:
req-todos = All
req-vazio = No requirements yet. Choose the type, type the title and click Add.
req-escolha = Choose a requirement from the list.
req-congelado = Approved: the text only changes through a change request.
req-campo_titulo = Title
req-campo_tipo = Type
req-campo_prioridade = Priority
req-campo_pai = Below
req-sem_pai = (at the top)
req-campo_fonte = Source
req-campo_texto = Description
req-campo_criterio = Acceptance criterion
req-campo_estado = Status
req-excluir = Delete requirement
req-especificacoes = Specifications
req-spec_descricao = Description
req-spec_alvo = Target
req-spec_lie = LSL
req-spec_lse = USL
req-spec_unidade = Unit
req-spec_caracteristica = Characteristic
req-nova_spec = New specification
req-verificacoes = Verifications
req-ver_metodo = Method
req-ver_descricao = Description
req-ver_spec = Verifies
req-ver_todo = the whole requirement
req-ver_resultado = Result
req-ver_data = Date
req-ver_responsavel = Owner
req-nova_verif = New verification
req-historico = History
req-sem_historico = No changes recorded.
req-resumo_dica = what changed
req-registrar = Record change
req-registrado = Change recorded: version { $versao }.

## pedidos de mudança

pm-titulo = Change requests
pm-explicacao = An approved requirement only changes through an approved request. Approving raises the version of the marked requirements and sets each back to proposed.
pm-novo_dica = request title
pm-abrir = Open request
pm-vazio = No change requests.
pm-aberto_por = Opened by { $autor } on { $data }
pm-motivo = Reason
pm-impacto = Impact (cost, schedule, process, suppliers)
pm-requisitos = Affected requirements
pm-aprovar = Approve
pm-rejeitar = Reject
pm-decidido = Decided by { $quem } on { $data }
pm-decisao_registrada = Decision recorded.

## rastreabilidade

ras-titulo = Traceability
ras-explicacao = Requirement → specification → verification. Click a requirement to edit it.
ras-cobertura = Verified: { $pct }%
ras-sem_spec = Without specification: { $n }
ras-sem_verif = Specifications without verification: { $n }
ras-com_falha = With failures: { $n }
ras-requisito = Requirement
ras-estado = Status
ras-especificacao = Specification
ras-verificacao = Verification
ras-falta_spec = needs a specification
ras-falta_verif = needs verification

## qfd.rs

qfd-titulo = House of quality (QFD)
qfd-explicacao = What the customer wants (rows, weighted 1 to 5) against the technical characteristics (columns). Click a cell to change the relationship.
qfd-nova_necessidade = New need
qfd-nova_tecnica = New technical characteristic
qfd-trazer_requisitos = Bring in customer requirements
qfd-trazer_ajuda = Creates a row for each customer requirement that is not here yet.
qfd-legenda = ● strong (9)   ○ medium (3)   weak (1)   · none.   ▲ increase   ◎ target   ▼ decrease
qfd-vazio = Create at least one need and one technical characteristic.
qfd-necessidade = Customer need
qfd-peso = Weight
qfd-tecnica_dica = characteristic
qfd-necessidade_dica = need
qfd-fraca = No technical characteristic meets this need well.
qfd-importancia = Importance

## fases.rs

fas-titulo = Phases and gates
fas-explicacao = Each phase ends at a gate. With the deliverables done, the checklist complete and the approvers in agreement, the gate decides: go, hold, recycle or stop.
fas-vazio = No phases. Create the first one.
fas-concluida = completed
fas-em_andamento = in progress
fas-a_fazer = to do
fas-nova_fase = New phase
fas-fase_n = Phase { $n }
fas-projeto_concluido = Project completed.
fas-projeto_parado = Project stopped.
fas-fase_titulo = Phase { $n }: { $nome }
fas-nome = Name
fas-objetivo = Objective
fas-inicio = Planned start
fas-fim = Planned end
fas-entregas = Deliverables
fas-entrega_dica = deliverable
fas-responsavel = owner
fas-documento = where it is
fas-nova_entrega = New deliverable
fas-checklist = Checklist
fas-novo_item = New item
fas-aprovadores = Approvers
fas-aprovador_dica = name or area
fas-aprovou = approved
fas-novo_aprovador = New approver
fas-remover_fase = Remove this phase
fas-portao = Gate
fas-sem_pendencias = Nothing pending: ready to go.
fas-pendencias = { $n ->
    [one] 1 thing missing:
   *[other] { $n } things missing:
}
fas-pend_entrega = deliverable: { $nome }
fas-pend_checklist = checklist: { $nome }
fas-pend_aprovador = approval: { $nome }
fas-justificativa = justification
fas-registrar_decisao = Record decision
fas-decisao_registrada = Gate decision recorded.
fas-linha_do_tempo = Timeline
fas-sem_decisoes = No gate decisions yet.

## estrutura.rs

est-titulo = Product structure
est-explicacao = The items and the multi-level bill of materials. A new item goes in as a component of the selected item.
est-novo_dica = new item name
est-adicionar = Add item
est-vazio = No items yet. Start with the product.
est-escolha = Choose an item from the list.
est-codigo = Code
est-nome = Name
est-tipo = Type
est-unidade = Unit
est-cor = 3D color
est-componentes = Components (per unit)
est-escolha_componente = choose the component
est-por_componente = Add component
est-excluir = Delete item
est-explosao = Explosion (quantity per product unit)
est-nivel = Level
est-item = Item
est-qtd_por_unidade = Quantity

## variantes

var-titulo = Variants
var-explicacao = The same product with options: components swapped, removed or added. Demand says how much of each goes into the simulation.
var-nova_dica = variant name
var-adicionar = Add variant
var-sem_produto = First create an item of type product in Structure.
var-vazio = No variants: the simulation uses each product as it is.
var-nome = Name
var-produto = Product
var-demanda = Demand
var-pct = { $pct }% of demand
var-trocas = Swaps
var-tirar = (remove)
var-nova_troca = New swap
var-novo_extra = Extra component
var-excluir = Delete variant

## roteiros.rs

rot-titulo = Routings
rot-explicacao = The operations of each item, in order. The resource becomes a processor in the UTSim model; resources with the same name are the same workstation.
rot-sem_itens = First create the items in Structure.
rot-item = Item:
rot-nova_operacao = New operation
rot-operacao_n = Operation { $n }
rot-vazio = This item has no operations yet.
rot-sequencia = Sequence
rot-nome = Name
rot-recurso = Resource
rot-recurso_dica = workstation or machine
rot-capacidade = Capacity
rot-tempo = Process time
rot-setup = Setup
rot-tempos_variante = Own times per variant
rot-excluir = Delete operation

## características

car-titulo = Critical characteristics
car-explicacao = Product measurements with limits. When linked to an operation, they go to the node in the model and Quality reads them from there.
car-nova = New characteristic
car-vazio = No characteristics yet.
car-nome = Name
car-nominal = Nominal
car-lie = LSL
car-lse = USL
car-unidade = Unit
car-classe = Class
car-item = Item
car-operacao = Operation
car-desvio = Std dev
car-desvio_ajuda = The expected standard deviation of the process. Zero: one eighth of the tolerance (Cp 1.33).
car-problema = { $nome }: { $problema }
car-prob_sem_nome = unnamed
car-prob_limites = the LSL must be less than the USL
car-prob_nominal = the nominal is outside the limits

## simulacao.rs

sim-titulo = For the simulation
sim-explicacao = The routings become a line in UTSim: one queue and one processor per resource, one item type per variant and the characteristics on the nodes.
sim-linha = The line
sim-recurso = Resource
sim-capacidade = Capacity
sim-tempo_de = Mean time: { $nome }
sim-mistura = Arrivals mix the variants according to demand. A variant that does not go through a resource has zero time on it.
sim-corrida = The run
sim-intervalo = Mean time between arrivals
sim-duracao = Duration
sim-aquecimento = Warm-up
sim-replicacoes = Replications
sim-gerar_titulo = Generate a new model
sim-gerar = Generate model
sim-gerar_ajuda = Writes a .ron file that UTSim opens (replaces the file if it already exists).
sim-gerado = Model saved to { $arquivo }.
sim-atualizar_titulo = Update an existing model
sim-atualizar_explicacao = Writes the times, capacities, setups and characteristics to the processors with the same name. The layout and the rest of the model stay as they are.
sim-atualizar = Update model
sim-atualizado = Model updated: { $arquivo }.
sim-avisos = Warnings
sim-filtro_ron = UTSim model (.ron)

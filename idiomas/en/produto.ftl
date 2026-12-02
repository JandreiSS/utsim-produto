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
app-nao_abriu = Could not open { $pasta }: { $erro }
app-revisao_n = revision { $n }
app-revisao_gravada = Revision { $n } saved.
app-gravar_revisao = Save revision
app-gravar_revisao_ajuda = Keeps a copy of the project as it is now, which never changes (in the revisoes folder). Shortcut: Ctrl+R.

## abertura

ab-abrir = Open project
ab-abrir_ajuda = Choose the folder of an existing product project.
ab-novo = New project
ab-novo_ajuda = Start a blank project. You save whenever you like.
ab-continuar = Continue
ab-continuar_ajuda = Go back to what is open.
ab-nada_aberto_ainda = No project open yet.
ab-precisa_nome = Enter your name first.
ab-recentes = Recent projects and studies
ab-onde_explicacao = A project is a folder with the produto.json file, the revisions and the journal; it can live on Google Drive so the team sees the same project. The study of one tool is a single file.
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
req-explicacao = What the product must meet. Start with what the customer wants; a new technical requirement goes below the selected one.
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
req-ver_descricao = Description
req-ver_spec = Verifies
req-ver_todo = the whole requirement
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
ras-cobertura = Verified: { $pct } %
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
qfd-explicacao = What the customer wants (rows) against how the product meets it (columns). Click the drawing to edit: the cells, the roof, the arrows, the weight and the rating.
qfd-nova_necessidade = Need
qfd-nova_tecnica = Technical characteristic
qfd-trazer_requisitos = Bring in customer requirements
qfd-trazer_ajuda = Creates a row for each customer requirement that is not in the house yet.
qfd-exemplo = See an example
qfd-vazio_titulo = Build the house of quality
qfd-vazio_texto = Start with the customer needs, or bring in the customer requirements you already wrote. Then add the technical characteristics that meet them.
qfd-nosso_produto = Our product
qfd-avaliando = Rating:
qfd-meta = Goal
qfd-concorrente_dica = competitor
qfd-novo_concorrente = Add competitor
qfd-correlacoes = Correlations
qfd-correlacao_entre = { $a } × { $b }: click to change (++, +, −, −−, none)
qfd-sentido_ajuda = Direction of improvement: click to change (increase, on target, decrease).
qfd-sem_nome = (unnamed)
qfd-solta = No need is linked to this characteristic.
qfd-clique_editar = Click to edit; drag to change the order.
qfd-avaliacao = Competitive assessment
qfd-peso_ajuda = Weight from 1 to 5: click adds, right-click subtracts.
qfd-necessidade = Customer need
qfd-necessidade_dica = need
qfd-peso = Weight
qfd-tecnica = Technical characteristic
qfd-tecnica_dica = characteristic
qfd-unidade = Unit
qfd-alvo = Target
qfd-importancia = Importance
qfd-importancia_relativa = Relative importance
qfd-ordem = Rank
qfd-dificuldade = Difficulty
qfd-dificuldade_ajuda = Technical difficulty from 0 to 5: click to change.
qfd-fraca = No technical characteristic meets this need well.
qfd-dica_editar = Click a need or a technical characteristic to edit the text, the target and the difficulty.
qfd-tirar = Remove
qfd-concorrentes = Products rated:
qfd-forte = strong (9)
qfd-media = medium (3)
qfd-fraca_rel = weak (1)
qfd-aumentar = increase
qfd-no_alvo = on target
qfd-diminuir = decrease
qfd-dica_cliques = Click changes the symbol; right-click on a cell clears it. In the assessment, click the score of whoever is chosen in "Rating".
qfd-celula = { $nec } × { $tec }: { $forca } · weight { $peso } → { $pontos }
qfd-ex_n1 = Light to carry
qfd-ex_n2 = Drop resistant
qfd-ex_n3 = Comfortable to hold
qfd-ex_n4 = Affordable price
qfd-ex_t1 = Mass
qfd-ex_t2 = Wall thickness
qfd-ex_t3 = Grip radius
qfd-ex_t4 = Material cost
qfd-ex_concorrente = Competitor A

## fases.rs

fas-titulo = Phases and gates
fas-explicacao = Each phase ends at a gate. With the deliverables done, the checklist complete and the approvers in agreement, the gate decides: go, hold, recycle or stop.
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
fas-remover_fase = Delete phase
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
fas-seguir_bloqueado = Clear the gate items before going on.
fas-decisao_registrada = Gate decision recorded.
fas-linha_do_tempo = Timeline
fas-sem_decisoes = No gate decisions yet.

## estrutura.rs

est-titulo = Product structure
est-explicacao = The items and the multi-level bill of materials. A new item goes in as a component of the selected item.
est-novo_dica = new item name
est-adicionar = Add item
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

## variantes

var-titulo = Variants
var-explicacao = The same product with options: components swapped, removed or added. Demand says how much of each goes into the simulation.
var-nova_dica = variant name
var-adicionar = Add variant
var-sem_produto = First create an item of type product in Structure.
var-vazio = No variants: the simulation uses each product as it is. A variant is the same product with a component swapped, removed or added.
var-nome = Name
var-produto = Product
var-demanda = Demand
var-pct = { $pct } % of demand
var-trocas = Swaps
var-tirar = (remove)
var-nova_troca = New swap
var-novo_extra = Extra component
var-excluir = Delete variant

## roteiros.rs

rot-titulo = Routings
rot-explicacao = The operations of each item, in order. The resource becomes a processor in the UTSim model; resources with the same name are the same workstation.
rot-sem_itens = A routing belongs to an item of the product. Create the first one here and name it; the other items live in Structure.
rot-item = Item:
rot-nova_operacao = New operation
rot-operacao_n = Operation { $n }
rot-vazio = This item has no operations yet. Each operation has a resource (station or machine) and a time.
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
car-vazio = No characteristics yet. A characteristic is a measurement of the product with limits, such as a length of 500 ± 2 mm.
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
sim-explicacao = The routings become a line: one queue per station, one item type per variant and the characteristics on the nodes. Each variant follows its own routing, with the parallel stations, the rework and the scrap. Simulate right here, or generate the model to open in UTSim.
sim-linha = The line
sim-recurso = Resource
sim-capacidade = Capacity
sim-tempo_de = Mean time: { $nome }
sim-mistura = The arrival mixes the variants by demand. Each variant follows its own routing: it does not join the queue of a resource it does not use.
sim-corrida = The run
sim-intervalo = Mean time between arrivals
sim-duracao = Duration
sim-aquecimento = Warm-up
sim-replicacoes = Replications
sim-unidade_tempo = Interval, duration and warm-up are in the same time unit as the routings. The model does not fix the unit: pick one (seconds, for example) and use it everywhere.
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

## atalhos, exemplo e estados vazios

app-atalhos = Shortcuts
app-atalhos_ajuda = Ctrl+S saves. Ctrl+Shift+S saves as. Ctrl+R saves a revision. Ctrl+Z undoes; Ctrl+Y or Ctrl+Shift+Z redoes. Ctrl+1 to Ctrl+9 switch screens, in the order of the bar.
app-gravado_agora = Saved.
app-carregar_exemplo = Load the bicycle example
ab-fases = Phases
req-vazio_titulo = Write the first requirement
req-vazio_texto = Start with what the customer wants. Then break it down into technical, regulatory, safety and quality requirements, each below the one it came from.
req-primeiro = First requirement
req-novo_titulo = New requirement
req-soltar_topo = Drop here to move to the top
req-dica_arrastar = Drag onto another requirement to put it below that one. With Shift, it goes right before it, at the same level.
req-movido = Requirement moved.
pm-vazio_titulo = No change requests
est-vazio_titulo = Build the product structure
est-vazio_texto = Create the product and the items that make it up: assemblies, parts, raw materials and purchased items. Drag an item onto another to make it a component.
est-primeiro_produto = Create the product
est-novo_produto = New product
est-soltar_aqui = Drop here to add as a component
est-dica_arrastar = Drag onto another item to make it a component of that item.
est-posto_em = { $item } was added to { $pai }.
var-vazio_titulo = No variants
rot-vazio_titulo = No operations
rot-sem_itens_titulo = No items
car-vazio_titulo = No characteristics
fas-vazio_titulo = Choose the project phases
fas-vazio_texto = Use the default template (Idea, Concept, Design, Validation, Launch), APQP, or build your own phase by phase.
fas-usar_padrao = Default template
fas-usar_apqp = APQP template
fas-apqp_ajuda = The five phases of advanced product quality planning, with the checklist of each.
fas-trocar_modelo = Change the template:
fas-dica_arrastar = Drag a phase that has not started to change the order.

## modelo APQP

apqp-1 = Plan and define
apqp-1_objetivo = Voice of the customer, goals and program plan
apqp-1_c1 = Design and reliability goals defined
apqp-1_c2 = Preliminary list of special characteristics
apqp-1_c3 = Program plan and schedule approved
apqp-2 = Product design and development
apqp-2_objetivo = Drawings, specifications and design verification
apqp-2_c1 = Design FMEA done
apqp-2_c2 = Drawings and specifications released
apqp-2_c3 = Design verification completed
apqp-3 = Process design and development
apqp-3_objetivo = Process flow, layout and pre-launch control plan
apqp-3_c1 = Process flow chart ready
apqp-3_c2 = Process FMEA done
apqp-3_c3 = Pre-launch control plan
apqp-4 = Product and process validation
apqp-4_objetivo = Pilot run, capability and part approval
apqp-4_c1 = Pilot run produced
apqp-4_c2 = Capability and measurement studies approved
apqp-4_c3 = Production part approval
apqp-5 = Feedback, assessment and corrective action
apqp-5_objetivo = Less variation, satisfied customer, lessons learned
apqp-5_c1 = Production control plan in use
apqp-5_c2 = Lessons learned recorded

## exemplo da bicicleta

ex-bicicleta = City bicycle
ex-quadro = Frame
ex-roda26 = 26-inch wheel
ex-roda29 = 29-inch wheel
ex-raio = Spoke
ex-tubo = Aluminum tube
ex-aro26 = 26-inch rim
ex-aro29 = 29-inch rim
ex-op_corte = Cut tubes
ex-op_solda = Weld frame
ex-op_raiar = Lace wheel
ex-op_montar = Final assembly
ex-rec_serra = Saw
ex-rec_solda = Welding
ex-rec_rodas = Wheels
ex-rec_montagem = Assembly
ex-car_comprimento = Frame length
ex-car_solda = Weld bead
ex-req_leve = Light enough to carry on the shoulder
ex-req_massa = Total mass up to 12 kg
ex-req_freio = Brake safely in the rain
ex-req_norma = Meet the bicycle standard
ex-req_quadro = Frame within tolerance
ex-fonte_cliente = Survey of city cyclists
ex-criterio_leve = 8 out of 10 people lift it without effort
ex-spec_massa = Mass of the assembled bicycle
ex-spec_freio = Braking distance at 25 km/h, wet track
ex-ver_balanca = Weighing on a calibrated scale
ex-ver_pista = Wet track test
ex-entrega_pesquisa = Market research
ex-entrega_caso = Business case
ex-diretoria = Board
sim-chegada = Arrival
sim-a_cada = every { $t }
sim-saida = Exit
sim-carga = load { $pct } %
sim-gargalo = bottleneck
sim-carga_ajuda = The load is estimated from the mean times, weighted by demand, over the capacity and the time between arrivals. Above 100 %, the queue grows without limit; the simulation shows the variation.

## rodada de acabamento

est-arraste_para_ca = Drag an item from the list here
qfd-conflito = { $a } and { $b } pull in opposite directions: improving one worsens the other.
qfd-legenda_titulo = Symbols
req-cancelar = Cancel
req-confirmar_excluir = Delete this requirement? Its children move to the top.
req-contagem = { $spec } spec. · { $ok }/{ $ver } verif.
req-contagem_ajuda = Specifications, and verifications passed out of the total.
req-excluir_ajuda = Asks for confirmation before deleting.
req-sec_identificacao = Identification
req-sem_spec = No specification yet. State the requirement in numbers: target, limits and unit.
req-sem_verif = No verification yet. Say how this requirement will be proven: test, inspection, analysis or demonstration.
req-spec_descricao_dica = what is measured
req-spec_vazio_ajuda = Target, LSL and USL: leave empty what does not apply.

## integração e datas

data-dica = YYYY-MM-DD
data-invalida = Invalid date. Use YYYY-MM-DD (or DD/MM/YYYY).
data-antes = This date is before {"{"}limite{"}"}.
est-sec_identificacao = Identification
est-confirmar_excluir = Delete this item? It also leaves the lists, the variants and the routings.
int-no_aberto = Opened from simulator node { $no }: the routing of the item that goes through it.
int-no_sem_roteiro = No routing of this project goes through resource { $no }.
int-sem_qualidade = UTSim Qualidade is not installed on this computer: install it from the UTSim launcher.
int-qualidade = Quality
int-qualidade_ajuda = Opens UTSim Qualidade on this operation’s node, in the last generated or updated model. When it closes, the capability study comes back with the Cpk.
int-qualidade_sem_operacao = First choose the operation where the characteristic is measured.
int-qualidade_sem_modelo = First generate or update the model on the For the simulation screen.
int-qualidade_aberta = UTSim Qualidade opened on node { $no }.

## diário, assinaturas e modelo ligado

app-grupo_equipe = Team
app-diario = Journal
dia-chegou = Changes from other people arrived.
dia-titulo = Journal
dia-explicacao = Several people can edit this project at the same time, each on their own computer, with the folder on Google Drive. Each save becomes a new file, signed with the key of whoever saved it; the app merges everyone’s saves every few seconds. Changes to the same field: the most recent one wins.
dia-confere = Everything checks out
dia-resumo = { $lotes } saves by { $pessoas } people, all signed by whoever saved them. { $selos } gate signatures.
dia-problemas = Something does not check out
dia-selos_ruins = { $n ->
    [one] A gate signature does not check out (the file was edited).
   *[other] { $n } gate signatures do not check out (the files were edited).
}
dia-problemas_ajuda = A save that does not check out is left out of the project. This reveals a change made outside the app but does not prevent it, and it is not a legally valid signature.
dia-pendentes = { $n ->
    [one] One file is still arriving through sync.
   *[other] { $n } files are still arriving through sync.
}
dia-pessoas = People
dia-ninguem = Nobody has saved yet.
dia-voce = you
dia-n_lotes = { $n ->
    [one] 1 save
   *[other] { $n } saves
}
dia-ultima = last on { $quando }
dia-n_selos = { $n ->
    [one] 1 gate signature
   *[other] { $n } gate signatures
}
dia-sua_chave = Your key on this computer starts with { $chave }. It stays in your profile, never in the project folder.
dia-linha = Saves
dia-sem_lotes = No saves yet: the first change creates one.
dia-n_ops = { $n ->
    [one] 1 change
   *[other] { $n } changes
}
dia-mais_antigos = and { $n } older saves.
dia-area_revisao = Revision
dia-area_projeto = Project
dia-prob_hash = A save by { $pessoa } was edited after being saved and was left out.
dia-prob_assinatura = A save by { $pessoa } has a signature that does not check out and was left out.
dia-prob_autor = A save in the name of { $pessoa } was signed by another key and was left out.
dia-prob_corpo = A file in the folder of { $pessoa } is not a save of the app and was left out.
dia-prob_falta = Saves by { $pessoa } are missing after number { $n } (is the folder still syncing?).
dia-prob_ordem = Save { $n } by { $pessoa } does not point to the previous one.
dia-prob_bifurcacao = { $pessoa } has two different saves number { $n } (a restored backup?).
fas-assinar = Sign
fas-assinar_ajuda = Seals your approval with the key of this computer. If the phase changes later, the signature warns.
fas-assinada_ok = Signature saved.
fas-assinada = signed
fas-assinada_mudou = changed since
fas-assinatura_invalida = does not check out
fas-assinada_ajuda = Signed by { $quem }, key { $chave }.
sim-ligado = Linked model: { $arquivo }
sim-ligado_em_dia = Linked model, up to date: { $arquivo }
sim-ligado_pilula = linked
sim-para_tras_pilula = behind
sim-para_tras = The model { $arquivo } is behind: the structure, the routings or the characteristics changed after it was saved.
sim-atualizar_ligado = Update the linked model
sim-atualizar_ligado_ajuda = Writes the times, capacities, setups and characteristics into the model, without touching the layout.
sim-ligado_sumiu = The model file is no longer there. Generate a new one below.

## capacidade que volta da Qualidade

car-cpk = Cpk
car-cpk_aguardando = waiting…
car-cpk_aguardando_ajuda = UTSim Qualidade is open on this characteristic’s node. Run the capability study there and close the app: the Cpk comes back here.
car-cpk_ajuda = No capability study yet. The Quality button opens UTSim Qualidade on the node; when it closes, the Cp and Cpk come back here.
car-cpk_historico = Capability studies (newest first):
car-cpk_chegou = The capability of { $nome } came back from Qualidade: Cpk { $cpk }.
car-cpk_sem_estudo = Qualidade closed without a capability study of { $nome }.
car-cpk_erro = Qualidade did not run the study of { $nome }: { $erro }
car-cpk_outras = { $n ->
    [one] One more characteristic got its Cpk.
   *[other] { $n } more characteristics got their Cpk.
}

## avisos e erros da exportação (utsim_produto_core::simulacao::Mensagem)
exp-sem_produto = There is no product to simulate: create an item of type product or a variant.
exp-sem_recursos = No operation has a resource: define the routings before simulating.
exp-fora_de_ordem = { $fluxo }: goes through { $recurso } out of the line order; the line follows the order of the first product.
exp-operacao_sem_recurso = { $fluxo }: operation { $operacao } has no resource and is left out.
exp-passa_duas_vezes = { $fluxo }: goes through { $recurso } twice; only the first operation counts.
exp-tempo_invalido = { $recurso }: invalid time ({ $erro }).
exp-caracteristica_repetida = { $recurso }: characteristic { $nome } appears twice; only the first one goes in.
exp-intervalo_zero = The time between arrivals must be greater than zero.
exp-demanda_zero = The variant demand adds up to zero.
exp-recurso_reservado = A resource cannot be called { $recurso }: rename it in the routing.
exp-tipo_novo = New item type in the model: { $tipo }.
exp-sem_processador = The model has no processor { $recurso }.
exp-nao_e_processador = { $recurso } exists in the model, but it is not a processor.

## relatório do portão (relatorio.rs)
rel-botao = Gate report
rel-botao_ajuda = Saves this phase’s report (HTML and PDF) in the project’s relatorios folder.
rel-gravado = Report saved to { $arquivo } (with the PDF next to it).
rel-titulo = Gate: { $fase }
rel-revisao = Revision { $n }
rel-fase = Phase
rel-projeto = Project
rel-situacao = Status
rel-nenhuma = None.
rel-entrega = Deliverable
rel-responsavel = Owner
rel-onde = Where it is
rel-feita = Done
rel-item = Item
rel-ok = OK
rel-nome = Name
rel-data = Date
rel-assinatura = Signature
rel-decisoes = Decisions at this gate
rel-decisao = Decision
rel-quem = Who
rel-sim = yes
rel-nao = no
rel-aviso_assinatura = The Signature column shows the app’s seals: they reveal a change made outside the app, but they are not a legally binding digital signature.
rel-rodape = Report generated by UTSim Product.
rot-tirar_caracteristica_aviso = Removes the characteristic and all its Cpk history.
qfd-tirar_necessidade_aviso = Removes the need and all relations in its row.
qfd-tirar_tecnica_aviso = Removes the technical characteristic and all relations in its column.
qfd-tirar_concorrente_aviso = Removes the competitor and all its ratings.
qfd-trazer_sem_requisitos = There are no customer requirements in the project to bring.
fas-trocar_modelo_aviso = Replaces all phases; typed deliverables, checklist, approvers and dates are lost.
fas-confirmar_decisao = Record the decision "{ $decisao }"? It goes to the log and cannot be undone.
fas-confirmar = Confirm
fas-cancelar = Cancel

## excluir e desfazer (app.rs, widgets.rs)
app-desfazer = Undo
app-desfazer_ajuda = Undoes the last change to the project (Ctrl+Z).
app-refazer = Redo
app-refazer_ajuda = Redoes what was undone (Ctrl+Y or Ctrl+Shift+Z).
app-desfeito = Change undone. Ctrl+Y redoes it.
app-refeito = Change redone.
req-excluido = Requirement { $codigo } deleted. Ctrl+Z undoes it.
est-excluido = { $nome } deleted. Ctrl+Z undoes it.

## regras do projeto (utsim_produto_core::Erro::Aviso), reabrir, remover fase e pedido
err-quantidade_zero = The quantity must be greater than zero.
err-item_nao_existe = Item #{ $id } does not exist.
err-item_ciclo = The item would end up inside itself.
err-componente_fora = The component is not in that item.
err-requisito_ciclo = The requirement would end up under itself.
err-requisito_nao_existe = Requirement #{ $id } does not exist.
err-requisito_aprovado = { $codigo } is already approved: changing it needs an approved change request.
err-pedido_nao_existe = Change request #{ $id } does not exist.
err-pedido_decidido = { $codigo } has already been decided.
err-pedido_usado = { $codigo } was approved and is in the requirements' history: it stays as a record.
err-projeto_encerrado = The project is closed. Reopen it to decide again.
err-projeto_aberto = The project is not closed.
err-sem_fases = There are no phases.
err-portao_pendencias = The gate has { $n } open item(s).
err-primeira_fase = Already at the first phase.
err-fase_fora = That phase is not in the list.
err-fase_comecou = Only phases that have not started yet can move or be removed.
err-fase_com_decisao = The phase has recorded decisions and stays as a record.
decisao-reabrir = Reopen
fas-reabrir = Reopen the project
fas-reabrir_aviso = Goes back to the phase the project was in, and the reopening goes into the timeline.
fas-reaberto = Project reopened.
fas-removida = Phase { $nome } removed.
pm-excluir = Delete request
pm-excluir_aviso = Deletes the request. An approved request stays, because it is in the requirements' history.
pm-excluido = Request { $codigo } deleted.

## visão geral, salvar e os campos por tipo de requisito
app-visao = Overview
app-nao_salvou = Could not save to { $pasta }: { $erro }
app-salvo_em = Saved to { $pasta }. From now on the project saves by itself.
app-salvar_ajuda = Saves the project (Ctrl+S). The first time, it asks for the name and the folder.
app-salvar_como_ajuda = Saves a copy to another folder and continues there (Ctrl+Shift+S).
ab-salvar_projeto = Save the project
dia-sem_pasta_titulo = The journal starts when the project is saved
dia-sem_pasta_texto = Once saved to a folder, every change is recorded here, with who made it and when.
sim-falta_titulo = Not ready to simulate yet
pm-requisitos_ajuda = A change request is for changing requirements that were already approved. Only those appear here.
pm-sem_aprovados = No approved requirement yet. While a requirement is not approved, change it directly on the Requirements screen.
vis-titulo = Overview
vis-explicacao = The steps to build the project, in order. Start wherever you like and save whenever you like.
vis-nome_dica = e.g. City bicycle
vis-descricao = Description
vis-descricao_dica = what the product is for and for whom
vis-passos = Project steps
vis-requisitos = What the product must meet: what the customer wants, standards, safety and quality.
vis-qfd = Links what the customer wants to the technical characteristics and shows what weighs most.
vis-estrutura = The parts and assemblies of the product, with the quantity of each.
vis-roteiros = How each item is made: the operations, the resources and the times.
vis-caracteristicas = The measures that matter, with limits, and the operation where each one is created.
vis-simulacao = Simulates the line to test capacity before producing, and generates the model for UTSim.
vis-fases = Splits the project into phases and decides, at each gate, whether it goes on.
vis-modelo_gerado = model generated
vis-abrir = Open
vis-comecar = Start
vis-quantos = { $n } so far
vis-vazio = still empty
vis-exemplo_ajuda = Fills the project with a complete example, to get to know the app without typing anything.
tipo-cliente_ajuda = What the customer wants, in their own words. No numbers yet.
tipo-tecnico_ajuda = How the product meets a request, in engineering terms. It usually has a number: target and limits.
tipo-regulatorio_ajuda = What a standard or law demands. It needs evidence that it was met.
tipo-seguranca_ajuda = What prevents a hazard for whoever uses or makes the product.
tipo-qualidade_ajuda = A quality level the product or the process must keep.
req-campo_titulo_ajuda = A short sentence that states the requirement.
req-campo_tipo_ajuda = Customer: what they want. Technical: how the product meets it. Regulatory: what the standard demands. Safety: what prevents a hazard. Quality: a level to keep.
req-campo_prioridade_ajuda = Must have: without it the product is no good. Should have: important, but it can launch without it. Could have: nice if it fits. Not now: left for a later version.
req-campo_atende = Meets
req-campo_atende_ajuda = The requirement this one turns into engineering. Usually a customer request.
req-fonte_cliente = Who asked
req-fonte_cliente_ajuda = Where the request came from: a customer, a survey, a complaint, the sales team.
req-fonte_cliente_dica = e.g. survey with 40 cyclists
req-fonte_norma = Standard or law
req-fonte_norma_ajuda = The standard or law that demands this, with the clause.
req-fonte_norma_dica = e.g. ISO 4210, clause 4.2
req-fonte_perigo = Hazard or standard
req-fonte_perigo_ajuda = The hazard this requirement prevents, or the safety standard that demands it.
req-fonte_perigo_dica = e.g. fall caused by a broken fork
req-campo_texto_ajuda = The requirement in full, with the context an outsider would need.
req-campo_como_saber = How to tell it was met
req-campo_como_saber_ajuda = What has to happen for everyone to agree the requirement was met.
req-campo_como_saber_dica = e.g. the cyclist lifts the bicycle with one hand
req-campo_situacao = Status
req-campo_situacao_ajuda = Draft: still being written. Proposed: ready to assess. Approved: locked, and only changes through a change request. Implemented and verified: already in the product and proven. Rejected: will not be done.
req-especificacoes_opcional = In numbers (optional)
req-especificacoes_ajuda = State the requirement as a number: the target and the limits (LSL is the minimum accepted, USL is the maximum). Leave empty what does not apply.
req-verificacoes_ajuda = How this requirement will be proven: test, inspection, analysis or demonstration, and the result.
req-mais_detalhes = More details
req-campo_pai_ajuda = The requirement above this one in the hierarchy. At the top: it does not depend on another.
req-campo_origem = Origin
req-campo_origem_ajuda = Where this requirement came from, if you want to record it.
req-historico_ajuda = Each recorded change raises the version and keeps who changed it, when and what.

## o caminho do portão, a ajuda dos campos e a operação com Excluir
decisao-seguir_ajuda = Moves on to the next phase. Only when the gate has no open items.
decisao-segurar_ajuda = Stays in the phase and records that the gate was assessed and something is still missing.
decisao-voltar_ajuda = Goes back to the previous phase, to redo what was not good enough.
decisao-parar_ajuda = Closes the project here. It can be reopened later.
decisao-reabrir_ajuda = Reopens the project in the phase it was in.
fas-nome_ajuda = How the phase appears in the phase line and in the reports.
fas-objetivo_ajuda = What must be settled when this phase ends.
fas-passo_entregas = What to deliver
fas-passo_entregas_ajuda = The documents, prototypes or reports the phase produces. Tick each one when it is ready.
fas-passo_checklist = What to check
fas-passo_checklist_ajuda = The questions that must be answered "yes" before moving on.
fas-passo_aprovadores = Who approves
fas-passo_aprovadores_ajuda = The people or areas that must agree. Whoever approves ticks "approved" and can sign.
fas-passo_decidir = Decide at the gate
fas-passo_decidir_ajuda = With everything above ready, the gate enables Go. The other outcomes are available at any time.
fas-datas_ajuda = The planned dates appear in the phase line. They do not block anything.
fas-remover_fase_aviso = Removes the phase from the project, with its deliverables, checklist and approvers.
fas-remover_fase_nao = Only a phase that has not started and has no recorded decision can be deleted.
fas-justificativa_dica = why this decision (optional)
fas-portao_passado = The gate of this phase has already been decided. The decisions are in the timeline, below.
fas-portao_futuro = The gate of this phase opens when the project gets to it.
est-nome_ajuda = How the item appears in the lists, in the explosion and in the model.
est-tipo_ajuda = Product: what is sold. Assembly: joins other items. Part: made here. Raw material: what the part consumes. Purchased: comes ready from outside.
est-unidade_ajuda = What the item is counted in: pcs, kg, m…
est-codigo_ajuda = The item code, unique in the project. The app suggests one.
est-cor_ajuda = The colour of the item in the 3D simulation, as #rrggbb. Empty: the default colour.
rot-confirmar_excluir = Delete this operation? The characteristics linked to it are left without an operation.
rot-sequencia_ajuda = The order of the item's operations: the lowest comes first. Count by tens so another one can be fitted in later.
rot-recurso_ajuda = The station or machine that does the operation. Operations with the same resource compete for the same station in the simulation.
rot-capacidade_ajuda = How many units the resource handles at the same time.
rot-tempo_ajuda = How long the operation takes per unit, as a distribution. In the same time unit as the simulation.
rot-setup_ajuda = The time to prepare the resource when the product changes. Unticked: no setup.
car-nominal_ajuda = The value the measure should have.
car-lie_ajuda = Lower specification limit: below it, the part is rejected. Empty: there is none.
car-lse_ajuda = Upper specification limit: above it, the part is rejected. Empty: there is none.
car-classe_ajuda = How much a deviation matters: critical affects safety or function, major affects use, minor is hardly noticed.
car-operacao_ajuda = The operation where the measure is created. Quality measures at its station.
car-cpk_coluna_ajuda = The latest capability study that came back from UTSim Qualidade: green from 1.33 up, yellow from 1.00 to 1.33, red below 1.00.

## tools on the Start screen and standalone studies
ini-ferramentas = Tools
ini-ferramentas_texto = Each tool opens on its own, in a blank study or with an example. You save whenever you like and can take the study into a project later.
ini-em_branco = Blank
ini-em_branco_ajuda = Opens an empty study of this tool only. It asks for the name first. Nothing is written until you save.
ini-exemplo = Example
ini-exemplo_ajuda = Opens the tool already filled with the bicycle example, to see how it works.
ini-aberta = open now
fer-requisitos = Requirements
fer-requisitos_texto = Write what the product must meet, put it in numbers and track what has been proven.
fer-qfd = House of quality
fer-qfd_texto = Cross what the customer wants with the technical characteristics and see what weighs most.
fer-fases = Phases and gates
fer-fases_texto = Split the work into phases with deliverables, checklist and approvers, and decide at each gate.
fer-estrutura = Product structure
fer-estrutura_texto = Build the multi-level bill of materials, with the quantities and the product variants.
fer-roteiros = Routings and characteristics
fer-roteiros_texto = Describe the operations of each item, with resources and times, and the critical measurements with limits.
fer-simulacao = Line for simulation
fer-simulacao_texto = See the line the routings ask for, simulate to find the bottleneck and generate the UTSim model.
app-estudo = Study of one tool
app-so_no_projeto = Revisions live in the folder of a project. This is the study of one tool, in a single file.
app-salvo_em_arquivo = Saved to { $arquivo }. From now on the study saves by itself.
app-ver_exemplo = See an example
ab-abrir_estudo = Open study
ab-abrir_estudo_ajuda = Choose the file of an existing study (.estudo.json).
ab-escolha_estudo = Choose the study file
ab-filtro_estudo = UTSim Produto study (.json)
ab-salvar_estudo = Save the study
ab-nome_do_estudo = Study name
ab-sera_criado = This file will be created: { $pasta }
rot-criar_item = Create the first item
rot-nome_item = Item name
rot-itens = Items…
rot-itens_ajuda = Opens Structure, where all the items of the product live.
car-nome_padrao = Characteristic { $n }
var-primeira = Create the first variant
var-nome_padrao = Variant 1
pm-vazio_como = To change an approved requirement, write the title of the request in the field above and click Open request.

## from the study to the project, and tools talking to each other
fas-evidencia = Evidence
fas-evidencia_ajuda = Links this item to project data. The app shows next to it how many are done; ticking the item is still up to you.
regra-nenhuma = No evidence from the project
regra-requisitos_cliente = Customer requirements approved
regra-especificados = Requirements with a specification
regra-verificados = Requirements verified
regra-estrutura = Products with a bill of materials
regra-roteiros = Manufactured items with a routing
regra-caracteristicas = Characteristics complete
regra-capacidade = Characteristics with Cpk of 1.33 or more
regra-modelo = Simulation model up to date
ev-contagem = { $regra }: { $feito } of { $total }
ev-nada = { $regra }: the project has nothing to check yet
ev-abrir_ajuda = Opens the tool where this gets done.
qfd-levar = Take to the requirements
qfd-levar_ajuda = Creates a customer requirement for each new need and a technical requirement for each new technical characteristic, with the target as the specification.
qfd-levar_nada = Everything in the house is already in the requirements.
qfd-levado = Taken to the requirements: { $clientes } customer and { $tecnicos } technical.
qfd-ligado = Requirement { $codigo }
qfd-solto = Not in the requirements yet.
req-na_casa_peso = weight { $peso } for the customer
req-na_casa_importancia = importance { $pct }%, position { $ordem }
req-criar_car = Create
req-criar_car_ajuda = Creates the critical characteristic of this specification, with the same limits, to follow in the process (operation and Cpk).
req-criar_car_sem_numero = Fill in the target or a limit first.
req-igualar = Match
req-igualar_ajuda = The linked characteristic has limits different from this specification. Match copies the ones from here to it.
req-car_criada = Characteristic created with the limits of the specification. It is on the Characteristics screen.
req-car_igualada = The characteristic now has the limits of the specification.
ras-caracteristica = Characteristic
car-requisito = Requirement
car-requisito_ajuda = The requirement whose specification created this characteristic.
lev-botao = Take to a project…
lev-botao_ajuda = Turns this study into a project, or merges what is in it into an existing project.
lev-titulo = Take to a project
lev-explicacao = A project brings all the tools together in a folder, with revisions and a journal. There are two ways:
lev-virar = Turn into a project
lev-virar_ajuda = This study gains the other tools. Then you choose the name and the folder of the project. The study file stays where it is.
lev-juntar = Merge into an existing project…
lev-juntar_ajuda = Choose the folder of the project. What is in this study goes into it, without removing anything already there.
lev-virou = The study became a project. Choose the name and the folder to save it.
lev-juntado = The study went into the project { $projeto }. { $resumo }.
lev-trazido = The study went into this project. { $resumo }. Ctrl+Z undoes it.
lev-vazio = The study was empty: nothing came in.
lev-fases_mantidas = the phases of the project already had work in them and stayed as they were
lev-trazer = Bring in a study…
lev-trazer_ajuda = Choose the file of a study (.estudo.json): what is in it goes into this project, without removing anything already here.

## simulate in the app and the report of each tool
sim-simular = Simulate now
sim-simular_ajuda = Runs the line right here, with the UTSim engine and the parameters above. Nothing is written to a file.
sim-simulando = Simulating…
sim-simulado = Simulation finished: mean of { $n } replications.
sim-resultado = Simulation result
sim-resultado_explicacao = Mean of { $n } replications. Times are in the unit of the routings.
sim-res_para_tras = The routings or the run changed after this simulation. Simulate again to update.
sim-kpi_saida = Finished per run
sim-kpi_saida_det = of { $chegaram } that arrived; between { $min } and { $max }
sim-kpi_cadencia = One finished every
sim-kpi_atravessamento = Lead time
sim-kpi_atravessamento_det = longest: { $max }
sim-kpi_gargalo = Measured bottleneck
sim-ocupacao = busy { $pct }%
sim-col_ocupacao = Busy
sim-col_fila = Mean queue
sim-col_fila_max = Longest queue
sim-col_espera = Mean wait
sim-col_atendidos = Served
sim-saturada = The line cannot keep up with the arrivals: { $recurso } works all the time and the queue grows until the end of the run. Increase its capacity, reduce the process time or increase the interval between arrivals.
sim-por_fluxo = By variant
sim-col_fluxo = Variant
sim-col_produzidos = Finished
sim-estimativa = Estimate from the mean times
sim-medido = Measured in the simulation
app-relatorio = Report
app-relatorio_ajuda = Writes the report of this tool as HTML and PDF, in the relatorios folder next to the project or the study.
app-relatorio_salve = Save first: the report goes in the relatorios folder, next to the project or the study.
rel-codigo = Code
rel-versao = Version
rel-qfd_legenda = ● strong (9) · ○ medium (3) · △ weak (1). The importance of each technical characteristic is the sum of weight × relationship.
rel-sentido = Direction
rel-pronto = Done
rel-componentes = Components
rel-explosao = Explosion
rel-nivel = Level
rel-quantidade = Quantity
rel-limites = Limits
rel-carga = Estimated load
rel-sem_corrida = No simulation run yet: the simulation screen has the Simulate now button.

## the next step on the bottom bar
app-proximo = Next: { $tela }
app-proximo_ajuda = The next step on the path of whoever builds the project. The sidebar takes you to any screen.

## the study name at the start
ini-nome_titulo = New study: { $ferramenta }
ini-nome_ajuda = The name shows on the sidebar, in the reports and in the file, when you save. You can leave it blank and name it when saving.
ini-comecar = Start

## design and process FMEA
app-fmea = FMEA
fer-fmea = FMEA
fer-fmea_texto = List what can fail in the product and in the process, rate it and see where to act first.
vis-fmea = What can fail in the product and in the process, and what to do before it fails.
regra-fmea_projeto = Design FMEA rows resolved
regra-fmea_processo = Process FMEA rows resolved
fmea-titulo = FMEA
fmea-explicacao = What can fail, why, and what to do before it fails. Each row gets a severity (S), an occurrence (O) and a detection (D), from 1 to 10, and the app works out the RPN and the action priority. The list comes in the order to act.
fmea-npr = RPN
fmea-tipo_projeto = Design
fmea-tipo_processo = Process
fmea-ap_alta = High
fmea-ap_media = Medium
fmea-ap_baixa = Low
fmea-ap_alta_ajuda = Action is needed: reduce the occurrence or improve the detection, or record why today's controls are enough.
fmea-ap_media_ajuda = Worth acting: look for an action that reduces the occurrence or improves the detection.
fmea-ap_baixa_ajuda = Today's controls are enough. Acting is optional.
fmea-ap = Priority
fmea-prioridade = Action priority: { $ap }
fmea-nova = New row
fmea-trazer_itens = Bring the items of the structure
fmea-trazer_itens_ajuda = Creates a row for each product, assembly and part of the structure that has none yet.
fmea-trazer_operacoes = Bring the operations of the routings
fmea-trazer_operacoes_ajuda = Creates a row for each operation of the routings that has none yet.
fmea-trazer_nada = Everything in the project already has a row.
fmea-trazidas = Rows created: { $n }. Write in each one how it can fail.
fmea-vazio_titulo = No rows yet
fmea-vazio_projeto = In the design FMEA, each row starts from an item and its function: what it may fail to do, what happens and why.
fmea-vazio_processo = In the process FMEA, each row starts from an operation: what can go wrong in it, what happens and why.
fmea-sem_nota = Not rated: { $n }
fmea-sem_acao = High priority without action: { $n }
fmea-criticas_sem_controle = Severity 9 or 10 without a critical characteristic: { $n }
fmea-sem_modo = (no failure mode)
fmea-a_avaliar = to rate
fmea-excluir = Delete row
fmea-confirmar_excluir = Delete this FMEA row?
fmea-excluida = Row deleted. Ctrl+Z undoes it.
fmea-depois_da_acao = After the action: RPN { $antes } → { $depois }
fmea-falta_nota = Give the three ratings (S, O and D) to see the RPN and the action priority.
fmea-passo_falha = What can fail
fmea-passo_falha_ajuda = The function or the step, how it fails and what happens when it fails.
fmea-item = Item
fmea-item_ajuda = The item of the structure this row analyses.
fmea-operacao = Operation
fmea-operacao_ajuda = The operation of the routing this row analyses.
fmea-funcao = Function
fmea-funcao_ajuda = What the item must do.
fmea-funcao_dica = e.g. hold the rider
fmea-etapa = Step
fmea-etapa_ajuda = The step of the process.
fmea-etapa_dica = e.g. weld the frame
fmea-modo = Failure mode
fmea-modo_ajuda = How the function stops being fulfilled, or how the step goes wrong.
fmea-modo_dica = e.g. crack in the weld
fmea-efeito = Effect
fmea-efeito_ajuda = What the customer or the next step notices when it fails.
fmea-efeito_dica = e.g. the frame breaks in use
fmea-s = Severity (S)
fmea-s_ajuda = How serious the effect is. 1: nobody notices. 4 to 6: the customer is dissatisfied. 7 and 8: the product loses its function. 9 and 10: a safety risk, or it breaks the law.
fmea-passo_causa = Why
fmea-passo_causa_ajuda = The cause of the failure and the chance of it happening.
fmea-causa = Cause
fmea-causa_ajuda = What makes the failure happen.
fmea-causa_dica = e.g. weld bead too thin
fmea-o = Occurrence (O)
fmea-o_ajuda = The chance of the cause happening. 1: almost impossible. 4 to 6: now and then. 7 and 8: often. 9 and 10: almost always.
fmea-passo_controles = What already controls it
fmea-passo_controles_ajuda = What exists today to keep the cause from happening and to catch the failure before the customer.
fmea-prevencao = Prevention
fmea-prevencao_ajuda = What exists today to keep the cause from happening.
fmea-deteccao = Detection
fmea-deteccao_ajuda = What exists today to catch the failure before it reaches the customer.
fmea-d = Detection (D)
fmea-d_ajuda = The chance of the control letting it through. 1: always catches it. 4 to 6: catches it most of the time. 7 and 8: catches it sometimes. 9 and 10: there is no control, or it does not catch it.
fmea-controles = Controls
fmea-passo_acao = What to do
fmea-passo_acao_ajuda = The action that reduces the occurrence or improves the detection, who does it and by when.
fmea-pede_acao = High priority: write the recommended action, or why today's controls are enough.
fmea-acao = Recommended action
fmea-acao_ajuda = What to do so the failure happens less or is caught sooner.
fmea-responsavel = Owner
fmea-prazo = Due
fmea-passo_depois = After the action
fmea-passo_depois_ajuda = What was done and the revised ratings. Leave blank the rating that did not change.
fmea-acao_tomada = Action taken
fmea-acao_tomada_ajuda = What was actually done.
fmea-s2 = Revised S
fmea-o2 = Revised O
fmea-d2 = Revised D
fmea-revista_ajuda = The rating after the action. Blank: the earlier one still holds.
fmea-ligacoes = Links
fmea-requisito = Requirement
fmea-requisito_ajuda = The requirement that is no longer met when this failure happens.
fmea-caracteristica = Characteristic
fmea-caracteristica_ajuda = The critical characteristic that controls this failure in the process.
fmea-criar_car = Create characteristic
fmea-criar_car_ajuda = Creates the critical characteristic that controls this failure, on the operation and the item of the row. The nominal and the limits are filled in on the Characteristics screen.
fmea-critica_sem_controle = Severity 9 or 10: this failure calls for a critical characteristic to control it.
fmea-car_criada = Characteristic created. Fill in the nominal and the limits on the Characteristics screen.
fmea-linhas = Rows
fmea-rel_legenda = RPN = S × O × D. The action priority looks first at the severity, then at the occurrence and the detection; the rows come in the order to act.
ex-fmea_f1 = Hold the rider
ex-fmea_m1 = Crack in the frame weld
ex-fmea_e1 = The frame breaks in use and the rider falls
ex-fmea_c1 = Weld bead too thin
ex-fmea_p1 = Specification of a 3 mm bead
ex-fmea_d1 = Fatigue test on the prototype
ex-fmea_a1 = Test three frames up to 100 thousand cycles
ex-fmea_f2 = Brake in the rain
ex-fmea_m2 = Long braking on a wet track
ex-fmea_e2 = The bicycle does not stop in time
ex-fmea_c2 = Brake pad hardens in the cold
ex-fmea_m3 = Porous weld bead
ex-fmea_e3 = Weak weld: the frame fails the test
ex-fmea_c3 = Tube with cutting oil
ex-fmea_p3 = Cleaning the tubes before welding
ex-fmea_d3 = Visual inspection of every part
ex-fmea_a3 = Wash the tubes in degreaser
ex-fmea_t3 = Washer installed before welding
ex-fmea_m4 = Tube cut off length
ex-fmea_c4 = Saw stop out of adjustment
ex-fmea_p4 = Check the stop at each changeover
ex-fmea_d4 = Go/no-go gauge

## the non-serial line: parallel stations, branches, rework and scrap
rot-rede = Parallel stations and branches
rot-paralelas_ajuda = A parallel station is another station that does the same operation, with its own time. The part goes to whichever is free, and the stations share one queue.
rot-nova_paralela = Parallel station
rot-retrabalho = Rework
rot-retrabalho_ajuda = The share of parts that goes back after this operation, to be redone.
rot-volta_para = back to
rot-volta_esta = this operation
rot-refugo = Scrap
rot-refugo_ajuda = The share of parts that leaves the line after this operation.
sim-paralelo = in parallel
sim-volta = { $pct }% back to { $recurso }
sim-refugo_pct = scrap { $pct }%
sim-kpi_refugo = Scrap per run
sim-kpi_refugo_det = { $pct }% of what arrived
sim-mesma_fila = same queue
sim-paralela_de = in parallel with { $recurso }
sim-exemplo_rede = Example with branches
sim-rede_ajuda = The line is not serial: each arrow shows where a variant goes, and the load counts only what passes through each station, with the rework loops.
exp-desvio_demais = { $fluxo }: at { $operacao }, rework and scrap add up to more than 95%; they were reduced to 95%.
exr-cadeira = Office chair
exr-estrutura = Frame
exr-braco = Armrest
exr-assento = Seat
exr-sem_braco = Without armrests
exr-com_braco = With armrests
exr-op_soldar = Weld frame
exr-op_pintar = Paint
exr-op_injetar = Mould armrest
exr-op_inspecionar = Inspect
exr-rec_solda2 = Welding 2
exr-rec_cabine = Paint booth
exr-rec_injetora = Moulding machine
exr-rec_inspecao = Inspection

## Parallel assembly: components made at the same time and the join
sim-montagem = The components are made
sim-montagem_serie = one after the other
sim-montagem_paralelo = at the same time, and join at assembly
sim-montagem_ajuda = One after the other: the same part goes through the routing of each component and then the product's. At the same time: each component with a routing has its own line, in the quantities of the structure, and they all join before the first operation of the item that receives them.
sim-junta = joins { $itens }
sim-refugo_repoe = scrap { $pct }%, replaced
sim-kpi_repostas = Parts replaced per run
sim-kpi_repostas_det = components scrapped and made again
sim-juncao_ajuda = Parallel assembly: each component with a routing has its own line, which starts when the order arrives (at the arrival, or at the small circle). The diamond marks where the parts join, in the quantities of the structure. The load counts the quantities and the replaced parts.
rel-juncao = Parallel assembly
rel-juncao_item = Assembled item
rel-juncao_recebe = Joins
rel-juncao_antes = Before
exp-quantidade_inteira = { $fluxo }: { $item } enters { $quantidade } times in the structure; the join uses { $usada }.
exp-volta_outro_trecho = { $fluxo }: the rework of { $operacao } would go back to another component's line; with parallel assembly, it redoes its own operation.

## Parallel assembly in an existing model
exp-juncao_fora_do_modelo = The model does not have parallel assembly: the times were written as in the serial line. Generate the model again to get the join.
exp-juncao_so_no_modelo = The model has parallel assembly and the product does not: the times were written as in the serial line. Generate the model again.
exp-juncao_diferente = { $objeto }: the model's join is not the product's; the join quantities were left as they were. Generate the model again.

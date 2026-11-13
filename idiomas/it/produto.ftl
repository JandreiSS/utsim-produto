## app.rs

app-subtitulo = Sviluppo prodotto
app-inicio = Home
app-abra_um_projeto = Apri un progetto dalla Home.
app-grupo_requisitos = Requisiti
app-requisitos = Requisiti
app-rastreabilidade = Tracciabilità
app-mudancas = Richieste di modifica
app-qfd = Casa della qualità
app-grupo_fases = Fasi
app-fases = Fasi e gate
app-grupo_produto = Prodotto
app-estrutura = Struttura
app-variantes = Varianti
app-roteiros = Cicli di lavorazione
app-caracteristicas = Caratteristiche
app-grupo_simulacao = Simulazione
app-simulacao = Per la simulazione
app-fase_atual = Fase: { $fase }
app-aberto = Progetto aperto: { $pasta }
app-nao_abriu = Impossibile aprire { $pasta }: { $erro }
app-gravado = salvato
app-gravando = salvataggio…
app-revisao_n = revisione { $n }
app-revisao_gravada = Revisione { $n } salvata.
app-gravar_revisao = Salva revisione
app-gravar_revisao_ajuda = Conserva una copia del progetto così com'è ora, che non cambia mai (nella cartella revisoes).

## abertura

ab-abrir = Apri progetto
ab-abrir_ajuda = Scegli la cartella di un progetto di prodotto già esistente.
ab-novo = Nuovo progetto
ab-novo_ajuda = Crea una nuova cartella per un prodotto, con le fasi standard.
ab-continuar = Continua
ab-continuar_ajuda = Torna al progetto aperto.
ab-nada_aberto_ainda = Nessun progetto aperto per ora.
ab-precisa_nome = Scrivi prima il tuo nome.
ab-recentes = Progetti recenti
ab-onde_explicacao = Ogni progetto è una cartella con il file produto.json e le revisioni. La cartella può stare su Google Drive, così il team vede lo stesso progetto.
ab-seu_nome = Il tuo nome:
ab-escolha_pasta = Scegli la cartella del progetto
ab-nome_do_produto = Nome del prodotto
ab-pasta = Cartella
ab-sera_criada = Verrà creata la cartella: { $pasta }
ab-criar = Crea
ab-o_que_fazer = Cosa vuoi fare?
ab-onde_salvo = Dove viene salvato
ab-nada_aberto = Nulla di aperto per ora.
ab-nada_aberto_texto = Ciò che apri o crei compare qui, per tornarci con un clic.
ab-aberto_agora = Aperto ora:
ab-mostrar_no_explorador = Mostra in Esplora file
ab-abrir_recente = Apri
ab-nao_encontrada = non trovata
ab-tirar_da_lista = Rimuovi dall'elenco
ab-procurar = Sfoglia…
ab-procurar_ajuda = Apre Esplora file per scegliere.
ab-dica_pasta = cartella: scrivi o fai clic su Sfoglia…
ab-dica_arquivo = file: scrivi o fai clic su Sfoglia…
ab-todos_os_arquivos = Tutti i file

## fases padrão

fase-ideia = Idea
fase-ideia_objetivo = Opportunità e ambito
fase-ideia_c1 = Problema o opportunità descritti
fase-ideia_c2 = Cliente target definito
fase-conceito = Concept
fase-conceito_objetivo = Requisiti e concept scelto
fase-conceito_c1 = Requisiti del cliente approvati
fase-conceito_c2 = Concept scelto
fase-projeto = Progetto
fase-projeto_objetivo = Struttura, specifiche e processo
fase-projeto_c1 = Struttura del prodotto completa
fase-projeto_c2 = Cicli di lavorazione definiti
fase-validacao = Validazione
fase-validacao_objetivo = Prototipo, test e processo validati
fase-validacao_c1 = Verifiche approvate
fase-validacao_c2 = Capacità del processo verificata
fase-lancamento = Lancio
fase-lancamento_objetivo = Produzione e mercato
fase-lancamento_c1 = Piano di controllo rilasciato
fase-lancamento_c2 = Produzione pilota conclusa

## listas

tipo-cliente = Cliente
tipo-tecnico = Tecnico
tipo-regulatorio = Normativo
tipo-seguranca = Sicurezza
tipo-qualidade = Qualità
prio-deve = Deve avere
prio-deveria = Dovrebbe avere
prio-poderia = Potrebbe avere
prio-nao_agora = Non ora
estado-rascunho = bozza
estado-proposto = proposto
estado-aprovado = approvato
estado-implementado = implementato
estado-verificado = verificato
estado-rejeitado = rifiutato
metodo-teste = Test
metodo-inspecao = Ispezione
metodo-analise = Analisi
metodo-demonstracao = Dimostrazione
resultado-pendente = in sospeso
resultado-passou = superato
resultado-falhou = fallito
pedido-aberto = aperta
pedido-aprovado = approvata
pedido-rejeitado = rifiutata
decisao-seguir = Procedere
decisao-segurar = Sospendere
decisao-voltar = Tornare indietro
decisao-parar = Fermare
item-produto = Prodotto
item-montagem = Assieme
item-peca = Parte
item-materia_prima = Materia prima
item-comprado = Acquistato
classe-critica = Critica
classe-maior = Maggiore
classe-menor = Minore
dist-constante = Costante
dist-uniforme = Uniforme
dist-triangular = Triangolare
dist-normal = Normale
dist-exponencial = Esponenziale
dist-lognormal = Lognormale
dist-outra = Altra
dist-min = min
dist-max = max
dist-moda = moda
dist-media = media
dist-desvio = dev. std

## requisitos.rs

req-titulo = Requisiti
req-explicacao = Ciò che il prodotto deve soddisfare, da dove viene e come si dimostra. Un nuovo requisito viene inserito sotto quello selezionato.
req-novo_dica = titolo del nuovo requisito
req-adicionar = Aggiungi
req-filtro = Mostra:
req-todos = Tutti
req-vazio = Ancora nessun requisito. Scegli il tipo, scrivi il titolo e fai clic su Aggiungi.
req-escolha = Scegli un requisito dall'elenco.
req-congelado = Approvato: il testo cambia solo con una richiesta di modifica.
req-campo_titulo = Titolo
req-campo_tipo = Tipo
req-campo_prioridade = Priorità
req-campo_pai = Sotto
req-sem_pai = (in cima)
req-campo_fonte = Fonte
req-campo_texto = Descrizione
req-campo_criterio = Criterio di accettazione
req-campo_estado = Stato
req-excluir = Elimina requisito
req-especificacoes = Specifiche
req-spec_descricao = Descrizione
req-spec_alvo = Target
req-spec_lie = LIE
req-spec_lse = LSE
req-spec_unidade = Unità
req-spec_caracteristica = Caratteristica
req-nova_spec = Nuova specifica
req-verificacoes = Verifiche
req-ver_metodo = Metodo
req-ver_descricao = Descrizione
req-ver_spec = Verifica
req-ver_todo = l'intero requisito
req-ver_resultado = Risultato
req-ver_data = Data
req-ver_responsavel = Responsabile
req-nova_verif = Nuova verifica
req-historico = Cronologia
req-sem_historico = Nessuna modifica registrata.
req-resumo_dica = cosa è cambiato
req-registrar = Registra modifica
req-registrado = Modifica registrata: versione { $versao }.

## pedidos de mudança

pm-titulo = Richieste di modifica
pm-explicacao = Un requisito approvato cambia solo con una richiesta approvata. Approvare fa salire la versione dei requisiti selezionati e riporta ciascuno a proposto.
pm-novo_dica = titolo della richiesta
pm-abrir = Apri richiesta
pm-vazio = Nessuna richiesta di modifica.
pm-aberto_por = Aperta da { $autor } il { $data }
pm-motivo = Motivo
pm-impacto = Impatto (costi, tempi, processo, fornitori)
pm-requisitos = Requisiti interessati
pm-aprovar = Approva
pm-rejeitar = Rifiuta
pm-decidido = Deciso da { $quem } il { $data }
pm-decisao_registrada = Decisione registrata.

## rastreabilidade

ras-titulo = Tracciabilità
ras-explicacao = Requisito → specifica → verifica. Fai clic su un requisito per modificarlo.
ras-cobertura = Verificati: { $pct }%
ras-sem_spec = Senza specifica: { $n }
ras-sem_verif = Specifiche senza verifica: { $n }
ras-com_falha = Con esito negativo: { $n }
ras-requisito = Requisito
ras-estado = Stato
ras-especificacao = Specifica
ras-verificacao = Verifica
ras-falta_spec = manca la specifica
ras-falta_verif = manca la verifica

## qfd.rs

qfd-titulo = Casa della qualità (QFD)
qfd-explicacao = Ciò che vuole il cliente (righe, con peso da 1 a 5) rispetto alle caratteristiche tecniche (colonne). Fai clic su una cella per cambiare la relazione.
qfd-nova_necessidade = Nuova esigenza
qfd-nova_tecnica = Nuova caratteristica tecnica
qfd-trazer_requisitos = Importa i requisiti del cliente
qfd-trazer_ajuda = Crea una riga per ogni requisito del cliente non ancora presente.
qfd-legenda = ● forte (9)   ○ media (3)   debole (1)   · nessuna.   ▲ aumentare   ◎ target   ▼ diminuire
qfd-vazio = Crea almeno un'esigenza e una caratteristica tecnica.
qfd-necessidade = Esigenza del cliente
qfd-peso = Peso
qfd-tecnica_dica = caratteristica
qfd-necessidade_dica = esigenza
qfd-fraca = Nessuna caratteristica tecnica soddisfa bene questa esigenza.
qfd-importancia = Importanza

## fases.rs

fas-titulo = Fasi e gate
fas-explicacao = Ogni fase termina con un gate. Con le consegne fatte, la checklist completa e gli approvatori d'accordo, il gate decide: procedere, sospendere, tornare indietro o fermare.
fas-vazio = Nessuna fase. Crea la prima.
fas-concluida = conclusa
fas-em_andamento = in corso
fas-a_fazer = da fare
fas-nova_fase = Nuova fase
fas-fase_n = Fase { $n }
fas-projeto_concluido = Progetto concluso.
fas-projeto_parado = Progetto fermato.
fas-fase_titulo = Fase { $n }: { $nome }
fas-nome = Nome
fas-objetivo = Obiettivo
fas-inicio = Inizio previsto
fas-fim = Fine prevista
fas-entregas = Consegne
fas-entrega_dica = consegna
fas-responsavel = responsabile
fas-documento = dove si trova
fas-nova_entrega = Nuova consegna
fas-checklist = Checklist
fas-novo_item = Nuova voce
fas-aprovadores = Approvatori
fas-aprovador_dica = nome o area
fas-aprovou = ha approvato
fas-novo_aprovador = Nuovo approvatore
fas-remover_fase = Rimuovi questa fase
fas-portao = Gate
fas-sem_pendencias = Nessuna pendenza: si può procedere.
fas-pendencias = { $n ->
    [one] Manca 1 cosa:
   *[other] Mancano { $n } cose:
}
fas-pend_entrega = consegna: { $nome }
fas-pend_checklist = checklist: { $nome }
fas-pend_aprovador = approvazione: { $nome }
fas-justificativa = motivazione
fas-registrar_decisao = Registra decisione
fas-decisao_registrada = Decisione del gate registrata.
fas-linha_do_tempo = Linea del tempo
fas-sem_decisoes = Ancora nessuna decisione di gate.

## estrutura.rs

est-titulo = Struttura del prodotto
est-explicacao = Gli articoli e la distinta base su più livelli. Un nuovo articolo entra come componente dell'articolo selezionato.
est-novo_dica = nome del nuovo articolo
est-adicionar = Aggiungi articolo
est-vazio = Ancora nessun articolo. Parti dal prodotto.
est-escolha = Scegli un articolo dall'elenco.
est-codigo = Codice
est-nome = Nome
est-tipo = Tipo
est-unidade = Unità
est-cor = Colore in 3D
est-componentes = Componenti (per unità)
est-escolha_componente = scegli il componente
est-por_componente = Aggiungi componente
est-excluir = Elimina articolo
est-explosao = Esplosione (quantità per unità di prodotto)
est-nivel = Livello
est-item = Articolo
est-qtd_por_unidade = Quantità

## variantes

var-titulo = Varianti
var-explicacao = Lo stesso prodotto con opzioni: componenti sostituiti, tolti o in più. La domanda indica quanta parte di ciascuna entra nella simulazione.
var-nova_dica = nome della variante
var-adicionar = Aggiungi variante
var-sem_produto = Crea prima un articolo di tipo prodotto nella Struttura.
var-vazio = Nessuna variante: la simulazione usa ogni prodotto così com'è.
var-nome = Nome
var-produto = Prodotto
var-demanda = Domanda
var-pct = { $pct }% della domanda
var-trocas = Sostituzioni
var-tirar = (togliere)
var-nova_troca = Nuova sostituzione
var-novo_extra = Componente in più
var-excluir = Elimina variante

## roteiros.rs

rot-titulo = Cicli di lavorazione
rot-explicacao = Le operazioni di ogni articolo, in ordine. La risorsa diventa un processore nel modello di UTSim; risorse con lo stesso nome sono la stessa postazione.
rot-sem_itens = Crea prima gli articoli nella Struttura.
rot-item = Articolo:
rot-nova_operacao = Nuova operazione
rot-operacao_n = Operazione { $n }
rot-vazio = Questo articolo non ha ancora operazioni.
rot-sequencia = Sequenza
rot-nome = Nome
rot-recurso = Risorsa
rot-recurso_dica = postazione o macchina
rot-capacidade = Capacità
rot-tempo = Tempo di processo
rot-setup = Setup
rot-tempos_variante = Tempi propri per variante
rot-excluir = Elimina operazione

## características

car-titulo = Caratteristiche critiche
car-explicacao = Misure del prodotto con limiti. Collegate a un'operazione, vanno al nodo nel modello e la Qualità le legge da lì.
car-nova = Nuova caratteristica
car-vazio = Ancora nessuna caratteristica.
car-nome = Nome
car-nominal = Nominale
car-lie = LIE
car-lse = LSE
car-unidade = Unità
car-classe = Classe
car-item = Articolo
car-operacao = Operazione
car-desvio = Deviazione
car-desvio_ajuda = La deviazione standard attesa del processo. Zero: un ottavo della tolleranza (Cp 1,33).
car-problema = { $nome }: { $problema }
car-prob_sem_nome = senza nome
car-prob_limites = il LIE deve essere minore del LSE
car-prob_nominal = il nominale è fuori dai limiti

## simulacao.rs

sim-titulo = Per la simulazione
sim-explicacao = I cicli di lavorazione diventano una linea in UTSim: una coda e un processore per risorsa, un tipo di articolo per variante e le caratteristiche nei nodi.
sim-linha = La linea
sim-recurso = Risorsa
sim-capacidade = Capacità
sim-tempo_de = Tempo medio: { $nome }
sim-mistura = L'arrivo mescola le varianti in base alla domanda. Una variante che non passa da una risorsa ha tempo zero su di essa.
sim-corrida = La corsa
sim-intervalo = Intervallo medio tra gli arrivi
sim-duracao = Durata
sim-aquecimento = Riscaldamento
sim-replicacoes = Repliche
sim-gerar_titulo = Genera un nuovo modello
sim-gerar = Genera modello
sim-gerar_ajuda = Salva un file .ron che UTSim apre (sostituisce il file se esiste già).
sim-gerado = Modello salvato in { $arquivo }.
sim-atualizar_titulo = Aggiorna un modello già esistente
sim-atualizar_explicacao = Scrive i tempi, le capacità, i setup e le caratteristiche nei processori con lo stesso nome. Il layout e il resto del modello restano come sono.
sim-atualizar = Aggiorna modello
sim-atualizado = Modello aggiornato: { $arquivo }.
sim-avisos = Avvisi
sim-filtro_ron = Modello di UTSim (.ron)

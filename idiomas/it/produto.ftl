# Traduzione automatica, in attesa di revisione umana.
# Tradução automática, aguardando revisão humana.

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
app-nao_abriu = Impossibile aprire { $pasta }: { $erro }
app-revisao_n = revisione { $n }
app-revisao_gravada = Revisione { $n } salvata.
app-gravar_revisao = Salva revisione
app-gravar_revisao_ajuda = Conserva una copia del progetto così com'è ora, che non cambia mai (nella cartella revisoes). Scorciatoia: Ctrl+R.

## abertura

ab-abrir = Apri progetto
ab-abrir_ajuda = Scegli la cartella di un progetto di prodotto già esistente.
ab-novo = Nuovo progetto
ab-novo_ajuda = Comincia un progetto vuoto. Salvi quando vuoi.
ab-continuar = Continua
ab-continuar_ajuda = Torna a ciò che è aperto.
ab-nada_aberto_ainda = Nessun progetto aperto per ora.
ab-precisa_nome = Scrivi prima il tuo nome.
ab-recentes = Progetti e studi recenti
ab-onde_explicacao = Un progetto è una cartella con il file produto.json, le revisioni e il diario; può stare su Google Drive, così il team vede lo stesso progetto. Lo studio di uno strumento è un solo file.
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
req-explicacao = Ciò che il prodotto deve soddisfare. Parti da ciò che vuole il cliente; un nuovo requisito tecnico va sotto quello selezionato.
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
req-ver_descricao = Descrizione
req-ver_spec = Verifica
req-ver_todo = l'intero requisito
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
ras-cobertura = Verificati: { $pct } %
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
qfd-explicacao = Ciò che vuole il cliente (righe) rispetto a come il prodotto lo soddisfa (colonne). Fai clic sul disegno per modificare: nelle celle, nel tetto, nelle frecce, nel peso e nella valutazione.
qfd-nova_necessidade = Esigenza
qfd-nova_tecnica = Caratteristica tecnica
qfd-trazer_requisitos = Importa i requisiti del cliente
qfd-trazer_ajuda = Crea una riga per ogni requisito del cliente non ancora presente nella casa.
qfd-exemplo = Vedi un esempio
qfd-vazio_titulo = Costruisci la casa della qualità
qfd-vazio_texto = Parti dalle esigenze del cliente, oppure importa i requisiti del cliente che hai già scritto. Poi aggiungi le caratteristiche tecniche che le soddisfano.
qfd-nosso_produto = Il nostro prodotto
qfd-avaliando = Valutando:
qfd-meta = Obiettivo
qfd-concorrente_dica = concorrente
qfd-novo_concorrente = Aggiungi concorrente
qfd-correlacoes = Correlazioni
qfd-correlacao_entre = { $a } × { $b }: fai clic per cambiare (++, +, −, −−, nessuna)
qfd-sentido_ajuda = Direzione di miglioramento: fai clic per cambiare (aumentare, target, diminuire).
qfd-sem_nome = (senza nome)
qfd-solta = Nessuna esigenza collegata a questa caratteristica.
qfd-clique_editar = Fai clic per modificare; trascina per cambiare l’ordine.
qfd-avaliacao = Valutazione competitiva
qfd-peso_ajuda = Peso da 1 a 5: il clic aggiunge, il tasto destro toglie.
qfd-necessidade = Esigenza del cliente
qfd-necessidade_dica = esigenza
qfd-peso = Peso
qfd-tecnica = Caratteristica tecnica
qfd-tecnica_dica = caratteristica
qfd-unidade = Unità
qfd-alvo = Target
qfd-importancia = Importanza
qfd-importancia_relativa = Importanza relativa
qfd-ordem = Ordine
qfd-dificuldade = Difficoltà
qfd-dificuldade_ajuda = Difficoltà tecnica da 0 a 5: fai clic per cambiare.
qfd-fraca = Nessuna caratteristica tecnica soddisfa bene questa esigenza.
qfd-dica_editar = Fai clic su un'esigenza o su una caratteristica tecnica per modificare il testo, il target e la difficoltà.
qfd-tirar = Rimuovi
qfd-concorrentes = Prodotti valutati:
qfd-forte = forte (9)
qfd-media = media (3)
qfd-fraca_rel = debole (1)
qfd-aumentar = aumentare
qfd-no_alvo = sul target
qfd-diminuir = diminuire
qfd-dica_cliques = Il clic cambia il simbolo; il tasto destro su una cella la svuota. Nella valutazione, fai clic sul voto di chi è scelto in "Valutando".
qfd-celula = { $nec } × { $tec }: { $forca } · peso { $peso } → { $pontos }
qfd-ex_n1 = Leggero da trasportare
qfd-ex_n2 = Resistente alle cadute
qfd-ex_n3 = Comodo da impugnare
qfd-ex_n4 = Prezzo accessibile
qfd-ex_t1 = Massa
qfd-ex_t2 = Spessore della parete
qfd-ex_t3 = Raggio dell'impugnatura
qfd-ex_t4 = Costo del materiale
qfd-ex_concorrente = Concorrente A

## fases.rs

fas-titulo = Fasi e gate
fas-explicacao = Ogni fase termina con un gate. Con le consegne fatte, la checklist completa e gli approvatori d'accordo, il gate decide: procedere, sospendere, tornare indietro o fermare.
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
fas-remover_fase = Elimina fase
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
fas-seguir_bloqueado = Risolvi i punti aperti del gate prima di procedere.
fas-decisao_registrada = Decisione del gate registrata.
fas-linha_do_tempo = Linea del tempo
fas-sem_decisoes = Ancora nessuna decisione di gate.

## estrutura.rs

est-titulo = Struttura del prodotto
est-explicacao = Gli articoli e la distinta base su più livelli. Un nuovo articolo entra come componente dell'articolo selezionato.
est-novo_dica = nome del nuovo articolo
est-adicionar = Aggiungi articolo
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

## variantes

var-titulo = Varianti
var-explicacao = Lo stesso prodotto con opzioni: componenti sostituiti, tolti o in più. La domanda indica quanta parte di ciascuna entra nella simulazione.
var-nova_dica = nome della variante
var-adicionar = Aggiungi variante
var-sem_produto = Crea prima un articolo di tipo prodotto nella Struttura.
var-vazio = Nessuna variante: la simulazione usa ogni prodotto così com'è. Una variante è lo stesso prodotto con un componente sostituito, tolto o in più.
var-nome = Nome
var-produto = Prodotto
var-demanda = Domanda
var-pct = { $pct } % della domanda
var-trocas = Sostituzioni
var-tirar = (togliere)
var-nova_troca = Nuova sostituzione
var-novo_extra = Componente in più
var-excluir = Elimina variante

## roteiros.rs

rot-titulo = Cicli di lavorazione
rot-explicacao = Le operazioni di ogni articolo, in ordine. La risorsa diventa un processore nel modello di UTSim; risorse con lo stesso nome sono la stessa postazione.
rot-sem_itens = Un ciclo appartiene a un articolo del prodotto. Crea qui il primo e dagli un nome; gli altri articoli stanno nella Struttura.
rot-item = Articolo:
rot-nova_operacao = Nuova operazione
rot-operacao_n = Operazione { $n }
rot-vazio = Questo articolo non ha ancora operazioni. Ogni operazione ha una risorsa (postazione o macchina) e un tempo.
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
car-vazio = Ancora nessuna caratteristica. Una caratteristica è una misura del prodotto con limiti, come una lunghezza di 500 ± 2 mm.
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
sim-explicacao = I cicli diventano una linea: una coda per postazione, un tipo di articolo per variante e le caratteristiche sui nodi. Ogni variante segue il suo ciclo, con le stazioni in parallelo, la rilavorazione e lo scarto. Simula qui, oppure genera il modello da aprire in UTSim.
sim-linha = La linea
sim-recurso = Risorsa
sim-capacidade = Capacità
sim-tempo_de = Tempo medio: { $nome }
sim-mistura = L'arrivo mescola le varianti in base alla domanda. Ogni variante segue il suo ciclo: non entra nella coda di una risorsa che non usa.
sim-corrida = La corsa
sim-intervalo = Intervallo medio tra gli arrivi
sim-duracao = Durata
sim-aquecimento = Riscaldamento
sim-replicacoes = Repliche
sim-unidade_tempo = Intervallo, durata e riscaldamento sono nella stessa unità di tempo dei cicli di lavorazione. Il modello non fissa l'unità: sceglietene una (i secondi, per esempio) e usatela ovunque.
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

## atalhos, exemplo e estados vazios

app-atalhos = Scorciatoie
app-atalhos_ajuda = Ctrl+S salva. Ctrl+Shift+S salva con nome. Ctrl+R salva una revisione. Ctrl+Z annulla; Ctrl+Y o Ctrl+Shift+Z ripristina. Ctrl+1 a Ctrl+9 cambiano schermata, nell'ordine della barra.
app-gravado_agora = Salvato.
app-carregar_exemplo = Carica l'esempio della bicicletta
ab-fases = Fasi
req-vazio_titulo = Scrivi il primo requisito
req-vazio_texto = Parti da ciò che vuole il cliente. Poi scomponilo in requisiti tecnici, normativi, di sicurezza e di qualità, ciascuno sotto quello da cui deriva.
req-primeiro = Primo requisito
req-novo_titulo = Nuovo requisito
req-soltar_topo = Rilascia qui per portarlo in cima
req-dica_arrastar = Trascina su un altro requisito per metterlo sotto di esso. Con Shift, va subito prima, allo stesso livello.
req-movido = Requisito spostato.
pm-vazio_titulo = Nessuna richiesta di modifica
est-vazio_titulo = Costruisci la struttura del prodotto
est-vazio_texto = Crea il prodotto e gli articoli che lo compongono: assiemi, parti, materie prime e acquistati. Trascina un articolo su un altro per metterlo come componente.
est-primeiro_produto = Crea il prodotto
est-novo_produto = Nuovo prodotto
est-soltar_aqui = Rilascia qui per metterlo come componente
est-dica_arrastar = Trascina su un altro articolo per metterlo come suo componente.
est-posto_em = { $item } è stato inserito in { $pai }.
var-vazio_titulo = Nessuna variante
rot-vazio_titulo = Nessuna operazione
rot-sem_itens_titulo = Nessun articolo
car-vazio_titulo = Nessuna caratteristica
fas-vazio_titulo = Scegli le fasi del progetto
fas-vazio_texto = Usa il modello standard (Idea, Concept, Progetto, Validazione, Lancio), l'APQP, oppure costruisci il tuo fase per fase.
fas-usar_padrao = Modello standard
fas-usar_apqp = Modello APQP
fas-apqp_ajuda = Le cinque fasi della pianificazione avanzata della qualità del prodotto, con la checklist di ciascuna.
fas-trocar_modelo = Cambia modello:
fas-dica_arrastar = Trascina una fase non ancora iniziata per cambiare l'ordine.

## modelo APQP

apqp-1 = Pianificare e definire
apqp-1_objetivo = Voce del cliente, obiettivi e piano del programma
apqp-1_c1 = Obiettivi di progetto e di affidabilità definiti
apqp-1_c2 = Elenco preliminare delle caratteristiche speciali
apqp-1_c3 = Piano e cronoprogramma del programma approvati
apqp-2 = Progetto del prodotto
apqp-2_objetivo = Disegno, specifiche e verifica del progetto
apqp-2_c1 = FMEA di progetto fatta
apqp-2_c2 = Disegni e specifiche rilasciati
apqp-2_c3 = Verifica del progetto conclusa
apqp-3 = Progetto del processo
apqp-3_objetivo = Flusso del processo, layout e piano di controllo di pre-lancio
apqp-3_c1 = Diagramma di flusso del processo pronto
apqp-3_c2 = FMEA di processo fatta
apqp-3_c3 = Piano di controllo di pre-lancio
apqp-4 = Validazione del prodotto e del processo
apqp-4_objetivo = Lotto pilota, capacità e approvazione del pezzo
apqp-4_c1 = Lotto pilota prodotto
apqp-4_c2 = Studio di capacità e di misura approvati
apqp-4_c3 = Approvazione del pezzo di produzione
apqp-5 = Feedback e miglioramento
apqp-5_objetivo = Meno variazione, cliente soddisfatto, lezioni apprese
apqp-5_c1 = Piano di controllo di produzione in uso
apqp-5_c2 = Lezioni apprese registrate

## exemplo da bicicleta

ex-bicicleta = Bicicletta urbana
ex-quadro = Telaio
ex-roda26 = Ruota da 26 pollici
ex-roda29 = Ruota da 29 pollici
ex-raio = Raggio
ex-tubo = Tubo di alluminio
ex-aro26 = Cerchio da 26 pollici
ex-aro29 = Cerchio da 29 pollici
ex-op_corte = Tagliare i tubi
ex-op_solda = Saldare il telaio
ex-op_raiar = Raggiare la ruota
ex-op_montar = Montaggio finale
ex-rec_serra = Sega
ex-rec_solda = Saldatura
ex-rec_rodas = Ruote
ex-rec_montagem = Montaggio
ex-car_comprimento = Lunghezza del telaio
ex-car_solda = Cordone di saldatura
ex-req_leve = Leggera da portare in spalla
ex-req_massa = Massa totale fino a 12 kg
ex-req_freio = Frenare in sicurezza sotto la pioggia
ex-req_norma = Rispettare la norma sulle biciclette
ex-req_quadro = Telaio entro la tolleranza
ex-fonte_cliente = Indagine con ciclisti urbani
ex-criterio_leve = 8 persone su 10 la sollevano senza sforzo
ex-spec_massa = Massa della bicicletta montata
ex-spec_freio = Spazio di frenata a 25 km/h, fondo bagnato
ex-ver_balanca = Pesatura su bilancia tarata
ex-ver_pista = Prova su pista bagnata
ex-entrega_pesquisa = Ricerca di mercato
ex-entrega_caso = Business case
ex-diretoria = Direzione
sim-chegada = Arrivo
sim-a_cada = ogni { $t }
sim-saida = Uscita
sim-carga = carico { $pct } %
sim-gargalo = collo di bottiglia
sim-carga_ajuda = Il carico è stimato con la media dei tempi, pesata per la domanda, rispetto alla capacità e all'intervallo tra gli arrivi. Sopra il 100 %, la coda cresce senza fermarsi; la simulazione mostra la variazione.

## rodada de acabamento

est-arraste_para_ca = Trascina qui un elemento dalla lista
qfd-conflito = { $a } e { $b } tirano in direzioni opposte: migliorare l’una peggiora l’altra.
qfd-legenda_titulo = Simboli
req-cancelar = Annulla
req-confirmar_excluir = Eliminare questo requisito? I figli salgono al primo livello.
req-contagem = { $spec } spec. · { $ok }/{ $ver } verif.
req-contagem_ajuda = Specifiche, e verifiche superate sul totale.
req-excluir_ajuda = Chiede conferma prima di eliminare.
req-sec_identificacao = Identificazione
req-sem_spec = Nessuna specifica per ora. Esprimi il requisito in numeri: target, limiti e unità.
req-sem_verif = Nessuna verifica per ora. Indica come sarà dimostrato il requisito: prova, ispezione, analisi o dimostrazione.
req-spec_descricao_dica = cosa si misura
req-spec_vazio_ajuda = Target, LSL e USL: lascia vuoto ciò che non si applica.

## integração e datas

data-dica = AAAA-MM-GG
data-invalida = Data non valida. Usa AAAA-MM-GG (o GG/MM/AAAA).
data-antes = Questa data è prima di {"{"}limite{"}"}.
est-sec_identificacao = Identificazione
est-confirmar_excluir = Eliminare questo elemento? Esce anche dalle liste, dalle varianti e dai cicli.
int-no_aberto = Aperto dal nodo { $no } del simulatore: il ciclo dell’elemento che ci passa.
int-no_sem_roteiro = Nessun ciclo di questo progetto passa per la risorsa { $no }.
int-sem_qualidade = UTSim Qualidade non è installato su questo computer: installalo dal launcher di UTSim.
int-qualidade = Qualità
int-qualidade_ajuda = Apre UTSim Qualidade sul nodo di questa operazione, nell’ultimo modello generato o aggiornato. Alla chiusura, lo studio di capacità torna con il Cpk.
int-qualidade_sem_operacao = Scegli prima l’operazione in cui si misura la caratteristica.
int-qualidade_sem_modelo = Genera o aggiorna prima il modello nella schermata Per la simulazione.
int-qualidade_aberta = UTSim Qualidade aperto sul nodo { $no }.

## diário, assinaturas e modelo ligado

app-grupo_equipe = Squadra
app-diario = Diario
dia-chegou = Sono arrivate modifiche di altre persone.
dia-titulo = Diario
dia-explicacao = Più persone possono modificare questo progetto nello stesso momento, ognuna sul proprio computer, con la cartella su Google Drive. Ogni salvataggio diventa un file nuovo, firmato con la chiave di chi ha salvato; l’app unisce i salvataggi di tutti ogni pochi secondi. Modifiche allo stesso campo: vale la più recente.
dia-confere = Tutto torna
dia-resumo = { $lotes } salvataggi di { $pessoas } persone, tutti firmati da chi ha salvato. { $selos } firme di gate.
dia-problemas = Qualcosa non torna
dia-selos_ruins = { $n ->
    [one] Una firma di gate non torna (il file è stato modificato).
   *[other] { $n } firme di gate non tornano (i file sono stati modificati).
}
dia-problemas_ajuda = Un salvataggio che non torna resta fuori dal progetto. Questo rivela una modifica fatta fuori dall’app, ma non la impedisce, e non è una firma con valore legale.
dia-pendentes = { $n ->
    [one] Un file sta ancora arrivando dalla sincronizzazione.
   *[other] { $n } file stanno ancora arrivando dalla sincronizzazione.
}
dia-pessoas = Persone
dia-ninguem = Nessuno ha ancora salvato.
dia-voce = tu
dia-n_lotes = { $n ->
    [one] 1 salvataggio
   *[other] { $n } salvataggi
}
dia-ultima = ultimo il { $quando }
dia-n_selos = { $n ->
    [one] 1 firma di gate
   *[other] { $n } firme di gate
}
dia-sua_chave = La tua chiave su questo computer inizia con { $chave }. Resta nel tuo profilo, mai nella cartella del progetto.
dia-linha = Salvataggi
dia-sem_lotes = Nessun salvataggio ancora: la prima modifica ne crea uno.
dia-n_ops = { $n ->
    [one] 1 modifica
   *[other] { $n } modifiche
}
dia-mais_antigos = e altri { $n } salvataggi più vecchi.
dia-area_revisao = Revisione
dia-area_projeto = Progetto
dia-prob_hash = Un salvataggio di { $pessoa } è stato modificato dopo il salvataggio ed è rimasto fuori.
dia-prob_assinatura = Un salvataggio di { $pessoa } ha una firma che non torna ed è rimasto fuori.
dia-prob_autor = Un salvataggio a nome di { $pessoa } è stato firmato da un’altra chiave ed è rimasto fuori.
dia-prob_corpo = Un file nella cartella di { $pessoa } non è un salvataggio dell’app ed è rimasto fuori.
dia-prob_falta = Mancano salvataggi di { $pessoa } dopo il numero { $n } (la cartella si sta ancora sincronizzando?).
dia-prob_ordem = Il salvataggio { $n } di { $pessoa } non punta al precedente.
dia-prob_bifurcacao = { $pessoa } ha due salvataggi { $n } diversi (un backup ripristinato?).
fas-assinar = Firma
fas-assinar_ajuda = Sigilla la tua approvazione con la chiave di questo computer. Se la fase cambia dopo, la firma lo segnala.
fas-assinada_ok = Firma salvata.
fas-assinada = firmata
fas-assinada_mudou = cambiata dopo
fas-assinatura_invalida = non torna
fas-assinada_ajuda = Firmata da { $quem }, chiave { $chave }.
sim-ligado = Modello collegato: { $arquivo }
sim-ligado_em_dia = Modello collegato e aggiornato: { $arquivo }
sim-ligado_pilula = collegato
sim-para_tras_pilula = indietro
sim-para_tras = Il modello { $arquivo } è rimasto indietro: la struttura, i cicli o le caratteristiche sono cambiati dopo il salvataggio.
sim-atualizar_ligado = Aggiorna il modello collegato
sim-atualizar_ligado_ajuda = Scrive i tempi, le capacità, i setup e le caratteristiche nel modello, senza toccare il layout.
sim-ligado_sumiu = Il file del modello non c’è più. Generane uno nuovo qui sotto.

## capacidade que volta da Qualidade

car-cpk = Cpk
car-cpk_aguardando = in attesa…
car-cpk_aguardando_ajuda = UTSim Qualidade è aperto sul nodo di questa caratteristica. Fai lì lo studio di capacità e chiudi l’app: il Cpk torna qui.
car-cpk_ajuda = Ancora nessuno studio di capacità. Il pulsante Qualità apre UTSim Qualidade sul nodo; alla chiusura, il Cp e il Cpk tornano qui.
car-cpk_historico = Studi di capacità (il più recente prima):
car-cpk_chegou = La capacità di { $nome } è tornata da Qualidade: Cpk { $cpk }.
car-cpk_sem_estudo = Qualidade è stato chiuso senza uno studio di capacità di { $nome }.
car-cpk_erro = Qualidade non ha fatto lo studio di { $nome }: { $erro }
car-cpk_outras = { $n ->
    [one] Un’altra caratteristica ha ricevuto il Cpk.
   *[other] Altre { $n } caratteristiche hanno ricevuto il Cpk.
}

## avisos e erros da exportação (utsim_produto_core::simulacao::Mensagem)
exp-sem_produto = Non c’è un prodotto da simulare: crea un articolo di tipo prodotto o una variante.
exp-sem_recursos = Nessuna operazione ha una risorsa: definisci i cicli prima di simulare.
exp-fora_de_ordem = { $fluxo }: passa per { $recurso } fuori dall’ordine della linea; la linea segue l’ordine del primo prodotto.
exp-operacao_sem_recurso = { $fluxo }: l’operazione { $operacao } non ha una risorsa e resta fuori.
exp-passa_duas_vezes = { $fluxo }: passa due volte per { $recurso }; conta solo la prima operazione.
exp-tempo_invalido = { $recurso }: tempo non valido ({ $erro }).
exp-caracteristica_repetida = { $recurso }: la caratteristica { $nome } compare due volte; entra solo la prima.
exp-intervalo_zero = L’intervallo tra gli arrivi deve essere maggiore di zero.
exp-demanda_zero = La domanda delle varianti è zero.
exp-recurso_reservado = Una risorsa non può chiamarsi { $recurso }: cambia il nome nel ciclo.
exp-tipo_novo = Nuovo tipo di articolo nel modello: { $tipo }.
exp-sem_processador = Il modello non ha il processore { $recurso }.
exp-nao_e_processador = { $recurso } esiste nel modello, ma non è un processore.

## relatório do portão (relatorio.rs)
rel-botao = Rapporto del gate
rel-botao_ajuda = Salva il rapporto di questa fase (HTML e PDF) nella cartella relatorios del progetto.
rel-gravado = Rapporto salvato in { $arquivo } (con il PDF accanto).
rel-titulo = Gate: { $fase }
rel-revisao = Revisione { $n }
rel-fase = Fase
rel-projeto = Progetto
rel-situacao = Stato
rel-nenhuma = Nessuna.
rel-entrega = Consegna
rel-responsavel = Responsabile
rel-onde = Dove si trova
rel-feita = Fatta
rel-item = Voce
rel-ok = OK
rel-nome = Nome
rel-data = Data
rel-assinatura = Firma
rel-decisoes = Decisioni di questo gate
rel-decisao = Decisione
rel-quem = Chi
rel-sim = sì
rel-nao = no
rel-aviso_assinatura = La colonna Firma mostra i sigilli dell’app: rivelano una modifica fatta fuori dall’app, ma non sono una firma digitale con valore legale.
rel-rodape = Rapporto generato da UTSim Prodotto.
rot-tirar_caracteristica_aviso = Rimuove la caratteristica e tutta la sua cronologia di Cpk.
qfd-tirar_necessidade_aviso = Rimuove il bisogno e tutte le relazioni della sua riga.
qfd-tirar_tecnica_aviso = Rimuove la caratteristica tecnica e tutte le relazioni della sua colonna.
qfd-tirar_concorrente_aviso = Rimuove il concorrente e tutti i suoi voti.
qfd-trazer_sem_requisitos = Nel progetto non ci sono requisiti del cliente da importare.
fas-trocar_modelo_aviso = Sostituisce tutte le fasi; consegne, checklist, approvatori e date inseriti vanno persi.
fas-confirmar_decisao = Registrare la decisione "{ $decisao }"? Va nel diario e non si può annullare.
fas-confirmar = Conferma
fas-cancelar = Annulla

## excluir e desfazer (app.rs, widgets.rs)
app-desfazer = Annulla
app-desfazer_ajuda = Annulla l’ultima modifica al progetto (Ctrl+Z).
app-refazer = Ripeti
app-refazer_ajuda = Ripete ciò che è stato annullato (Ctrl+Y o Ctrl+Shift+Z).
app-desfeito = Modifica annullata. Ctrl+Y la ripete.
app-refeito = Modifica ripetuta.
req-excluido = Requisito { $codigo } eliminato. Ctrl+Z annulla.
est-excluido = { $nome } eliminato. Ctrl+Z annulla.

## regras do projeto (utsim_produto_core::Erro::Aviso), reabrir, remover fase e pedido
err-quantidade_zero = La quantità deve essere maggiore di zero.
err-item_nao_existe = L’articolo #{ $id } non esiste.
err-item_ciclo = L’articolo finirebbe dentro sé stesso.
err-componente_fora = Il componente non è in quell’articolo.
err-requisito_ciclo = Il requisito finirebbe sotto sé stesso.
err-requisito_nao_existe = Il requisito #{ $id } non esiste.
err-requisito_aprovado = { $codigo } è già approvato: la modifica richiede una richiesta di modifica approvata.
err-pedido_nao_existe = La richiesta #{ $id } non esiste.
err-pedido_decidido = { $codigo } è già stata decisa.
err-pedido_usado = { $codigo } è stata approvata ed è nella cronologia dei requisiti: resta come registro.
err-projeto_encerrado = Il progetto è chiuso. Riaprilo per decidere di nuovo.
err-projeto_aberto = Il progetto non è chiuso.
err-sem_fases = Non ci sono fasi.
err-portao_pendencias = Il gate ha { $n } punto/i in sospeso.
err-primeira_fase = È già alla prima fase.
err-fase_fora = Quella fase non è nell’elenco.
err-fase_comecou = Solo le fasi non ancora iniziate cambiano posto o vengono tolte.
err-fase_com_decisao = La fase ha decisioni registrate e resta come registro.
decisao-reabrir = Riaprire
fas-reabrir = Riapri il progetto
fas-reabrir_aviso = Torna alla fase in cui era il progetto, e la riapertura entra nella linea del tempo.
fas-reaberto = Progetto riaperto.
fas-removida = Fase { $nome } tolta.
pm-excluir = Elimina richiesta
pm-excluir_aviso = Cancella la richiesta. Una richiesta approvata resta, perché è nella cronologia dei requisiti.
pm-excluido = Richiesta { $codigo } eliminata.

## visão geral, salvar e os campos por tipo de requisito
app-visao = Panoramica
app-nao_salvou = Impossibile salvare in { $pasta }: { $erro }
app-salvo_em = Salvato in { $pasta }. Da ora in poi il progetto si salva da solo.
app-salvar_ajuda = Salva il progetto (Ctrl+S). La prima volta chiede il nome e la cartella.
app-salvar_como_ajuda = Salva una copia in un'altra cartella e continua lì (Ctrl+Shift+S).
ab-salvar_projeto = Salva il progetto
dia-sem_pasta_titulo = Il diario comincia quando il progetto viene salvato
dia-sem_pasta_texto = Una volta salvato in una cartella, ogni modifica resta registrata qui, con chi l'ha fatta e quando.
sim-falta_titulo = Non si può ancora simulare
pm-requisitos_ajuda = Una richiesta di modifica serve a cambiare requisiti già approvati. Solo quelli compaiono qui.
pm-sem_aprovados = Nessun requisito approvato per ora. Finché un requisito non è approvato, modificalo direttamente nella schermata Requisiti.
vis-titulo = Panoramica
vis-explicacao = I passi per costruire il progetto, in ordine. Comincia da dove vuoi e salva quando vuoi.
vis-nome_dica = es.: Bicicletta da città
vis-descricao = Descrizione
vis-descricao_dica = a cosa serve il prodotto e per chi
vis-passos = Passi del progetto
vis-requisitos = Ciò che il prodotto deve soddisfare: ciò che vuole il cliente, norme, sicurezza e qualità.
vis-qfd = Collega ciò che vuole il cliente alle caratteristiche tecniche e mostra ciò che pesa di più.
vis-estrutura = I pezzi e gli assiemi del prodotto, con la quantità di ciascuno.
vis-roteiros = Come si fa ogni articolo: le operazioni, le risorse e i tempi.
vis-caracteristicas = Le misure che contano, con i limiti, e l'operazione in cui nasce ciascuna.
vis-simulacao = Simula la linea per provare la capacità prima di produrre, e genera il modello per UTSim.
vis-fases = Divide il progetto in fasi e decide, a ogni gate, se va avanti.
vis-modelo_gerado = modello generato
vis-abrir = Apri
vis-comecar = Comincia
vis-quantos = { $n } finora
vis-vazio = ancora vuoto
vis-exemplo_ajuda = Riempie il progetto con un esempio completo, per conoscere l'app senza scrivere nulla.
tipo-cliente_ajuda = Ciò che vuole il cliente, con le sue parole. Ancora senza numeri.
tipo-tecnico_ajuda = Come il prodotto risponde a una richiesta, in termini di ingegneria. Di solito ha un numero: obiettivo e limiti.
tipo-regulatorio_ajuda = Ciò che una norma o una legge richiede. Serve la prova che è stato rispettato.
tipo-seguranca_ajuda = Ciò che evita un pericolo per chi usa o fabbrica il prodotto.
tipo-qualidade_ajuda = Un livello di qualità che il prodotto o il processo deve mantenere.
req-campo_titulo_ajuda = Una frase breve che dice il requisito.
req-campo_tipo_ajuda = Cliente: ciò che vuole. Tecnico: come il prodotto risponde. Normativo: ciò che richiede la norma. Sicurezza: ciò che evita un pericolo. Qualità: un livello da mantenere.
req-campo_prioridade_ajuda = Deve avere: senza, il prodotto non serve. Dovrebbe avere: importante, ma si può lanciare senza. Potrebbe avere: bene se ci sta. Non ora: rimandato a una versione successiva.
req-campo_atende = Risponde a
req-campo_atende_ajuda = Il requisito che questo traduce in ingegneria. Di solito è una richiesta del cliente.
req-fonte_cliente = Chi l'ha chiesto
req-fonte_cliente_ajuda = Da dove viene la richiesta: un cliente, un sondaggio, un reclamo, l'area commerciale.
req-fonte_cliente_dica = es.: sondaggio con 40 ciclisti
req-fonte_norma = Norma o legge
req-fonte_norma_ajuda = La norma o la legge che lo richiede, con il punto.
req-fonte_norma_dica = es.: ISO 4210, punto 4.2
req-fonte_perigo = Pericolo o norma
req-fonte_perigo_ajuda = Il pericolo che questo requisito evita, o la norma di sicurezza che lo richiede.
req-fonte_perigo_dica = es.: caduta per rottura della forcella
req-campo_texto_ajuda = Il requisito per esteso, con il contesto che servirebbe a una persona esterna.
req-campo_como_saber = Come capire che è soddisfatto
req-campo_como_saber_ajuda = Che cosa deve succedere perché tutti siano d'accordo che il requisito è soddisfatto.
req-campo_como_saber_dica = es.: il ciclista solleva la bicicletta con una mano
req-campo_situacao = Stato
req-campo_situacao_ajuda = Bozza: ancora in scrittura. Proposto: pronto da valutare. Approvato: bloccato, cambia solo con una richiesta di modifica. Implementato e verificato: è già nel prodotto ed è stato dimostrato. Rifiutato: non si farà.
req-especificacoes_opcional = In numeri (facoltativo)
req-especificacoes_ajuda = Di' il requisito in numeri: l'obiettivo e i limiti (LIE è il minimo accettato, LSE il massimo). Lascia vuoto ciò che non si applica.
req-verificacoes_ajuda = Come sarà dimostrato questo requisito: prova, ispezione, analisi o dimostrazione, e il risultato.
req-mais_detalhes = Altri dettagli
req-campo_pai_ajuda = Il requisito sopra nella gerarchia. In cima: non dipende da un altro.
req-campo_origem = Origine
req-campo_origem_ajuda = Da dove viene questo requisito, se vuoi annotarlo.
req-historico_ajuda = Ogni modifica registrata fa salire la versione e conserva chi ha modificato, quando e che cosa.

## o caminho do portão, a ajuda dos campos e a operação com Excluir
decisao-seguir_ajuda = Passa alla fase successiva. Solo con il gate senza punti in sospeso.
decisao-segurar_ajuda = Resta nella fase e registra che il gate è stato valutato e manca ancora qualcosa.
decisao-voltar_ajuda = Torna alla fase precedente, per rifare ciò che non andava bene.
decisao-parar_ajuda = Chiude il progetto qui. Si può riaprire dopo.
decisao-reabrir_ajuda = Riapre il progetto nella fase in cui era.
fas-nome_ajuda = Come appare la fase nella linea delle fasi e nei rapporti.
fas-objetivo_ajuda = Ciò che deve essere risolto quando questa fase finisce.
fas-passo_entregas = Che cosa consegnare
fas-passo_entregas_ajuda = I documenti, i prototipi o i rapporti che la fase produce. Spunta ciascuno quando è pronto.
fas-passo_checklist = Che cosa controllare
fas-passo_checklist_ajuda = Le domande che devono avere risposta "sì" prima di andare avanti.
fas-passo_aprovadores = Chi approva
fas-passo_aprovadores_ajuda = Le persone o le aree che devono essere d'accordo. Chi approva spunta "ha approvato" e può firmare.
fas-passo_decidir = Decidere al gate
fas-passo_decidir_ajuda = Con tutto quanto sopra pronto, il gate abilita Procedere. Le altre uscite valgono in qualsiasi momento.
fas-datas_ajuda = Le date previste compaiono nella linea delle fasi. Non bloccano nulla.
fas-remover_fase_aviso = Toglie la fase dal progetto, con le sue consegne, la checklist e gli approvatori.
fas-remover_fase_nao = Si può eliminare solo una fase non ancora iniziata e senza decisioni registrate.
fas-justificativa_dica = perché questa decisione (facoltativo)
fas-portao_passado = Il gate di questa fase è già stato deciso. Le decisioni sono nella linea del tempo, sotto.
fas-portao_futuro = Il gate di questa fase si apre quando il progetto ci arriva.
est-nome_ajuda = Come appare l'articolo negli elenchi, nell'esplosione e nel modello.
est-tipo_ajuda = Prodotto: ciò che si vende. Assieme: unisce altri articoli. Pezzo: fatto qui. Materia prima: ciò che il pezzo consuma. Acquistato: arriva pronto da fuori.
est-unidade_ajuda = In che cosa si conta l'articolo: pz, kg, m…
est-codigo_ajuda = Il codice dell'articolo, unico nel progetto. L'app ne suggerisce uno.
est-cor_ajuda = Il colore dell'articolo nella simulazione 3D, come #rrggbb. Vuoto: il colore predefinito.
rot-confirmar_excluir = Eliminare questa operazione? Le caratteristiche collegate restano senza operazione.
rot-sequencia_ajuda = L'ordine delle operazioni dell'articolo: la più bassa viene prima. Conta di 10 in 10 per poterne inserire un'altra dopo.
rot-recurso_ajuda = La postazione o la macchina che fa l'operazione. Le operazioni con la stessa risorsa si contendono la stessa postazione nella simulazione.
rot-capacidade_ajuda = Quante unità la risorsa serve nello stesso momento.
rot-tempo_ajuda = Quanto dura l'operazione per unità, come distribuzione. Nella stessa unità di tempo della simulazione.
rot-setup_ajuda = Il tempo per preparare la risorsa quando cambia il prodotto. Non spuntato: senza setup.
car-nominal_ajuda = Il valore che la misura dovrebbe avere.
car-lie_ajuda = Limite inferiore di specifica: sotto, il pezzo è scartato. Vuoto: non c'è.
car-lse_ajuda = Limite superiore di specifica: sopra, il pezzo è scartato. Vuoto: non c'è.
car-classe_ajuda = Quanto pesa uno scostamento: critica tocca la sicurezza o la funzione, maggiore tocca l'uso, minore quasi non si nota.
car-operacao_ajuda = L'operazione in cui nasce la misura. La Qualità misura alla sua postazione.
car-cpk_coluna_ajuda = L'ultimo studio di capacità tornato da UTSim Qualidade: verde da 1,33 in su, giallo da 1,00 a 1,33, rosso sotto 1,00.

## strumenti nell'Inizio e studi isolati
ini-ferramentas = Strumenti
ini-ferramentas_texto = Ogni strumento si apre da solo, in uno studio vuoto o con un esempio. Salvi quando vuoi e puoi portare lo studio in un progetto più tardi.
ini-em_branco = Vuoto
ini-em_branco_ajuda = Apre uno studio vuoto solo di questo strumento. Prima chiede il nome. Non viene scritto nulla finché non salvi.
ini-exemplo = Esempio
ini-exemplo_ajuda = Apre lo strumento già compilato con l'esempio della bicicletta, per vedere come funziona.
ini-aberta = aperto ora
fer-requisitos = Requisiti
fer-requisitos_texto = Scrivi ciò che il prodotto deve soddisfare, dillo in numeri e segui ciò che è già stato provato.
fer-qfd = Casa della qualità
fer-qfd_texto = Incrocia ciò che vuole il cliente con le caratteristiche tecniche e vedi che cosa pesa di più.
fer-fases = Fasi e gate
fer-fases_texto = Dividi il lavoro in fasi con consegne, checklist e approvatori, e decidi a ogni gate.
fer-estrutura = Struttura del prodotto
fer-estrutura_texto = Costruisci la distinta base a più livelli, con le quantità e le varianti del prodotto.
fer-roteiros = Cicli e caratteristiche
fer-roteiros_texto = Descrivi le operazioni di ogni articolo, con risorse e tempi, e le misure critiche con limiti.
fer-simulacao = Linea per la simulazione
fer-simulacao_texto = Vedi la linea richiesta dai cicli, simula per trovare il collo di bottiglia e genera il modello UTSim.
app-estudo = Studio di uno strumento
app-so_no_projeto = Le revisioni stanno nella cartella di un progetto. Questo è lo studio di uno strumento, in un solo file.
app-salvo_em_arquivo = Salvato in { $arquivo }. D'ora in poi lo studio si salva da solo.
app-ver_exemplo = Vedi un esempio
ab-abrir_estudo = Apri studio
ab-abrir_estudo_ajuda = Scegli il file di uno studio già esistente (.estudo.json).
ab-escolha_estudo = Scegli il file dello studio
ab-filtro_estudo = Studio di UTSim Produto (.json)
ab-salvar_estudo = Salva lo studio
ab-nome_do_estudo = Nome dello studio
ab-sera_criado = Verrà creato il file: { $pasta }
rot-criar_item = Crea il primo articolo
rot-nome_item = Nome dell'articolo
rot-itens = Articoli…
rot-itens_ajuda = Apre la Struttura, dove stanno tutti gli articoli del prodotto.
car-nome_padrao = Caratteristica { $n }
var-primeira = Crea la prima variante
var-nome_padrao = Variante 1
pm-vazio_como = Per modificare un requisito approvato, scrivi il titolo della richiesta nel campo qui sopra e fai clic su Apri richiesta.

## dallo studio al progetto e gli strumenti che si parlano
fas-evidencia = Evidenza
fas-evidencia_ajuda = Collega questa voce a un dato del progetto. L'app mostra accanto quanti sono già fatti; spuntare la voce resta una tua scelta.
regra-nenhuma = Senza evidenza dal progetto
regra-requisitos_cliente = Requisiti del cliente approvati
regra-especificados = Requisiti con specifica
regra-verificados = Requisiti verificati
regra-estrutura = Prodotti con distinta base
regra-roteiros = Articoli fabbricati con ciclo
regra-caracteristicas = Caratteristiche complete
regra-capacidade = Caratteristiche con Cpk di 1,33 o più
regra-modelo = Modello di simulazione aggiornato
ev-contagem = { $regra }: { $feito } di { $total }
ev-nada = { $regra }: il progetto non ha ancora nulla da controllare
ev-abrir_ajuda = Apre lo strumento in cui questo si risolve.
qfd-levar = Porta nei requisiti
qfd-levar_ajuda = Crea un requisito del cliente per ogni nuova esigenza e un requisito tecnico per ogni nuova caratteristica tecnica, con l'obiettivo come specifica.
qfd-levar_nada = Tutto ciò che è nella casa è già nei requisiti.
qfd-levado = Portati nei requisiti: { $clientes } del cliente e { $tecnicos } tecnici.
qfd-ligado = Requisito { $codigo }
qfd-solto = Non ancora nei requisiti.
req-na_casa_peso = peso { $peso } per il cliente
req-na_casa_importancia = importanza { $pct } %, posizione { $ordem }
req-criar_car = Crea
req-criar_car_ajuda = Crea la caratteristica critica di questa specifica, con gli stessi limiti, per seguirla nel processo (operazione e Cpk).
req-criar_car_sem_numero = Compila prima l'obiettivo o un limite.
req-igualar = Allinea
req-igualar_ajuda = La caratteristica collegata ha limiti diversi da quelli di questa specifica. Allinea copia quelli di qui su di essa.
req-car_criada = Caratteristica creata con i limiti della specifica. Si trova nella schermata Caratteristiche.
req-car_igualada = La caratteristica ha ora i limiti della specifica.
ras-caracteristica = Caratteristica
car-requisito = Requisito
car-requisito_ajuda = Il requisito la cui specifica ha creato questa caratteristica.
lev-botao = Porta in un progetto…
lev-botao_ajuda = Fa di questo studio un progetto, o unisce il suo contenuto a un progetto già esistente.
lev-titulo = Porta in un progetto
lev-explicacao = Un progetto riunisce tutti gli strumenti in una cartella, con revisioni e diario. Ci sono due strade:
lev-virar = Trasforma in progetto
lev-virar_ajuda = Questo studio riceve gli altri strumenti. Poi scegli il nome e la cartella del progetto. Il file dello studio resta dov'è.
lev-juntar = Unisci a un progetto esistente…
lev-juntar_ajuda = Scegli la cartella del progetto. Il contenuto di questo studio vi entra, senza togliere nulla di ciò che c'è già.
lev-virou = Lo studio è diventato un progetto. Scegli il nome e la cartella per salvarlo.
lev-juntado = Lo studio è entrato nel progetto { $projeto }. { $resumo }.
lev-trazido = Lo studio è entrato in questo progetto. { $resumo }. Ctrl+Z annulla.
lev-vazio = Lo studio era vuoto: non è entrato nulla.
lev-fases_mantidas = le fasi del progetto avevano già del lavoro e sono rimaste com'erano
lev-trazer = Porta dentro uno studio…
lev-trazer_ajuda = Scegli il file di uno studio (.estudo.json): il suo contenuto entra in questo progetto, senza togliere nulla di ciò che c'è già.

## simulare nell'app e il report di ogni strumento
sim-simular = Simula ora
sim-simular_ajuda = Esegue la linea qui, con il motore UTSim e i parametri qui sopra. Nulla viene scritto su file.
sim-simulando = Simulazione in corso…
sim-simulado = Simulazione terminata: media di { $n } repliche.
sim-resultado = Risultato della simulazione
sim-resultado_explicacao = Media di { $n } repliche. I tempi sono nell'unità dei cicli.
sim-res_para_tras = I cicli o l'esecuzione sono cambiati dopo questa simulazione. Simula di nuovo per aggiornare.
sim-kpi_saida = Usciti per esecuzione
sim-kpi_saida_det = su { $chegaram } arrivati; tra { $min } e { $max }
sim-kpi_cadencia = Un'uscita ogni
sim-kpi_atravessamento = Tempo di attraversamento
sim-kpi_atravessamento_det = il più lungo: { $max }
sim-kpi_gargalo = Collo di bottiglia misurato
sim-ocupacao = occupazione { $pct } %
sim-col_ocupacao = Occupazione
sim-col_fila = Coda media
sim-col_fila_max = Coda massima
sim-col_espera = Attesa media
sim-col_atendidos = Serviti
sim-saturada = La linea non regge gli arrivi: { $recurso } lavora tutto il tempo e la coda cresce fino alla fine dell'esecuzione. Aumenta la sua capacità, riduci il tempo di processo o aumenta l'intervallo tra gli arrivi.
sim-por_fluxo = Per variante
sim-col_fluxo = Variante
sim-col_produzidos = Usciti
sim-estimativa = Stima dalla media dei tempi
sim-medido = Misurato nella simulazione
app-relatorio = Report
app-relatorio_ajuda = Scrive il report di questo strumento in HTML e PDF, nella cartella relatorios accanto al progetto o allo studio.
app-relatorio_salve = Salva prima: il report va nella cartella relatorios, accanto al progetto o allo studio.
rel-codigo = Codice
rel-versao = Versione
rel-qfd_legenda = ● forte (9) · ○ media (3) · △ debole (1). L'importanza di ogni caratteristica tecnica è la somma di peso × relazione.
rel-sentido = Verso
rel-pronto = Fatto
rel-componentes = Componenti
rel-explosao = Esplosione
rel-nivel = Livello
rel-quantidade = Quantità
rel-limites = Limiti
rel-carga = Carico stimato
rel-sem_corrida = Nessuna simulazione eseguita finora: la schermata della simulazione ha il pulsante Simula ora.

## il passo successivo nella barra in basso
app-proximo = Successivo: { $tela }
app-proximo_ajuda = Il passo successivo nel percorso di chi costruisce il progetto. La barra laterale porta a qualsiasi schermata.

## il nome dello studio all'inizio
ini-nome_titulo = Nuovo studio: { $ferramenta }
ini-nome_ajuda = Il nome compare nella barra laterale, nei report e nel file, quando salvi. Puoi lasciarlo vuoto e darlo al salvataggio.
ini-comecar = Inizia

## FMEA di progetto e di processo
app-fmea = FMEA
fer-fmea = FMEA
fer-fmea_texto = Elenca ciò che può guastarsi nel prodotto e nel processo, dai i voti e vedi dove agire per primo.
vis-fmea = Ciò che può guastarsi nel prodotto e nel processo, e che cosa fare prima che accada.
regra-fmea_projeto = Righe della FMEA di progetto risolte
regra-fmea_processo = Righe della FMEA di processo risolte
fmea-titulo = FMEA
fmea-explicacao = Ciò che può guastarsi, perché e che cosa fare prima che accada. Ogni riga riceve la severità (S), l'occorrenza (O) e la rilevazione (D), da 1 a 10, e l'app calcola l'RPN e la priorità d'azione. L'elenco è nell'ordine in cui agire.
fmea-npr = RPN
fmea-tipo_projeto = Di progetto
fmea-tipo_processo = Di processo
fmea-ap_alta = Alta
fmea-ap_media = Media
fmea-ap_baixa = Bassa
fmea-ap_alta_ajuda = Bisogna agire: riduci l'occorrenza o migliora la rilevazione, oppure registra perché i controlli di oggi bastano.
fmea-ap_media_ajuda = Conviene agire: cerca un'azione che riduca l'occorrenza o migliori la rilevazione.
fmea-ap_baixa_ajuda = I controlli di oggi bastano. Agire è facoltativo.
fmea-ap = Priorità
fmea-prioridade = Priorità d'azione: { $ap }
fmea-nova = Nuova riga
fmea-trazer_itens = Porta gli articoli della struttura
fmea-trazer_itens_ajuda = Crea una riga per ogni prodotto, assieme e pezzo della struttura che non ne ha ancora.
fmea-trazer_operacoes = Porta le operazioni dei cicli
fmea-trazer_operacoes_ajuda = Crea una riga per ogni operazione dei cicli che non ne ha ancora.
fmea-trazer_nada = Tutto ciò che c'è nel progetto ha già una riga.
fmea-trazidas = Righe create: { $n }. Scrivi in ognuna come può guastarsi.
fmea-vazio_titulo = Ancora nessuna riga
fmea-vazio_projeto = Nella FMEA di progetto, ogni riga parte da un articolo e dalla sua funzione: che cosa può smettere di fare, che cosa succede e perché.
fmea-vazio_processo = Nella FMEA di processo, ogni riga parte da un'operazione: che cosa può andare storto, che cosa succede e perché.
fmea-sem_nota = Senza voto: { $n }
fmea-sem_acao = Priorità alta senza azione: { $n }
fmea-criticas_sem_controle = Severità 9 o 10 senza caratteristica critica: { $n }
fmea-sem_modo = (senza modo di guasto)
fmea-a_avaliar = da valutare
fmea-excluir = Elimina riga
fmea-confirmar_excluir = Eliminare questa riga della FMEA?
fmea-excluida = Riga eliminata. Ctrl+Z annulla.
fmea-depois_da_acao = Dopo l'azione: RPN { $antes } → { $depois }
fmea-falta_nota = Dai i tre voti (S, O e D) per vedere l'RPN e la priorità d'azione.
fmea-passo_falha = Che cosa può guastarsi
fmea-passo_falha_ajuda = La funzione o la fase, come si guasta e che cosa succede quando si guasta.
fmea-item = Articolo
fmea-item_ajuda = L'articolo della struttura analizzato da questa riga.
fmea-operacao = Operazione
fmea-operacao_ajuda = L'operazione del ciclo analizzata da questa riga.
fmea-funcao = Funzione
fmea-funcao_ajuda = Ciò che l'articolo deve fare.
fmea-funcao_dica = es.: sostenere il ciclista
fmea-etapa = Fase
fmea-etapa_ajuda = La fase del processo.
fmea-etapa_dica = es.: saldare il telaio
fmea-modo = Modo di guasto
fmea-modo_ajuda = Come la funzione smette di essere svolta, o come la fase va storta.
fmea-modo_dica = es.: cricca nella saldatura
fmea-efeito = Effetto
fmea-efeito_ajuda = Ciò che il cliente o la fase successiva nota quando si guasta.
fmea-efeito_dica = es.: il telaio si rompe durante l'uso
fmea-s = Severità (S)
fmea-s_ajuda = La gravità dell'effetto. 1: nessuno se ne accorge. Da 4 a 6: il cliente è insoddisfatto. 7 e 8: il prodotto perde la funzione. 9 e 10: rischio per la sicurezza o violazione della legge.
fmea-passo_causa = Perché
fmea-passo_causa_ajuda = La causa del guasto e la probabilità che si verifichi.
fmea-causa = Causa
fmea-causa_ajuda = Ciò che fa accadere il guasto.
fmea-causa_dica = es.: cordone di saldatura troppo sottile
fmea-o = Occorrenza (O)
fmea-o_ajuda = La probabilità che la causa si verifichi. 1: quasi impossibile. Da 4 a 6: ogni tanto. 7 e 8: spesso. 9 e 10: quasi sempre.
fmea-passo_controles = Che cosa lo controlla già
fmea-passo_controles_ajuda = Ciò che esiste oggi per evitare la causa e per intercettare il guasto prima del cliente.
fmea-prevencao = Prevenzione
fmea-prevencao_ajuda = Ciò che esiste oggi per evitare la causa.
fmea-deteccao = Rilevazione
fmea-deteccao_ajuda = Ciò che esiste oggi per intercettare il guasto prima che arrivi al cliente.
fmea-d = Rilevazione (D)
fmea-d_ajuda = La probabilità che il controllo lo lasci passare. 1: lo intercetta sempre. Da 4 a 6: lo intercetta la maggior parte delle volte. 7 e 8: lo intercetta a volte. 9 e 10: non c'è controllo, o non lo intercetta.
fmea-controles = Controlli
fmea-passo_acao = Che cosa fare
fmea-passo_acao_ajuda = L'azione che riduce l'occorrenza o migliora la rilevazione, chi la fa ed entro quando.
fmea-pede_acao = Priorità alta: scrivi l'azione raccomandata, oppure perché i controlli di oggi bastano.
fmea-acao = Azione raccomandata
fmea-acao_ajuda = Che cosa fare perché il guasto accada meno o sia intercettato prima.
fmea-responsavel = Responsabile
fmea-prazo = Scadenza
fmea-passo_depois = Dopo l'azione
fmea-passo_depois_ajuda = Ciò che è stato fatto e i voti rivisti. Lascia vuoto il voto che non è cambiato.
fmea-acao_tomada = Azione eseguita
fmea-acao_tomada_ajuda = Ciò che è stato fatto davvero.
fmea-s2 = S rivista
fmea-o2 = O rivista
fmea-d2 = D rivista
fmea-revista_ajuda = Il voto dopo l'azione. Vuoto: vale ancora quello di prima.
fmea-ligacoes = Collegamenti
fmea-requisito = Requisito
fmea-requisito_ajuda = Il requisito che non è più soddisfatto quando avviene questo guasto.
fmea-caracteristica = Caratteristica
fmea-caracteristica_ajuda = La caratteristica critica che controlla questo guasto nel processo.
fmea-criar_car = Crea caratteristica
fmea-criar_car_ajuda = Crea la caratteristica critica che controlla questo guasto, sull'operazione e sull'articolo della riga. Il nominale e i limiti si compilano nella schermata Caratteristiche.
fmea-critica_sem_controle = Severità 9 o 10: questo guasto richiede una caratteristica critica che lo controlli.
fmea-car_criada = Caratteristica creata. Compila il nominale e i limiti nella schermata Caratteristiche.
fmea-linhas = Righe
fmea-rel_legenda = RPN = S × O × D. La priorità d'azione guarda prima la severità, poi l'occorrenza e la rilevazione; le righe sono nell'ordine in cui agire.
ex-fmea_f1 = Sostenere il ciclista
ex-fmea_m1 = Cricca nella saldatura del telaio
ex-fmea_e1 = Il telaio si rompe durante l'uso e il ciclista cade
ex-fmea_c1 = Cordone di saldatura troppo sottile
ex-fmea_p1 = Specifica del cordone di 3 mm
ex-fmea_d1 = Prova di fatica sul prototipo
ex-fmea_a1 = Provare tre telai fino a 100 mila cicli
ex-fmea_f2 = Frenare sotto la pioggia
ex-fmea_m2 = Frenata lunga su pista bagnata
ex-fmea_e2 = La bicicletta non si ferma in tempo
ex-fmea_c2 = Il pattino del freno si indurisce con il freddo
ex-fmea_m3 = Cordone con porosità
ex-fmea_e3 = Saldatura debole: il telaio non supera la prova
ex-fmea_c3 = Tubo con olio da taglio
ex-fmea_p3 = Pulizia dei tubi prima della saldatura
ex-fmea_d3 = Ispezione visiva di tutti i pezzi
ex-fmea_a3 = Lavare i tubi nello sgrassante
ex-fmea_t3 = Lavatrice installata prima della saldatura
ex-fmea_m4 = Tubo tagliato fuori lunghezza
ex-fmea_c4 = Battuta della sega sregolata
ex-fmea_p4 = Controllare la battuta a ogni cambio
ex-fmea_d4 = Calibro passa-non passa

## la linea non seriale: stazioni in parallelo, deviazioni, rilavorazione e scarto
rot-rede = Stazioni in parallelo e deviazioni
rot-paralelas_ajuda = Una stazione in parallelo è un'altra postazione che fa la stessa operazione, con il suo tempo. Il pezzo va a quella libera, e le postazioni condividono la stessa coda.
rot-nova_paralela = Stazione in parallelo
rot-retrabalho = Rilavorazione
rot-retrabalho_ajuda = La parte dei pezzi che torna indietro dopo questa operazione, per essere rifatta.
rot-volta_para = torna a
rot-volta_esta = questa operazione
rot-refugo = Scarto
rot-refugo_ajuda = La parte dei pezzi che esce dalla linea dopo questa operazione.
sim-paralelo = in parallelo
sim-volta = { $pct } % torna a { $recurso }
sim-refugo_pct = scarto { $pct } %
sim-kpi_refugo = Scarto per esecuzione
sim-kpi_refugo_det = { $pct } % di ciò che è arrivato
sim-mesma_fila = stessa coda
sim-paralela_de = in parallelo con { $recurso }
sim-exemplo_rede = Esempio con deviazioni
sim-rede_ajuda = La linea non è in serie: ogni freccia mostra dove va una variante, e il carico conta solo ciò che passa per ogni postazione, con i ritorni di rilavorazione.
exp-desvio_demais = { $fluxo }: in { $operacao }, rilavorazione e scarto superano il 95 %; sono stati ridotti al 95 %.
exr-cadeira = Sedia da ufficio
exr-estrutura = Struttura
exr-braco = Bracciolo
exr-assento = Seduta
exr-sem_braco = Senza braccioli
exr-com_braco = Con braccioli
exr-op_soldar = Saldare la struttura
exr-op_pintar = Verniciare
exr-op_injetar = Stampare il bracciolo
exr-op_inspecionar = Ispezionare
exr-rec_solda2 = Saldatura 2
exr-rec_cabine = Cabina di verniciatura
exr-rec_injetora = Pressa a iniezione
exr-rec_inspecao = Ispezione

## Il montaggio in parallelo: i componenti fatti insieme e la giunzione
sim-montagem = I componenti sono fatti
sim-montagem_serie = uno dopo l'altro
sim-montagem_paralelo = insieme, e si uniscono al montaggio
sim-montagem_ajuda = Uno dopo l'altro: lo stesso pezzo segue il ciclo di ogni componente e poi quello del prodotto. Insieme: ogni componente con un ciclo ha la sua linea, nelle quantità della struttura, e tutti si uniscono prima della prima operazione dell'articolo che li riceve.
sim-junta = unisce { $itens }
sim-refugo_repoe = scarto { $pct } %, con rimpiazzo
sim-kpi_repostas = Pezzi rimpiazzati per corsa
sim-kpi_repostas_det = componenti scartati e rifatti
sim-juncao_ajuda = Montaggio in parallelo: ogni componente con un ciclo ha la sua linea, che parte all'arrivo dell'ordine (all'arrivo, o al cerchietto). Il rombo segna dove i pezzi si uniscono, nelle quantità della struttura. Il carico conta le quantità e i pezzi rimpiazzati.
rel-juncao = Montaggio in parallelo
rel-juncao_item = Articolo montato
rel-juncao_recebe = Unisce
rel-juncao_antes = Prima di
exp-quantidade_inteira = { $fluxo }: { $item } entra { $quantidade } volte nella struttura; la giunzione usa { $usada }.
exp-volta_outro_trecho = { $fluxo }: la rilavorazione di { $operacao } tornerebbe sulla linea di un altro componente; con il montaggio in parallelo, rifà la propria operazione.

## Il montaggio in parallelo in un modello esistente
exp-juncao_fora_do_modelo = Il modello non ha il montaggio in parallelo: i tempi sono stati scritti come nella linea in serie. Generi di nuovo il modello per avere la giunzione.
exp-juncao_so_no_modelo = Il modello ha il montaggio in parallelo e il prodotto no: i tempi sono stati scritti come nella linea in serie. Generi di nuovo il modello.
exp-juncao_diferente = { $objeto }: la giunzione del modello non è quella del prodotto; le quantità della giunzione sono rimaste com'erano. Generi di nuovo il modello.

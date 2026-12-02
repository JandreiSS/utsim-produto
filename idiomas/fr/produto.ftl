# Traduction automatique, en attente de relecture humaine.
# Tradução automática, aguardando revisão humana.

## app.rs

app-subtitulo = Développement de produit
app-inicio = Accueil
app-abra_um_projeto = Ouvrez un projet depuis l'Accueil.
app-grupo_requisitos = Exigences
app-requisitos = Exigences
app-rastreabilidade = Traçabilité
app-mudancas = Demandes de modification
app-qfd = Maison de la qualité
app-grupo_fases = Phases
app-fases = Phases et jalons
app-grupo_produto = Produit
app-estrutura = Structure
app-variantes = Variantes
app-roteiros = Gammes
app-caracteristicas = Caractéristiques
app-grupo_simulacao = Simulation
app-simulacao = Pour la simulation
app-fase_atual = Phase : { $fase }
app-nao_abriu = Impossible d'ouvrir { $pasta } : { $erro }
app-revisao_n = révision { $n }
app-revisao_gravada = Révision { $n } enregistrée.
app-gravar_revisao = Enregistrer une révision
app-gravar_revisao_ajuda = Conserve une copie du projet dans son état actuel, qui ne change jamais (dans le dossier revisoes). Raccourci : Ctrl+R.

## abertura

ab-abrir = Ouvrir un projet
ab-abrir_ajuda = Choisissez le dossier d'un projet de produit existant.
ab-novo = Nouveau projet
ab-novo_ajuda = Commencez un projet vide. Vous enregistrez quand vous voulez.
ab-continuar = Continuer
ab-continuar_ajuda = Revenez à ce qui est ouvert.
ab-nada_aberto_ainda = Aucun projet ouvert pour l'instant.
ab-precisa_nome = Écrivez d'abord votre nom.
ab-recentes = Projets et études récents
ab-onde_explicacao = Un projet est un dossier contenant le fichier produto.json, les révisions et le journal ; il peut se trouver sur Google Drive pour que l'équipe voie le même projet. L'étude d'un outil est un seul fichier.
ab-seu_nome = Votre nom :
ab-escolha_pasta = Choisissez le dossier du projet
ab-nome_do_produto = Nom du produit
ab-pasta = Dossier
ab-sera_criada = Le dossier suivant sera créé : { $pasta }
ab-criar = Créer
ab-o_que_fazer = Que voulez-vous faire ?
ab-onde_salvo = Où c'est enregistré
ab-nada_aberto = Rien d'ouvert pour l'instant.
ab-nada_aberto_texto = Ce que vous ouvrez ou créez apparaît ici, pour y revenir en un clic.
ab-aberto_agora = Ouvert maintenant :
ab-mostrar_no_explorador = Afficher dans l'explorateur
ab-abrir_recente = Ouvrir
ab-nao_encontrada = introuvable
ab-tirar_da_lista = Retirer de la liste
ab-procurar = Parcourir…
ab-procurar_ajuda = Ouvre l'explorateur de fichiers pour choisir.
ab-dica_pasta = dossier : écrivez ou cliquez sur Parcourir…
ab-dica_arquivo = fichier : écrivez ou cliquez sur Parcourir…
ab-todos_os_arquivos = Tous les fichiers

## fases padrão

fase-ideia = Idée
fase-ideia_objetivo = Opportunité et périmètre
fase-ideia_c1 = Problème ou opportunité décrit
fase-ideia_c2 = Client cible défini
fase-conceito = Concept
fase-conceito_objetivo = Exigences et concept retenu
fase-conceito_c1 = Exigences du client approuvées
fase-conceito_c2 = Concept retenu
fase-projeto = Conception
fase-projeto_objetivo = Structure, spécifications et processus
fase-projeto_c1 = Structure du produit complète
fase-projeto_c2 = Gammes définies
fase-validacao = Validation
fase-validacao_objetivo = Prototype, essais et processus validés
fase-validacao_c1 = Vérifications approuvées
fase-validacao_c2 = Capabilité du processus vérifiée
fase-lancamento = Lancement
fase-lancamento_objetivo = Production et marché
fase-lancamento_c1 = Plan de contrôle validé
fase-lancamento_c2 = Production pilote terminée

## listas

tipo-cliente = Client
tipo-tecnico = Technique
tipo-regulatorio = Réglementaire
tipo-seguranca = Sécurité
tipo-qualidade = Qualité
prio-deve = Doit avoir
prio-deveria = Devrait avoir
prio-poderia = Pourrait avoir
prio-nao_agora = Pas maintenant
estado-rascunho = brouillon
estado-proposto = proposé
estado-aprovado = approuvé
estado-implementado = mis en œuvre
estado-verificado = vérifié
estado-rejeitado = rejeté
metodo-teste = Essai
metodo-inspecao = Inspection
metodo-analise = Analyse
metodo-demonstracao = Démonstration
resultado-pendente = en attente
resultado-passou = réussi
resultado-falhou = échoué
pedido-aberto = ouverte
pedido-aprovado = approuvée
pedido-rejeitado = rejetée
decisao-seguir = Poursuivre
decisao-segurar = Suspendre
decisao-voltar = Revenir en arrière
decisao-parar = Arrêter
item-produto = Produit
item-montagem = Assemblage
item-peca = Pièce
item-materia_prima = Matière première
item-comprado = Acheté
classe-critica = Critique
classe-maior = Majeure
classe-menor = Mineure
dist-constante = Constante
dist-uniforme = Uniforme
dist-triangular = Triangulaire
dist-normal = Normale
dist-exponencial = Exponentielle
dist-lognormal = Log-normale
dist-outra = Autre
dist-min = min
dist-max = max
dist-moda = mode
dist-media = moyenne
dist-desvio = écart-type

## requisitos.rs

req-titulo = Exigences
req-explicacao = Ce que le produit doit satisfaire. Commencez par ce que veut le client ; une nouvelle exigence technique s'ajoute sous celle qui est choisie.
req-novo_dica = titre de la nouvelle exigence
req-adicionar = Ajouter
req-filtro = Afficher :
req-todos = Toutes
req-vazio = Aucune exigence pour l'instant. Choisissez le type, écrivez le titre et cliquez sur Ajouter.
req-escolha = Choisissez une exigence dans la liste.
req-congelado = Approuvée : le texte ne change que par une demande de modification.
req-campo_titulo = Titre
req-campo_tipo = Type
req-campo_prioridade = Priorité
req-campo_pai = Sous
req-sem_pai = (au sommet)
req-campo_fonte = Source
req-campo_texto = Description
req-campo_criterio = Critère d'acceptation
req-campo_estado = État
req-excluir = Supprimer l'exigence
req-especificacoes = Spécifications
req-spec_descricao = Description
req-spec_alvo = Cible
req-spec_lie = LSI
req-spec_lse = LSS
req-spec_unidade = Unité
req-spec_caracteristica = Caractéristique
req-nova_spec = Nouvelle spécification
req-verificacoes = Vérifications
req-ver_descricao = Description
req-ver_spec = Vérifie
req-ver_todo = toute l'exigence
req-ver_data = Date
req-ver_responsavel = Responsable
req-nova_verif = Nouvelle vérification
req-historico = Historique
req-sem_historico = Aucune modification enregistrée.
req-resumo_dica = ce qui a changé
req-registrar = Enregistrer la modification
req-registrado = Modification enregistrée : version { $versao }.

## pedidos de mudança

pm-titulo = Demandes de modification
pm-explicacao = Une exigence approuvée ne change que par une demande approuvée. Approuver fait monter la version des exigences cochées et remet chacune à l'état proposé.
pm-novo_dica = titre de la demande
pm-abrir = Ouvrir la demande
pm-vazio = Aucune demande de modification.
pm-aberto_por = Ouverte par { $autor } le { $data }
pm-motivo = Motif
pm-impacto = Impact (coût, délai, processus, fournisseurs)
pm-requisitos = Exigences concernées
pm-aprovar = Approuver
pm-rejeitar = Rejeter
pm-decidido = Décidé par { $quem } le { $data }
pm-decisao_registrada = Décision enregistrée.

## rastreabilidade

ras-titulo = Traçabilité
ras-explicacao = Exigence → spécification → vérification. Cliquez sur une exigence pour la modifier.
ras-cobertura = Vérifiées : { $pct } %
ras-sem_spec = Sans spécification : { $n }
ras-sem_verif = Spécifications sans vérification : { $n }
ras-com_falha = En échec : { $n }
ras-requisito = Exigence
ras-estado = État
ras-especificacao = Spécification
ras-verificacao = Vérification
ras-falta_spec = à spécifier
ras-falta_verif = à vérifier

## qfd.rs

qfd-titulo = Maison de la qualité (QFD)
qfd-explicacao = Ce que veut le client (lignes) face à la façon dont le produit y répond (colonnes). Cliquez sur le dessin pour modifier : cellules, toit, flèches, poids et évaluation.
qfd-nova_necessidade = Besoin
qfd-nova_tecnica = Caractéristique technique
qfd-trazer_requisitos = Importer les exigences du client
qfd-trazer_ajuda = Crée une ligne pour chaque exigence du client qui n'est pas encore dans la maison.
qfd-exemplo = Voir un exemple
qfd-vazio_titulo = Construisez la maison de la qualité
qfd-vazio_texto = Commencez par les besoins du client, ou importez les exigences du client déjà écrites. Ajoutez ensuite les caractéristiques techniques qui y répondent.
qfd-nosso_produto = Notre produit
qfd-avaliando = Évaluation de :
qfd-meta = Objectif
qfd-concorrente_dica = concurrent
qfd-novo_concorrente = Ajouter un concurrent
qfd-correlacoes = Corrélations
qfd-correlacao_entre = { $a } × { $b } : cliquez pour changer (++, +, −, −−, aucune)
qfd-sentido_ajuda = Sens d'amélioration : cliquez pour changer (augmenter, sur la cible, diminuer).
qfd-sem_nome = (sans nom)
qfd-solta = Aucun besoin lié à cette caractéristique.
qfd-clique_editar = Cliquez pour modifier ; faites glisser pour changer l’ordre.
qfd-avaliacao = Évaluation concurrentielle
qfd-peso_ajuda = Poids de 1 à 5 : le clic ajoute, le clic droit retire.
qfd-necessidade = Besoin du client
qfd-necessidade_dica = besoin
qfd-peso = Poids
qfd-tecnica = Caractéristique technique
qfd-tecnica_dica = caractéristique
qfd-unidade = Unité
qfd-alvo = Cible
qfd-importancia = Importance
qfd-importancia_relativa = Importance relative
qfd-ordem = Rang
qfd-dificuldade = Difficulté
qfd-dificuldade_ajuda = Difficulté technique de 0 à 5 : cliquez pour changer.
qfd-fraca = Aucune caractéristique technique ne répond bien à ce besoin.
qfd-dica_editar = Cliquez sur un besoin ou une caractéristique technique pour modifier le texte, la cible et la difficulté.
qfd-tirar = Retirer
qfd-concorrentes = Produits évalués :
qfd-forte = forte (9)
qfd-media = moyenne (3)
qfd-fraca_rel = faible (1)
qfd-aumentar = augmenter
qfd-no_alvo = sur la cible
qfd-diminuir = diminuer
qfd-dica_cliques = Le clic change le symbole ; le clic droit sur une cellule l'efface. Dans l'évaluation, cliquez sur la note de celui qui est choisi dans « Évaluation de ».
qfd-celula = { $nec } × { $tec } : { $forca } · poids { $peso } → { $pontos }
qfd-ex_n1 = Léger à porter
qfd-ex_n2 = Résistant aux chutes
qfd-ex_n3 = Confortable à tenir
qfd-ex_n4 = Prix abordable
qfd-ex_t1 = Masse
qfd-ex_t2 = Épaisseur de paroi
qfd-ex_t3 = Rayon de la poignée
qfd-ex_t4 = Coût de la matière
qfd-ex_concorrente = Concurrent A

## fases.rs

fas-titulo = Phases et jalons
fas-explicacao = Chaque phase se termine par un jalon. Une fois les livrables remis, la liste de contrôle complète et les approbateurs d'accord, le jalon décide : poursuivre, suspendre, revenir en arrière ou arrêter.
fas-concluida = terminée
fas-em_andamento = en cours
fas-a_fazer = à faire
fas-nova_fase = Nouvelle phase
fas-fase_n = Phase { $n }
fas-projeto_concluido = Projet terminé.
fas-projeto_parado = Projet arrêté.
fas-fase_titulo = Phase { $n } : { $nome }
fas-nome = Nom
fas-objetivo = Objectif
fas-inicio = Début prévu
fas-fim = Fin prévue
fas-entregas = Livrables
fas-entrega_dica = livrable
fas-responsavel = responsable
fas-documento = où il se trouve
fas-nova_entrega = Nouveau livrable
fas-checklist = Liste de contrôle
fas-novo_item = Nouvel élément
fas-aprovadores = Approbateurs
fas-aprovador_dica = nom ou service
fas-aprovou = a approuvé
fas-novo_aprovador = Nouvel approbateur
fas-remover_fase = Supprimer la phase
fas-portao = Jalon
fas-sem_pendencias = Rien en attente : vous pouvez poursuivre.
fas-pendencias = { $n ->
    [one] Il manque { $n } élément :
   *[other] Il manque { $n } éléments :
}
fas-pend_entrega = livrable : { $nome }
fas-pend_checklist = liste de contrôle : { $nome }
fas-pend_aprovador = approbation : { $nome }
fas-justificativa = justification
fas-seguir_bloqueado = Réglez les points en attente de la porte avant de continuer.
fas-decisao_registrada = Décision du jalon enregistrée.
fas-linha_do_tempo = Chronologie
fas-sem_decisoes = Aucune décision de jalon pour l'instant.

## estrutura.rs

est-titulo = Structure du produit
est-explicacao = Les articles et la nomenclature à plusieurs niveaux. Un nouvel article s'ajoute comme composant de l'article choisi.
est-novo_dica = nom du nouvel article
est-adicionar = Ajouter un article
est-escolha = Choisissez un article dans la liste.
est-codigo = Code
est-nome = Nom
est-tipo = Type
est-unidade = Unité
est-cor = Couleur en 3D
est-componentes = Composants (par unité)
est-escolha_componente = choisissez le composant
est-por_componente = Ajouter le composant
est-excluir = Supprimer l'article
est-explosao = Éclatement (quantité par unité de produit)

## variantes

var-titulo = Variantes
var-explicacao = Le même produit avec des options : composants remplacés, retirés ou ajoutés. La demande indique quelle part de chacune entre dans la simulation.
var-nova_dica = nom de la variante
var-adicionar = Ajouter une variante
var-sem_produto = Créez d'abord un article de type produit dans la Structure.
var-vazio = Aucune variante : la simulation utilise chaque produit tel quel. Une variante est le même produit avec un composant remplacé, retiré ou ajouté.
var-nome = Nom
var-produto = Produit
var-demanda = Demande
var-pct = { $pct } % de la demande
var-trocas = Remplacements
var-tirar = (retirer)
var-nova_troca = Nouveau remplacement
var-novo_extra = Composant en plus
var-excluir = Supprimer la variante

## roteiros.rs

rot-titulo = Gammes
rot-explicacao = Les opérations de chaque article, dans l'ordre. La ressource devient un processeur dans le modèle UTSim ; des ressources de même nom forment le même poste.
rot-sem_itens = Une gamme appartient à un article du produit. Créez le premier ici et nommez-le ; les autres articles sont dans la Structure.
rot-item = Article :
rot-nova_operacao = Nouvelle opération
rot-operacao_n = Opération { $n }
rot-vazio = Cet article n'a pas encore d'opérations. Chaque opération a une ressource (poste ou machine) et un temps.
rot-sequencia = Séquence
rot-nome = Nom
rot-recurso = Ressource
rot-recurso_dica = poste ou machine
rot-capacidade = Capacité
rot-tempo = Temps de traitement
rot-setup = Réglage
rot-tempos_variante = Temps propres à chaque variante
rot-excluir = Supprimer l'opération

## características

car-titulo = Caractéristiques critiques
car-explicacao = Mesures du produit avec des limites. Liées à une opération, elles vont au nœud dans le modèle et la Qualité les lit de là.
car-nova = Nouvelle caractéristique
car-vazio = Aucune caractéristique pour l'instant. Une caractéristique est une mesure du produit avec des limites, par exemple une longueur de 500 ± 2 mm.
car-nome = Nom
car-nominal = Nominale
car-lie = LSI
car-lse = LSS
car-unidade = Unité
car-classe = Classe
car-item = Article
car-operacao = Opération
car-desvio = Écart-type
car-desvio_ajuda = L'écart-type attendu du processus. Zéro : un huitième de la tolérance (Cp 1,33).
car-problema = { $nome } : { $problema }
car-prob_sem_nome = sans nom
car-prob_limites = la LSI doit être inférieure à la LSS
car-prob_nominal = la valeur nominale est hors des limites

## simulacao.rs

sim-titulo = Pour la simulation
sim-explicacao = Les gammes deviennent une ligne : une file par poste, un type d'article par variante et les caractéristiques sur les nœuds. Chaque variante suit sa gamme, avec les postes en parallèle, la retouche et le rebut. Simulez ici même, ou générez le modèle pour l'ouvrir dans UTSim.
sim-linha = La ligne
sim-recurso = Ressource
sim-capacidade = Capacité
sim-tempo_de = Temps moyen : { $nome }
sim-mistura = L'arrivée mélange les variantes selon la demande. Chaque variante suit sa gamme : elle n'entre pas dans la file d'une ressource qu'elle n'utilise pas.
sim-corrida = L'exécution
sim-intervalo = Intervalle moyen entre arrivées
sim-duracao = Durée
sim-aquecimento = Échauffement
sim-replicacoes = Réplications
sim-unidade_tempo = L'intervalle, la durée et l'échauffement sont dans la même unité de temps que les gammes. Le modèle ne fixe pas l'unité : choisissez-en une (les secondes, par exemple) et gardez-la partout.
sim-gerar_titulo = Générer un nouveau modèle
sim-gerar = Générer le modèle
sim-gerar_ajuda = Enregistre un fichier .ron qu'UTSim ouvre (remplace le fichier s'il existe déjà).
sim-gerado = Modèle enregistré dans { $arquivo }.
sim-atualizar_titulo = Mettre à jour un modèle existant
sim-atualizar_explicacao = Enregistre les temps, les capacités, les réglages et les caractéristiques dans les processeurs de même nom. La disposition et le reste du modèle restent tels quels.
sim-atualizar = Mettre à jour le modèle
sim-atualizado = Modèle mis à jour : { $arquivo }.
sim-avisos = Avertissements
sim-filtro_ron = Modèle UTSim (.ron)

## atalhos, exemplo e estados vazios

app-atalhos = Raccourcis
app-atalhos_ajuda = Ctrl+S enregistre. Ctrl+Shift+S enregistre sous. Ctrl+R enregistre une révision. Ctrl+Z annule ; Ctrl+Y ou Ctrl+Shift+Z rétablit. Ctrl+1 à Ctrl+9 changent d'écran, dans l'ordre de la barre.
app-gravado_agora = Enregistré.
app-carregar_exemplo = Charger l'exemple du vélo
ab-fases = Phases
req-vazio_titulo = Écrivez la première exigence
req-vazio_texto = Commencez par ce que veut le client. Déclinez ensuite en exigences techniques, réglementaires, de sécurité et de qualité, chacune sous celle dont elle découle.
req-primeiro = Première exigence
req-novo_titulo = Nouvelle exigence
req-soltar_topo = Déposez ici pour placer au sommet
req-dica_arrastar = Glissez sur une autre exigence pour la placer dessous. Avec Maj, elle passe juste avant, au même niveau.
req-movido = Exigence déplacée.
pm-vazio_titulo = Aucune demande de modification
est-vazio_titulo = Construisez la structure du produit
est-vazio_texto = Créez le produit et les articles qui le composent : assemblages, pièces, matières premières et articles achetés. Glissez un article sur un autre pour le placer comme composant.
est-primeiro_produto = Créer le produit
est-novo_produto = Nouveau produit
est-soltar_aqui = Déposez ici pour placer comme composant
est-dica_arrastar = Glissez sur un autre article pour le placer comme son composant.
est-posto_em = { $item } placé dans { $pai }.
var-vazio_titulo = Aucune variante
rot-vazio_titulo = Aucune opération
rot-sem_itens_titulo = Aucun article
car-vazio_titulo = Aucune caractéristique
fas-vazio_titulo = Choisissez les phases du projet
fas-vazio_texto = Utilisez le modèle standard (Idée, Concept, Conception, Validation, Lancement), l'APQP, ou construisez le vôtre phase par phase.
fas-usar_padrao = Modèle standard
fas-usar_apqp = Modèle APQP
fas-apqp_ajuda = Les cinq phases de la planification avancée de la qualité du produit, avec la liste de contrôle de chacune.
fas-trocar_modelo = Changer de modèle :
fas-dica_arrastar = Glissez une phase qui n'a pas encore commencé pour changer l'ordre.

## modelo APQP

apqp-1 = Planifier et définir
apqp-1_objetivo = Voix du client, objectifs et plan du programme
apqp-1_c1 = Objectifs de conception et de fiabilité définis
apqp-1_c2 = Liste préliminaire des caractéristiques spéciales
apqp-1_c3 = Plan et calendrier du programme approuvés
apqp-2 = Conception du produit
apqp-2_objetivo = Dessin, spécifications et vérification de la conception
apqp-2_c1 = AMDEC de conception faite
apqp-2_c2 = Dessins et spécifications validés
apqp-2_c3 = Vérification de la conception terminée
apqp-3 = Conception du processus
apqp-3_objetivo = Flux du processus, implantation et plan de contrôle de préproduction
apqp-3_c1 = Logigramme du processus prêt
apqp-3_c2 = AMDEC de processus faite
apqp-3_c3 = Plan de contrôle de préproduction
apqp-4 = Validation du produit et du processus
apqp-4_objetivo = Lot pilote, capabilité et approbation de la pièce
apqp-4_c1 = Lot pilote produit
apqp-4_c2 = Étude de capabilité et de mesure approuvées
apqp-4_c3 = Approbation de la pièce de série
apqp-5 = Retour d'expérience et amélioration
apqp-5_objetivo = Moins de variation, client satisfait, leçons apprises
apqp-5_c1 = Plan de contrôle de production en usage
apqp-5_c2 = Leçons apprises enregistrées

## exemplo da bicicleta

ex-bicicleta = Vélo urbain
ex-quadro = Cadre
ex-roda26 = Roue 26 pouces
ex-roda29 = Roue 29 pouces
ex-raio = Rayon
ex-tubo = Tube en aluminium
ex-aro26 = Jante 26
ex-aro29 = Jante 29
ex-op_corte = Couper les tubes
ex-op_solda = Souder le cadre
ex-op_raiar = Rayonner la roue
ex-op_montar = Montage final
ex-rec_serra = Scie
ex-rec_solda = Soudure
ex-rec_rodas = Roues
ex-rec_montagem = Montage
ex-car_comprimento = Longueur du cadre
ex-car_solda = Cordon de soudure
ex-req_leve = Léger à porter sur l'épaule
ex-req_massa = Masse totale jusqu'à 12 kg
ex-req_freio = Freiner en sécurité sous la pluie
ex-req_norma = Respecter la norme des vélos
ex-req_quadro = Cadre dans la tolérance
ex-fonte_cliente = Enquête auprès de cyclistes urbains
ex-criterio_leve = 8 personnes sur 10 le soulèvent sans effort
ex-spec_massa = Masse du vélo monté
ex-spec_freio = Distance de freinage à 25 km/h, piste mouillée
ex-ver_balanca = Pesée sur balance étalonnée
ex-ver_pista = Essai sur piste mouillée
ex-entrega_pesquisa = Étude de marché
ex-entrega_caso = Dossier d'affaires
ex-diretoria = Direction
sim-chegada = Arrivée
sim-a_cada = toutes les { $t }
sim-saida = Sortie
sim-carga = charge { $pct } %
sim-gargalo = goulot
sim-carga_ajuda = La charge est estimée à partir de la moyenne des temps, pondérée par la demande, rapportée à la capacité et à l'intervalle entre arrivées. Au-dessus de 100 %, la file grossit sans fin ; la simulation montre la variation.

## rodada de acabamento

est-arraste_para_ca = Glissez ici un article de la liste
qfd-conflito = { $a } et { $b } tirent en sens opposés : améliorer l’une dégrade l’autre.
qfd-legenda_titulo = Symboles
req-cancelar = Annuler
req-confirmar_excluir = Supprimer cette exigence ? Ses enfants remontent au premier niveau.
req-contagem = { $spec } spéc. · { $ok }/{ $ver } vérif.
req-contagem_ajuda = Spécifications, et vérifications réussies sur le total.
req-excluir_ajuda = Demande une confirmation avant de supprimer.
req-sec_identificacao = Identification
req-sem_spec = Aucune spécification pour l’instant. Exprimez l’exigence en chiffres : cible, limites et unité.
req-sem_verif = Aucune vérification pour l’instant. Indiquez comment l’exigence sera prouvée : essai, inspection, analyse ou démonstration.
req-spec_descricao_dica = ce qui est mesuré
req-spec_vazio_ajuda = Cible, LSI et LSS : laissez vide ce qui ne s’applique pas.

## integração e datas

data-dica = AAAA-MM-JJ
data-invalida = Date non valide. Utilisez AAAA-MM-JJ (ou JJ/MM/AAAA).
data-antes = Cette date est antérieure à {"{"}limite{"}"}.
est-sec_identificacao = Identification
est-confirmar_excluir = Supprimer cet article ? Il sort aussi des listes, des variantes et des gammes.
int-no_aberto = Ouvert depuis le nœud { $no } du simulateur : la gamme de l’article qui y passe.
int-no_sem_roteiro = Aucune gamme de ce projet ne passe par la ressource { $no }.
int-sem_qualidade = UTSim Qualidade n’est pas installé sur cet ordinateur : installez-le depuis le launcher UTSim.
int-qualidade = Qualité
int-qualidade_ajuda = Ouvre UTSim Qualidade sur le nœud de cette opération, dans le dernier modèle généré ou mis à jour. À sa fermeture, l’étude de capabilité revient avec le Cpk.
int-qualidade_sem_operacao = Choisissez d’abord l’opération où la caractéristique est mesurée.
int-qualidade_sem_modelo = Générez ou mettez à jour d’abord le modèle dans l’écran Pour la simulation.
int-qualidade_aberta = UTSim Qualidade ouvert sur le nœud { $no }.

## diário, assinaturas e modelo ligado

app-grupo_equipe = Équipe
app-diario = Journal
dia-chegou = Des modifications d’autres personnes sont arrivées.
dia-titulo = Journal
dia-explicacao = Plusieurs personnes peuvent modifier ce projet en même temps, chacune sur son ordinateur, avec le dossier sur Google Drive. Chaque enregistrement devient un nouveau fichier, signé avec la clé de qui l’a fait ; l’application réunit les enregistrements de tous toutes les quelques secondes. Modifications du même champ : la plus récente l’emporte.
dia-confere = Tout est conforme
dia-resumo = { $lotes } enregistrements de { $pessoas } personnes, tous signés par leur auteur. { $selos } signatures de jalon.
dia-problemas = Quelque chose n’est pas conforme
dia-selos_ruins = { $n ->
    [one] Une signature de jalon n’est pas conforme (le fichier a été modifié).
   *[other] { $n } signatures de jalon ne sont pas conformes (les fichiers ont été modifiés).
}
dia-problemas_ajuda = Un enregistrement non conforme reste hors du projet. Cela révèle une modification faite hors de l’application sans l’empêcher, et ce n’est pas une signature ayant valeur légale.
dia-pendentes = { $n ->
    [one] Un fichier arrive encore par la synchronisation.
   *[other] { $n } fichiers arrivent encore par la synchronisation.
}
dia-pessoas = Personnes
dia-ninguem = Personne n’a encore enregistré.
dia-voce = vous
dia-n_lotes = { $n ->
    [one] 1 enregistrement
   *[other] { $n } enregistrements
}
dia-ultima = dernier le { $quando }
dia-n_selos = { $n ->
    [one] 1 signature de jalon
   *[other] { $n } signatures de jalon
}
dia-sua_chave = Votre clé sur cet ordinateur commence par { $chave }. Elle reste dans votre profil, jamais dans le dossier du projet.
dia-linha = Enregistrements
dia-sem_lotes = Aucun enregistrement pour l’instant : la première modification en crée un.
dia-n_ops = { $n ->
    [one] 1 modification
   *[other] { $n } modifications
}
dia-mais_antigos = et { $n } enregistrements plus anciens.
dia-area_revisao = Révision
dia-area_projeto = Projet
dia-prob_hash = Un enregistrement de { $pessoa } a été modifié après coup et reste hors du projet.
dia-prob_assinatura = Un enregistrement de { $pessoa } a une signature non conforme et reste hors du projet.
dia-prob_autor = Un enregistrement au nom de { $pessoa } a été signé par une autre clé et reste hors du projet.
dia-prob_corpo = Un fichier du dossier de { $pessoa } n’est pas un enregistrement de l’application et reste hors du projet.
dia-prob_falta = Il manque des enregistrements de { $pessoa } après le numéro { $n } (le dossier se synchronise encore ?).
dia-prob_ordem = L’enregistrement { $n } de { $pessoa } ne pointe pas vers le précédent.
dia-prob_bifurcacao = { $pessoa } a deux enregistrements { $n } différents (une sauvegarde restaurée ?).
fas-assinar = Signer
fas-assinar_ajuda = Scelle votre approbation avec la clé de cet ordinateur. Si la phase change ensuite, la signature le signale.
fas-assinada_ok = Signature enregistrée.
fas-assinada = signée
fas-assinada_mudou = modifiée depuis
fas-assinatura_invalida = non conforme
fas-assinada_ajuda = Signée par { $quem }, clé { $chave }.
sim-ligado = Modèle lié : { $arquivo }
sim-ligado_em_dia = Modèle lié et à jour : { $arquivo }
sim-ligado_pilula = lié
sim-para_tras_pilula = en retard
sim-para_tras = Le modèle { $arquivo } est en retard : la structure, les gammes ou les caractéristiques ont changé après son enregistrement.
sim-atualizar_ligado = Mettre à jour le modèle lié
sim-atualizar_ligado_ajuda = Écrit les temps, les capacités, les réglages et les caractéristiques dans le modèle, sans toucher à l’implantation.
sim-ligado_sumiu = Le fichier du modèle n’est plus là. Générez-en un nouveau ci-dessous.

## capacidade que volta da Qualidade

car-cpk = Cpk
car-cpk_aguardando = en attente…
car-cpk_aguardando_ajuda = UTSim Qualidade est ouvert sur le nœud de cette caractéristique. Faites-y l’étude de capabilité et fermez l’application : le Cpk revient ici.
car-cpk_ajuda = Pas encore d’étude de capabilité. Le bouton Qualité ouvre UTSim Qualidade sur le nœud ; à sa fermeture, le Cp et le Cpk reviennent ici.
car-cpk_historico = Études de capabilité (la plus récente d’abord) :
car-cpk_chegou = La capabilité de { $nome } est revenue de Qualidade : Cpk { $cpk }.
car-cpk_sem_estudo = Qualidade a été fermé sans étude de capabilité de { $nome }.
car-cpk_erro = Qualidade n’a pas fait l’étude de { $nome } : { $erro }
car-cpk_outras = { $n ->
    [one] Une caractéristique de plus a reçu son Cpk.
   *[other] { $n } caractéristiques de plus ont reçu leur Cpk.
}

## avisos e erros da exportação (utsim_produto_core::simulacao::Mensagem)
exp-sem_produto = Il n’y a pas de produit à simuler : créez un article de type produit ou une variante.
exp-sem_recursos = Aucune opération n’a de ressource : définissez les gammes avant de simuler.
exp-fora_de_ordem = { $fluxo } : passe par { $recurso } hors de l’ordre de la ligne ; la ligne suit l’ordre du premier produit.
exp-operacao_sem_recurso = { $fluxo } : l’opération { $operacao } n’a pas de ressource et reste en dehors.
exp-passa_duas_vezes = { $fluxo } : passe deux fois par { $recurso } ; seule la première opération compte.
exp-tempo_invalido = { $recurso } : temps non valide ({ $erro }).
exp-caracteristica_repetida = { $recurso } : la caractéristique { $nome } apparaît deux fois ; seule la première est prise.
exp-intervalo_zero = L’intervalle entre arrivées doit être supérieur à zéro.
exp-demanda_zero = La demande des variantes est nulle.
exp-recurso_reservado = Une ressource ne peut pas s’appeler { $recurso } : renommez-la dans la gamme.
exp-tipo_novo = Nouveau type d’article dans le modèle : { $tipo }.
exp-sem_processador = Le modèle n’a pas de processeur { $recurso }.
exp-nao_e_processador = { $recurso } existe dans le modèle, mais ce n’est pas un processeur.

## relatório do portão (relatorio.rs)
rel-botao = Rapport du jalon
rel-botao_ajuda = Enregistre le rapport de cette phase (HTML et PDF) dans le dossier relatorios du projet.
rel-gravado = Rapport enregistré dans { $arquivo } (avec le PDF à côté).
rel-titulo = Jalon : { $fase }
rel-revisao = Révision { $n }
rel-fase = Phase
rel-projeto = Projet
rel-situacao = État
rel-nenhuma = Aucune.
rel-entrega = Livrable
rel-responsavel = Responsable
rel-onde = Emplacement
rel-feita = Fait
rel-item = Élément
rel-ok = OK
rel-nome = Nom
rel-data = Date
rel-assinatura = Signature
rel-decisoes = Décisions de ce jalon
rel-decisao = Décision
rel-quem = Qui
rel-sim = oui
rel-nao = non
rel-aviso_assinatura = La colonne Signature montre les sceaux de l’application : ils révèlent une modification faite hors de l’application, mais ce ne sont pas des signatures électroniques ayant valeur légale.
rel-rodape = Rapport généré par UTSim Produit.
rot-tirar_caracteristica_aviso = Retire la caractéristique et tout son historique de Cpk.
qfd-tirar_necessidade_aviso = Retire le besoin et toutes les relations de sa ligne.
qfd-tirar_tecnica_aviso = Retire la caractéristique technique et toutes les relations de sa colonne.
qfd-tirar_concorrente_aviso = Retire le concurrent et toutes ses notes.
qfd-trazer_sem_requisitos = Le projet n’a pas d’exigences client à importer.
fas-trocar_modelo_aviso = Remplace toutes les phases ; livrables, checklist, approbateurs et dates saisis sont perdus.
fas-confirmar_decisao = Enregistrer la décision « { $decisao } » ? Elle va au journal et ne peut pas être annulée.
fas-confirmar = Confirmer
fas-cancelar = Annuler

## excluir e desfazer (app.rs, widgets.rs)
app-desfazer = Annuler
app-desfazer_ajuda = Annule la dernière modification du projet (Ctrl+Z).
app-refazer = Rétablir
app-refazer_ajuda = Rétablit ce qui a été annulé (Ctrl+Y ou Ctrl+Shift+Z).
app-desfeito = Modification annulée. Ctrl+Y la rétablit.
app-refeito = Modification rétablie.
req-excluido = Exigence { $codigo } supprimée. Ctrl+Z annule.
est-excluido = { $nome } supprimé. Ctrl+Z annule.

## regras do projeto (utsim_produto_core::Erro::Aviso), reabrir, remover fase e pedido
err-quantidade_zero = La quantité doit être supérieure à zéro.
err-item_nao_existe = L’article #{ $id } n’existe pas.
err-item_ciclo = L’article se retrouverait dans lui-même.
err-componente_fora = Le composant n’est pas dans cet article.
err-requisito_ciclo = L’exigence se retrouverait sous elle-même.
err-requisito_nao_existe = L’exigence #{ $id } n’existe pas.
err-requisito_aprovado = { $codigo } est déjà approuvée : la modifier demande une demande de modification approuvée.
err-pedido_nao_existe = La demande #{ $id } n’existe pas.
err-pedido_decidido = { $codigo } a déjà été décidée.
err-pedido_usado = { $codigo } a été approuvée et figure dans l’historique des exigences : elle reste comme trace.
err-projeto_encerrado = Le projet est clos. Rouvrez-le pour décider à nouveau.
err-projeto_aberto = Le projet n’est pas clos.
err-sem_fases = Il n’y a pas de phases.
err-portao_pendencias = Le jalon a { $n } point(s) en attente.
err-primeira_fase = Déjà à la première phase.
err-fase_fora = Cette phase n’est pas dans la liste.
err-fase_comecou = Seules les phases pas encore commencées changent de place ou sont retirées.
err-fase_com_decisao = La phase a des décisions enregistrées et reste comme trace.
decisao-reabrir = Rouvrir
fas-reabrir = Rouvrir le projet
fas-reabrir_aviso = Revient à la phase où était le projet, et la réouverture entre dans la chronologie.
fas-reaberto = Projet rouvert.
fas-removida = Phase { $nome } retirée.
pm-excluir = Supprimer la demande
pm-excluir_aviso = Supprime la demande. Une demande approuvée reste, car elle figure dans l’historique des exigences.
pm-excluido = Demande { $codigo } supprimée.

## visão geral, salvar e os campos por tipo de requisito
app-visao = Vue d'ensemble
app-nao_salvou = Impossible d'enregistrer dans { $pasta } : { $erro }
app-salvo_em = Enregistré dans { $pasta }. Désormais le projet s'enregistre tout seul.
app-salvar_ajuda = Enregistre le projet (Ctrl+S). La première fois, demande le nom et le dossier.
app-salvar_como_ajuda = Enregistre une copie dans un autre dossier et continue dedans (Ctrl+Shift+S).
ab-salvar_projeto = Enregistrer le projet
dia-sem_pasta_titulo = Le journal commence quand le projet est enregistré
dia-sem_pasta_texto = Une fois enregistré dans un dossier, chaque modification est consignée ici, avec son auteur et sa date.
sim-falta_titulo = Pas encore possible de simuler
pm-requisitos_ajuda = Une demande de modification sert à changer des exigences déjà approuvées. Elles seules apparaissent ici.
pm-sem_aprovados = Aucune exigence approuvée pour l'instant. Tant qu'une exigence n'est pas approuvée, modifiez-la directement dans l'écran Exigences.
vis-titulo = Vue d'ensemble
vis-explicacao = Les étapes pour monter le projet, dans l'ordre. Commencez où vous voulez et enregistrez quand vous voulez.
vis-nome_dica = ex. : Vélo de ville
vis-descricao = Description
vis-descricao_dica = à quoi sert le produit et pour qui
vis-passos = Étapes du projet
vis-requisitos = Ce que le produit doit satisfaire : ce que veut le client, normes, sécurité et qualité.
vis-qfd = Relie ce que veut le client aux caractéristiques techniques et montre ce qui pèse le plus.
vis-estrutura = Les pièces et les ensembles du produit, avec la quantité de chacun.
vis-roteiros = Comment chaque article est fabriqué : les opérations, les ressources et les temps.
vis-caracteristicas = Les mesures qui comptent, avec leurs limites, et l'opération où chacune naît.
vis-simulacao = Simule la ligne pour tester la capacité avant de produire, et génère le modèle pour UTSim.
vis-fases = Découpe le projet en phases et décide, à chaque jalon, s'il continue.
vis-modelo_gerado = modèle généré
vis-abrir = Ouvrir
vis-comecar = Commencer
vis-quantos = { $n } pour l'instant
vis-vazio = encore vide
vis-exemplo_ajuda = Remplit le projet avec un exemple complet, pour découvrir l'application sans rien saisir.
tipo-cliente_ajuda = Ce que veut le client, avec ses mots. Pas encore de chiffres.
tipo-tecnico_ajuda = Comment le produit répond à une demande, en termes d'ingénierie. Il y a souvent un chiffre : cible et limites.
tipo-regulatorio_ajuda = Ce qu'exige une norme ou une loi. Il faut une preuve que c'est respecté.
tipo-seguranca_ajuda = Ce qui évite un danger pour ceux qui utilisent ou fabriquent le produit.
tipo-qualidade_ajuda = Un niveau de qualité que le produit ou le procédé doit tenir.
req-campo_titulo_ajuda = Une phrase courte qui énonce l'exigence.
req-campo_tipo_ajuda = Client : ce qu'il veut. Technique : comment le produit y répond. Réglementaire : ce qu'exige la norme. Sécurité : ce qui évite un danger. Qualité : un niveau à tenir.
req-campo_prioridade_ajuda = Doit avoir : sans cela le produit ne convient pas. Devrait avoir : important, mais on peut lancer sans. Pourrait avoir : bien si cela rentre. Pas maintenant : reporté à une version suivante.
req-campo_atende = Répond à
req-campo_atende_ajuda = L'exigence que celle-ci traduit en ingénierie. C'est en général une demande du client.
req-fonte_cliente = Qui l'a demandé
req-fonte_cliente_ajuda = D'où vient la demande : un client, une enquête, une réclamation, le service commercial.
req-fonte_cliente_dica = ex. : enquête auprès de 40 cyclistes
req-fonte_norma = Norme ou loi
req-fonte_norma_ajuda = La norme ou la loi qui l'exige, avec l'article.
req-fonte_norma_dica = ex. : ISO 4210, article 4.2
req-fonte_perigo = Danger ou norme
req-fonte_perigo_ajuda = Le danger que cette exigence évite, ou la norme de sécurité qui l'impose.
req-fonte_perigo_dica = ex. : chute due à la rupture de la fourche
req-campo_texto_ajuda = L'exigence en toutes lettres, avec le contexte dont aurait besoin quelqu'un d'extérieur.
req-campo_como_saber = Comment savoir qu'elle est satisfaite
req-campo_como_saber_ajuda = Ce qui doit se passer pour que tout le monde convienne que l'exigence est satisfaite.
req-campo_como_saber_dica = ex. : le cycliste soulève le vélo d'une main
req-campo_situacao = État
req-campo_situacao_ajuda = Brouillon : encore en rédaction. Proposé : prêt à être évalué. Approuvé : verrouillé, ne change que par une demande de modification. Implémenté et vérifié : déjà dans le produit et prouvé. Rejeté : ne sera pas fait.
req-especificacoes_opcional = En chiffres (facultatif)
req-especificacoes_ajuda = Dites l'exigence en chiffres : la cible et les limites (LSI est le minimum accepté, LSS le maximum). Laissez vide ce qui ne s'applique pas.
req-verificacoes_ajuda = Comment cette exigence sera prouvée : essai, inspection, analyse ou démonstration, et le résultat.
req-mais_detalhes = Plus de détails
req-campo_pai_ajuda = L'exigence au-dessus dans la hiérarchie. Tout en haut : elle ne dépend d'aucune autre.
req-campo_origem = Origine
req-campo_origem_ajuda = D'où vient cette exigence, si vous voulez le noter.
req-historico_ajuda = Chaque modification consignée fait monter la version et garde qui a modifié, quand et quoi.

## o caminho do portão, a ajuda dos campos e a operação com Excluir
decisao-seguir_ajuda = Passe à la phase suivante. Seulement quand le jalon n'a plus rien en attente.
decisao-segurar_ajuda = Reste dans la phase et consigne que le jalon a été évalué et qu'il manque encore quelque chose.
decisao-voltar_ajuda = Revient à la phase précédente, pour refaire ce qui n'était pas bon.
decisao-parar_ajuda = Clôt le projet ici. Il peut être rouvert plus tard.
decisao-reabrir_ajuda = Rouvre le projet dans la phase où il était.
fas-nome_ajuda = Comment la phase apparaît dans la ligne des phases et dans les rapports.
fas-objetivo_ajuda = Ce qui doit être réglé à la fin de cette phase.
fas-passo_entregas = Quoi livrer
fas-passo_entregas_ajuda = Les documents, prototypes ou rapports que la phase produit. Cochez chacun quand il est prêt.
fas-passo_checklist = Quoi vérifier
fas-passo_checklist_ajuda = Les questions dont la réponse doit être « oui » avant de continuer.
fas-passo_aprovadores = Qui approuve
fas-passo_aprovadores_ajuda = Les personnes ou services qui doivent être d'accord. Celui qui approuve coche « a approuvé » et peut signer.
fas-passo_decidir = Décider au jalon
fas-passo_decidir_ajuda = Quand tout ce qui précède est prêt, le jalon active Poursuivre. Les autres issues sont possibles à tout moment.
fas-datas_ajuda = Les dates prévues apparaissent dans la ligne des phases. Elles ne bloquent rien.
fas-remover_fase_aviso = Retire la phase du projet, avec ses livrables, sa liste de contrôle et ses approbateurs.
fas-remover_fase_nao = On ne peut supprimer qu'une phase pas encore commencée et sans décision enregistrée.
fas-justificativa_dica = pourquoi cette décision (facultatif)
fas-portao_passado = Le jalon de cette phase a déjà été décidé. Les décisions sont dans la chronologie, ci-dessous.
fas-portao_futuro = Le jalon de cette phase s'ouvre quand le projet y arrive.
est-nome_ajuda = Comment l'article apparaît dans les listes, dans la nomenclature éclatée et dans le modèle.
est-tipo_ajuda = Produit : ce qui est vendu. Assemblage : réunit d'autres articles. Pièce : fabriquée ici. Matière première : ce que la pièce consomme. Acheté : arrive prêt de l'extérieur.
est-unidade_ajuda = En quoi on compte l'article : pce, kg, m…
est-codigo_ajuda = Le code de l'article, unique dans le projet. L'application en propose un.
est-cor_ajuda = La couleur de l'article dans la simulation 3D, sous la forme #rrggbb. Vide : la couleur par défaut.
rot-confirmar_excluir = Supprimer cette opération ? Les caractéristiques qui y sont liées restent sans opération.
rot-sequencia_ajuda = L'ordre des opérations de l'article : la plus petite passe en premier. Comptez de 10 en 10 pour pouvoir en intercaler une plus tard.
rot-recurso_ajuda = Le poste ou la machine qui fait l'opération. Les opérations ayant la même ressource se disputent le même poste dans la simulation.
rot-capacidade_ajuda = Combien d'unités la ressource traite en même temps.
rot-tempo_ajuda = Combien de temps prend l'opération par unité, sous forme de distribution. Dans la même unité de temps que la simulation.
rot-setup_ajuda = Le temps de préparation de la ressource quand le produit change. Décoché : pas de réglage.
car-nominal_ajuda = La valeur que la mesure devrait avoir.
car-lie_ajuda = Limite inférieure de spécification : en dessous, la pièce est refusée. Vide : il n'y en a pas.
car-lse_ajuda = Limite supérieure de spécification : au-dessus, la pièce est refusée. Vide : il n'y en a pas.
car-classe_ajuda = Le poids d'un écart : critique touche la sécurité ou la fonction, majeure touche l'usage, mineure se remarque à peine.
car-operacao_ajuda = L'opération où la mesure naît. La Qualité mesure à son poste.
car-cpk_coluna_ajuda = La dernière étude de capabilité revenue d'UTSim Qualidade : vert à partir de 1,33, jaune de 1,00 à 1,33, rouge en dessous de 1,00.

## outils à l'Accueil et études isolées
ini-ferramentas = Outils
ini-ferramentas_texto = Chaque outil s'ouvre seul, dans une étude vide ou avec un exemple. Vous enregistrez quand vous voulez et pouvez intégrer l'étude à un projet plus tard.
ini-em_branco = Vide
ini-em_branco_ajuda = Ouvre une étude vide de cet outil seulement. Demande d'abord le nom. Rien n'est écrit tant que vous n'enregistrez pas.
ini-exemplo = Exemple
ini-exemplo_ajuda = Ouvre l'outil déjà rempli avec l'exemple du vélo, pour voir comment il fonctionne.
ini-aberta = ouvert maintenant
fer-requisitos = Exigences
fer-requisitos_texto = Écrivez ce que le produit doit satisfaire, chiffrez-le et suivez ce qui a déjà été prouvé.
fer-qfd = Maison de la qualité
fer-qfd_texto = Croisez ce que veut le client avec les caractéristiques techniques et voyez ce qui pèse le plus.
fer-fases = Phases et jalons
fer-fases_texto = Divisez le travail en phases avec livrables, liste de contrôle et approbateurs, et décidez à chaque jalon.
fer-estrutura = Structure du produit
fer-estrutura_texto = Construisez la nomenclature à plusieurs niveaux, avec les quantités et les variantes du produit.
fer-roteiros = Gammes et caractéristiques
fer-roteiros_texto = Décrivez les opérations de chaque article, avec ressources et temps, et les mesures critiques avec limites.
fer-simulacao = Ligne pour la simulation
fer-simulacao_texto = Voyez la ligne que demandent les gammes, simulez pour trouver le goulot et générez le modèle UTSim.
app-estudo = Étude d'un outil
app-so_no_projeto = Les révisions se trouvent dans le dossier d'un projet. Ceci est l'étude d'un outil, dans un seul fichier.
app-salvo_em_arquivo = Enregistré dans { $arquivo }. Désormais l'étude s'enregistre toute seule.
app-ver_exemplo = Voir un exemple
ab-abrir_estudo = Ouvrir une étude
ab-abrir_estudo_ajuda = Choisissez le fichier d'une étude existante (.estudo.json).
ab-escolha_estudo = Choisissez le fichier de l'étude
ab-filtro_estudo = Étude UTSim Produto (.json)
ab-salvar_estudo = Enregistrer l'étude
ab-nome_do_estudo = Nom de l'étude
ab-sera_criado = Ce fichier sera créé : { $pasta }
rot-criar_item = Créer le premier article
rot-nome_item = Nom de l'article
rot-itens = Articles…
rot-itens_ajuda = Ouvre la Structure, où se trouvent tous les articles du produit.
car-nome_padrao = Caractéristique { $n }
var-primeira = Créer la première variante
var-nome_padrao = Variante 1
pm-vazio_como = Pour modifier une exigence approuvée, écrivez le titre de la demande dans le champ ci-dessus et cliquez sur Ouvrir la demande.

## de l'étude au projet, et les outils qui se parlent
fas-evidencia = Preuve
fas-evidencia_ajuda = Relie cet élément à une donnée du projet. L'application affiche à côté combien sont faits ; cocher l'élément reste votre décision.
regra-nenhuma = Sans preuve du projet
regra-requisitos_cliente = Exigences client approuvées
regra-especificados = Exigences avec spécification
regra-verificados = Exigences vérifiées
regra-estrutura = Produits avec nomenclature
regra-roteiros = Articles fabriqués avec gamme
regra-caracteristicas = Caractéristiques complètes
regra-capacidade = Caractéristiques avec un Cpk de 1,33 ou plus
regra-modelo = Modèle de simulation à jour
ev-contagem = { $regra } : { $feito } sur { $total }
ev-nada = { $regra } : le projet n'a encore rien à vérifier
ev-abrir_ajuda = Ouvre l'outil où cela se règle.
qfd-levar = Porter aux exigences
qfd-levar_ajuda = Crée une exigence client pour chaque nouveau besoin et une exigence technique pour chaque nouvelle caractéristique technique, avec la cible comme spécification.
qfd-levar_nada = Tout ce qui est dans la maison est déjà dans les exigences.
qfd-levado = Portés aux exigences : { $clientes } client et { $tecnicos } techniques.
qfd-ligado = Exigence { $codigo }
qfd-solto = Pas encore dans les exigences.
req-na_casa_peso = poids { $peso } pour le client
req-na_casa_importancia = importance { $pct } %, position { $ordem }
req-criar_car = Créer
req-criar_car_ajuda = Crée la caractéristique critique de cette spécification, avec les mêmes limites, pour la suivre dans le processus (opération et Cpk).
req-criar_car_sem_numero = Renseignez d'abord la cible ou une limite.
req-igualar = Aligner
req-igualar_ajuda = La caractéristique liée a des limites différentes de celles de cette spécification. Aligner copie celles d'ici vers elle.
req-car_criada = Caractéristique créée avec les limites de la spécification. Elle se trouve dans l'écran Caractéristiques.
req-car_igualada = La caractéristique a maintenant les limites de la spécification.
ras-caracteristica = Caractéristique
car-requisito = Exigence
car-requisito_ajuda = L'exigence dont la spécification a créé cette caractéristique.
lev-botao = Porter dans un projet…
lev-botao_ajuda = Fait de cette étude un projet, ou fusionne son contenu dans un projet existant.
lev-titulo = Porter dans un projet
lev-explicacao = Un projet réunit tous les outils dans un dossier, avec révisions et journal. Il y a deux façons :
lev-virar = Transformer en projet
lev-virar_ajuda = Cette étude reçoit les autres outils. Vous choisissez ensuite le nom et le dossier du projet. Le fichier de l'étude reste où il est.
lev-juntar = Fusionner dans un projet existant…
lev-juntar_ajuda = Choisissez le dossier du projet. Le contenu de cette étude y entre, sans rien retirer de ce qui s'y trouve déjà.
lev-virou = L'étude est devenue un projet. Choisissez le nom et le dossier pour l'enregistrer.
lev-juntado = L'étude est entrée dans le projet { $projeto }. { $resumo }.
lev-trazido = L'étude est entrée dans ce projet. { $resumo }. Ctrl+Z annule.
lev-vazio = L'étude était vide : rien n'est entré.
lev-fases_mantidas = les phases du projet contenaient déjà du travail et sont restées telles quelles
lev-trazer = Importer une étude…
lev-trazer_ajuda = Choisissez le fichier d'une étude (.estudo.json) : son contenu entre dans ce projet, sans rien retirer de ce qui s'y trouve déjà.

## simuler dans l'application et le rapport de chaque outil
sim-simular = Simuler maintenant
sim-simular_ajuda = Exécute la ligne ici même, avec le moteur UTSim et les paramètres ci-dessus. Rien n'est écrit dans un fichier.
sim-simulando = Simulation en cours…
sim-simulado = Simulation terminée : moyenne de { $n } réplications.
sim-resultado = Résultat de la simulation
sim-resultado_explicacao = Moyenne de { $n } réplications. Les temps sont dans l'unité des gammes.
sim-res_para_tras = Les gammes ou l'exécution ont changé après cette simulation. Simulez à nouveau pour mettre à jour.
sim-kpi_saida = Sortis par exécution
sim-kpi_saida_det = sur { $chegaram } arrivés ; entre { $min } et { $max }
sim-kpi_cadencia = Une sortie toutes les
sim-kpi_atravessamento = Temps de traversée
sim-kpi_atravessamento_det = le plus long : { $max }
sim-kpi_gargalo = Goulot mesuré
sim-ocupacao = occupation { $pct } %
sim-col_ocupacao = Occupation
sim-col_fila = File moyenne
sim-col_fila_max = File maximale
sim-col_espera = Attente moyenne
sim-col_atendidos = Traités
sim-saturada = La ligne ne suit pas les arrivées : { $recurso } travaille tout le temps et la file grandit jusqu'à la fin de l'exécution. Augmentez sa capacité, réduisez le temps de processus ou augmentez l'intervalle entre arrivées.
sim-por_fluxo = Par variante
sim-col_fluxo = Variante
sim-col_produzidos = Sortis
sim-estimativa = Estimation par la moyenne des temps
sim-medido = Mesuré dans la simulation
app-relatorio = Rapport
app-relatorio_ajuda = Écrit le rapport de cet outil en HTML et PDF, dans le dossier relatorios à côté du projet ou de l'étude.
app-relatorio_salve = Enregistrez d'abord : le rapport va dans le dossier relatorios, à côté du projet ou de l'étude.
rel-codigo = Code
rel-versao = Version
rel-qfd_legenda = ● forte (9) · ○ moyenne (3) · △ faible (1). L'importance de chaque caractéristique technique est la somme de poids × relation.
rel-sentido = Sens
rel-pronto = Fait
rel-componentes = Composants
rel-explosao = Éclatement
rel-nivel = Niveau
rel-quantidade = Quantité
rel-limites = Limites
rel-carga = Charge estimée
rel-sem_corrida = Aucune simulation effectuée pour l'instant : l'écran de la simulation a le bouton Simuler maintenant.

## l'étape suivante dans la barre du bas
app-proximo = Suivant : { $tela }
app-proximo_ajuda = L'étape suivante sur le chemin de celui qui construit le projet. La barre latérale mène à n'importe quel écran.

## le nom de l'étude au début
ini-nome_titulo = Nouvelle étude : { $ferramenta }
ini-nome_ajuda = Le nom apparaît dans la barre latérale, dans les rapports et dans le fichier, à l'enregistrement. Vous pouvez le laisser vide et le donner à l'enregistrement.
ini-comecar = Commencer

## AMDEC produit et processus
app-fmea = AMDEC
fer-fmea = AMDEC
fer-fmea_texto = Listez ce qui peut défaillir dans le produit et le processus, notez-le et voyez où agir d'abord.
vis-fmea = Ce qui peut défaillir dans le produit et le processus, et quoi faire avant la défaillance.
regra-fmea_projeto = Lignes de l'AMDEC produit résolues
regra-fmea_processo = Lignes de l'AMDEC processus résolues
fmea-titulo = AMDEC
fmea-explicacao = Ce qui peut défaillir, pourquoi, et quoi faire avant la défaillance. Chaque ligne reçoit la sévérité (S), l'occurrence (O) et la détection (D), de 1 à 10, et l'application calcule l'IPR et la priorité d'action. La liste vient dans l'ordre où agir.
fmea-npr = IPR
fmea-tipo_projeto = Produit
fmea-tipo_processo = Processus
fmea-ap_alta = Haute
fmea-ap_media = Moyenne
fmea-ap_baixa = Basse
fmea-ap_alta_ajuda = Il faut agir : réduisez l'occurrence ou améliorez la détection, ou notez pourquoi les contrôles actuels suffisent.
fmea-ap_media_ajuda = Il vaut la peine d'agir : cherchez une action qui réduit l'occurrence ou améliore la détection.
fmea-ap_baixa_ajuda = Les contrôles actuels suffisent. Agir est facultatif.
fmea-ap = Priorité
fmea-prioridade = Priorité d'action : { $ap }
fmea-nova = Nouvelle ligne
fmea-trazer_itens = Importer les articles de la structure
fmea-trazer_itens_ajuda = Crée une ligne pour chaque produit, assemblage et pièce de la structure qui n'en a pas encore.
fmea-trazer_operacoes = Importer les opérations des gammes
fmea-trazer_operacoes_ajuda = Crée une ligne pour chaque opération des gammes qui n'en a pas encore.
fmea-trazer_nada = Tout ce qui est dans le projet a déjà une ligne.
fmea-trazidas = Lignes créées : { $n }. Écrivez dans chacune comment elle peut défaillir.
fmea-vazio_titulo = Aucune ligne pour l'instant
fmea-vazio_projeto = Dans l'AMDEC produit, chaque ligne part d'un article et de sa fonction : ce qu'il peut cesser de faire, ce qui arrive et pourquoi.
fmea-vazio_processo = Dans l'AMDEC processus, chaque ligne part d'une opération : ce qui peut mal tourner, ce qui arrive et pourquoi.
fmea-sem_nota = Sans note : { $n }
fmea-sem_acao = Priorité haute sans action : { $n }
fmea-criticas_sem_controle = Sévérité 9 ou 10 sans caractéristique critique : { $n }
fmea-sem_modo = (sans mode de défaillance)
fmea-a_avaliar = à noter
fmea-excluir = Supprimer la ligne
fmea-confirmar_excluir = Supprimer cette ligne de l'AMDEC ?
fmea-excluida = Ligne supprimée. Ctrl+Z annule.
fmea-depois_da_acao = Après l'action : IPR { $antes } → { $depois }
fmea-falta_nota = Donnez les trois notes (S, O et D) pour voir l'IPR et la priorité d'action.
fmea-passo_falha = Ce qui peut défaillir
fmea-passo_falha_ajuda = La fonction ou l'étape, comment elle défaille et ce qui arrive alors.
fmea-item = Article
fmea-item_ajuda = L'article de la structure que cette ligne analyse.
fmea-operacao = Opération
fmea-operacao_ajuda = L'opération de la gamme que cette ligne analyse.
fmea-funcao = Fonction
fmea-funcao_ajuda = Ce que l'article doit faire.
fmea-funcao_dica = ex. : supporter le cycliste
fmea-etapa = Étape
fmea-etapa_ajuda = L'étape du processus.
fmea-etapa_dica = ex. : souder le cadre
fmea-modo = Mode de défaillance
fmea-modo_ajuda = Comment la fonction cesse d'être remplie, ou comment l'étape tourne mal.
fmea-modo_dica = ex. : fissure dans la soudure
fmea-efeito = Effet
fmea-efeito_ajuda = Ce que le client ou l'étape suivante perçoit lors de la défaillance.
fmea-efeito_dica = ex. : le cadre casse à l'usage
fmea-s = Sévérité (S)
fmea-s_ajuda = La gravité de l'effet. 1 : personne ne le remarque. 4 à 6 : le client est insatisfait. 7 et 8 : le produit perd sa fonction. 9 et 10 : risque pour la sécurité ou non-respect de la loi.
fmea-passo_causa = Pourquoi
fmea-passo_causa_ajuda = La cause de la défaillance et la chance qu'elle se produise.
fmea-causa = Cause
fmea-causa_ajuda = Ce qui provoque la défaillance.
fmea-causa_dica = ex. : cordon de soudure trop fin
fmea-o = Occurrence (O)
fmea-o_ajuda = La chance que la cause se produise. 1 : presque impossible. 4 à 6 : de temps en temps. 7 et 8 : souvent. 9 et 10 : presque toujours.
fmea-passo_controles = Ce qui le maîtrise déjà
fmea-passo_controles_ajuda = Ce qui existe aujourd'hui pour empêcher la cause et pour détecter la défaillance avant le client.
fmea-prevencao = Prévention
fmea-prevencao_ajuda = Ce qui existe aujourd'hui pour empêcher la cause.
fmea-deteccao = Détection
fmea-deteccao_ajuda = Ce qui existe aujourd'hui pour détecter la défaillance avant qu'elle n'atteigne le client.
fmea-d = Détection (D)
fmea-d_ajuda = La chance que le contrôle laisse passer. 1 : détecte toujours. 4 à 6 : détecte la plupart du temps. 7 et 8 : détecte parfois. 9 et 10 : pas de contrôle, ou il ne détecte pas.
fmea-controles = Contrôles
fmea-passo_acao = Quoi faire
fmea-passo_acao_ajuda = L'action qui réduit l'occurrence ou améliore la détection, qui la fait et pour quand.
fmea-pede_acao = Priorité haute : écrivez l'action recommandée, ou pourquoi les contrôles actuels suffisent.
fmea-acao = Action recommandée
fmea-acao_ajuda = Quoi faire pour que la défaillance arrive moins ou soit détectée plus tôt.
fmea-responsavel = Responsable
fmea-prazo = Échéance
fmea-passo_depois = Après l'action
fmea-passo_depois_ajuda = Ce qui a été fait et les notes révisées. Laissez vide la note qui n'a pas changé.
fmea-acao_tomada = Action menée
fmea-acao_tomada_ajuda = Ce qui a réellement été fait.
fmea-s2 = S révisée
fmea-o2 = O révisée
fmea-d2 = D révisée
fmea-revista_ajuda = La note après l'action. Vide : celle d'avant reste valable.
fmea-ligacoes = Liens
fmea-requisito = Exigence
fmea-requisito_ajuda = L'exigence qui n'est plus satisfaite quand cette défaillance se produit.
fmea-caracteristica = Caractéristique
fmea-caracteristica_ajuda = La caractéristique critique qui maîtrise cette défaillance dans le processus.
fmea-criar_car = Créer la caractéristique
fmea-criar_car_ajuda = Crée la caractéristique critique qui maîtrise cette défaillance, sur l'opération et l'article de la ligne. Le nominal et les limites se renseignent dans l'écran Caractéristiques.
fmea-critica_sem_controle = Sévérité 9 ou 10 : cette défaillance demande une caractéristique critique qui la maîtrise.
fmea-car_criada = Caractéristique créée. Renseignez le nominal et les limites dans l'écran Caractéristiques.
fmea-linhas = Lignes
fmea-rel_legenda = IPR = S × O × D. La priorité d'action regarde d'abord la sévérité, puis l'occurrence et la détection ; les lignes viennent dans l'ordre où agir.
ex-fmea_f1 = Supporter le cycliste
ex-fmea_m1 = Fissure dans la soudure du cadre
ex-fmea_e1 = Le cadre casse à l'usage et le cycliste tombe
ex-fmea_c1 = Cordon de soudure trop fin
ex-fmea_p1 = Spécification d'un cordon de 3 mm
ex-fmea_d1 = Essai de fatigue sur le prototype
ex-fmea_a1 = Essayer trois cadres jusqu'à 100 000 cycles
ex-fmea_f2 = Freiner sous la pluie
ex-fmea_m2 = Freinage long sur piste mouillée
ex-fmea_e2 = Le vélo ne s'arrête pas à temps
ex-fmea_c2 = Le patin de frein durcit avec le froid
ex-fmea_m3 = Cordon poreux
ex-fmea_e3 = Soudure faible : le cadre échoue à l'essai
ex-fmea_c3 = Tube avec de l'huile de coupe
ex-fmea_p3 = Nettoyage des tubes avant le soudage
ex-fmea_d3 = Inspection visuelle de toutes les pièces
ex-fmea_a3 = Laver les tubes au dégraissant
ex-fmea_t3 = Laveuse installée avant le soudage
ex-fmea_m4 = Tube coupé hors longueur
ex-fmea_c4 = Butée de la scie déréglée
ex-fmea_p4 = Vérifier la butée à chaque changement
ex-fmea_d4 = Calibre entre-n'entre pas

## la ligne non sérielle : postes en parallèle, dérivations, retouche et rebut
rot-rede = Postes en parallèle et dérivations
rot-paralelas_ajuda = Un poste en parallèle est un autre poste qui fait la même opération, avec son propre temps. La pièce va à celui qui est libre, et les postes partagent la même file.
rot-nova_paralela = Poste en parallèle
rot-retrabalho = Retouche
rot-retrabalho_ajuda = La part des pièces qui revient après cette opération, pour être refaite.
rot-volta_para = retour à
rot-volta_esta = cette opération
rot-refugo = Rebut
rot-refugo_ajuda = La part des pièces qui quitte la ligne après cette opération.
sim-paralelo = en parallèle
sim-volta = { $pct } % de retour à { $recurso }
sim-refugo_pct = rebut { $pct } %
sim-kpi_refugo = Rebut par exécution
sim-kpi_refugo_det = { $pct } % de ce qui est arrivé
sim-mesma_fila = même file
sim-paralela_de = en parallèle avec { $recurso }
sim-exemplo_rede = Exemple avec dérivations
sim-rede_ajuda = La ligne n'est pas en série : chaque flèche montre où va une variante, et la charge ne compte que ce qui passe par chaque poste, avec les retours de retouche.
exp-desvio_demais = { $fluxo } : à { $operacao }, la retouche et le rebut dépassent 95 % ; ils ont été ramenés à 95 %.
exr-cadeira = Chaise de bureau
exr-estrutura = Structure
exr-braco = Accoudoir
exr-assento = Assise
exr-sem_braco = Sans accoudoirs
exr-com_braco = Avec accoudoirs
exr-op_soldar = Souder la structure
exr-op_pintar = Peindre
exr-op_injetar = Injecter l'accoudoir
exr-op_inspecionar = Inspecter
exr-rec_solda2 = Soudage 2
exr-rec_cabine = Cabine de peinture
exr-rec_injetora = Presse à injecter
exr-rec_inspecao = Inspection

## L'assemblage en parallèle : les composants faits en même temps et la jonction
sim-montagem = Les composants sont faits
sim-montagem_serie = l'un après l'autre
sim-montagem_paralelo = en même temps, et se rejoignent à l'assemblage
sim-montagem_ajuda = L'un après l'autre : la même pièce suit la gamme de chaque composant puis celle du produit. En même temps : chaque composant avec une gamme a sa ligne, dans les quantités de la structure, et tous se rejoignent avant la première opération de l'article qui les reçoit.
sim-junta = réunit { $itens }
sim-refugo_repoe = rebut { $pct } %, remplacé
sim-kpi_repostas = Pièces remplacées par exécution
sim-kpi_repostas_det = composants rebutés et refaits
sim-juncao_ajuda = Assemblage en parallèle : chaque composant avec une gamme a sa ligne, qui démarre à l'arrivée de la commande (à l'arrivée, ou au petit cercle). Le losange marque l'endroit où les pièces se rejoignent, dans les quantités de la structure. La charge compte les quantités et les pièces remplacées.
rel-juncao = Assemblage en parallèle
rel-juncao_item = Article assemblé
rel-juncao_recebe = Réunit
rel-juncao_antes = Avant
exp-quantidade_inteira = { $fluxo } : { $item } entre { $quantidade } fois dans la structure ; la jonction utilise { $usada }.
exp-volta_outro_trecho = { $fluxo } : la reprise de { $operacao } reviendrait sur la ligne d'un autre composant ; avec l'assemblage en parallèle, elle refait sa propre opération.

## L'assemblage en parallèle dans un modèle existant
exp-juncao_fora_do_modelo = Le modèle n'a pas l'assemblage en parallèle : les temps ont été écrits comme dans la ligne en série. Générez le modèle à nouveau pour avoir la jonction.
exp-juncao_so_no_modelo = Le modèle a l'assemblage en parallèle et le produit non : les temps ont été écrits comme dans la ligne en série. Générez le modèle à nouveau.
exp-juncao_diferente = { $objeto } : la jonction du modèle n'est pas celle du produit ; les quantités de la jonction sont restées telles quelles. Générez le modèle à nouveau.

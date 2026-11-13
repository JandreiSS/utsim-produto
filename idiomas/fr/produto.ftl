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
app-aberto = Projet ouvert : { $pasta }
app-nao_abriu = Impossible d'ouvrir { $pasta } : { $erro }
app-gravado = enregistré
app-gravando = enregistrement…
app-revisao_n = révision { $n }
app-revisao_gravada = Révision { $n } enregistrée.
app-gravar_revisao = Enregistrer une révision
app-gravar_revisao_ajuda = Conserve une copie du projet dans son état actuel, qui ne change jamais (dans le dossier revisoes).

## abertura

ab-abrir = Ouvrir un projet
ab-abrir_ajuda = Choisissez le dossier d'un projet de produit existant.
ab-novo = Nouveau projet
ab-novo_ajuda = Créez un nouveau dossier pour un produit, avec les phases standard.
ab-continuar = Continuer
ab-continuar_ajuda = Revenez au projet ouvert.
ab-nada_aberto_ainda = Aucun projet ouvert pour l'instant.
ab-precisa_nome = Écrivez d'abord votre nom.
ab-recentes = Projets récents
ab-onde_explicacao = Chaque projet est un dossier contenant le fichier produto.json et les révisions. Le dossier peut se trouver sur Google Drive pour que l'équipe voie le même projet.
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
req-explicacao = Ce que le produit doit satisfaire, d'où cela vient et comment on le prouve. Une nouvelle exigence s'ajoute sous celle qui est choisie.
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
req-ver_metodo = Méthode
req-ver_descricao = Description
req-ver_spec = Vérifie
req-ver_todo = toute l'exigence
req-ver_resultado = Résultat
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
qfd-explicacao = Ce que veut le client (lignes, avec un poids de 1 à 5) face aux caractéristiques techniques (colonnes). Cliquez sur une cellule pour changer la relation.
qfd-nova_necessidade = Nouveau besoin
qfd-nova_tecnica = Nouvelle caractéristique technique
qfd-trazer_requisitos = Importer les exigences du client
qfd-trazer_ajuda = Crée une ligne pour chaque exigence du client qui n'est pas encore ici.
qfd-legenda = ● forte (9)   ○ moyenne (3)   faible (1)   · aucune.   ▲ augmenter   ◎ cible   ▼ diminuer
qfd-vazio = Créez au moins un besoin et une caractéristique technique.
qfd-necessidade = Besoin du client
qfd-peso = Poids
qfd-tecnica_dica = caractéristique
qfd-necessidade_dica = besoin
qfd-fraca = Aucune caractéristique technique ne répond bien à ce besoin.
qfd-importancia = Importance

## fases.rs

fas-titulo = Phases et jalons
fas-explicacao = Chaque phase se termine par un jalon. Une fois les livrables remis, la liste de contrôle complète et les approbateurs d'accord, le jalon décide : poursuivre, suspendre, revenir en arrière ou arrêter.
fas-vazio = Aucune phase. Créez la première.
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
fas-remover_fase = Supprimer cette phase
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
fas-registrar_decisao = Enregistrer la décision
fas-decisao_registrada = Décision du jalon enregistrée.
fas-linha_do_tempo = Chronologie
fas-sem_decisoes = Aucune décision de jalon pour l'instant.

## estrutura.rs

est-titulo = Structure du produit
est-explicacao = Les articles et la nomenclature à plusieurs niveaux. Un nouvel article s'ajoute comme composant de l'article choisi.
est-novo_dica = nom du nouvel article
est-adicionar = Ajouter un article
est-vazio = Aucun article pour l'instant. Commencez par le produit.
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
est-nivel = Niveau
est-item = Article
est-qtd_por_unidade = Quantité

## variantes

var-titulo = Variantes
var-explicacao = Le même produit avec des options : composants remplacés, retirés ou ajoutés. La demande indique quelle part de chacune entre dans la simulation.
var-nova_dica = nom de la variante
var-adicionar = Ajouter une variante
var-sem_produto = Créez d'abord un article de type produit dans la Structure.
var-vazio = Aucune variante : la simulation utilise chaque produit tel quel.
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
rot-sem_itens = Créez d'abord les articles dans la Structure.
rot-item = Article :
rot-nova_operacao = Nouvelle opération
rot-operacao_n = Opération { $n }
rot-vazio = Cet article n'a pas encore d'opérations.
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
car-vazio = Aucune caractéristique pour l'instant.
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
sim-explicacao = Les gammes deviennent une ligne dans UTSim : une file et un processeur par ressource, un type d'article par variante et les caractéristiques sur les nœuds.
sim-linha = La ligne
sim-recurso = Ressource
sim-capacidade = Capacité
sim-tempo_de = Temps moyen : { $nome }
sim-mistura = Les arrivées mélangent les variantes selon la demande. Une variante qui ne passe pas par une ressource a un temps nul sur celle-ci.
sim-corrida = L'exécution
sim-intervalo = Intervalle moyen entre arrivées
sim-duracao = Durée
sim-aquecimento = Échauffement
sim-replicacoes = Réplications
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

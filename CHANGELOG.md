# Changelog

As mudanças deste repositório ficam registradas aqui. O histórico de antes da separação
(2026-11-26) está no CHANGELOG.md da família.

## [Não lançado]

### Adicionado
- **Ferramentas no Início.** O app abre no Início, que mostra as seis ferramentas em cartões (Requisitos, Casa da qualidade, Fases e portões, Estrutura do produto, Roteiros e características, Linha para a simulação), cada uma com o que faz e os botões "Em branco" e "Exemplo".
- **Estudo isolado.** Cada ferramenta abre sozinha, sem projeto: a barra lateral mostra só as telas dela, e o Salvar grava um arquivo só (`<nome>.estudo.json`), sem pasta nem diário. Vale o mesmo "começar sem salvar e salvar depois" do projeto (Não salvo, Salvar como, pergunta ao fechar, salvamento automático). "Abrir estudo" e os recentes reabrem o arquivo.
- **Exemplo por ferramenta**, tirado da bicicleta: cada estudo traz só a parte que é dele.
- Telas vazias com o próximo passo dentro: Roteiros sem item cria o primeiro item ali (e o nome do item muda na própria tela), Características e Variantes criam a primeira, Pedidos de mudança leva aos requisitos quando nenhum foi aprovado, e a simulação sem linha oferece o exemplo.

- **Do estudo para o projeto.** Num estudo, "Levar para um projeto…" (no pé da barra) oferece dois caminhos: "Virar um projeto" (o estudo ganha as outras ferramentas e passa a ser uma pasta) e "Juntar a um projeto que existe". Num projeto, "Trazer um estudo…" fica na Visão geral. O que entra ganha ids e códigos novos, as ligações continuam valendo, e nada do que já estava no projeto sai (`Projeto::juntar`).
- **Casa da qualidade → Requisitos.** "Levar para os requisitos" cria um requisito do cliente para cada necessidade nova e um requisito técnico para cada característica técnica, abaixo da necessidade que mais pesa nela e com o alvo como especificação. Ligados, o título do requisito é o texto que vale nos dois lados, e o requisito mostra o peso ou a importância que tem na casa.
- **Requisitos → Características.** A especificação em número cria a característica crítica com os mesmos limites ("Criar"); se os dois lados ficam diferentes, aparece "Igualar". A tela Características mostra de que requisito cada uma veio.
- **Rastreabilidade** mostra a característica crítica de cada especificação com o último Cpk, e as verificações feitas para o requisito como um todo (antes não apareciam).
- **Evidência do projeto no checklist do portão.** Um item pode ser ligado ao que o projeto confere (requisitos do cliente aprovados, especificados, verificados, estrutura, roteiros, características, Cpk, modelo em dia): a contagem aparece ao lado, com o atalho para a ferramenta, e o portão avisa de um item marcado que o projeto ainda não confirma. Os modelos padrão e APQP já vêm com os itens ligados. Marcar continua sendo de quem responde pelo portão, e ligar um item não mexe nas assinaturas.

- **Simular agora.** A tela "Para a simulação" roda a linha ali mesmo, com o motor do UTSim e os parâmetros da corrida, sem gravar arquivo: mostra quantos saíram, a cadência, o tempo de atravessamento, o gargalo medido e, por recurso, ocupação, fila e espera (e, com variantes, o que saiu de cada uma). O desenho da linha passa a mostrar a ocupação medida, o resultado fica guardado no projeto e avisa quando os roteiros ou a corrida mudam depois dele. Uma linha que não dá conta da chegada ganha um aviso que diz o que mexer.
- **Relatório de cada ferramenta** em HTML e PDF, pelo botão "Relatório" na barra de baixo: requisitos com a rastreabilidade, casa da qualidade (matriz, importância, telhado e avaliação), fases, estrutura com a explosão por produto e variante, roteiros com as características e a linha com o resultado da simulação. Sai na pasta `relatorios` ao lado do projeto ou do estudo, e um clique mostra o arquivo.

- **A montagem em paralelo num modelo que já existe.** Atualizar um modelo gerado com a junção grava os tempos por peça e as quantidades da junção (as cópias na entrada de cada componente e o que o combinador espera), sem mexer no leiaute. Se a junção do modelo mudou de forma, os tempos vão do mesmo jeito, a junção fica como estava e o app diz qual nó mudou; num modelo em série, os tempos vão como na linha em série, com aviso. A atualização também grava as frações de retrabalho e de refugo nos desvios.
- **Montagem em paralelo.** Em "Para a simulação", quando o produto recebe mais de um componente com roteiro (ou mais de uma unidade de um deles), dá para escolher como os componentes são feitos: um depois do outro, como sempre foi, ou ao mesmo tempo, cada um na linha dele, juntando-se nas quantidades da estrutura antes da primeira operação do item que os recebe.
  - Submontagens têm a junção delas; um componente só, em uma unidade, segue na mesma peça; um item sem roteiro só agrupa.
  - Duas linhas de componente podem usar a mesma estação, cada uma com o tempo dela.
  - O refugo num componente não perde o produto: a peça é reposta, e o resultado mostra as peças repostas por corrida.
  - O desenho marca a junção com um losango, a quantidade na seta e o que se junta embaixo do posto; a carga estimada conta as quantidades e as reposições; o relatório ganha a tabela das junções.
  - O modelo gerado leva um separador, as filas e um combinador por junção. A escolha fica gravada no estudo ou no projeto.
- **Linha não serial.** A linha gerada deixa de ser uma fila única de postos:
  - cada variante segue o roteiro dela, desvia onde os roteiros diferem e volta a se juntar adiante, sem entrar na fila de um recurso por onde não passa;
  - uma operação pode ter estações em paralelo (outros postos que fazem o mesmo trabalho, cada um com o tempo dele, dividindo uma fila só);
  - depois de uma operação, uma parte das peças pode voltar (retrabalho, para a mesma operação ou para uma anterior) e uma parte pode sair (refugo).
  A tela "Para a simulação" desenha a rede em camadas, estima a carga contando as voltas, simula e mostra o refugo; os Roteiros ganham "Estações em paralelo e desvios" em cada operação; o modelo gerado leva a rota de cada variante e os desvios. Há um segundo exemplo, com desvios (uma cadeira). Vale sozinha, nos estudos de roteiros e de linha, e no projeto.
- **FMEA, a sétima ferramenta.** De projeto (cada linha parte de um item e da função dele) e de processo (cada linha parte de uma operação), em duas abas. O editor segue cinco passos: o que pode falhar, por quê, o que já controla, o que fazer e depois da ação. Com a severidade, a ocorrência e a detecção (de 1 a 10, em dez botões), o app calcula o NPR e a prioridade de ação pela tabela da família, e a lista vem na ordem de agir, com o antes e o depois de cada ação. Abre sozinha, num estudo de um arquivo só, com exemplo e relatório em HTML e PDF, ou dentro de um projeto, onde "Trazer os itens da estrutura" e "Trazer as operações dos roteiros" criam as linhas, cada linha aponta o requisito ameaçado e "Criar característica" faz a característica crítica que controla a falha. O checklist do portão ganha a evidência das linhas resolvidas, e o modelo APQP já vem com "FMEA de projeto feita" e "FMEA de processo feita" ligados a ela.
- **Nome do estudo no começo.** O cartão de uma ferramenta pergunta o nome do estudo antes de abri-lo (com o exemplo, já sugere o dele). Enter começa, Esc cancela, e dá para deixar em branco. O nome aparece na barra lateral e nos relatórios, e o Salvar já vem com ele.
- **Próximo passo.** Na barra de baixo, à direita, o botão "Próximo: … →" leva à tela seguinte do caminho (a ordem da Visão geral); no fim de um estudo, ele abre "Levar para um projeto".

### Corrigido
- Uma variante que não usava um recurso passava por ele com tempo zero e ainda entrava na fila dele; e um fluxo que usava os recursos em outra ordem só ganhava um aviso. Agora cada um segue o próprio roteiro.
- Um produto sem variante deixava de entrar na simulação quando outro produto ganhava variantes: agora a linha tem cada variante e cada produto sem variante.
- O código de um item novo podia repetir o de outro depois de uma exclusão: agora é o seguinte ao maior em uso.

- A janela "Salvar" abria estreita e crescia aos poucos: nos primeiros quadros o botão "Procurar…" aparecia cortado. Agora ela abre já na largura do conteúdo, nas cinco línguas.
- Dois relatórios do mesmo portão no mesmo segundo davam erro de arquivo que já existe: o segundo ganha um número no nome.
- A rastreabilidade escreve os limites com a vírgula decimal da língua e mostra o alvo de uma especificação sem limites.
- Um aviso comprido na barra de baixo empurrava os botões para fora: agora ele encolhe com reticências e aparece inteiro ao passar o ponteiro.

### Alterado
- O Início mostra os sete cartões em quatro por fileira numa janela larga (duas fileiras, como antes).
- Na barra lateral, "Para a simulação" passa para o grupo Produto, depois da FMEA, e o grupo Simulação sai: assim o Diário continua à vista numa janela de altura comum.
- Em "Para a simulação", a corrida fica numa linha só e o Simular agora e o resultado vêm logo abaixo do desenho da linha; a tabela dos tempos e o gerar/atualizar modelo descem.
- No checklist do portão, o seletor "Evidência" fica na cor do app quando o item está ligado.
- Manual e README atualizados com as ferramentas sozinhas, a conversa entre elas, a simulação e os relatórios.
- O relatório do portão de um estudo de fases sai na pasta `relatorios` ao lado do arquivo do estudo. O botão Assinar só aparece num projeto salvo em pasta (é onde a assinatura fica).

### Corrigido
- O pé da barra lateral passa a ser o da família (`Barra::mostrar_com_pe`, família v0.2.2), no lugar do painel feito no app.
- Para a simulação: uma linha diz em que unidade ficam o intervalo, a duração e o aquecimento. O núcleo passa os tempos como estão e o modelo não fixa a unidade, então a tela pede a mesma unidade dos roteiros em tudo; a dica do tempo de processo, nos roteiros, diz o mesmo.

### Alterado
- Usa a família pela tag v0.2.2 (era a v0.1.1).

### Alterado
- Repositório próprio, separado do monorepo da família UTSim; usa a família pela tag v0.1.0.
- Consistência com a família: na Visão geral, o próximo passo a fazer leva o botão principal (na cor do app); "Gerar modelo" e o primeiro botão das telas vazias também. Os campos numéricos de arrastar mostram a vírgula decimal da língua ("2,5"), como as tabelas, e aceitam ponto ou vírgula.
- Usa a família pela tag v0.1.1 (as fontes da família entram no `install` comum).

### Corrigido
- O pé da barra lateral (Atalhos, Gravar revisão e a língua) ficava cortado na borda de baixo e por cima da lista de telas; agora tem lugar próprio, com a língua por último, como no UTSim LSS.
- A barra de baixo dizia "gravando…" enquanto a de cima dizia "Salvo": o estado fica só na barra do documento, como na família, e o aviso do Ctrl+S diz "Salvo.".
- As porcentagens saem com espaço ("60 %"), como no resto da família.

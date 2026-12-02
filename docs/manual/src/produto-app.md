# UTSim Produto

O UTSim Produto (desenvolvimento de produto) é um aplicativo da família UTSim com janela própria. Ele
organiza os requisitos do produto, as fases do desenvolvimento com os portões, a estrutura do
produto com as variantes e os roteiros, simula a linha que os roteiros pedem e gera o modelo
que o UTSim abre. Funciona sem internet e sem servidor.

Pela linha de comando, `utsim-produto` abre a janela e `utsim-produto --utsim-abrir=<pasta>`
abre direto um projeto.

## O Início e as ferramentas

O app abre no **Início**. No alto ficam as sete ferramentas, cada uma num cartão que diz o que
ela faz:

| Ferramenta | Telas |
|---|---|
| Requisitos | Requisitos, Rastreabilidade, Pedidos de mudança |
| Casa da qualidade | Casa da qualidade |
| Fases e portões | Fases e portões |
| Estrutura do produto | Estrutura, Variantes |
| Roteiros e características | Roteiros, Características, Estrutura |
| Linha para a simulação | Para a simulação, Estrutura, Variantes, Roteiros, Características |
| FMEA | FMEA |

Cada ferramenta funciona de dois jeitos:

- **Sozinha, num estudo.** No cartão, **Em branco** abre um estudo vazio só daquela
  ferramenta e **Exemplo** abre o mesmo estudo já preenchido com a parte da bicicleta que é
  dela. Antes de abrir, o app pergunta o nome do estudo (Enter começa; dá para deixar em
  branco e dar o nome no Salvar). A barra lateral mostra só as telas da ferramenta. O Salvar grava **um arquivo só**
  (`<nome>.estudo.json`), sem pasta, diário nem revisões; "Abrir estudo" e os recentes
  reabrem o arquivo.
- **Dentro de um projeto.** O projeto junta todas as ferramentas numa pasta, e o que nasce
  numa aparece nas outras (veja "As ferramentas conversam", abaixo).

Um estudo vai para um projeto quando você quiser: **Levar para um projeto…**, no pé da barra
lateral, oferece **Virar um projeto** (o estudo ganha as outras ferramentas e o Salvar passa a
pedir a pasta) e **Juntar a um projeto que existe** (o que está no estudo entra no projeto,
sem tirar nada do que já está lá). De dentro de um projeto, **Trazer um estudo…** fica na
Visão geral. Nos dois casos o arquivo do estudo continua onde estava.

Na barra de baixo, à direita, o botão **Próximo: … →** leva ao passo seguinte do caminho; no
fim de um estudo, ele vira "Levar para um projeto". A barra lateral leva a qualquer tela.

## O projeto

"Novo projeto", no Início, começa um projeto em branco, na **Visão geral**. Dá para montar à
vontade e salvar depois: nada pede pasta nem nome antes.

- **Salvar** (Ctrl+S), na barra de cima, pergunta na primeira vez o nome do produto e onde
  criar a pasta do projeto. Enquanto o projeto não foi salvo, a barra mostra "Não salvo".
- Depois de salvo, o projeto é uma pasta com o arquivo `produto.json`. A pasta pode ficar no
  Google Drive.
- A chave **Salvamento automático**, no canto de cima à esquerda, fica ligada depois do
  primeiro Salvar: tudo o que você muda é gravado sozinho, menos de dois segundos depois.
  Desligada, o projeto grava só no Salvar, a barra mostra "Não salvo" enquanto houver mudança
  e fechar pergunta antes. Ligar a chave num projeto que nunca foi salvo abre o Salvar. A
  escolha fica guardada para cada projeto, neste computador. Com a chave desligada, o que as
  outras pessoas gravaram só chega depois do seu Salvar.
- **Salvar como…** (Ctrl+Shift+S) copia o projeto para outra pasta, com as revisões, os
  relatórios e as assinaturas, e continua nela. A pasta antiga fica como estava.
- Fechar a janela, começar outro projeto ou abrir um projeto com trabalho que ainda não foi
  salvo pergunta antes: **Salvar**, **Não salvar** ou **Cancelar**.
- O botão **Gravar revisão** (Ctrl+R), embaixo da barra lateral, guarda uma cópia que nunca muda em
  `revisoes/r0001.json`, `r0002.json` e assim por diante: use antes de cada portão.

O diário da equipe, as assinaturas, o relatório do portão e as revisões precisam da pasta:
aparecem depois do primeiro Salvar. O seu nome (vai no histórico e nas decisões) vem do
usuário do computador; troque no **Início**, onde também ficam "Abrir projeto" e os recentes.

A **Visão geral** mostra os passos de quem monta um projeto, na ordem, com o que cada um já
tem e um botão para ir: Requisitos, Casa da qualidade, Estrutura, Roteiros, Características,
FMEA, Para a simulação e Fases e portões. É ali também que se escreve o nome e a descrição do
produto. Um projeto novo já vem com cinco fases: Ideia, Conceito, Projeto, Validação e
Lançamento.

## Requisitos

Escolha o tipo, escreva o título e clique em Adicionar. O código é automático (`RC-001`,
`RT-001`...). O editor mostra só o que faz sentido para o tipo, e cada campo explica o que é
quando você passa o ponteiro:

| Tipo | O que é | Campo próprio |
|---|---|---|
| Cliente | O que o cliente quer, nas palavras dele | **Quem pediu** |
| Técnico | Como o produto atende um pedido, com número | **Atende a** (o requisito que ele traduz) |
| Regulatório | O que uma norma ou lei exige | **Norma ou lei** |
| Segurança | O que evita um perigo | **Perigo ou norma** |
| Qualidade | Um nível de qualidade a manter | — |

Todos têm título, prioridade, descrição, **Como saber que foi atendido** e **Situação**
(rascunho, proposto, aprovado, implementado, verificado, rejeitado). Um requisito técnico novo
entra abaixo do que estiver escolhido; os outros entram no topo.

- **Especificações** dizem o requisito em número: alvo, LIE, LSE, unidade e a característica
  crítica ligada. Num projeto, o botão **Criar** faz a característica da especificação, com
  os mesmos limites; se depois os dois lados ficarem diferentes, aparece **Igualar**.
- **Verificações** dizem como cada especificação se prova (teste, inspeção, análise,
  demonstração) e o resultado.
- **Mais detalhes** guarda o que se usa menos: a posição na hierarquia ("Abaixo de"), a
  origem e o histórico. **Registrar alteração** sobe a versão e guarda quem, quando e o quê.

As especificações já vêm abertas nos tipos que pedem número (técnico, segurança, qualidade) e
recolhidas como "Em números (opcional)" nos outros. As verificações abrem quando já existe
alguma, ou no tipo regulatório, que pede evidência.

Um requisito aprovado fica travado. Ele só muda por um **pedido de mudança**: abra o pedido,
escreva o motivo e o impacto, marque os requisitos afetados (só os já aprovados aparecem) e aprove. Aprovar sobe a versão
de cada requisito marcado e volta cada um para "proposto", para ser revisto. Um pedido aberto
ou rejeitado pode ser excluído (o primeiro clique pede confirmação); um aprovado fica, porque
está no histórico dos requisitos que mudou.

A tela **Rastreabilidade** mostra cada requisito com as especificações, a característica
crítica de cada uma com o último Cpk e as verificações, e em amarelo o que falta especificar
ou verificar.

Na lista, a faixa colorida diz o tipo e a pílula, o estado. Embaixo, à direita, ficam o
número de especificações e quantas verificações passaram. **Arraste** um requisito para
cima de outro para pô-lo abaixo dele; com **Shift**, ele fica logo antes, no mesmo nível; na
faixa que aparece no topo durante o arrasto, ele sobe para o topo.

## Casa da qualidade

A casa é desenhada inteira e se edita clicando nela:

- **Matriz.** Cada clique numa célula troca a relação: nenhuma, fraca (△, 1), média (○, 3),
  forte (●, 9). O botão direito limpa a célula.
- **Telhado.** Cada losango cruza duas características técnicas: ++ e + (em verde) quando
  melhorar uma ajuda a outra, − e −− (em vermelho) quando atrapalha. Os conflitos aparecem
  em vermelho embaixo da casa.
- **Sentido.** A seta acima de cada característica diz se ela deve aumentar, ficar no alvo
  ou diminuir.
- **Peso.** O número ao lado de cada necessidade (1 a 5): clique soma, botão direito
  subtrai.
- **Avaliação competitiva.** À direita, a nota de 1 a 5 do nosso produto e de cada
  concorrente em cada necessidade, com a linha de cada um. Escolha em "Avaliando" de quem é a
  nota e clique na escala; "Meta" marca a nota que queremos (o losango branco).
- **Porão.** O alvo, a importância (soma de peso × relação), a importância relativa em
  barras, a ordem (a primeira em destaque) e a dificuldade técnica (clique nos pontinhos).

Clicar numa necessidade ou numa característica abre embaixo o quadro para editar o texto, a
unidade, o alvo e a dificuldade. **Arraste** o nome de uma necessidade para cima ou para baixo,
ou o de uma característica técnica para os lados, para mudar a ordem: a linha colorida mostra onde
ela entra, e a relação, o telhado e as notas vão junto. Uma necessidade sem relação média ou forte ganha um "!"
amarelo; uma característica sem nenhuma relação fica em amarelo. "Ver um exemplo" monta uma
casa pronta.

Num projeto, a casa e os requisitos são a mesma informação:

- **Trazer requisitos do cliente** cria uma linha por requisito do cliente.
- **Levar para os requisitos** faz o caminho de volta: cada necessidade nova vira um requisito
  do cliente, e cada característica técnica vira um requisito técnico, abaixo do requisito da
  necessidade que mais pesa nela e com o alvo como especificação ("≤ 12" vira LSE 12).
- Depois de ligados, o título do requisito é o texto da linha ou da coluna: mudar num lado
  muda no outro. Um requisito aprovado só muda por pedido de mudança.

## Fases e portões

A linha de cima mostra as fases em setas: as feitas em verde, com visto; a atual na cor do
app; as outras em contorno. Cada uma mostra o andamento (quanto das entregas, do checklist e
das aprovações está pronto) e, embaixo, o losango do portão com a cor da última decisão.
Arraste uma fase que ainda não começou para mudar a ordem.

Um projeto novo escolhe o modelo de fases: o padrão ou o **APQP** (planejar e definir,
projeto do produto, projeto do processo, validação do produto e do processo, retroalimentação
e melhoria), cada fase com o seu checklist.

O detalhe da fase segue o caminho de quem conduz o portão, em quatro passos:

1. **O que entregar**: os documentos, protótipos ou relatórios da fase. Marque cada um quando
   estiver pronto.
2. **O que conferir**: o checklist, as perguntas que precisam de "sim" antes de seguir. Num
   projeto, cada item pode ser ligado em **Evidência** ao que o projeto confere (requisitos do
   cliente aprovados, com especificação, verificados, produtos com lista de materiais, itens
   com roteiro, características completas, Cpk de 1,33 ou mais, modelo em dia). A contagem
   aparece ao lado, com o atalho para a ferramenta, e o portão avisa de um item marcado que o
   projeto ainda não confirma. Os modelos padrão e APQP já vêm com os itens ligados. Marcar o
   item continua sendo de quem responde pelo portão.
3. **Quem aprova**: as pessoas ou áreas que precisam concordar. Quem aprova marca "aprovou" e
   pode assinar.
4. **Decidir no portão**: à direita, o app lista o que falta e mostra as quatro saídas. Cada
   botão explica o que faz quando você passa o ponteiro.

Em **Mais detalhes** ficam as datas previstas, a troca do modelo de fases (antes da primeira
decisão de portão) e **Excluir fase**. O botão **+ Nova fase** fica acima do detalhe. Com tudo
pronto, a decisão "Seguir" passa para a próxima fase. "Segurar" registra sem mudar de fase, "Voltar"
volta uma fase e "Parar" encerra o projeto. Toda decisão fica na linha do tempo, com data,
quem e a justificativa. Um projeto parado (ou concluído) volta com **Reabrir o projeto**, na
fase em que estava, e a reabertura também entra na linha do tempo.

Só sai uma fase que ainda não começou e não tem decisão registrada. As decisões e as
assinaturas das outras fases continuam nas suas fases quando uma fase sai ou muda de lugar.

O botão **Relatório do portão**, ao lado do portão de cada fase, grava o relatório daquela fase na
pasta `relatorios` do projeto, em HTML (abre no navegador) e em PDF: objetivo e datas, o que
ainda falta no portão, as entregas, o checklist, os aprovadores com a situação da assinatura,
as decisões tomadas naquele portão e uma linha por aprovador para assinar no papel. Cada
clique grava um arquivo novo, com a data e a hora no nome.

## Estrutura, variantes e roteiros

Na **Estrutura**, crie o produto e os itens (montagem, peça, matéria-prima, comprado) e
monte a lista de materiais com a quantidade por unidade. **Arraste** um item para cima de
outro na lista, ou para a faixa "Solte aqui" do item aberto, para pô-lo como componente. O app recusa um item dentro dele
mesmo. A explosão mostra todos os níveis com a quantidade por unidade do produto.

Nas **Variantes**, cada variante parte de um produto e troca, tira ou acrescenta componentes.
A demanda diz quanto de cada variante entra na simulação.

Nos **Roteiros**, cada item tem as operações em ordem, com o recurso (o posto ou a máquina),
a capacidade, o tempo de processo e o setup como distribuição. Uma operação pode ter tempo
próprio em uma variante. Em **Estações em paralelo e desvios**, a operação ganha outros
postos que fazem o mesmo trabalho (cada um com o tempo dele), a porcentagem de retrabalho
(e para que operação ele volta) e a de refugo. Cada operação tem o título no topo e, à direita, o **Excluir
operação**, que pede confirmação ali mesmo.

Na Estrutura, o editor do item mostra nome, tipo e unidade; o código e a cor no 3D ficam em
**Mais detalhes**.

Em todas as telas vale o mesmo: o botão que cria começa com **+**, o que apaga se chama
**Excluir** e pede confirmação no lugar, e o rótulo de cada campo explica o que é quando você
passa o ponteiro.

Nas **Características**, cada medida tem nominal, LIE, LSE, unidade, classe e a operação onde
nasce. O desvio é o do processo esperado; zero quer dizer um oitavo da tolerância (Cp 1,33).
A coluna **Cpk** mostra o último estudo de capacidade que voltou do UTSim Qualidade: verde de
1,33 para cima, amarelo de 1,00 a 1,33 e vermelho abaixo de 1,00. Passe o ponteiro para ver o
histórico com o Cp, o Cpk, o Pp e o Ppk.

## FMEA

A FMEA lista o que pode falhar, por quê e o que fazer antes que falhe. Há duas, cada uma na
sua aba:

- **De projeto**: cada linha parte de um item e da função dele (o que ele pode deixar de
  fazer).
- **De processo**: cada linha parte de uma operação do roteiro (o que pode dar errado nela).

O editor da linha segue cinco passos: **o que pode falhar** (função ou etapa, modo de falha,
efeito e a severidade), **por quê** (a causa e a ocorrência), **o que já controla** (prevenção,
detecção e a nota da detecção), **o que fazer** (ação recomendada, responsável e prazo) e
**depois da ação** (o que foi feito e as notas revistas). As três notas vão de 1 a 10, em dez
botões: um clique escolhe, outro clique no mesmo limpa, e o ponteiro em cima explica a escala.

Com as três notas, o app calcula o **NPR** (S × O × D) e a **prioridade de ação** (alta, média
ou baixa), pela tabela da família UTSim: a severidade pesa primeiro, depois a ocorrência e a
detecção. Por isso uma falha de severidade 10 pode ter prioridade alta com um NPR menor que o
de outra. A lista vem na ordem de agir, e a faixa de cima conta quantas há de cada prioridade,
quantas de prioridade alta ainda estão sem ação e quantas de severidade 9 ou 10 ainda não têm
característica crítica. Revistas as notas, a linha mostra o NPR e a prioridade de antes e de
depois.

Num projeto, a FMEA conversa com as outras ferramentas:

- **Trazer os itens da estrutura** e **Trazer as operações dos roteiros** criam uma linha para
  cada item fabricado ou operação que ainda não tem nenhuma.
- Cada linha pode apontar o **requisito** que deixa de ser atendido e a **característica
  crítica** que controla a falha. **Criar característica** faz a característica a partir da
  linha, na operação e no item dela, com classe crítica quando a severidade é 9 ou 10.
- No checklist do portão, a evidência "Linhas da FMEA de projeto resolvidas" (e a de processo)
  conta as linhas com as três notas e, se a prioridade é alta, com a ação escrita. O modelo
  APQP já vem com "FMEA de projeto feita" e "FMEA de processo feita" ligados a elas.

## Para a simulação

A tela desenha a linha que os roteiros pedem, da chegada à saída, com a carga estimada de
cada recurso (tempo médio pesado pela demanda, sobre a capacidade e o intervalo entre
chegadas) e o gargalo em destaque. Os recursos seguem a ordem das operações, do componente
mais fundo ao produto. Cada variante é um fluxo, e um produto sem variante também.

**Simular agora** roda a linha ali mesmo, com o motor do UTSim e os parâmetros da corrida, sem
gravar arquivo. O resultado é a média das replicações:

- quantos saíram por corrida (e quantos chegaram), uma saída a cada quanto tempo, o tempo de
  atravessamento e o gargalo medido;
- por recurso, a ocupação, a fila média e a máxima, a espera média e quantos foram atendidos;
- com mais de uma variante, o que saiu de cada uma.

Com uma simulação em dia, o desenho da linha mostra a ocupação medida no lugar da carga
estimada. A estimativa olha só a média dos tempos; a simulação conta também o setup, a
variação e a espera por causa do recurso de antes, então o gargalo medido pode ser outro. O
resultado fica guardado no projeto e avisa quando os roteiros ou a corrida mudam depois dele.
Uma linha que não dá conta da chegada ganha um aviso que diz o que mexer.

Abaixo do resultado fica a tabela com o tempo médio de cada variante em cada recurso.

- **Gerar modelo** grava um `.ron` novo: uma chegada com a mistura das variantes, uma fila
  por posto (ou por grupo de estações em paralelo), um processador por recurso, a rota de
  cada variante, os desvios de retrabalho e de refugo, as junções da montagem em
  paralelo, os tempos, os setups e as características nos nós, com LIE e LSE. O UTSim abre esse arquivo como qualquer modelo, e o UTSim Qualidade lê
  as características do nó.
- **Atualizar modelo** grava os tempos, as capacidades, os setups e as características num
  modelo que já existe, nos processadores com o mesmo nome do recurso. O leiaute, as ligações
  e o resto ficam como estão.

O intervalo entre chegadas, a duração, o aquecimento, as replicações e o arquivo de destino
ficam gravados no projeto: valem para todos que abrem o projeto e continuam lá na próxima vez.
Sem destino escolhido, o app usa o último modelo gerado, ou um arquivo com o nome do projeto
ao lado dele.

A linha não precisa ser em série:

- **Cada variante segue o roteiro dela.** Onde os roteiros diferem (um componente trocado,
  um componente a mais), a variante desvia para o posto dela e volta a se juntar às outras
  adiante. Uma variante não entra na fila de um recurso por onde não passa. No desenho, a
  seta diz quem vai por ela, e a variante que pula um posto segue reto pela faixa de cima.
- **Estações em paralelo.** Postos que fazem a mesma operação dividem uma fila só, e a peça
  vai para o que estiver livre. Aparecem empilhados, dentro do mesmo contorno.
- **Retrabalho e refugo.** Depois de uma operação, uma parte das peças pode voltar (para
  refazer a mesma operação ou uma anterior) e uma parte pode sair da linha. O desenho escreve
  as duas coisas embaixo do posto, a carga estimada conta as voltas, e o resultado da
  simulação diz quantas peças foram para o refugo.

As estações em paralelo, o retrabalho e o refugo são de cada operação: ficam na tela
**Roteiros**, em "Estações em paralelo e desvios". No modelo gerado, a rota de cada variante
vai num rótulo do tipo de item, e cada desvio de retrabalho ou refugo é uma fila de passagem
chamada "Desvio" mais o nome do posto.

Uma variante que passa duas vezes pela mesma estação conta só a primeira operação (o app
avisa).

### Montagem em paralelo

Quando o produto recebe mais de um componente com roteiro, ou mais de uma unidade de um
deles, a tela pergunta como **os componentes são feitos**:

- **um depois do outro** (como sempre foi): a mesma peça passa pelo roteiro de cada
  componente e depois pelo do produto. Duas rodas contam como uma passagem só pelo posto
  das rodas;
- **ao mesmo tempo, e se juntam na montagem**: cada componente com roteiro tem a linha
  dele, que começa quando o pedido chega. As peças prontas esperam umas pelas outras e se
  juntam, nas quantidades da estrutura, antes da primeira operação do item que as recebe.
  Duas rodas por bicicleta são duas passagens pelo posto das rodas.

No desenho, o losango marca a junção, a seta que chega a ele diz quantas unidades entram
("× 2") e embaixo do posto vem o que se junta ali. A linha de um componente começa na
chegada ou, quando fica mais adiante no desenho, num círculo pequeno no canto da caixa.

O que muda com a montagem em paralelo:

- uma submontagem (um componente que tem componentes) tem a junção dela, antes da junção
  do produto;
- um componente só, em uma unidade, não pede junção: é a mesma peça que segue;
- um item sem roteiro só agrupa: os componentes dele entram direto em quem recebe o item,
  com a quantidade multiplicada;
- duas linhas de componente podem usar a mesma estação (a cabine que pinta o quadro e as
  rodas), cada uma com o tempo dela;
- o **refugo** num componente não perde o produto: a peça refugada sai e outra entra no
  lugar, no começo da linha do componente (uma submontagem reposta pede os componentes
  dela de novo). O resultado mostra as **peças repostas por corrida**. No trecho do
  produto, o refugo continua sendo a peça que sai da linha;
- o **retrabalho** só volta para uma operação da mesma linha de componente; se a operação
  pedida ficou na linha de outro, ele refaz a própria operação (o app avisa);
- uma quantidade quebrada na estrutura (2,5) vira inteira na junção (o app avisa).

No modelo gerado, cada junção é um separador (copia o pedido para cada componente), uma
fila de pedidos, uma fila de peças prontas por componente e um combinador com as
quantidades. A entrada da linha de cada componente grava na peça o rótulo `peca` (de que
linha ela é) e as rotas dela. Variantes com a mesma montagem usam a mesma junção. A escolha
fica gravada no estudo ou no projeto e vale para a tela, a simulação, o modelo gerado e o
relatório.

Atualizar um modelo **que já existe** com a montagem em paralelo ligada:

- num modelo gerado com ela, os tempos vão por peça (a receita de uma estação dividida entre
  dois componentes tem um tempo para cada um) e as quantidades da junção também: as cópias
  na entrada de cada componente e o que o combinador espera. O leiaute, as equipes e o
  resto do modelo ficam como estão;
- se a junção do modelo não é mais a do produto (um componente novo, ou uma quantidade que
  passou de 1 para 2, o que muda as ligações), os tempos vão do mesmo jeito, mas nada da
  junção é tocado e o app diz qual nó mudou: gere o modelo de novo;
- num modelo gerado em série, os tempos vão como na linha em série e o app avisa que o
  modelo não tem a junção. O mesmo vale para o contrário, um modelo com a junção e o
  produto de volta para "um depois do outro".

Com a junção ou sem ela, a atualização também grava as frações de retrabalho e de refugo
nos desvios que o modelo já tem.

No estado vazio da tela, **Ver um exemplo** abre a bicicleta (em série) e **Exemplo com
desvios** abre uma cadeira com duas soldas em paralelo, uma variante que desvia pela injetora
e uma inspeção com retrabalho e refugo.

## Relatórios

O botão **Relatório**, na barra de baixo, grava o relatório da ferramenta da tela aberta em
HTML (abre no navegador) e em PDF, na pasta `relatorios` ao lado do projeto ou do estudo:

- **Requisitos**: a lista em árvore, a rastreabilidade (especificação, característica com o
  Cpk e verificações) e os pedidos de mudança.
- **Casa da qualidade**: a matriz, a importância e a ordem de cada característica técnica, o
  telhado, os conflitos e a avaliação competitiva.
- **Fases e portões**: as fases com a situação e o andamento, o que cada uma entrega e
  confere, e a linha do tempo das decisões. (O relatório de um portão, com as assinaturas,
  tem o botão próprio na tela das fases.)
- **Estrutura do produto**: os itens, a explosão de cada produto e de cada variante, e as
  variantes.
- **Roteiros e características**: as operações de cada item e as características críticas.
- **FMEA**: o retrato das prioridades e, para cada tipo, as linhas na ordem de agir e as
  ações com o antes e o depois.
- **Linha para a simulação**: a linha, a corrida e o resultado da última simulação.

Cada clique grava um arquivo novo, com a data e a hora no nome, e a barra oferece "Mostrar no
explorador". É preciso ter salvo antes.

## As ferramentas conversam

Dentro de um projeto, o que nasce numa ferramenta aparece nas outras:

- a **casa da qualidade** traz os requisitos do cliente e leva de volta as necessidades e as
  características técnicas, como requisitos;
- a **especificação** de um requisito cria a **característica crítica**, que vai para o nó da
  operação no modelo e recebe o Cpk do UTSim Qualidade; a rastreabilidade mostra a corrente
  inteira, do requisito ao Cpk;
- os **roteiros** viram a linha da simulação, com as variantes da estrutura;
- a **FMEA** nasce dos itens e das operações, aponta o requisito ameaçado e cria a
  característica crítica que controla a falha;
- o **checklist dos portões** mostra a evidência que o projeto dá a cada item.

## Com os outros apps

- **Do simulador para o produto.** O modelo gerado ou atualizado pelo app guarda de que projeto
  e revisão veio. Aberto a partir de um nó (`utsim-produto --utsim-abrir=<modelo.ron>
  --utsim-no=<nó>`, ou um pedido `--utsim-pedido` com o modelo e o nó), o app abre esse
  projeto na tela Roteiros, no item cujo roteiro passa pelo recurso do nó. Um pedido que pede
  resposta é respondido quando o app fecha: concluído, ou o que impediu.
- **Das características para a Qualidade, e de volta.** Na tela Características, o botão
  "Qualidade" de uma característica medida numa operação abre o UTSim Qualidade no
  processador dessa operação, no último modelo gerado ou atualizado, pedindo o estudo de
  capacidade dela. Enquanto a Qualidade está aberta, a coluna Cpk diz "aguardando…". Ao
  fechar a Qualidade, o Cp e o Cpk voltam para a característica (mesmo que o Desenvolvimento
  de Produto tenha sido fechado e aberto no meio). Sem modelo ainda, o botão fica apagado e
  diz o que fazer.
- **Modelo ligado.** A tela Para a simulação mostra o modelo ligado (o último gerado ou
  atualizado). Quando a estrutura, os roteiros ou as características mudam depois, ela avisa
  que o modelo ficou para trás e oferece "Atualizar o modelo ligado".
- **Datas.** Os campos de data aceitam `AAAA-MM-DD` ou `DD/MM/AAAA` e ficam com a borda
  vermelha quando a data não existe ou, no fim de uma fase, vem antes do início.

## Trabalho em equipe

Várias pessoas podem editar o mesmo projeto ao mesmo tempo, cada uma no seu computador, com
a pasta do projeto no Google Drive (ou outra pasta sincronizada):

- Cada gravação vira um arquivo novo na pasta `diario`, com as mudanças daquela pessoa,
  assinado com a chave do computador dela. Ninguém escreve por cima do arquivo de outra
  pessoa, então a sincronização nunca cria cópias em conflito.
- A cada poucos segundos o app junta as gravações de todos. Duas pessoas mexendo em coisas
  diferentes, ou em campos diferentes da mesma coisa, ficam as duas; no mesmo campo, vale a
  gravação mais recente. Dois requisitos criados ao mesmo tempo com o mesmo código ganham
  códigos diferentes sozinhos.
- A tela **Equipe › Diário** mostra quem grava neste projeto (com a chave de cada um), se
  tudo confere e a linha das gravações, com o que cada uma mudou. Uma gravação mexida fora do
  app, ou com assinatura que não confere, fica de fora e aparece em vermelho.
- A chave fica no perfil de cada pessoa (`produto_chave_assinatura.txt`, ao lado da
  configuração), nunca na pasta do projeto.

Um projeto feito numa versão anterior ganha o diário na primeira vez que é aberto. Depois
disso, a versão anterior do app não o abre mais: atualize pelo launcher.

### Assinaturas dos portões

Na tela Fases e portões, um aprovador que marcou "aprovou" e tem o mesmo nome escrito na
abertura vê o botão **Assinar**: a aprovação fica selada com a chave dele. Quem decide um
portão sela a decisão do mesmo jeito, e a linha do tempo mostra "assinada". Se a fase mudar
depois (entregas, checklist, objetivo), a assinatura continua lá, em amarelo: "mudou depois".

A assinatura revela uma alteração feita fora do app, mas não a impede, e não é assinatura
digital com valor legal.

## Atalhos e exemplo

- **Ctrl+S** salva; **Ctrl+Shift+S** é o Salvar como; **Ctrl+R** grava uma revisão.
- **Ctrl+1** a **Ctrl+9** trocam de tela, na ordem da barra lateral.
- **Ctrl+Z** desfaz e **Ctrl+Y** (ou **Ctrl+Shift+Z**) refaz, até 50 passos; os botões
  Desfazer e Refazer ficam na barra de baixo. Dentro de um campo de texto, o Ctrl+Z é do campo.
- **Delete** pede para excluir o requisito ou o item escolhido na lista (o botão vermelho
  Excluir fica no topo do editor, e o botão direito na lista também oferece Excluir). Esc
  cancela; depois de excluir, o Ctrl+Z traz de volta.
- Toda tela vazia diz o primeiro passo e tem o botão para ele. "Ver um exemplo" (ou
  "Carregar o exemplo da bicicleta", na Visão geral) preenche com requisitos, estrutura com
  duas variantes, roteiros, características e a casa da qualidade, para conhecer o app sem
  digitar nada; num estudo, vem só a parte da ferramenta.

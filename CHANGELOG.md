# Changelog

As mudanças deste repositório ficam registradas aqui. O histórico de antes da separação
(2026-11-26) está no CHANGELOG.md da família.

## [Não lançado]

### Adicionado
- **Ferramentas no Início.** O app abre no Início, que mostra as seis ferramentas em cartões (Requisitos, Casa da qualidade, Fases e portões, Estrutura do produto, Roteiros e características, Linha para a simulação), cada uma com o que faz e os botões "Em branco" e "Exemplo".
- **Estudo isolado.** Cada ferramenta abre sozinha, sem projeto: a barra lateral mostra só as telas dela, e o Salvar grava um arquivo só (`<nome>.estudo.json`), sem pasta nem diário. Vale o mesmo "começar sem salvar e salvar depois" do projeto (Não salvo, Salvar como, pergunta ao fechar, salvamento automático). "Abrir estudo" e os recentes reabrem o arquivo.
- **Exemplo por ferramenta**, tirado da bicicleta: cada estudo traz só a parte que é dele.
- Telas vazias com o próximo passo dentro: Roteiros sem item cria o primeiro item ali (e o nome do item muda na própria tela), Características e Variantes criam a primeira, Pedidos de mudança leva aos requisitos quando nenhum foi aprovado, e a simulação sem linha oferece o exemplo.

### Alterado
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

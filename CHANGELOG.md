# Changelog

As mudanças deste repositório ficam registradas aqui. O histórico de antes da separação
(2026-11-26) está no CHANGELOG.md da família.

## [Não lançado]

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

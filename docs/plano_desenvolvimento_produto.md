# UTSim Produto: plano

Pedido do Jandrei (13/11/2026): "Gostaria de criar mais um app que depois ficará integrado,
especificamente sobre Desenvolvimento de Produto. Esse app deve permitir fazer toda a gestão
de requisitos do produto, passar pelas fases, e também permitir a modelagem do produto, que
depois pode ser utilizado na simulação."

## O app

- Nome: **UTSim Produto** (até 2026-11 era "UTSim Desenvolvimento de Produto"). Subtítulo no lançador: "Desenvolvimento de
  produto". Programa `utsim-produto`, produto do lançador `produto`, tag `prod-v<versão>`.
- Cor: magenta `#D9467A` (livre na paleta: azul do UTSim, azul da Qualidade, laranja da
  Segurança, verde-água da Estatística, verde do Seis Sigma, roxo do Ensino).
- Ícone plano: um cubo em perspectiva (o produto) com uma marca de visto, branco sobre o
  degradê magenta.
- Crates: `utsim-produto-core` (o domínio, sem janela, com testes) e `utsim-produto-app`
  (a janela egui, binário `utsim-produto`). Textos em `idiomas/<língua>/produto.ftl`.

## Onde fica salvo

Um projeto de produto é uma pasta (escolhida com "Procurar…"), que pode ficar no Google
Drive:

```
<Projeto>/
  produto.json                   a base: o estado quando o diário começou (formato 2)
  diario/<chave16>/000001.json   cada gravação de uma pessoa, assinada (D6)
  assinaturas/<fase>-<chave16>-<ms>.json   aprovações e decisões de portão seladas (P6)
  revisoes/r0001.json            cada "Gravar revisão" deixa uma cópia que nunca muda
  relatorios/portao-01-<momento>.html (e .pdf)   cada "Relatório do portão"
```

Todos os arquivos são novos (`utsim_pasta::write_new`): ninguém reescreve o arquivo de
outra pessoa (decisão G6). Só a conversão de um projeto do formato 1 reescreve
`produto.json`, uma vez.

## O domínio (`utsim-produto-core`)

1. **Requisitos.** Tipo (cliente, técnico, regulatório, segurança, qualidade), código
   (`RC-001`, `RT-003`...), texto, pai (hierarquia), prioridade (MoSCoW), estado
   (rascunho, proposto, aprovado, implementado, verificado, rejeitado), critério de
   aceitação, versão e histórico de mudanças (quem, quando, o quê, por quê).
2. **Rastreabilidade.** Requisito → especificação (valor-alvo, LIE, LSE, unidade, ligada a
   um item da estrutura ou a uma característica) → verificação (método: teste, inspeção,
   análise, demonstração; resultado: pendente, passou, falhou). A matriz mostra o que está
   sem especificação ou sem verificação.
3. **Controle de mudança.** Pedido de mudança com os requisitos afetados, motivo,
   impacto e decisão (aberto, aprovado, rejeitado). Aprovar sobe a versão dos requisitos.
4. **QFD (casa da qualidade).** Necessidades do cliente com peso × características
   técnicas, relação 0/1/3/9, sentido de melhoria e importância técnica calculada.
5. **Fases (stage-gate).** Modelo configurável (padrão: Ideia → Conceito → Projeto →
   Validação → Lançamento). Cada portão tem entregas, checklist, aprovadores, a decisão
   (seguir, segurar, voltar, parar) com data, quem e justificativa, e a linha do tempo.
6. **Estrutura do produto.** Itens (produto, montagem, peça, matéria-prima, comprado),
   lista de materiais em vários níveis com quantidade e unidade, explosão com quantidades
   totais.
7. **Variantes.** Cada variante escolhe opções (itens trocados ou incluídos) e tem a sua
   participação na demanda.
8. **Roteiros.** Operações por item: recurso (posto), tempo de processo e de setup como
   distribuição (`utsim_core::Dist`), capacidade e características medidas na operação.
9. **Características críticas.** Nome, valor nominal, LIE, LSE, unidade, classe (crítica,
   maior, menor) e a operação onde nasce.
10. **Para a simulação.** Gera um modelo do UTSim (`utsim_model::Model`): um tipo de item
    por variante, uma fonte com a mistura das variantes, fila e processador por recurso,
    tempos por variante com `recipe` sobre o rótulo `type`, setup, e as características
    críticas em `quality.characteristics` com LIE e LSE (a Qualidade lê do nó). "Atualizar
    modelo" grava os tempos e as características num `.ron` que já existe, casando os
    processadores pelo nome, sem mexer no leiaute.

O formato do modelo **não muda**: o app só escreve campos que já existem. Nenhum arquivo
do núcleo (`crates/utsim-model`) é tocado nesta etapa.

## Fases

| Fase | O quê | Estado |
|---|---|---|
| D0 | Este plano, as decisões, crate core com o domínio e testes | feito |
| D1 | MVP de janela: abertura da família, barra lateral, requisitos, rastreabilidade, pedidos de mudança, QFD, fases, estrutura (BOM), variantes, roteiros, características, gerar e atualizar `.ron`; cinco línguas; ícone; script de publicação; manual (`docs/manual/src/produto-app.md`) | feito |
| D2 | Casa da qualidade desenhada, fases em setas com APQP, arrastar e soltar, estados vazios, exemplo, atalhos e linha da simulação com carga; aprovação com assinatura (P6); relatório HTML/PDF do portão (`relatorios/`); avisos e erros da exportação nas cinco línguas (`simulacao::Mensagem`, chaves `exp-*`) (feito). Falta a montagem com `Combiner` no modelo gerado | em parte |
| D3 | Atualizar modelo existente pela tela, comparar revisões, importar BOM e roteiro de CSV/Excel | a fazer |
| D4 | Integração: `--utsim-abrir=<modelo.ron> --utsim-no=<nó>` e `--utsim-pedido` (ações `abrir_modelo`, `editar_no`, `editar_produto`) abrem o projeto pelo `product` do modelo, no roteiro do item; resposta ao fechar; característica → UTSim Qualidade no processador da operação | feito (o Cp, o Cpk, o Pp e o Ppk voltam da Qualidade na D6) |
| D5 | Ligação viva com o modelo: o `.ron` lembra de qual projeto e revisão veio (`product`), e a tela Para a simulação avisa quando o modelo ligado ficou para trás (resumo dos itens, variantes, operações e características) e atualiza ali mesmo | feito |
| D6 | Trabalho em equipe na pasta do Drive: diário de operações por pessoa (`utsim_produto_core::diario`), assinado e encadeado com `utsim-diario`, ids sorteados, códigos repetidos renumerados, tela Diário; assinaturas dos portões (P6, `assinaturas`); Cp e Cpk de volta da Qualidade pela resposta do pedido; reordenar a casa da qualidade arrastando | feito (instantâneos para abrir mais rápido um diário muito grande ficam para depois) |

## Decisões do dono (13/11/2026)

- **P1.** Nome, cor magenta `#D9467A` e ícone de cubo com visto: aprovados.
- **P2.** Ideia → Conceito → Projeto → Validação → Lançamento como padrão configurável, com
  um modelo APQP pronto para escolher (feito na rodada visual).
- **P3.** O QFD entra na D2, como casa da qualidade de verdade: telhado de correlações,
  símbolos ●○△, importância, avaliação competitiva, alvos e cores, editando direto nas
  células (feito na rodada visual).
- **P4.** Ligação viva com o modelo: pedido o campo `product: { project, revision }` à sessão
  Lean, dona do núcleo.
- **P5.** Várias pessoas editando ao mesmo tempo, com diário de operações como no Seis Sigma
  (D6).
- **P6.** Aprovação dos portões com assinatura na cadeia do `utsim-diario` (D2).

Ênfase do dono: "o visual desse camarada precisa ser muito bom, ele precisa ser fácil de
mexer". O visual é requisito, não acabamento: telas desenhadas (casa da qualidade, linha das
fases, linha da simulação), arrastar e soltar (requisitos, estrutura, fases), estados vazios
que guiam, exemplo pronto e atalhos.

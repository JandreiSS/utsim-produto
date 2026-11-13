# UTSim Desenvolvimento de Produto: plano

Pedido do Jandrei (13/11/2026): "Gostaria de criar mais um app que depois ficará integrado,
especificamente sobre Desenvolvimento de Produto. Esse app deve permitir fazer toda a gestão
de requisitos do produto, passar pelas fases, e também permitir a modelagem do produto, que
depois pode ser utilizado na simulação."

## O app

- Nome: **UTSim Desenvolvimento de Produto**. Subtítulo no lançador: "Desenvolvimento de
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
  produto.json          o estado atual (um só gravador por vez)
  revisoes/r0001.json   cada "Gravar revisão" deixa uma cópia que nunca muda
```

`produto.json` é gravado com `utsim_pasta::write_replace` e as revisões com `write_new`
(as mesmas primitivas da Qualidade, da Segurança e do Seis Sigma, decisão G6).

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
| D2 | Aprovação com assinatura (se P6 pedir), relatório HTML/PDF do portão, mensagens de erro e avisos da exportação nas cinco línguas (hoje só em português), montagem com `Combiner` no modelo gerado | a fazer |
| D3 | Atualizar modelo existente pela tela, comparar revisões, importar BOM e roteiro de CSV/Excel | a fazer |
| D4 | Integração: `--utsim-abrir=<projeto>`, `--utsim-pedido` (ação `editar_produto`), o nó do simulador abre o roteiro do item; a Qualidade abre as características críticas (plano de controle) e devolve Cpk | a fazer |
| D5 | Ligação viva com o modelo (o `.ron` lembra de qual projeto e revisão veio) | depende da decisão P4 |
| D6 | Trabalho em equipe na pasta do Drive (diário de operações, como o Seis Sigma) | depende da decisão P5 |

## Decisões abertas (para o Jandrei)

- **P1. Nome e cor.** "UTSim Desenvolvimento de Produto", magenta `#D9467A`, ícone de cubo
  com visto. Serve?
- **P2. Fases padrão.** Ideia → Conceito → Projeto → Validação → Lançamento (cinco fases,
  quatro portões), ou outro modelo da empresa (por exemplo APQP com cinco fases)?
- **P3. QFD.** Entra na D2 (proposta) ou fica para depois?
- **P4. Ligação com o modelo.** Hoje: gerar um `.ron` novo ou atualizar um existente pelo
  nome dos processadores (sem mudar o formato). Para a ligação viva, o modelo precisaria de
  um campo novo (`product: { projeto, revisao }`), que é do núcleo: a sessão Lean decide.
  Vale pedir?
- **P5. Equipe.** Um gravador por vez (como a Qualidade) basta no começo, ou várias pessoas
  editando o mesmo projeto ao mesmo tempo já é preciso (diário de operações, mais trabalho)?
- **P6. Aprovação nos portões.** Só o nome e a data, ou assinatura com a cadeia do
  `utsim-diario` (como o Seis Sigma e o Ensino)?

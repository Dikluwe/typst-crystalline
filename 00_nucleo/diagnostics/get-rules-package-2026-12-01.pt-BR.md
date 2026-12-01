# Proposta de pacote: regras de leitura (`elem.campo` em `context`)

**1º de dezembro de 2026 · aprovado pelo dono em 1º/12/2026 (“Aprovo A–D”, no chat) sob a [ADR-0127](../adr/adr-0127-l0-gate-stop-vs-continuous-flow.md) §1 (comportamento da linguagem e diagnósticos observáveis)**

Escolhido pela revisão de L1 depois do [pacote de linhas e traços de grade](grid-lines-package-2026-11-30.pt-BR.md). Na suíte oficial, a mensagem de erro do cristalino mais frequente depois das asserções é `function `X` does not contain field `Y``, com 19 testes que têm uma causa só em L1. A linguagem tem *get rules*: dentro de `context`, `heading.numbering`, `block.above`, `text.font` ou `page.width` devolvem o valor da regra `set` mais próxima, ou o padrão do campo. O cristalino só faz isso para `text.size`, `text.lang` e os campos de `move`, `rotate`, `scale` e `skew`. Os demais campos configuráveis dão erro.

O grupo seguinte, chamadas em modo math (`math/call.typ`, 19 testes), continua para depois. As mensagens em português nos construtores e métodos de `str`, `int`, `calc`, `array` e `decimal` somam mais testes, cerca de 100, mas estão espalhadas por dezenas de donos e não têm uma causa só.

## Os problemas

1. **Ler um campo configurável em `context` dá erro.** `#context block.above` dá `function `block` does not contain field `above``. No vanilla, devolve `auto`, ou o valor de `#set block(above: …)`.
2. **`text` e `page` só respondem a `size` e `lang`.** `text.font`, `text.fill`, `text.costs`, `page.width` e `page.margin` dão erro.
3. **O valor lido sai convertido e combinado no vanilla.** Depois de `#set rect(stroke: red)` e `#set rect(stroke: 4pt)`, `rect.stroke` é `4pt + red`. `#set block(inset: 5pt)` dá `0% + 5pt`. `#set block(spacing: 3pt)` faz `block.above` valer `3pt`.
4. **Chamar um campo dá a mensagem errada.** `#heading.numbering(1)` fora de `context` deve dar `can only be used when context is known`, com duas dicas. Dentro de `context`, deve dar ``numbering` is not a valid method for type `function``. O cristalino responde `function `heading` does not contain field `numbering`` nos dois casos.

## Medição

HEAD `e7c424541`, árvore com a alteração de outra autoria em `layout/decorations` (`git diff HEAD --stat`: 5 arquivos, 359 inserções e 34 remoções, nenhum de avaliação ou estilos). Cristalino debug `adc89901efd0d8d5b1b3d8d3e2ff69242e4cc9aeb98ede317e4d6145fe20ffd0`, compilado às 12:25 de Brasília desse estado. Vanilla `lab/typst-original/target/release/typst`. Sondas de 12:25 a 12:26.

**Cada campo da tabela de `set`.** Para os 305 pares elemento–campo de `properties` (`01_core/src/compiler/eval/rules/set/schema.rs:171`), foi lido `#context panic(elem.campo)` nos dois binários (`getprobe.json`, SHA-256 com prefixo `7abab81b0a537c55`, no scratchpad da sessão). Resultado:

- **23 iguais:** os 12 campos de `move`, `rotate`, `scale` e `skew`, `figure.caption` e 10 campos que o vanilla também recusa, por só existirem na escrita: `block.spacing`, `circle.radius`, `square.size`, `pad.x`, `pad.y`, `pad.rest`, `grid.gutter`, `table.gutter`, `table.numbering` e `math.mat.gap`.
- **282 diferentes:** o vanilla devolve o padrão e o cristalino dá `does not contain field`.

**`text`, `page` e outros elementos fora da tabela,** pela mesma sonda:

| Fonte | Vanilla | Cristalino |
|---|---|---|
| `text.size`, `text.lang` | `11pt`, `"en"` | igual |
| `text.font`, `text.fill`, `text.weight` | `"libertinus serif"`, `luma(0%)`, `"regular"` | `does not contain field` |
| os outros 28 campos de `text` | o padrão | `does not contain field` |
| `page.width`, `page.margin`, `page.number-align` | `595.28pt`, `auto`, `center + bottom` | `does not contain field` |
| os outros 14 campos de `page` | o padrão | `does not contain field` |
| `strong.delta`, `math.equation.block`, `math.root.index` | `300`, `false`, `none` | `does not contain field` |
| `page.paper`, `link.dest`, `emph.body`, `math.class.class` | `does not contain field` | igual |

**Conversão e combinação no vanilla:**

| Fonte | Vanilla |
|---|---|
| `#set block(inset: 5pt)`, `block.inset` | `0% + 5pt` |
| `block.inset` sem `set` | `(:)` |
| `#set block(stroke: red)`, `#set block(stroke: 2pt)`, `block.stroke` | `2pt + rgb("#ff4136")` |
| `#set box(baseline: 2pt)`, `box.baseline` | `(shift: 0% + 2pt)` |
| `#set block(spacing: 3pt)`, `block.above` | `3pt` |
| `#set block(width: 50%)`, `block.width` | `50% + 0pt` |
| `#set page(margin: 1cm)`, `page.margin` | `0% + 28.35pt` |
| `#set text(red)`, `text.fill` | `rgb("#ff4136")` |
| `#context heading.body` | `function `heading` does not contain field `body`` |
| `#heading.numbering` fora de `context` | `can only be used when context is known` |

**Na suíte oficial** (`pdf-grid2.json`, SHA-256 com prefixo `ea2ed4a9891305ce`, a medição de fechamento do pacote de grade, do mesmo código Rust):

- **13 testes** param em `does not contain field` onde o vanilla compila:
  - `block-above-below-context`, `box-baseline-context`
  - `issue-3671-get-from-page-call`, `page-bleed`
  - `costs-access`, `issue-4769-document-context-conditional`, `outline-indent-auto`
  - `par-spacing-context`, `par-first-line-indent-folding`, `par-show-styles`
  - `get-rule-call`, `get-rule-folding`, `text-font-variations-fold`
- **6 testes** dão erro nos dois, com outra mensagem: `field-call-no-context`, `field-call-contextual-invalid` e `field-call-contextual-non-func`, cada um também na forma math.
- Alguns dos 13 podem parar depois em outra causa. O número final só se conhece na execução.

## Causa

- **Leitura:** `eval_field_access` trata a leitura de estilo em dois casos fixos. Um é a família de transformações, com padrões escritos à mão (`01_core/src/compiler/eval/bindings/field_access/fields.rs:248-301`). O outro é `text.size` e `text.lang` (`:303-332`). Qualquer outro campo de função cai no namespace da função e dá `does not contain field` (`:559-574`).
- **O que já existe:** `set` valida nomes e tipos por `properties` (`01_core/src/compiler/eval/rules/set/schema.rs:59-171`). A maioria dos elementos guarda o valor em `custom("elem.campo")` (`01_core/src/entities/style_chain.rs:467`), sem conversão nem combinação, e o último nível vence.
- **`text` e `page`:** a maioria dos campos de `text` mora em campos tipados de `StyleDelta` (`01_core/src/entities/style_chain.rs:44`). `page` guarda parte em `custom` (`01_core/src/compiler/eval/rules/set/page.rs:546`). Nenhum dos dois está em `properties`.
- **Chamada de campo:** o despacho de métodos sobre `Value::Func` não reconhece campos de estilo. Por isso não aplica a verificação de `context` nem a mensagem ``X` is not a valid method for type `function``.

## Escopo proposto

| Parte | Mudança |
|---|---|
| A | **Leitura genérica.** Em `context`, `elem.campo` para cada campo de `properties` devolve o `set` mais próximo ou o padrão do vanilla. Os padrões ficam numa tabela medida do vanilla, ao lado de `properties`. Fora de `context`, dá `can only be used when context is known`, com as duas dicas do vanilla. Campos não configuráveis e os só de escrita dão `function `X` does not contain field `Y``. `figure.caption` continua sendo o elemento. A família de transformações passa a usar o mesmo caminho. |
| B | **Conversão e combinação na leitura,** como o vanilla. Comprimento relativo sai como `x% + ypt`. Lados e cantos saem como dicionário só com os lados dados, combinados entre níveis. Traços se combinam entre níveis. `spacing` alimenta `above` e `below`. `box.baseline` e as margens de `page` saem na forma do vanilla. |
| C | **`text`, `page` e os demais elementos fora da tabela:** os 33 campos de `text`, a partir dos campos tipados e de `custom`; os 17 campos de `page`; e `strong.delta`, `math.equation` e `math.root`. |
| D | **Chamada de campo:** fora de `context`, `heading.numbering(1)` dá `can only be used when context is known` com as dicas. Dentro, dá ``numbering` is not a valid method for type `function``. `(heading.numbering)(1, 2)` chama o valor lido. |

## Compatibilidade e contrato

- **A, B e C fazem compilar documentos que hoje falham.** Nenhum documento que hoje compila muda de resultado: a leitura só existia para `text.size`, `text.lang` e as transformações, que mantêm os valores atuais.
- **D muda o texto de dois diagnósticos,** que é contrato observável, para o texto da linguagem.
- **Nada mais muda:** não há flag, padrão, fase nem dependência nova. A leitura acontece na avaliação, como hoje.

## Fora

- Campos que o cristalino ainda não aceita em `set`. Por exemplo, `columns(balanced:)` é recusado na construção, num grupo próprio de 7 testes. A leitura devolve o padrão do vanilla, e a escrita fica para o pacote do recurso.
- Campos materializados em conteúdo (`heading.numbering` lido de um elemento já construído, `content-field-materialized-*`). É outra causa, no acesso a campos de conteúdo.
- As mensagens em português dos construtores e métodos de `foundations`.

## Aceitação

1. L0 primeiro, com selos e linhagem limpos: `field_access/fields`, `rules/set/schema`, `rules/set/text`, `rules/set/page` e o despacho de métodos sobre funções, conforme os arquivos tocados.
2. RED em L1 para cada linha das tabelas de medição, com o mesmo valor do vanilla em `repr` ou a mesma mensagem.
3. A sonda dos 305 campos passa a dar 305 iguais. A sonda de `text` e `page` dá iguais em todos os campos medidos.
4. Os 19 testes da suíte oficial listados acima saem com o resultado do vanilla, ou o relatório nomeia a outra causa em que param. Nenhum teste que hoje passa piora.
5. Suíte completa do projeto, lint e linhagem reversa, com build em RAM.

## Decisão pedida

Aprovar A–D. A alternativa é aprovar A, B e D, deixando C (`text` e `page`, que leem campos tipados) para um pacote próprio.

## Execução

**Aprovado em 1º/12/2026 (“Aprovo A–D”).** Árvore não commitada sobre `e7c424541`, com a alteração de outra autoria em `layout/decorations` intacta. `git diff HEAD --stat`: 47 arquivos, 2.001 inserções e 91 remoções, contando os 5 arquivos da outra autoria. Cristalino release `2d3f32ea8e71fd8811ed562bd3a013508fa7254a296f337046f6e7abe7218613`, compilado às 13:05 de Brasília desse estado. As sondas rodaram de 12:40 a 13:00, com o binário debug do mesmo código.

### O que mudou

- **Registro:** cada regra `set` registra os argumentos declarados num canal próprio do delta de estilo (`declared`), num nível só dele. As chaves seguem a forma `elemento.campo`. Os argumentos vêm da única avaliação da regra, capturada por `eval_args`. Uma regra que avalia item a item só é reavaliada quando a sintaxe não atribui nada nem chama método mutante. `collapse` e `diff_styles` levam as declarações para o conteúdo estilizado do markup.
- **Leitura:** em `context`, `elem.campo` combina as declarações sobre o padrão. Os padrões são uma tabela de 345 entradas medida do vanilla, escrita como fonte da linguagem e avaliada na biblioteca padrão. A combinação segue as regras da linguagem para lados, cantos, traços, `spacing`, `baseline`, `first-line-indent`, `costs`, `variations`, `features`, `font`, `weight`, `page.width`, `page.height` e `page.margin`. `text.fill` e `text.lang` leem o valor tipado.
- **Erros:** fora de `context`, a leitura dá a mensagem do vanilla com as duas dicas. Chamar um campo dá ``X` is not a valid method for type `function``, com a dica do vanilla em código e em math.
- **Igualdade:** a igualdade da linguagem compara traços pelos componentes dados e argumentos pelos valores, sem spans. Nos dois casos o vanilla já diz `true`.
- **Layout:** as três certidões de delta do layout (`paragraph_prepare`, `inline_allocation`, `inline_prefix`) passam a admitir o canal `declared`, que é inerte no layout. Sem isso, `#set page(…)` seguido de `repeat` perdia o caminho preparado. O caso foi achado pelos testes `p1502` e `remaining_inline_local_repeat`.

### Medição

- **Padrões:** dos 357 pares lidos no vanilla, 356 são iguais. O único diferente é `footnote.entry.separator`: o valor é um `line`, mas o `repr` de `line` no cristalino diz `shape`, uma diferença que já existia.
- **Leitura depois de `set`:** dos 91 casos, 89 são iguais. Os 2 restantes estão em Limites.
- **Suíte oficial** (`pdf-get.json`, SHA-256 com prefixo `202af0a858508d10`):
  - **20 testes melhoraram e nenhum piorou** em relação a `pdf-grid2.json`.
  - Os testes iguais passaram de 980 para 992, e os erros com a mesma mensagem de 641 para 647.
  - Dos 19 testes listados na medição, 17 saem como o vanilla. Também passaram `get-rule-basic`, `arguments-filter` e `arguments-map`.
- **Suíte do projeto:** 11.024 testes passaram, sem falhas, e os doc tests também passaram (5).
- **Lint:** só aparece o V17 que já existia, em `realize/recipes.rs:301`.
- **Linhagem reversa:** 1.034 consumidores, sem erros.

### Limites

- `issue-3671-get-from-page-call`: `page(margin: 10pt, …)` com corpo não declara estilos para a leitura. O mesmo vale para `text(…)[…]`, exceto `fill` e `lang`, que vêm do valor tipado.
- `par-show-styles`: o callback de `show` ainda não roda com `context` conhecido.
- `#set page(margin: 10%)` falha na escrita, que não aceita razão. É um limite de `set page`.
- `context { set block(above: 4pt); block.above }` lê `4pt`; o vanilla lê o estilo da entrada do `context`, `auto`.
- Os campos que o cristalino aceita em `set` mas ainda não aplica, como `columns.gutter`, agora são lidos com o valor declarado. O efeito no layout continua sendo o do pacote de cada recurso.

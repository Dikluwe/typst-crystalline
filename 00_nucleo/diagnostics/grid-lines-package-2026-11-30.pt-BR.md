# Proposta de pacote: linhas e traços de grade

**30 de novembro de 2026 · aprovado pelo dono em 30/11/2026 (“Aprovo A–D”, no chat) sob a [ADR-0127](../adr/adr-0127-l0-gate-stop-vs-continuous-flow.md) §1 (diagnósticos observáveis)**

Escolhido pela revisão de L1 depois do [pacote de `import`](import-sources-package-2026-11-30.pt-BR.md). `layout/grid/stroke.typ` é o arquivo da suíte oficial com mais testes que dão erro onde o vanilla compila, ou que compilam onde ele dá erro. Os 37 testes medidos se dividem em quatro causas em L1, todas no código de grade e de traço, sem tocar a alteração de outra autoria em `layout/decorations`. O grupo seguinte, chamadas em modo math (`math/call.typ`, cerca de 20 testes), fica para depois.

## Os problemas

1. **Traço em dicionário, gradiente ou padrão é recusado** em linhas, células, `grid` e `block`: `grid.hline(stroke: (paint: red, thickness: 2pt))` dá `espera Length / Color / Stroke, recebeu dictionary`. Em `rect` a mesma forma funciona.
2. **A posição de `vline` não aceita `start` nem `end`.** Com uma posição inválida, a mensagem é em português e diz que alinhamento é aceito: `grid.vline(position): espera str, alignment ou auto, recebeu alignment`.
3. **Linhas impossíveis passam sem erro:** linha fora da grade, `table.hline` dentro de `grid` ou o contrário, linha que termina antes de começar, `bottom` na borda de baixo.
4. **Traço por lado não existe** em células e em `grid`. `table.cell(stroke: (left: red))` e `grid(stroke: (top: red))` dão erro. Em `table(stroke: (x: red, y: blue))` a tabela compila, mas difere do vanilla em 82 pixels a 50 dpi.

## Medição

HEAD `dde2c753e`, árvore com a alteração de outra autoria em `layout/decorations` (`git diff HEAD --stat`: 5 arquivos, nenhum de grade ou traço). Cristalino debug `d5dc20be18ba303b700cfeee8157cf687309399c22eec95856210fcfb07d0358`, compilado do mesmo código Rust que `dde2c753e`, com a mesma alteração de outra autoria. Vanilla `lab/typst-original/target/release/typst`. Sondas de 21:35 a 21:56 de Brasília. Nos casos que compilam, as páginas foram comparadas a 50 dpi.

**`layout/grid/stroke.typ` com os arquivos de apoio e as definições do harness:** 10 de 38 testes iguais e 28 diferentes (`stroke-now.txt`, SHA-256 com prefixo `4e7d28af611b12d2`, no scratchpad da sessão).

| Fonte | Vanilla | Cristalino |
|---|---|---|
| `grid.hline(stroke: (paint: red, thickness: 2pt))` | compila | `grid.hline(stroke): espera Length / Color / Stroke, recebeu dictionary` |
| `grid.hline(stroke: tiling(…))` | compila | `…recebeu tiling` |
| `block(stroke: (paint: red, thickness: 2pt))` | compila | `…recebeu dictionary` |
| `rect(stroke: (paint: red, thickness: 2pt))` | compila | compila, igual |
| `grid.vline(x: 1, position: end)` e `position: start` | compila | `grid.vline(position): espera str, alignment ou auto, recebeu alignment` |
| `grid.hline(position: horizon)` | `expected `top` or `bottom`, found horizon` | `grid.hline(position): espera str, alignment ou auto, recebeu alignment` |
| `grid.hline(y: 3)` numa grade de 1 linha | `cannot place horizontal line at invalid row 3` | compila |
| `table.hline()` dentro de `grid` | `cannot use `table.hline` as a grid line` | compila |
| `grid.hline(start: 2, end: 1)` | `line cannot end before it starts` | compila |
| `grid.hline(y: 1, position: bottom)` numa grade de 1 linha | `cannot place horizontal line at the 'bottom' position of the bottom border (y = 1)` | compila |
| `table.cell(stroke: (left: red))` | compila | `table_cell(stroke): espera Length / Color / Stroke, recebeu dictionary` |
| `grid(stroke: (top: red))` | compila | `grid(stroke): …recebeu dictionary` |
| `table(stroke: (x: red, y: blue))` | compila | compila, 82 pixels diferentes |
| `table(stroke: (x, y) => …)` e `stroke: (red, blue)` | compila | compila, 1 pixel diferente |

**Na suíte oficial** (`pdf-import.json`, a última medição do pacote de `import`), com o mesmo binário:

- **11 testes** param na posição de linha: 10 em `stroke.typ` e `grid-rtl-vline-position`.
- **13 testes** param no traço em dicionário ou padrão: 2 de linha, 4 de `grid(stroke:)` e 7 de células, em `stroke.typ`, `rowspan.typ`, `positioning.typ` e `subheaders.typ`.
- **13 testes** compilam onde o vanilla dá erro de linha: 12 em `stroke.typ` e `grid-rtl-vline-out-of-bounds`.

## Causa

- **Traço:** `extract_stroke` aceita só comprimento, cor e `stroke` (`01_core/src/compiler/stdlib/layout/casting.rs:236-290`). As formas em dicionário, gradiente e padrão já existem em `positional_stroke` (`01_core/src/compiler/stdlib/layout/stroke.rs:302`), que `rect` usa (`01_core/src/compiler/stdlib/shapes/paint.rs:44-47`). Linhas, células, `grid` e `block` usam `extract_stroke`.
- **Posição:** os quatro construtores de linha aceitam para `vline` só `left` e `right` (`01_core/src/compiler/stdlib/structural/table_lines.rs:159-176` e `:240-257`). As mensagens de erro são próprias (`:121-139`, `:166-183`, `:211-229`, `:256-273`). O vanilla aceita `start`, `left`, `right` e `end` em `vline` e `top` e `bottom` em `hline`, e diz `expected …, found …`.
- **Validação:** nada confere as linhas contra a grade resolvida. O layout da grade já devolve erros de posicionamento, como `footer must end at the last row` (`01_core/src/compiler/layout/grid/row_groups.rs:1055`).
- **Traço por lado:** a célula guarda um traço só (`01_core/src/entities/elements/table_cell.rs:74`, `grid_cell.rs:28`), e as bordas desenham esse traço nos quatro lados (`01_core/src/compiler/layout/grid/borders.rs`). `grid()` recusa dicionário, lista e função de traço já na construção (`01_core/src/compiler/stdlib/layout/grid.rs:630-634`), embora a realização por célula já trate lista e função (`01_core/src/compiler/realize/grid.rs:30-52`). No vanilla, a célula tem traço por lado e as linhas entre células são resolvidas por prioridade.

## Escopo proposto

| Parte | Mudança |
|---|---|
| A | `extract_stroke` aceita o traço em dicionário, gradiente e padrão, pelo mesmo caminho de `rect`. Vale para linhas, células, `grid`, `table`, `block` e os demais usuários. |
| B | `vline` aceita `start` e `end`, resolvidos pela direção do texto. As posições inválidas dão `expected `top` or `bottom`, found …` e `expected `start`, `left`, `right`, or `end`, found …`. |
| C | A grade confere as linhas: linha ou coluna inválida, linha de tabela em grade e o contrário, fim antes do início, `bottom` na borda de baixo e `end` na borda do fim, com as mensagens do vanilla. |
| D | Traço por lado em células, `grid` e `table` (`left`, `top`, `right`, `bottom`, `x`, `y`, `rest`), com `grid` aceitando também dicionário, lista e função como `table`. As bordas desenham cada lado com o seu traço, na prioridade do vanilla entre linha, célula e grade. |

## Compatibilidade e contrato

- **A, B e D fazem compilar documentos que hoje falham.** D também muda o desenho das tabelas com traço por lado, para o desenho do vanilla.
- **C faz falhar documentos com linhas impossíveis,** que hoje compilam e desenham a linha em outro lugar ou não a desenham.
- **B e C mudam o texto de diagnósticos,** que é contrato observável, para o texto da linguagem.
- **Nada mais muda:** não há flag, padrão, fase nem dependência nova.

## Fora

- Traço em gradiente em texto e preenchimento em gradiente de `block`: pertencem à alteração de outra autoria em `layout/decorations` e ao pacote de gradientes.
- As demais diferenças visuais de grade (`rowspan`, `headers`, `footers`), que pedem medição própria.

## Aceitação

1. L0 primeiro, com selos e linhagem limpos: `layout/casting`, `structural/table_lines`, `stdlib/layout/grid`, `realize/grid`, `realize/table_cells`, o elemento de célula e `layout/grid/*`, conforme os arquivos tocados.
2. RED em L1 para cada linha da tabela de medição, com o mesmo resultado do vanilla em sucesso e mensagem. Nos casos que compilam, a mesma página a 50 dpi.
3. Os 37 testes da suíte oficial listados acima saem com o resultado do vanilla, e nenhum teste que hoje passa piora.
4. Suíte completa do projeto, lint e linhagem reversa, com build em RAM.

## Decisão pedida

Aprovar A–D. A alternativa é aprovar só A–C, que ficam em avaliação e validação, deixando D, a mudança de layout, para um pacote próprio.

## Execução

**30 de novembro de 2026.** HEAD `dde2c753e`, árvore não commitada com A–D e a alteração de outra autoria (`git diff HEAD --stat`: 69 arquivos, 5 deles da outra autoria; mais este diagnóstico, não rastreado). Cristalino debug `c60d2338302123528c95dca4fd804d1957a406b536b961140d84a81f58a2c1fc`, compilado em RAM às 22:37.

- **Suíte do projeto:** 11.017 aprovados, 0 falhas, 7 ignorados; doc-tests 5.
- **Lint:** sem violações; só o V17 anterior em `realize/recipes.rs:301`.
- **Linhagem reversa:** 1.034 consumidores, 0 erros.

**Testes RED → GREEN.** `04_wiring/tests/cli.rs`, módulo `grid_lines_package`:

- Cada mensagem da tabela de medição e os casos que compilam.
- A contagem de traços por cor no SVG de oito casos de traço por lado, com os números do vanilla: por exemplo, `table(stroke: (x: red))` com 3 traços vermelhos e 2 pretos, e `table.cell(stroke: red)` numa tabela preta com 4 vermelhos e 6 pretos.

**Sondas.** Às 22:29:

- **`layout/grid/stroke.typ` com arquivos de apoio:** os testes diferentes do vanilla caíram de 28 para 2 (`stroke-after.txt`, prefixo SHA-256 `550cbe67a541293f`).
- **Tabela da proposta:** as 16 linhas têm o mesmo resultado do vanilla em sucesso e mensagem. Nas que compilam, 10 saem com a mesma página a 50 dpi e 6 diferem de 1 a 34 pixels (ver limites).

**Suíte oficial.** De 22:37:48 a 22:40:09, via PDF (`pdf-grid2.json`, SHA-256 `ea2ed4a9891305ce29887b15827f6b848776661e35d7d15ad49a01177e6ac606`), comparada com `pdf-import.json`. A rodada repete, teste a teste, a de 22:26 com o binário anterior à reescrita pedida pelo lint (`pdf-grid.json`).

- **Melhoraram 38 testes, e nenhum piorou.**
- **Erros com a mesma mensagem do vanilla:** passaram de 622 para 641, por B e C.
- **Idênticos ao vanilla:** passaram de 977 para 980.
- **Quase idênticos:** `grid-stroke-priority-cell` e `grid-stroke-border-partial` passaram de diferentes para quase idênticos.
- **Compilam agora:** 14 testes que davam erro, mas ainda com diferença visual. Entre eles estão `grid-stroke-complex`, `-func`, `-folding`, `-tiling`, `-priority-line`, os quatro de `rowspan` e os dois de `subheaders`.
- **Diferença em pixels:** caiu em 5 testes já diferentes, por exemplo `grid-header-stroke-edge-cases`, de 403 para 31. Subiu em `grid-stroke-automatically-positioned-lines`, de 235 para 248: a `vline` amarela automática agora vai para a borda direita, como no vanilla, e antes caía na borda esquerda, escondida sob a azul.

**Como ficou.**

- **A:** `extract_stroke` aceita traço em dicionário, gradiente e padrão pelo mesmo caminho de `rect`.
- **B:**
  - As posições `start`, `left`, `right` e `end` de `vline` ficam como dadas e são resolvidas pela direção do texto no layout (`paragraph::chain_direction`).
  - As posições inválidas dão as mensagens do vanilla.
  - Uma `vline` automática depois de uma linha completa vai para a borda do fim, e não volta à coluna 0.
- **C:**
  - Linhas de `table` em `grid` e o contrário dão erro na construção, assim como o fim antes do início.
  - Linhas fora da grade ou depois da última borda dão erro no layout, com a dica do vanilla.
- **D:**
  - **Onde fica o traço por lado:** células e `table` aceitam dicionário de lados. `grid` e `table` levam o traço por célula de dicionário, lista e função para `CellStrokes.grid`, e o que a própria célula dá fica em `CellStrokes.own`.
  - **Bordas:** `layout/grid/borders.rs` resolve cada lado com dobra e prioridade como `typst-layout/src/grid/lines.rs`. As bordas horizontais são resolvidas por coluna em cada fronteira e juntadas em trechos, e uma fronteira dentro de `rowspan` não desenha nada.
  - **Dicionário de `table`:** é dobrado sobre o traço padrão de 1pt preto, como no vanilla (medido às 22:05 por SVG).
  - **Marcas de campo:** `grid.cell(stroke: red)` passou a marcar quais campos foram dados, como `table.cell`. Na fronteira, um traço sem nenhuma marca conta como completo.

**Testes antigos ajustados à linguagem.**

- **Fronteira divergente:** o teste de traço divergente por célula esperava os dois lados desenhados um sobre o outro na fronteira. Agora espera um só segmento, vermelho, porque o lado que a célula deu vence o lado herdado da grade, como no vanilla.
- **Posição padrão:** os testes da posição padrão de `vline` esperam `start`.

**Limites que ficam.**

- As linhas explícitas continuam desenhadas por cima das bordas, sem se dobrar com o traço das células. Por isso `grid.hline(stroke: none)` não apaga a borda da célula, e uma linha com só alguns campos não herda os outros da borda.
- As pontas das linhas explícitas diferem de 1 a 3 pixels, como `grid.hline(stroke: red + 2pt)` já diferia antes do pacote.
- Um bloco com traço em dicionário sai igual a um bloco com `stroke((paint: red, thickness: 2pt))`, e os dois diferem do vanilla em 34 pixels. A diferença vem do traço montado a partir de dicionário, que já existia.
- `grid-stroke-set-on-cell-and-line` (`set grid.hline(stroke:)` ainda sem efeito), `grid-stroke-field-in-show` e `grid-calendar` (campos de célula em regras de show) param em outras causas.
- Se a previsão de que a linha seguinte cabe na página falhar, a borda de baixo da linha anterior não é desenhada, como já acontecia.

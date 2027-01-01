# L0 — compiler/layout/grid/row_pagination
Hash do Código: 5ee1bfb2

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff

## Evidence before specification

At HEAD `ea7ae25ab` (clean tree,2026-09-30), behavior is at `grid/cell_emission.rs:67-91`. This delimits existing code, without a new performance measurement.

`lab/results/construction/diagnostics/tiling-nativo-2026-10-14/before.json.gz` records HEAD, working tree, diffstat/UTC and sources/owners before migration. `layout_types.rs:510–511` still transports Paint/Stroke; `shape.rs:151–191` materializes only fill in groups; `tiling.rs:85` limits/clones the grid. `prepare_cell` already returns TilingFrame once per occurrence. Probes `tiling-preparacao-2026-10-14/{before,after}-renders/results.json.gz` establish that dense-open and stroke-open still diverge in all three targets. The contract was approved in manifest `d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d`; receipt: `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`. Preparation/object counts are transport mechanics; render, contours, text, geometry and diagnostics are observable language obligations.

## Ownership and contract

Layer L1. Sole productive consumer: `01_core/src/compiler/layout/grid/row_pagination.rs`. Decide a break before a grid row. If it fits on a fresh page, flush open vertical segments on the prior page before creating the page. A row larger than useful area retains current overflow. Forward self to private prepared-segment flush before the break; preserve pagination decision/order. Preserve public signatures, defaults, pipeline phase, compatibility, static dispatch and L1 purity.

## Acceptance and limits

L1 tests, build and crystalline-lint must pass. Structural separation proves no performance gain.

Apply the pinned nucleus. Ratification supersedes older clauses awaiting approval or requiring declarative Paint/Stroke inside Shape only within the approved contract. Preserve all other existing behavior. L0 comes first, followed by RED→GREEN; explicitly migrate fixtures/consumers without a total From<Paint> conversion, PartialEq on carriers or a solid fallback merely to obtain a green build. Do not raise the old limit or move layout into L3. Validate fill/stroke transport, resources, clipping, affine Parent, native targets, Solid/Gradient controls, page semantics and the complete suite/build/doc/fmt/lineage. Prepared transport, native target integration and verification (historical T1c/T2/T3) are complete only together; a broken or partial intermediate state does not certify production. The remaining historical T4 scope and publication remain outside this package.


## R5 — pintura compartilhada e coordenadas de linha (2026-10-24)

### Medição anterior à decisão

`lab/results/construction/diagnostics/painting-r5-2026-10-24/baseline.json` e
`baseline-source.json.gz` preservam HEAD cf21f47a3b63f0e9fc5308925e1d0b67925e7227,
árvore não commitada, lista exata/diffstat, UTC, fontes/L0 e binários. O oráculo
continua bd5ebec285505889e8ff1d4f68804ab147a699f3, árvore
cac836c07e4dec2a89219370428292393a3216b5, SHA256
9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9.
`before/receipt.json` mede tabela: 18/10 pixels distintos a72dpi e1548/1532
a600dpi; os outros seis documentos coincidem a72dpi. `pdf-experiments/receipt.json`
isola deduplicação de linhas idênticas e transformação local: só ambas zeram
a diferença nas duas resoluções. Isso sustenta correção de pintura observável,
não igualdade de bytes/comandos. `borders.rs:332-360` emite fundo e topo
coincidentes de linhas adjacentes; `row_pagination.rs:26-32` contém a decisão
de quebra; `cell_emission.rs:124-190` conhece alturas e ordem física.
`draw.rs:483-495,914-932` emite endpoints absolutos arredondados e inverte
inclinação no espaço local já refletido. `before-local/receipt.json` registra
linha inclinada em Box recortado:183 pixels distintos a72dpi e5511 a600dpi.
Esses são efeitos de linguagem/render; intenção upstream não foi inferida.

### Classificação e aceitação

Correção interna de paridade, fluxo contínuo ADR-0127: nenhum campo, enum, trait,
API pública, default de produto, fase ou quebra de compatibilidade novo.
Atualizar L0 antes de testes/código, V15/V26 antes de reseal bidirecional,
RED funcional antes da implementação, GREEN sem enfraquecer expectativas.
Exigir PDF rasterizado bilateral a72/600dpi e SVG físico, transparência, fills,
None/zero, spans, gaps, strokes distintos e bordas em quebras de página;
linhas inclinadas/negativas/fracionárias/top/local e modos Compact/Verbose.
Preservar texto, geometria, efeitos, ordem dos corpos e demais gates A–H/R1–R4,
suítes/build/Clippy/doc/fmt/lint zero, uma tarefa pesada por vez,12GiB/zero swap.
Não certificar prioridades gerais de strokes distintos, gutters ricos, spans
multipágina ou paridade global por essa amostra. PNG nativo e nomes públicos
de fontes são superfícies separadas; nenhuma renomeação/normalização de
comparadores é autorizada para aparentar MATCH.

### Contrato exclusivo desta unidade

Extrair predicado privado reutilizável que recebe cursor hipotético e altura
resolvida: quebra se cursor+altura excede limite e altura cabe em área útil.
A paginação real usa o mesmo predicado, mantendo flush antes de new_page e
overflow da linha maior que área útil. Consulta não pagina, não mede corpo,
não executa conteúdo e não altera estado. O emissor pode consultá-lo com fim
da linha atual para decidir se a próxima permanece na página.

## Rows broken across pages (2026-12-23)

**Measurement.** Probes on 2026-12-23 with the pinned vanilla and the product of `08dbe4e939` (release binary SHA-256 `5fc9125bdbc33e031b8d311f62fa7692d5b1b74cc8243e125838eebf9dd8f4d0`), `text(10pt)`, page 120pt × 100pt, margin 10pt. A table with one cell holding `lorem(30)`: vanilla uses three pages (five, four and two lines); the product uses one page and 12 of the 30 words fall off it. The same with a header, a footer or both. A repeated header and footer around a 50pt rectangle: vanilla uses one page with the footer at the bottom; the product uses three, two of them without body content. Vanilla breaks every breakable auto row into the remaining regions (`lab/typst-original/crates/typst-layout/src/grid/layouter.rs:1149–1600`), and each fragment but the last fills its region.

**Decided behavior.** A row is cut across pages when it does not fit what is left of the page (after the repeated footer), its track is `auto`, it is not a header or footer row, no row span crosses it, no cell declares `breakable: false`, the page height is finite, the grid is not in columns or a sub-frame, and every cell holds only text lines and its own fill, without footnotes. The trial layout of a row that stays whole is rolled back. Each cell is laid out once and its lines are assigned to regions in order: a line stays when it fits above the bottom padding; a single line is not left alone at the start of a cell nor carried alone to the next page. Every fragment but the last takes all the height left; fills and borders follow each fragment. Repeated headers and footers surround every fragment. A region that so far holds only header rows does not break before its first body row; an `auto` row that cannot be cut then takes the height left. Rows with other content (shapes, images, blocks), with row spans or in the excluded contexts keep the previous behavior.

**After.** Product built from the staged index on base `08dbe4e939` (exported with `git checkout-index`), release binary SHA-256 `3585fcdb82c0cc7da28ceabe05c9bfb653ad6f8617bf2efc9d52e4c0659d54b0`; changed files: `01_core/src/compiler/layout/grid/{row_pagination,cell_emission}.rs` and their two owners. Long text rows with one or several cells, with headers, footers, fills, strokes, gutters and rules, match vanilla word for word at 0.001pt; so does the header-and-footer case around a rectangle. Two probes still differ: a fixed-height block, which vanilla splits and this leaves whole (it now takes the space left), and a row span. Upstream suite runner on 2026-12-23 between 13:48:51 and 13:50:17 (UTC−3) against the base run: 1297 → 1299 match, 855 → 853 visual, no section left a class for a worse one; `issue-7103-wrong-state-calculation` and `grid-header-too-large-repeating-orphan` now match, `issue-7188-grid-counter-order` goes from 1 to 2 pages (vanilla 3). A first version cut rows with footnotes and put the note on the page before its marker; such rows now stay whole. RED→GREEN: `a_row_taller_than_the_page_continues_on_the_next_pages` and `a_region_holding_only_headers_does_not_break_before_the_first_row` here both fail at base and pass after.

Approved on 2026-12-23 (“Sim, quebra de linha”): vanilla-parity correction of the pagination of grid and table rows, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Explicit lines in the borders (2026-12-24)

**Decided behavior.** A page break inside the replay flushes the border state
before the new page.

Prepared on 2026-12-24 after the request relayed by the coordinating session (“Chame as conversar para continuarem”): vanilla-parity correction of grid and table lines, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## Gutters, page breaks and set strokes (2026-12-24)

Each place that starts a new page inside a grid closes the borders of the
region before leaving it.

Prepared on 2026-12-24 after the user's request (“Corrija”): vanilla-parity correction of grid lines and grid set strokes, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-24 (“Aprovo”).

## Rows with line breaks and paragraphs (2026-12-28)

**Measurement.** Sweep on 2026-12-28 with the pinned vanilla (binary SHA-256 `e36333ee02be…`) and the product of `15605310d3` built from its exported tree (release binary SHA-256 `38916601471d…`): 16 grid and table cells, each at 13 vertical offsets on a 140pt × 120pt page, comparing page and position of every word. 201 of 208 cases differ, 5 have the same words on the same pages and 2 are exact. A cell with a linebreak or a second paragraph is not cut and its remaining lines leave the page: `#grid[L1 \\ … \\ L14]` gives one page with eight lines where vanilla gives two pages with fourteen. The cause is that a line break and a paragraph break reach the cell as `Semantic` items (`01_core/src/compiler/layout/parbreak.rs:28-38`) and `RowFragments` accepts only text items. Reading them as lines is not enough: the boundary carries an empty text at the top of the line that just ended, which would become a line of its own.

**Decided behavior.** A boundary item (`ExplicitLinebreakBoundary`, `ParbreakBoundary`) gives a position and no line; it travels with the line it closes. A `ParbreakBoundary` ends a paragraph. An empty text outside a boundary is an empty line and counts. Any other `Semantic` item counts as one line when its text sits on a single baseline, and otherwise keeps the row whole. Widow and orphan prevention is decided for each paragraph, with the flags of `text.costs` in force at the grid: with prevention, a paragraph of three lines is not cut, the first line of a paragraph is not left alone when its second line has text, and its last line is not carried alone when the line before it has text. A region that holds no line of a cell is left only when no other cut is possible.

**Rules touched.** Each with its vanilla origin, the edges probed, (1) what it is and (2) whether the user controls it.

| Rule | Vanilla | Edges | (1) What it is | (2) User control |
|---|---|---|---|---|
| A breakable `auto` row is cut across regions, whatever its cells hold | `typst-layout/src/grid/layouter.rs:1149` | two and three pages, several cells, header, footer, inset, gutter, page columns | rule | yes, `breakable: false` |
| A row that spans an `auto` track is breakable by default | `typst-library/src/layout/grid/resolve.rs:1955` | `breakable: false` | rule | yes |
| Widows and orphans are prevented per paragraph; three lines stay together | `typst-layout/src/flow/collect.rs:196-230` | paragraphs of one to four lines, linebreaks, empty lines | mechanism is a rule; the default costs are an arbitrary choice | yes, `set text(costs: ..)`; in part here, since costs set inside a cell are not read |
| Spacing between paragraphs is dropped at the top of a region | `typst-layout/src/flow/distribute.rs:219-228` | cut at a paragraph boundary | rule | in part, through `par(spacing: ..)` elsewhere |
| A row moves to the next region when a cell would leave its first region empty | `typst-layout/src/grid/layouter.rs:1338-1355` | a short cell beside a long one | unknown: the code comment calls it a hack for tags | no |

**Limits.** These keep the row whole: lists, enums, nested grids and other content that reaches the cell as a group; shapes, images, blocks, strokes, underlines and links; footnotes; row spans; sub-frames; header and footer rows; and page columns. A cell holding content aligned to the middle or bottom is also kept whole: its position depends on the height of the region, and the product already loses the text that follows such a block (`grid-breaking-expand-vertically`). A repeated header or footer does not move a first row that has room for a single line, as before for wrapped text.

Prepared on 2026-12-28 at the user's request (“Quebra de linha”): vanilla-parity correction of the pagination of grid and table rows, without a protected contract or pipeline phase change.

## Lists, enums and blocks in cut rows (2026-12-28)

**Measurement.** 2026-12-28, pinned vanilla (binary SHA-256 `e36333ee02be…`) and the release product of `615a129ea4`: 22 cells at 11 vertical offsets on a 140pt × 120pt page. Of 242 cases 12 are exact and 3404 words present in vanilla are missing from the pages. List, enum and term items and blocks reach the cell as a block group, which keeps the row whole, and on trial the block broke the page on its own.

**Decided behavior.** The trial layout of a row has no height limit, so nothing inside it breaks a page. A group with identity matrix and no clip is read as its children, placed at the group position, and the end of a paint root group ends a paragraph, so each list item has its own widows and orphans. A cell holding an unbreakable block keeps the row whole. The cut fragments carry the children without the group.

**Rules touched.**

| Rule | Vanilla | Edges | (1) What it is | (2a) Vanilla lets the user control | (2b) The product honors |
|---|---|---|---|---|---|
| Lists and blocks inside a cell break across regions line by line | `typst-layout/src/grid/layouter.rs:1149`, `typst-layout/src/flow/distribute.rs:345-370` | list, enum, terms, nested, loose, multi-line items, blocks, quote, header, footer, right to left | rule | yes, `block(breakable: false)` | yes |
| Widows and orphans apply to each item paragraph | `typst-layout/src/flow/collect.rs:196-230` | items of one and three lines | arbitrary default costs | through `text.costs` | at the grid, not inside the cell |

**Limits.** Filled, stroked or clipped blocks still keep the row whole, as do nested grids with strokes. A cut row loses the paint root of the blocks it cuts. The spacing between a paragraph and a list inside a cell and the wrap width of item text already differ from vanilla without a page break.

Prepared on 2026-12-28 as the next grid package requested through the coordinating session: vanilla-parity correction without a protected contract or pipeline phase change.

## Footnotes and formulas in cut rows (2026-12-31)

Each footnote of the trial leaves an anchor after its marker. A fragment takes only the lines that fit together with the notes anchored in them, and the next fragment needs the room of its first lines and their notes. An equation is read as one box: it joins the text line whose extent holds its middle, or is a line of its own.

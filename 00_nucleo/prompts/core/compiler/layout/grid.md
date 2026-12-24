# L0 — grid
Hash do Código: 5c011671

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/coordinates.toml sha256:3921c80230cfcc66a807429fbf8bc07ee090bae4988c351b6524023038bab84b
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/table/cell-realization.toml sha256:2b9e828f5e0d958f4328d98a35320ba2ea321997e541e6ab90520d2e8811e7bf
- 00_nucleo/prompts/_nuclei/table/declarative-alignment.toml sha256:011aad6ca3199e192d8eb8eecd55d718b4d7ce7097f7987f982cb7a5f12f9a10
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/grid.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

The current consumer implements the operations specified below at `01_core/src/compiler/layout/grid.rs:125`, `01_core/src/compiler/layout/grid.rs:154`, `01_core/src/compiler/layout/grid.rs:536`, `01_core/src/compiler/layout/grid.rs:30`, `01_core/src/compiler/layout/grid.rs:31`, `01_core/src/compiler/layout/grid.rs:32`.

Source inspection establishes current behavior and mechanical ownership; it is not a new bilateral parity measurement or evidence of upstream intent. Observable text, morphology, geometry and errors remain language-level obligations; buffer layout and traversal structure are implementation mechanics. Historical probes and their snapshot-specific qualifications are recorded in `lab/results/construction/diagnostics/sanitization-layout-history.md`. The former reference `9f2b6e8715237cb086899a42873660fe744622e8` and older vanilla pins are historical snapshots. They do not certify later snapshots. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for a new comparison.

`tracks.rs:175`, `cell_body.rs:155` and `lab/results/construction/diagnostics/reuso-sem-transformacao-2026-10-05.md` precede measured-product reuse.

`lab/results/construction/diagnostics/table-cell-realizacao-d08b3-2026-10-07/{before,additional,order,aliases}.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, historical pin `9f2b6e8715237cb086899a42873660fe744622e8`, UTC/diffstat/status/sources/binaries/arguments/results. Oracle SHA-256 `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`; Tekt `7c0957f45fe40290aa809e3358c9a87979aa1e28058511ad0ee978feea6713a2`. Pinned `layout/grid/resolve.rs:204–278,1500–1530,1665–1703,1945–1988` resolves fields/conflicts/padding/breakability. Tekt `grid_placement.rs:91–112,262–270`, `realize/mod.rs:160–200`, `table.rs:127–152` expose explicit-first/Grid-only placement, bottom-up recipes and discarded wrappers. order measures no cell effects under replaced Table/no Heading effects under hidden cell; aliases measures LOCAL a, OUTER LOCAL a, NEW a. Language/effects, not copied mechanics/bytes/Rust equality. Unknown fields/hidden effects/wrong order refute correction; cache/pagination equivalence is not inferred.

block-auto-width-2026-10-14/green-first.log preserves integrated RED: inset7 Block with 20+30 tracks/gutter4 gives 64 width versus 68 in pinned before/grid-vanilla.svg. `grid.rs:171` receives _gutter but`:217` reserves/translates none; previous 160 backing width hid it. before-grid-owner preserves source/L0/HEAD/diffstat/UTC.

`lab/results/construction/diagnostics/tiling-nativo-2026-10-14/before.json.gz` records HEAD, working tree, diffstat/UTC and sources/owners before migration. `layout_types.rs:510–511` still transports Paint/Stroke; `shape.rs:151–191` materializes only fill in groups; `tiling.rs:85` limits/clones the grid. `prepare_cell` already returns TilingFrame once per occurrence. Probes `tiling-preparacao-2026-10-14/{before,after}-renders/results.json.gz` establish that dense-open and stroke-open still diverge in all three targets. The contract was approved in manifest `d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d`; receipt: `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`. Preparation/object counts are transport mechanics; render, contours, text, geometry and diagnostics are observable language obligations.

Arity C014: `grid.rs:164` layout_grid has 13 Clippy arguments against threshold 7, captured at HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree,2026-10-15T16:39:18.873477+00:00 with full source/prior L0/signatures/hashes/status/diffstat in `lab/results/construction/diagnostics/too-many-arguments-2026-10-15/before.json.gz` and classification.json. Grid/Table repeat twelve positional fields for the same visual engine; a cohesive private named request is justified by those uses rather than a functional-defect claim from arity alone.

`lab/results/construction/diagnostics/clippy-aridade-final-2026-10-16/before.json.gz` preserves source/L0/HEAD/dirty tree/UTC/status/diffstat/global hashes; callers.txt includes fixtures. Same-named math::MathLayouter calls are another unchanged engine. Prior inventory has 22 warnings/five corresponding arities; this measures private Rust structure, not parity/upstream intent.

The owner approved insertion-time resolved Table (historical D08B3-A) on 2026-10-07 (`comfirmo`), archived at `lab/history/construction/records/00_nucleo/materialization/table-cell-realizacao-d08b3-2026-10-07.md:3`, manifest `5fec42835e38e9a28ee2ea2714b30135f069f111c140bb5e918a0902a06cc82b`: five public fields, two public carriers, one public facade and logical preparation before Cell show. This supersedes its stale proposed-only gate only within the approved scope. Standalone Cell defaults/generation (historical D08B3-B) were separately ratified/materialized (`confirmo`), archived at `lab/history/construction/records/00_nucleo/materialization/table-cell-isolada-d08b3b-2026-10-07.md:3`, manifest `3375b0a09a4d39d02c2f0bafbcaf3016c6afde27acdf632331da7a98de31e1df`. A did not authorize B's added public field/type; B's separate confirmation did. Neither closes broader incomplete scope.

## Ownership and contract

This prompt owns only the named consumer. State storage and general coordination remain in `00_nucleo/prompts/core/compiler/layout/mod.md`; the contract below defines this unit's operations, not ownership of that hub.

Own Grid dispatch and the shared visual grid/table engine. Delegate cell-row emission and pagination to `00_nucleo/prompts/core/compiler/layout/grid/cell_emission.md`. Delegate column/row track sizing and its pagination point to `00_nucleo/prompts/core/compiler/layout/grid/tracks.md`. Delegate header/footer normalization and collision detection to `00_nucleo/prompts/core/compiler/layout/grid/row_groups.md`, and visual h/v rules to `00_nucleo/prompts/core/compiler/layout/grid/rules.md`. Delegate row-border coalescing and h/v segment emission to `00_nucleo/prompts/core/compiler/layout/grid/borders.md`, retaining their invocation order and geometry. Preserve track resolution (fixed/auto/fractional), gutters, per-cell overrides and span measurement, row-group extraction/repetition, h/v rules, fill/stroke and row-border coalescing. Obtain occupied placement from `00_nucleo/prompts/core/compiler/layout/grid_placement.md`; no second placement algorithm is defined in the hub or cell wrappers.

Measure cell content with injected metrics/styles in the existing finite column widths, apply per-axis inherited alignment and inset, and lay out each cell once in its absolute cell origin/region. Recompose by incremental deltas, keeping parent bbox, cell alignment/context, decorations and orphan fixup paths consistent and restored. Preserve breakable-row splitting, repeated header/footer visual output and deferred cell tails within the source's bounded support; `00_nucleo/prompts/core/compiler/layout/slicing.md` performs partition/rebase and `00_nucleo/prompts/core/compiler/layout/cell_tail_commit.md` later emits tails. Table semantic metadata belongs to `00_nucleo/prompts/core/compiler/layout/table.md`; do not derive it from visual strokes/fills. Unsupported multipage/span/container combinations remain limited rather than silently promoted to parity.

Coordinate the invocation-local pool returned by tracks and forward it to emission; declare measurement_cache child, whose rules belong to `00_nucleo/prompts/core/compiler/layout/grid/measurement_cache.md`. No Layouter cache or legacy Grid placement-before-measurement change.

Keep one physical engine, with a private prepared-Table entry using already-known plan positions before measurement. This exception supersedes historical order prohibition only for prepared Table; legacy Grid still places after measurement. Delegate every occupancy decision to `00_nucleo/prompts/core/compiler/layout/grid_placement.md`, never a hub duplicate. Known properties/roles follow plan, while tracks/fonts/pagination stay physical; no Engine/Func or second measurement to obtain show.

Resolve scalar horizontal gutter Length in current style, reserve(n-1)*gap before track resolution and add i*gap to each column origin. Track widths exclude gap; spans use existing actual origins. No gap before first/after last column. Fractions receive postreservation remainder. This repairs only existing scalar horizontal axis, with no new public field/default/phase.

Forward Layouter to private rule emitter to prepare paint before Shape creation; preserve public traits, declarative Stroke comparison, tracks/cells.

Materialize C014 through borrowed GridLayoutInput, pub(super) for Grid/Table only, with twelve named fields columns, rows, cells, hlines, vlines, gutter, align, inset, header, footer, stroke, fill and unchanged types/H/V generics. layout_grid receives self/input, destructures once and keeps engine body. Grid/Table project exact fields, without deep Content copy, extra placement owner/algorithm or public export. This supersedes only the earlier pending materialization for the nominal arity scope.

## Acceptance and limits

Preserve the unit's current rendered content, morphology, causal positions/pages, styles and diagnostics, including the explicitly documented limits. Follow the existing static descendant interface without altering public signatures, defaults, compatibility or pipeline phase. This documentation does not authorize implementation of unresolved proposals.

Require RED→GREEN, suites/build/lint/restricted preservation and D08A/B2, D05/D06/D07/query collections. Accept real language/effects/geometry, not byte equality or whitespace normalization to close render. General Table defaults/fields (table-root-equality), rich style functions/paint/strokes/insets, rich lines/gutters, multipage spans and PDF/UA are not certified. Preserve extra legacy D08B2 casts, syntax/flags and global nonlocatable policy.

Horizontal gutter requires unchanged-expectation RED→GREEN plus fixed/fractional-track controls/exact-state provenance. Vertical/rich gutters, rules between gutters and fragmented spans remain incomplete for Grid integration, not certified by a one-row case.

Arity maintenance follows continuous-flow ADR-0127 without public/default/phase/compatibility change. L0 first/restricted reseal, selected too_many_arguments RED→GREEN without suppression/threshold change, with prior expectations fulfilled. Verify named field order/value transport/body, unchanged track/gutter/header/footer/span/style/Table semantics and no deep copies. Initial audit-only pending restrictions are superseded only by concrete nominal materialization; other required corrections stay pending. Private signature changes migrate callers/their L0 before code; newly required public/external compatibility needs a concrete ADR-0127 gate, not anticipatory permission. Preserve layers/static dispatch/no global mutable state, fixtures/tolerances and functional expectations without carrier-mirror tests.

Run existing Grid/Table/outline/SVG/tiling before/after, full workspace suite/build/Clippy all-targets/Rustdoc/fmt/strict-reverse lineage/Tekt no new warnings under 12GiB/zero swap/one job. No global parity/PDF-UA claim.

Apply the pinned nucleus.Ratification supersedes older clauses awaiting approval or requiring declarative Paint/Stroke inside Shape only within the approved contract. Preserve all other existing behavior. L0 comes first, followed by RED→GREEN; explicitly migrate fixtures/consumers without a total From<Paint> conversion, PartialEq on carriers or a solid fallback merely to obtain a green build. Do not raise the old limit or move layout into L3. Validate fill/stroke transport, resources, clipping, affine Parent, native targets, Solid/Gradient controls, page semantics and the complete suite/build/doc/fmt/lineage. Prepared transport, native target integration and verification (historical T1c/T2/T3) are complete only together; a broken or partial intermediate state does not certify production. The remaining historical T4 scope and publication remain outside this package.


## Approved physical source routing

### Evidence before decision

Exact source/owner bytes, HEAD, dirty-tree state and UTC before these amendments are archived in `lab/results/set-page-header-implementation-2026-10-21/agents/index/grid-original-before.json.gz`. The finite direct-site classification is `lab/results/set-page-header-2026-10-21/agents/parity/descendant-site-classification.json`. Source anchors include `01_core/src/compiler/layout/grid.rs:212-325`, `01_core/src/compiler/layout/grid_placement.rs:232-399`, `01_core/src/compiler/layout/grid/row_groups.rs:22-64`, `01_core/src/compiler/layout/grid/tracks.rs:224,543-561`, `01_core/src/compiler/layout/grid/cell_body.rs:285-346`, and `01_core/src/compiler/layout/table.rs:83-126`. Placement visibly reorders inputs; Auto-height products may be consumed later; Align/Block/prefix constructors wrap particular real source children. These establish transport ownership, not a new geometry/parity claim. The exact public/phase package is ratified in `lab/results/set-page-header-implementation-2026-10-21/approval.json`; no further public contract is introduced here.

### Exclusive routing contract

Carry a private source-cursor sidecar alongside the existing combined and placed cells. The index comes from exact original typed GridCell or Table resolved/raw child edges and the row-group owner's explicit extraction, never body equality, pointer comparison or coordinates. Preserve the existing GridLayoutInput/public PlacedCell types and occupied placement policy. Header/footer padding is generated with no source cursor; known source wrapper/Sequence spines may be omitted only when their complete nominal root fact is empty. Physical emission, not measurement, owns source admission.

Preserve legacy unplanned rendering, source parents, explicit aliases, all existing source/geometry/style/diagnostic expectations and the bounded support/debts above. Measurement or generated-only output has no source fact; actual selected source descendants cannot silently become unplanned. Keep the exhaustive static dispatcher and owner-local child decisions. Use nominal plan/edge provenance, never Content/Func equality, text or frame scanning. Deferred physical positions remain separate from causal source anchor/order; preserve the actual source admission through page movement. Missing/conflicting edges fail closed before Complete.

### Acceptance

Require original-index preservation after explicit-first placement, resolved/raw/standalone selected children, header/footer and padding, aligned/inset generated wrappers retaining their source descendants, no phantom measurement effect or duplicate cache admission, source parents/aliases and deferred page anchors. Preserve prior tests and the original native path byte-for-byte in expectation. Actual source-language and unchanged legacy geometry/refusal controls plus full build/suites/strict lint/Clippy/Rustdoc/fmt/forward/reverse lineage are required before closure; no speed or broader Table/PDF-UA parity is inferred.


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

Manter delegação de paginação/emissão/bordas nos owners existentes. Migrar
apenas chamadas privadas de testes para fornecer ausência de próxima linha
quando o fixture tem uma única linha. Não adicionar algoritmo no hub.


## Approved declarative Table alignment — 2026-10-29

### Measurement and authorization before decision

readiness-fixes-2026-10-28/table-align-before/receipt.json and
 table-align-extra-before/receipt.json under lab/results/construction/diagnostics/
retain the exact physical12/pinned64c5e8c0 binaries, HEAD, dirty input/diffstat,
UTC, source hashes and bilateral geometry/errors/effect order. The signed review
review-table-column-alignment.md SHA256
1e73466f33e416cb14541575124b16244272079ac336e04159ac89ce1bdef66e
was approved by the human as “Aprovar o contrato proposto”; receipt
lab/results/construction/diagnostics/readiness-fixes-2026-10-28/table-column-alignment-approval.json.
This gate covers exactly TableAlignment and TableElem.align plus the explicit
runtime-none rejection and unsupported-function diagnostic. It adds no other
public signature, Grid field, trait, callback, default mode or phase.

### Exclusive amendment

Extend only the private Grid request to distinguish Table declarative alignment from legacy uniform Grid. Use actual placed column for raw Table alignment, retain known prepared plan alignment, and keep measurement/emission region/alignment consistent. Preserve original Grid ordering and actual source edges; no new public API or callbacks. Unproved cache eligibility misses without weakening existing refusals.

### Gates and bounded scope

This amendment supersedes only conflicting legacy scalar/None and name-based
Table-set clauses. General Table root reflection including .align remains
unsupported; functions, Grid column arrays, rich paints/insets, multipage spans
and PDF/UA remain negative scope. Require genuine source RED before code, GREEN
for arrays/cycle/auto/presence/aliases/late/local/condition/effects/errors/spans,
header/footer/padding/colspan and hidden/replaced Table/Cell, raw/prepared and
unchanged legacy controls. No relaxation of expected output/tolerance or cache
controls. Rebuild financial original and compare PDF/SVG, words/pages/0.001pt
and independent paint without normalization; compilation does not certify the
whole financial document. Final stable batch requires valid V15/V26, resealed
forward/reverse lineage, full warning-denying lint, twelve gates, historical
1720 flags and both original JPEG resource/timing campaigns under one job,
12GiB/High8GiB/swap0. Keep failures and unrelated readiness debt explicit.


### Legacy raw placement preservation after full-core refutation

The frozen table-alignment-core-before-repair log records a regression in the
unchanged layout_table_cell_dentro_de_table_renderiza_como_cell: legacy synthetic
None alignment intentionally ignores TableCell x=2 in two columns and retains
all four texts. Applying TableDocumentOrder to every raw Table instead rejects
that existing fixture. Preserve this old None/Uniform raw path and its original
Grid placement; only newly represented raw Auto/Columns declarations use the
Table indexed adapter before measurement. Complete prepared source Tables keep
their authoritative alignment/placement and do not reinstall lexical root axes.
This bounded correction preserves the original test rather than changing its
invalid-coordinate fixture/expectations. Legacy synthetic placement remains a
separate compatibility limitation, not global Table parity.


## Issue 8894 — approved Stroke migration

Measurement: the source inventory and previous owner bytes in
`lab/results/construction/diagnostics/issue-8894-2026-10-31/` bind exact
HEAD/dirty diffstat/UTC and each affected source/owner before migration.
`stdlib/layout/stroke.rs:430–434` erases em; geometry.rs:81 carries only f64.
The explicit user approval in approval.json ratifies the public Length field
and occurrence-layout resolution, as specified by
`00_nucleo/prompts/core/entities/geometry.md`. This consumer retains its
exclusive responsibility and all other ratified clauses and controls.

Migrate this consumer's declarative Stroke literal thickness from scalar
points to Length::pt without changing their value or other fields. FrameStroke
remains scalar. Keep all existing semantic assertions; update only their
representation as necessary. Producers preserve full Length; layout consumers
resolve against effective font size before scalar geometry. Repr preserves
absolute/em components. RED→GREEN, build/tests and scoped lineage are required.


## Issue 8954 — approved integration

### Evidence before implementation

`lab/results/construction/diagnostics/issue-8954-2026-10-31/implementation-before.json.gz`
retains this exact owner/source, UTC, HEAD and dirty diffstat/status; measurements.json.gz
contains the fresh combined native probes and actual glyph baselines. The original
case is rejected, while distinct levels reorder 0,A,B,1 into A,B,0,1. Ordered
replacement/repeat controls establish group-level language behavior independently
of Cell kind or upstream panic mechanics. Human ratification is approval.json
in that directory, patch SHA 18e5019618e3c08e71c3a9d2f51a4f50d9b4a2e624fc70ab6d8de6c4aac6ee20.

### Exclusive amendment

Borrow optional prepared header groups in the private Grid request and forward them to cell emission; Grid and legacy callers pass an empty slice. Preserve placement, measurement/cache, explicit rules and source routes. No new public signature or pipeline phase.

L0 and restricted reseal precede RED/code. Preserve prior ratifications, purity and
static dispatch. Validate original source order, adjacent/replaced/nonrepeating
groups, effects and no hidden admission, spans/conflicts/padding, finite region
progress, legacy controls, native PDF/SVG/HTML, proportional suites/build and full
forward/reverse lineage/lint. All compilation/tests use only the exclusive RAM
target /dev/shm/typst-crystalline-8954-target; no fallback to disk. Rich interactions
remain bounded; no global parity or PDF/UA claim. Additional public/phase changes
require a new gate; the approved fields are not inferred from diagnostics.

### Native visual refutation: retain complete uniform borders with headers

The final-native/contact.png raster and after.json.gz at the exclusive RAM
target/diagnostic retain binary/source/UTC/dirty state. The ordered header path
shows missing horizontal borders although row text/page order passes. Excluding
all header ranges from the #8777 uniform complete-cell path is refuted.
Preserve that certificate for uniform solid nonbreakable rectangles. Flush its
physical boundaries before every actual page break, including a header-next-row
reservation break. A private emission-request boolean may suppress only border
painting of recursively replayed headers when the enclosing request owns the
uniform compound path; collect their actual physical row boundaries into that
owner's page path. Keep cell body/fill/selected-source layout unchanged. Other
borders keep the existing fallback. No product flag, new geometry owner, public
contract or phase change. Require local border-coverage RED→GREEN, original
#8777 coverage controls, native raster review and unchanged language acceptance.

## Grid and table package

Column and row gutters sit between tracks; relative ones resolve against the region. Tracks are measured at the cells' actual positions. A row reached only by explicitly placed cells is as tall as its single-row cells. Row gutters are kept for the grid being laid out and restored on exit.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Grid headers and footers package

A grid whose `cells` hold headers or a footer is placed in document order with the grid cell positions, and its header and footer row groups drive repetition. A grid with a single leading header and explicit lines still repeats that header when `repeat` is true.

Approved on 2026-11-26 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-headers-package-2026-11-26.pt-BR.md`.

## Grid lines package

Cell literals carry the new `side_strokes` field: absent where nothing is given per side, and copied from the source cell where a cell is rebuilt from another. The border tests pass whether the previous row is on the same page.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch8` (ADR-0133): the header conflict of a cell is `CellConflictsWithHeader` with the hint `TryMovingCellOrHeader`, built by `grid_placement::header_conflict_diag`; the projection checks are Crystalline-only invariants (`GridProjectionMismatch`, `GridCellSourceIndexOutside`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Layout and morphology parity (2026-12-06)

**Measurement.** Vanilla draws the lines of a grid with row groups at the positions resolved together with the cells (`lab/typst-original/crates/typst-library/src/layout/grid/resolve.rs:1284-1381`, `lab/typst-original/crates/typst-library/src/layout/grid/resolve.rs:1717-1790`).

**Decided behavior.** A grid whose `cells` hold headers or a footer takes its hlines and vlines from `place_grid_items_with_lines` instead of the element's line lists.

Provenance: base commit `2e3cce6e2` plus the uncommitted working tree of this package (2026-12-06); upstream sections compiled with the standard test preamble and `--root lab/typst-original/tests` against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”, “Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## A source grid is a block (2026-12-12)

**Measurement.** Vanilla lays out a grid and a table in the same way: inside a block (`lab/typst-original/crates/typst-layout/src/rules.rs:544-546` and `lab/typst-original/crates/typst-layout/src/rules.rs:704-706`). A grid therefore ends the paragraph before it and takes the block spacing above and below it. Crystalline gave this only to a prepared table (`01_core/src/compiler/layout/table.rs:31-47`, `01_core/src/compiler/layout/table.rs:221-235`). After `#grid([x], [y])`, the following text started right below the last row: at 92.58pt instead of 105.78pt, 13.2pt (1.2em) too high. Text before the grid shared the grid's first line (92.49pt instead of 98.54pt for both).

**Decided behavior.** A grid built by the `grid` constructor (its `spec` is present) enters and leaves the flow as a block. `begin_source_block` ends the paragraph indent, admits the frame with the block spacing above and starts a new baseline chain. The prepared table without caption uses the same two functions. Grids built by Crystalline itself without `spec` keep the raw placement.

**Limits.** `#set block(spacing: ..)` did not reach the spacing around a grid or table, which used the paragraph spacing; section "Block spacing around a source grid" corrects this.

Provenance: commit `57c3a8e0b` with no uncommitted changes; pinned vanilla `lab/typst-original/target/release/typst` against the product binary built from that commit, comparing the glyph positions of the SVG export.

Approved on 2026-12-12 (“Corrija a sobreposição do texto depois do grid”): vanilla-parity correction without a pipeline phase change.

## A source grid at the top of a cell (2026-12-12)

**Measurement.** At the top of a cell the sub-frame cursor holds the first baseline, and the cell moves its text items by one text top edge more than its other items (`01_core/src/compiler/layout/grid/cell_body.rs:470-496`). A block there starts at the cursor as its top and wraps its body in one `FrameItem::Group` (`01_core/src/compiler/layout/block.rs:640-662`), so the cell moves it as a whole. A grid or table emits its text and lines as loose items, so one of them landed 7.24pt (the top edge at 11pt) off, and the cell was measured short by that amount: `#table(table([x], [y]), [z])` put the inner text at 95.34pt instead of 88.10pt, and `#grid(grid([a], [b]), [c])` put `c` at 85.34pt, on the line of `b`, instead of 92.58pt. In vanilla the grid is a block frame (`lab/typst-original/crates/typst-layout/src/rules.rs:704-706`).

**Decided behavior.** When `admit_prepared_top` reports that the cursor is not a geometric top, `begin_source_block` still takes the cursor as the top of the grid and leaves the baseline pending, and `end_source_block` wraps every item the grid emitted into one `FrameItem::Group` at that top, as a block does, as wide as the right edge of those items (an auto column measures the same width as before), moving pending horizontal alignments with it. The grid then sits at the top of the cell with its text and lines together, and the cell is as tall as the grid.

Provenance: commit `7a1058c60` with no uncommitted changes; pinned vanilla `lab/typst-original/target/release/typst` against the debug product binary built from that commit, comparing the glyph positions of the SVG export and 100 ppi renders.

Approved on 2026-12-12 (“Corrija o grid no topo da célula”): vanilla-parity correction without a pipeline phase change.

## Block spacing around a source grid (2026-12-12)

**Measurement.** In vanilla the grid's block takes `above`, `below` and `spacing` from the block styles (`lab/typst-original/crates/typst-layout/src/rules.rs:704-706`), so `#set block(spacing: 30pt)` and `#show grid: set block(spacing: 30pt)` space a grid exactly as they space a `#block`. Crystalline admitted the grid and left it with the paragraph spacing (`01_core/src/compiler/layout/block.rs:1340-1346`, `01_core/src/compiler/layout/grid.rs:318-321`), while a `#block` in the same place already matched vanilla. With `#set block(spacing: 30pt)`, text, grid, text put the grid text at 27.84pt and the following text at 48.28pt instead of 44.64pt and 81.88pt; `#set block(above: 5pt, below: 40pt)` gave 27.84pt and 48.28pt instead of 19.64pt and 66.88pt; `#set block(spacing: 2em)` at 20pt gave 42.44pt and 79.60pt instead of 58.44pt and 111.60pt. `#show table: set block(spacing: 3pt)` reached neither a table nor a grid.

**Decided behavior.** `admit_prepared_top` admits the frame with the block's `above` (else `spacing`) declared in the style chain, resolved against the current text size, as an explicit margin; without one, the paragraph spacing as an automatic margin, as before. `end_source_block` leaves the block's `below` (else `spacing`) pending in the same way, explicit when declared. The collapse with the neighbouring margins is the one a `#block` uses. At the top of a cell no spacing applies, as before.

**Limits.** A fractional block spacing around a grid or table falls back to the paragraph spacing.

Provenance: commit `d0b5dc528` with no uncommitted changes; pinned vanilla `lab/typst-original/target/release/typst` against the debug product binary built from that commit, comparing word positions from `pdftotext -bbox`.

Approved on 2026-12-12 (“Corrija o block(spacing:) ignorado em volta do grid”): vanilla-parity correction without a pipeline phase change.

## A nested grid is as wide as its columns (2026-12-12)

**Measurement.** In vanilla a grid's frame is as wide as its columns and gutters. The `FrameItem::Group` that wraps a source grid at the top of a cell took the right edge of its items (section "A source grid at the top of a cell"), which leaves out the right inset of the last column. An `auto` column holding `grid(inset: 3pt, [a], [bbbb])` was 3pt narrower than in vanilla.

**Decided behavior.** `layout_grid` returns the right edge of its last column (the last column start plus its width), or nothing when it lays out no columns. `end_source_block` makes the group as wide as the larger of that edge and the right edge of the items. The measurement of an `auto` column is in `00_nucleo/prompts/core/compiler/layout/grid/tracks.md`, section "A nested grid in an auto column".

Provenance: commit `28cc9cbdb` with no uncommitted changes; pinned vanilla `lab/typst-original/target/release/typst` against the debug product binary built from that commit, comparing word positions from `pdftotext -bbox`.

Approved on 2026-12-12 (“Corrija a coluna auto com grade aninhada”): vanilla-parity correction without a pipeline phase change.

## Infinite grid size (2026-12-17)

**What must hold.** After the cells are placed, `layout_grid` asks `infinite_grid_diagnostic` (`00_nucleo/prompts/core/compiler/layout/grid/tracks.md`) and, if it answers, records the error, restores the grid state it changed and lays out nothing of the grid. Measurement and vanilla source in `00_nucleo/prompts/core/compiler/eval/call_dispatch/contextual_calls.md` (section “Layout size and infinite stacks and grids”, 2026-12-17).

Approved on 2026-12-17 (“O completo”): vanilla-parity correction of the size given to `layout()` and of the errors for stacks and grids of infinite size, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Relative track sizes (2026-12-18)

`layout_grid` resolves every column track with the grid's font size against the available width, and every row track against the region's full height (page height minus vertical margins), before any measurement, so the units below only see resolved tracks. A row past the given tracks uses the last given track (`TrackSizing::at`), not the track at `index % len`.

Measurement, vanilla source and the full decision are in `00_nucleo/prompts/core/compiler/stdlib/layout/grid.md` (section “Relative track sizes (2026-12-18)”).

Approved on 2026-12-18 (“Pacote 1: trilhas em/%”): vanilla-parity correction of relative grid and table track sizes and of the repetition of the last row track, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Explicit lines in the borders (2026-12-24)

**Decided behavior.** The grid builds the explicit lines by boundary before
emitting and tells `rules` whether to draw them.

Prepared on 2026-12-24 after the request relayed by the coordinating session (“Chame as conversar para continuarem”): vanilla-parity correction of grid and table lines, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

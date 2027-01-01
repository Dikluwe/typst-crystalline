# L0 — compiler/layout/grid/cell_emission
Hash do Código: f9f2ee31

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/flow-frame-width.toml sha256:0684f5fcab7844d2ac81dd302d9afc7c12595cf5651a9f4c7c91daea8166b3f7
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/place-flow-boundary.toml sha256:2e0595153eaf379004fd35fe6a3887a7d62532bec78700833e8b8569e672137e
- 00_nucleo/prompts/_nuclei/table/cell-realization.toml sha256:2b9e828f5e0d958f4328d98a35320ba2ea321997e541e6ab90520d2e8811e7bf
- 00_nucleo/prompts/_nuclei/table/declarative-alignment.toml sha256:011aad6ca3199e192d8eb8eecd55d718b4d7ce7097f7987f982cb7a5f12f9a10
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff

## Evidence before specification

Original behavior is at `01_core/src/compiler/layout/grid.rs:276-882`, HEAD `6fc546566`, clean tree,2026-10-01 01:04:22 UTC. This is extraction, not new parity/performance evidence. `tracks.rs:175`, `cell_body.rs:155` and `lab/results/construction/diagnostics/reuso-sem-transformacao-2026-10-05.md` precede private pool forwarding.

`lab/results/construction/diagnostics/table-cell-realizacao-d08b3-2026-10-07/{before,additional,order,aliases}.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, historical pin `9f2b6e8715237cb086899a42873660fe744622e8`, UTC/diffstat/status/sources/binaries/arguments/results. Oracle SHA-256 `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`; Tekt `7c0957f45fe40290aa809e3358c9a87979aa1e28058511ad0ee978feea6713a2`. Pinned `layout/grid/resolve.rs:204–278,1500–1530,1665–1703,1945–1988` resolves fields/conflicts/padding/breakability. Tekt `grid_placement.rs:91–112,262–270`, `realize/mod.rs:160–200`, `table.rs:127–152` expose explicit-first/Grid-only placement, bottom-up recipes and discarded wrappers. order measures no cell effects under replaced Table/no Heading effects under hidden cell; aliases measures LOCAL a, OUTER LOCAL a, NEW a. Language/effects, not copied mechanics/bytes/Rust equality. Unknown fields/hidden effects/wrong order refute correction; cache/pagination equivalence is not inferred.

Selected Clippy sites `cell_emission.rs:49,50` are preserved with source/owners/references/binary/UTC/HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`/uncommitted tree/status/diffstat and checked spans in `lab/results/construction/diagnostics/iteracao-parametros-ci-2026-10-13/before.json.gz`; mechanics/uses establish no new bilateral parity or performance gain.

`lab/results/construction/diagnostics/place-fluxo-2026-10-14/before/results.json.gz`records the same HEAD, uncommitted tree/diffstat/UTC/sources/binaries/argv and historical pin. All 24 root/Box pairs after 12 prefixes differ: Linebreak/Parbreak require y22.25pt, Shape y27pt, Block/Grid/VSpace20pt y35pt, Tekt 15pt. Rotate also overlaps independently. `line_commit.rs:721–733` prepares next baseline; `shape.rs:196–206` adds below/cap; `block.rs:465` separates boundary/margin; `place.rs:91–99` recognizes still-pending line only. Pinned flow/distribute.rs:703–715 uses physical flow offset for axis-unspecified Place. Weak margins/overlap/new page/rollback/subframe leakage can refute the causal-end hypothesis.

`block-auto-width-2026-10-14/before/results.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC/diffstat/status/sources/binaries/argv and historical pin 9f2b6e871. The initial extractor sought blue as #0000ff; blue-geometries-corrected.json reads actual #0074d9 from the same SVGs without rerun. For Shape, Empty, Place-only, Grid and Stack, Tekt backing width is 160 versus pin54,14,14,68,68 respectively. `block.rs:222,416,453` uses available width; `line_commit.rs:753` loses cursor on closure; `sub_frame.rs:354` saves terminal cursor only. Pinned `flow/block.rs:145–166,281–290,339–363` distinguishes Auto from expansion. Geometry is language; witness structure is internal mechanics. Place contaminating width, leaking scopes, lost literal advances or changed explicit-container dimensions refute the hypothesis.

`lab/results/construction/diagnostics/tiling-nativo-2026-10-14/before.json.gz` records HEAD, working tree, diffstat/UTC and sources/owners before migration. `layout_types.rs:510–511` still transports Paint/Stroke; `shape.rs:151–191` materializes only fill in groups; `tiling.rs:85` limits/clones the grid. `prepare_cell` already returns TilingFrame once per occurrence. Probes `tiling-preparacao-2026-10-14/{before,after}-renders/results.json.gz` establish that dense-open and stroke-open still diverge in all three targets. The contract was approved in manifest `d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d`; receipt: `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`. Preparation/object counts are transport mechanics; render, contours, text, geometry and diagnostics are observable language obligations.

The owner approved insertion-time resolved Table (historical D08B3-A) on 2026-10-07 (`comfirmo`), archived at `lab/history/construction/records/00_nucleo/materialization/table-cell-realizacao-d08b3-2026-10-07.md:3`, manifest `5fec42835e38e9a28ee2ea2714b30135f069f111c140bb5e918a0902a06cc82b`: five public fields, two public carriers, one public facade and logical preparation before Cell show. This supersedes its stale proposed-only gate only within the approved scope. Standalone Cell defaults/generation (historical D08B3-B) were separately ratified/materialized (`confirmo`), archived at `lab/history/construction/records/00_nucleo/materialization/table-cell-isolada-d08b3b-2026-10-07.md:3`, manifest `3375b0a09a4d39d02c2f0bafbcaf3016c6afde27acdf632331da7a98de31e1df`. A did not authorize B's added public field/type; B's separate confirmation did. Neither closes broader incomplete scope.

## Exclusive ownership and contract

Layer L1. Sole consumer: `01_core/src/compiler/layout/grid/cell_emission.rs`. Emit placed Grid/Table cells row by row with page breaks, inherited align/inset, subframes, overflow tails, fill/stroke order and border flush. Return emitted row starts for explicit visual rules. Preserve Layouter restoration, item order, path fixups, bounded-region support, public contract/phase/default/compatibility/L1 purity/static dispatch.

Forward consumable tracks pool to each cell_body without changing pagination/order. Define neither key nor eligibility here; `00_nucleo/prompts/core/compiler/layout/grid/measurement_cache.md` owns invariants.

Emit plan origin cells at plan row/column in appropriate order without duplicate merged slots. Physical header/footer repeat prepared visual rather than recipe; preserve pagination/tails/stroke/fill/ranges without new execution/context.

Fill grid_owner via mutable slot references, retaining explicit row/column bounds and origin skip: origin beyond bounds produces empty iteration, never invalid slice. Compute identical endpoints with identical arithmetic, not saturating addition. Each cell assigns Some(i) at same slots/order, including later-write precedence on overlap; no border/pagination/content change.

After each completed row/cursor advance, record row_start_y+row_h as committed-flow end, never import cell-body local boundary. Publish horizontal extent of positioned tracks during row emission, distinct from inner paint/stroke/cell ink.

Forward self to private border/flush helpers, preserving every emission time, declarative coalescing field and row/page geometry.

## Acceptance and incomplete scope

L1 suite/build/crystalline-lint pass, with no inferred speed gain. Equivalent internal ADR-0127 iteration preserves expectations, public contract/default/phase and does not warrant tests mirroring loops or new suppressions. Validate core conflicts/spans/fixups/markers/differential selection, every target/build/docs/Clippy/lineage with restricted reseal.

Require RED→GREEN, suites/build/lint/restricted preservation and D08A/B2, D05/D06/D07/query collections. Accept real language/effects/geometry, not byte equality or whitespace normalization to close render. General Table defaults/fields (table-root-equality), rich style functions/paint/strokes/insets, rich lines/gutters, multipage spans and PDF/UA are not certified. Preserve extra legacy D08B2 casts, syntax/flags and global nonlocatable policy.

Causal-end correction authorizes only necessary private state, superseding extraction-only no-state restrictions to that extent; LIFO save/restore is mandatory. L0 first/RED→GREEN/reseal without public field/flag/default/phase change; revalidate full HTML/context/PDF/SVG/build/doc/fmt/check/lineage/warning inventory. Certified line/shape/Block/Align/Grid/Raw/VSpace anchors do not close Block/inset/fragmentation or late inline Box/Transform and Heading/List/Stack/Equation/Columns producers. Invalid witness stays legacy fallback/pending, never parity credit; broad Place/tiling production scope remains separately gated.

This internal parity correction under ADR-0127 adds no public contract/default/phase. L0 precedes RED→GREEN/restricted resealing. Causal width is only part of the ongoing block-region/width/transport correction: Auto height/backing, late alignment, fractions, fragmentation, outset and PDF Parent retain their own criteria. Testing a carrier alone does not approve render. Preserve full bilateral controls/refuters, suite/build/doc/fmt/lineage/inventories.

Apply the pinned nucleus.Ratification supersedes older clauses awaiting approval or requiring declarative Paint/Stroke inside Shape only within the approved contract. Preserve all other existing behavior. L0 comes first, followed by RED→GREEN; explicitly migrate fixtures/consumers without a total From<Paint> conversion, PartialEq on carriers or a solid fallback merely to obtain a green build. Do not raise the old limit or move layout into L3. Validate fill/stroke transport, resources, clipping, affine Parent, native targets, Solid/Gradient controls, page semantics and the complete suite/build/doc/fmt/lineage. Prepared transport, native target integration and verification (historical T1c/T2/T3) are complete only together; a broken or partial intermediate state does not certify production. The remaining historical T4 scope and publication remain outside this package.


## Approved physical source routing

### Evidence before decision

Exact source/owner bytes, HEAD, dirty-tree state and UTC before these amendments are archived in `lab/results/set-page-header-implementation-2026-10-21/agents/index/grid-original-before.json.gz`. The finite direct-site classification is `lab/results/set-page-header-2026-10-21/agents/parity/descendant-site-classification.json`. Source anchors include `01_core/src/compiler/layout/grid.rs:212-325`, `01_core/src/compiler/layout/grid_placement.rs:232-399`, `01_core/src/compiler/layout/grid/row_groups.rs:22-64`, `01_core/src/compiler/layout/grid/tracks.rs:224,543-561`, `01_core/src/compiler/layout/grid/cell_body.rs:285-346`, and `01_core/src/compiler/layout/table.rs:83-126`. Placement visibly reorders inputs; Auto-height products may be consumed later; Align/Block/prefix constructors wrap particular real source children. These establish transport ownership, not a new geometry/parity claim. The exact public/phase package is ratified in `lab/results/set-page-header-implementation-2026-10-21/approval.json`; no further public contract is introduced here.

### Exclusive routing contract

Transport the already-proved optional source cursor for each placed result into the existing actual cell paint in the same row/index order. Generated holes have None. Retain all pagination, border, semantic, overflow and deferred transport; neither reconstruct nor deduplicate source facts from cell frame items.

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

Após emissão de corpos da linha, consultar alturas já resolvidas e predicado
do owner row_pagination com row_start_y+row_h e altura seguinte. Informar ao
owner borders se existe próxima linha na mesma página. Não antecipar layout
de corpos/efeitos nem alterar paginação, cursor, tracks, rotas ou tails.


## Approved declarative Table alignment transport — 2026-10-29

Measurement precedes decision in readiness-fixes-2026-10-28/table-align-before
and table-align-extra-before receipts; approval is table-column-alignment-approval.json,
review SHA256 1e73466f33e416cb14541575124b16244272079ac336e04159ac89ce1bdef66e.
The private GridEmissionInput may borrow TableAlignment. Before each actual raw
cell paint select the declaration at placed.col through the shared compiler
helper, install the existing cell_align only for that cell and restore afterward.
Prepared Complete cells retain their own result. Legacy wrappers pass no Table
declaration. Do not add Layouter/global state, public signatures, callbacks or
recipes; preserve source cursors, cache refusals, region, paint and pagination.
Together with the amended Grid/tracks owners require RED→GREEN and unchanged
final batch gates, including native financial PDF/SVG and original JPEG limits.
Reflection, alignment functions, Grid column arrays, rich paint/insets, multipage
spans and PDF/UA remain explicitly outside certification.

The borrowed aggregate becomes the sole production entry. A current source search
finds no remaining caller of the old private positional emit_grid_cells wrapper;
remove that unused wrapper rather than add dead-code suppression. Preserve the
aggregate body and every actual caller's values/routes. This is private Rust
maintenance, not another public contract.


## Issue 8777 — uniform border intersections (2026-10-31)

### Evidence before decision

`lab/results/construction/diagnostics/issue-8777-fix-2026-10-31/resume-baseline.json`
preserves exact HEAD, dirty status/diffstat, UTC and source/L0 bytes.
The official fixture and prior receipts are in
`lab/results/construction/diagnostics/typst-open-bugs-2026-10-30/`.
`borders.rs:194-238` paints extended horizontal/vertical segments separately;
`cell_emission.rs:163-214` emits them on the same physical page. Issue 8777
describes darker antialiased intersections even with equal strokes. Upstream
discussion suggests one path, without establishing an intended language
requirement for darkening. Overlapping operations are mechanics; declared cell
geometry, paint and continuous border coverage are language/render obligations.
Inference: a single coverage operation removes repeated edge alpha. Residual
darkening, corner gaps, changed footprint/alpha/text or page-crossing bands
refute it. This does not infer global vanilla intent or parity.

### Contract and acceptance

Ask borders for a uniform-lattice proof after occupancy is known. Only for eligible lattices, record physical row boundaries and replace the row-border route with page-local compound fill, after cell bodies/fills. Flush before the existing predicted row page break and at completion. Keep original pagination, source routes, cell effects, tracks, tails, vertical flush and flow state. Explicit hline/vline rules retain their owner/order; no cross-page band.

Internal correction, continuous flow ADR-0127; preserve all prior approvals.
Supersede old separate-segment/order/FrameStroke requirements only for the
eligible lattice: its positive solid paint is a single prepared fill after
cell fills on the same page. All ineligible cases retain their current route.
L0 and restricted reseal precede independent RED, then GREEN. Require build,
relevant tests, full crystalline-lint and reverse lineage. Validate original
fixture visually and PDF raster 72/600dpi plus SVG, compact versus verbose,
alpha/fills, None/zero, spans/gaps, distinct strokes and physical page breaks.
No broader rich-stroke, span-pagination or global parity claim follows.
Build/test artifacts must use the exclusive RAM target; insufficient RAM
blocks validation, never silently falls back to disk.

The new route requires resolved, nonbreakable TableCell occurrences throughout the lattice.
Raw internal Table/Grid carriers retain their existing emission; the native
Table language route already supplies resolved occurrences; the official case sets breakable: false. Breakable cells retain the existing route because cell-body fragmentation can change the physical page during a logical row. This protects the
approved raw/Grid policy rather than using it to infer Table preparation.
The regression constructs that prepared boundary and the original native
fixture validates the complete language route.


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

Resolve the existing declarative Length thickness against the restored table
font size, as the original final segment emitters now do. Require that physical
thickness to be positive and finite; preserve the concurrently approved Length
contract rather than reverting it to a scalar.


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

Consume prepared header ranges in physical emission. Treat a header group atomically against the region. Cache its actually emitted frames once and replay translated frames on later pages; do not rerun body layout, recipes or source admission for replay. Maintain active groups by explicit level, removing equal/higher on an original occurrence even when repeat=false; activate only after original completion. Page starts paint active lower groups once before the incoming original group/body. Flush vertical borders at group/cache/page boundaries; preserve page-local 8777 lattice painting for tables without groups. Detect region nonprogress or unexpected group fragmentation through the existing diagnostic channel, never loop or panic.

L0 and restricted reseal precede RED/code. Preserve prior ratifications, purity and
static dispatch. Validate original source order, adjacent/replaced/nonrepeating
groups, effects and no hidden admission, spans/conflicts/padding, finite region
progress, legacy controls, native PDF/SVG/HTML, proportional suites/build and full
forward/reverse lineage/lint. All compilation/tests use only the exclusive RAM
target /dev/shm/typst-crystalline-8954-target; no fallback to disk. Rich interactions
remain bounded; no global parity or PDF/UA claim. Additional public/phase changes
require a new gate; the approved fields are not inferred from diagnostics.


### Page-context refutation of fixed-frame replay

The pinned oracle probe header-context-oracle.json in the exclusive RAM target
observes header here().page() values 1,2,3 over the three physical pages. Closed
FrameItem text copied from the first paint cannot change this value. Therefore
fixed-frame caching is not a valid general replay mechanism and the earlier
cache-frames prescription above is superseded. Repeat the already Complete
prepared visual through the same cell-emission/source-cursor interfaces, with
logical fields/guards intact and the measurement owner's existing cache refusals.
Do not call preparation/recipes again or manufacture Location. A bounded internal
recursive emission of only the prepared header slice, with empty group metadata,
may reuse the same row/border engine. Rebase only physical row indices for that
request; retain canonical source cursors and Cell declaration positions.
Keep one logical metadata member on native replays. Per-page context was a
hypothesis requiring native verification, not an additional phase authorization.

### Native pagination refutation before correction

The fresh RAM probes/tekt-long/receipt.json and probes/vanilla-long/receipt.json
retain exact dirty state, UTC and binaries: Tekt orphaned B/C at the end of the
preceding page. Reserve the next row together with each starting header, while
checking the header's own capacity separately. Repeated lower levels plus that
reservation must fit or return a controlled diagnostic. No loop or hidden loss.

### Bounded contextual and auto-rowspan debt after native refutation

Fresh extra/{tekt,vanilla}/receipt.json records absent here().page() output
in Tekt's first header as well as repeats. A separate ordinary Table-cell probe
also produces empty text, whereas context outside Table prints 1. Thus replay
through existing interfaces alone does not establish contextual header support.
Do not claim this acceptance or add a context-evaluation phase/Location merely
to close it. Contexts remain a recorded Table limitation; page-local execution
needs its own measured contract. Similarly, auto-height rowspan text is missing
in both ordinary and header Table cells; fixed row heights render the header.
The placement ranges/spans do not close that separate measurement/emission debt.
Explicit row-gutter remains the prior controlled unsupported argument.

Replay track indexing: cell_body.rs reads row_tracks[placed.row % len] when
deciding overflow clipping. A physical rebase to zero must therefore also
project the original group's cyclic track declarations into its local slice;
passing the original unsliced declarations would change Fixed/Auto behavior.
No domain declaration coordinate changes and no new cache certificate.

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

## Issue 8935 — proven prepared-header paint replay

### Measurement before decision

lab/results/construction/diagnostics/issue-8935-2026-10-31/stage2-red.json.gz records an actual planned,
multipage fixed-row Table with a labeled Footnote. The header paints repeatedly;
the test fails on duplicate Root/PostChildren events for the same Arc plan and
packets. The original measurement-isolation tests are GREEN in stage1-green;
stage1-tekt records repeat:false and the original source now compiling, while
the compact genuinely repeated source still fails. stage2-before.json.gz retains
the exact pre-edit owners/consumers; receipts bind HEAD/UTC/dirty state/binary.

cell_emission.rs reuses original header cell cursors for recursive physical paint;
page_running_requests.rs:441–466 admits those same packet phases again. This is
a source-protocol defect under #8954's ratified one-logical-member prepared alias
contract, not a reason to copy vanilla's duplicate-label bug. The pinned native
footnote documentation permits several references to a labeled note; real source
duplicate declarations must still reject. Data/trace representation is mechanics;
reference resolution, membership, counter values and visible paint are language.

Classification: ADR-0127 continuous private correction inside the existing layout
source protocol. No public API/entity/trait/signature, allocation rule, phase/order,
mode/default, compatibility break or evaluation in layout. Do not add a second
Context solver, replace source authority, or infer identity from paint/equality.

### Exclusive obligation

Keep all original cell emission, physical replay, row/track/header replacement,
repeat:false, region progress and uniform compound border behavior. At the exact
existing header-recursion boundary, convert each present original cell route
through the source-protocol owner's private proven prepared-header replay
constructor. Keep absent generated/padding routes absent. On invalid authority
retain the error and stop this emission; do not fall back to an unplanned cell,
allocate Location or weaken completeness. Retain the same selected visual, body
layout, inset/style, Note queue and physical page behavior. Deferred descendants
carry the cursor's replay selection, so a later Note flush cannot readmit it.
No source plan/index mutation, public field, frame-copy approximation or global
duplicate suppression belongs here.

Require actual-header phase RED→GREEN, original/compact/repeat:false/reference
controls, logical note query/counter tests, #8954/#8777/raster and all prior source
corruption gates. Native render/geometry debts remain separate; this is not a
claim of general Footnote call/body placement or Table context parity. Preserve
unique RAM target/resources and restricted 1:1 lineage resealing.

### Issue 8935 — legacy allocation diagnostic test

Stage2-tekt.json.gz still records contextual instability in the compact repeated
source. The explicit-source protocol correction is under its phase regression;
ordinary unplanned layout has no cursor at all. mod.rs:1275–1299 allocates each
unlocated locatable with Locator.next, and the recursive header reuses prepared
visuals without retaining a legacy source allocation frontier. Add a focused
unplanned Complete-Table control: same one logical Footnote header, repeat:false
versus repeat:true, fixed small page and rows. Prove actual multipage/header paint
and compare sealed source-position cardinality. This is an internal diagnostic
for ghost allocations, supplementary to the real source reference/query/counter
gates, not an oracle for language parity by integer IDs. No productive correction
is authorized by this test amendment; measure the RED before deciding it.

### Issue 8935 — retain actual first-paint legacy allocation scope

Measurement before decision: legacy-red.json.gz and legacy-red-state.json.gz in
issue-8935-2026-10-31 preserve exact code/owner/UTC/HEAD/dirty stat. The same one
logical Note produces two sealed positions without repeat and four with repeat.
Stage2-green proves unique raw planned phases, but the ordinary compact source
still fails; the legacy path has no source cursor. mod.rs:1286 calls next() for
unplanned unlocated Footnote paints. Locator's current owning contract explicitly
authorizes checkpoint/from_seed to replay the SAME canonical body and keeps the
seed opaque. This supports preserving the first selected prepared header's actual
allocation scope, not generating IDs or changing identity/allocation policy.

Capture each original header group's actual start/end LocatorSeed with its
existing completed-group capture. On physical replay ONLY when no source routes
exist, temporarily resume that exact first-paint start through Locator::from_seed,
render the same prepared visual through the unchanged engine, then restore the
live outer seed. Require the replay end to equal the recorded original end;
mismatch/missing authority returns a controlled error, never guessed IDs or an
unplanned fallback. Do not infer seeds from tags/pages/hashes/packet intervals.
Preserve the live current_location and transported_root_location across physical
repaint in both planned and legacy paths. Physical alias position carriers and
Note paint remain actual; no new logical source member or semantic frontier is
created. Planned replay continues through its proven source cursor and needs no
legacy allocator reset. Keep all ordinary allocations, raw repeated declarations,
page-margin occurrences, source coverage and strict corruption checks unchanged.

ADR-0127 continuous internal alias-preservation correction under ratified #8954;
no public API/entity, product default/mode, compatibility or pipeline/phase change.
Require legacy module RED→GREEN plus real compact reference/query/counter controls
and later distinct-note counter2, all earlier stages and #8954/#8777. All build,
test and generated render artifacts use only
/dev/shm/typst-crystalline-8935-01a191de with the recorded resource limits.
Do not claim general Table context, call/body-page, Note width or rich-float parity.

## Grid and table package

A row gutter follows every row but the last, and a repeated header keeps the gutter after it. With gutters every cell strokes its own outline; no edge is shared.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Grid headers and footers package

A repeating footer is reserved in every region: when the next row would leave no room for it, the footer rows are emitted right after the last row of the region, as the language does, and the grid continues in the next region. The footer's final occurrence stays after the last row.

Approved on 2026-11-26 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-headers-package-2026-11-26.pt-BR.md`.

A header taller than the region is laid out once, may break across regions and does not repeat; headers that would leave no room for the next row are not repeated in that region. Neither case is an error, as in the language.

## Grid lines package

D. The row border emission learns whether the previous row is on the same page, so the boundary between two rows is drawn once, folded. With gutters, every cell draws each side with its own resolved side stroke.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch8` (ADR-0133): the internal-invariant failures of this unit are keyed Crystalline-only messages (`TableHeaderRangesInvalid`, `TableHeaderReplayNoScope`, `TableHeaderReplayFootprintChanged`, `TableHeaderGroupFragmented`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Relative track sizes (2026-12-18)

Repeated header and footer rows take their row track with `TrackSizing::at`, so a row past the given tracks repeats the last one.

Measurement, vanilla source and the full decision are in `00_nucleo/prompts/core/compiler/stdlib/layout/grid.md` (section “Relative track sizes (2026-12-18)”).

Approved on 2026-12-18 (“Pacote 1: trilhas em/%”): vanilla-parity correction of relative grid and table track sizes and of the repetition of the last row track, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Rows broken across pages (2026-12-23)

The row loop emits a cut row one fragment per page, using `row_pagination` for the lines of each region, and asks the existing header and footer replay to open the next one. It also tracks whether the current region holds a body row, to keep a header-only region from breaking.

The decision and measurement are in `00_nucleo/prompts/core/compiler/layout/grid/row_pagination.md` (section “Rows broken across pages (2026-12-23)”).

Approved on 2026-12-23 (“Sim, quebra de linha”): vanilla-parity correction of the pagination of grid and table rows, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Explicit lines in the borders (2026-12-24)

**Decided behavior.** The emission receives the explicit lines, gives a
repeated row group the lines of its rows, and keeps the border state of each
page until it is flushed.

Prepared on 2026-12-24 after the request relayed by the coordinating session (“Chame as conversar para continuarem”): vanilla-parity correction of grid and table lines, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## Gutters, page breaks and set strokes (2026-12-24)

The emission tells the borders when a row's lower neighbor is on the same
page, so that gutters and breaks are told apart. With gutters the borders are
emitted row by row, as without them.

Prepared on 2026-12-24 after the user's request (“Corrija”): vanilla-parity correction of grid lines and grid set strokes, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-24 (“Aprovo”).

## Right-to-left grids (2026-12-24)

**Measurement.** Vanilla lays a grid out in logical column order and mirrors the
horizontal position of cells, fills and lines when the text direction is right to
left (`typst-layout/src/grid/layouter.rs:515,782,885,1511`,
`rowspans.rs:131`). At `cd2c827483` the columns stayed left to right; only
`grid.vline` positions followed the direction.

**Decided behavior.** Track sizing, pagination and stroke sides stay logical.
Cell emission derives one mirror axis from the grid's own extent and hands it to
cell bodies, to the border state and to the uniform table border.

**After.** On base `cd2c827483` plus this change and the spanning-column rules of
the tracks owner (release binary SHA-256
`ad9f8f30de4435e7e71f633a66284c18c0fe8658c2e535472e58347f530db92f`, upstream
suite of 2026-12-24 18:03), matching sections rise by twelve over the same base,
one more is near, two differ by a larger amount and none changes to a worse
class.

Prepared on 2026-12-24 after the request (“Sim, grid RTL”): vanilla-parity correction of grid placement, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## Page break before a row that starts a span (2026-12-28)

A span is drawn from the row it starts in, so that row needs room for the whole height of the spanning cell, limited to the height of a region, and moves to the next region otherwise. Without this, growing the last covered row leaves the text of the span below the page. Vanilla splits a breakable span instead (`typst-layout/src/grid/rowspans.rs:94`), which the product does not do; under repeated headers the earlier behavior is kept.

## Trial layout of a row without a height limit (2026-12-28)

While a row is laid out on trial for cutting, the region height is unlimited, so blocks do not break pages; the height is restored before the fragments are built. A cell holding an unbreakable block keeps the row whole, like content aligned by the region height.

## Headers and rowspan blocks at the end of a region (2026-12-28)

**Measurement.** 2026-12-28, pinned vanilla (binary SHA-256 `e36333ee02be…`) and the release product of `a1746b4813`: 33 tables at 12 vertical offsets on a 140pt × 120pt page, and two-column tables of 10, 20 and 30 rows after 0 to 900 words of text on A4. Of the 396 small-page cases 301 are exact; of the 96 A4 cases 60 are exact, because a grid that fit a page but not the rest of the current one moved whole.

**Decided behavior.** A grid is no longer moved whole (see `tracks.md`). A header starts a new region when it does not fit together with the headers stacked right after it and the first body row, or, when that row can be cut, its first admissible lines, plus a repeated footer when nothing of the grid is in the region yet. A header replaced at once by one of the same or a lower level anchors nothing. When the stack with its row is taller than a page, each header keeps only the next row. Rows covered by a rowspan that starts in a row move together when they fit a page. Nothing starts a new region from the top of a page.

**Rules touched.**

| Rule | Vanilla | Edges | (1) What it is | (2a) Vanilla lets the user control | (2b) The product honors |
|---|---|---|---|---|---|
| H4: a header is not left alone at the end of a region | `typst-layout/src/grid/repeated.rs:276-300`, `typst-layout/src/grid/layouter.rs:1604-1618` | stacked and replaced levels, `repeat: false`, split, fixed, rowspan and unbreakable first rows, gutter, stack taller than the page | arbitrary choice: one row or one line is enough | no | no control, same choice |
| Short-lived headers have no prevention | `typst-library/src/layout/grid/resolve.rs:1847`, `typst-layout/src/grid/repeated.rs:83` | consecutive headers of one level | rule | yes, by header levels | yes |
| H7: a repeated footer does not stay alone with the header | `typst-layout/src/grid/layouter.rs:1631-1650` | footer with and without header, gutter | arbitrary choice | no | no control, same choice |
| Rows of an unbreakable rowspan move together | `typst-layout/src/grid/rowspans.rs:237-300` | fixed rows covered by a rowspan | rule | yes, `breakable` | partly: automatic rows of a span also move together, where vanilla may split them |

H4 and H7 were candidates for a parameter in the pilot; no parameter is created.

**Limits.** A rowspan is still not split across regions. A header stack taller than the page, multiple page columns, nested and breakable figures keep their differences from vanilla. In two of the A4 cases the text after the table breaks one line differently.

Prepared on 2026-12-28 as the next grid package requested through the coordinating session: vanilla-parity correction without a protected contract or pipeline phase change.

## Which rows of a rowspan move together (2026-12-29)

Rows covered by a rowspan move together only when none of them is automatic, or when a cell spanning from that row is `breakable: false`, which is the vanilla rule (`typst-layout/src/grid/rowspans.rs:237-300`). Automatic rows of a span may separate again; this replaces the statement of 2026-12-28.

## Rows holding footnotes, numbered pages and unbreakable cells (2026-12-31)

**Measurement.** 2026-12-31, pinned vanilla (binary SHA-256 `e36333ee02be…`) and the release product of `4df579828c`: 22 tables with footnotes at 8 vertical offsets on a 200pt × 140pt page. Of 176 cases 18 are exact and 3429 words present in vanilla are missing from the pages. A row with a footnote was kept whole, so the excess left the page; so was any row of a document with page numbering (planned cells were not laid out on trial) and of a cell with a formula; a tall `breakable: false` cell started in the middle of a page.

**Decided behavior.** A row holding a footnote is tried when it is too tall or when the row and its notes do not fit what is left. The notes of the trial are held, and each is queued again with the fragment that holds its line, so it is set on that page. Planned cells are tried through the planned path. A row with an unbreakable cell that does not fit the rest of the page starts on the next one, even when it is taller than a page. So does a row that is to be cut but whose first piece does not fit what is left: an equation or a box is never dropped for lack of room; taller than a page, it is placed at the top of one and overflows.

**Rules touched.**

| Rule | Vanilla | Edges | (1) What it is | (2a) Vanilla lets the user control | (2b) The product honors |
|---|---|---|---|---|---|
| A footnote goes with the region of its marker and takes its space there | `typst-layout/src/flow/compose.rs` footnote handling | marker at start, middle and end, several notes, two cells, long note, formula, list, block, header, footer, nested grid, numbered pages, counter | rule | through `footnote.entry` | yes |
| A cell breaks across regions, footnotes or not | `typst-layout/src/grid/layouter.rs` auto rows | numbered pages, formulas | rule | yes, `breakable` | yes |
| An unbreakable cell row moves to the next region | `typst-layout/src/grid/rowspans.rs:237-300` | taller than a page, with and without notes | rule | yes, `breakable: false` | yes |

**Limits.** When a note does not fit, vanilla may keep its line and move only the note; the product may move a line or a note differently. A cell with an image, a link or a shape among its lines is still kept whole. Rowspan rows are not split.

Prepared on 2026-12-31 as the next grid package requested through the coordinating session: vanilla-parity correction without a protected contract or pipeline phase change.

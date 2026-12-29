# L0 — compiler/layout/grid/tracks
Hash do Código: 1a5d385c



Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/table/cell-realization.toml sha256:2b9e828f5e0d958f4328d98a35320ba2ea321997e541e6ab90520d2e8811e7bf
- 00_nucleo/prompts/_nuclei/table/declarative-alignment.toml sha256:011aad6ca3199e192d8eb8eecd55d718b4d7ce7097f7987f982cb7a5f12f9a10


## Evidence before specification

Original behavior is at `01_core/src/compiler/layout/grid.rs:212-451`, HEAD `51a027f99`, clean tree,2026-10-01 00:44:23 UTC. This establishes extraction, not new bilateral parity/performance. Historical full measurements and qualifications remain archived in `lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/compiler/layout/grid/tracks.md`.

`tracks.rs:175`, `cell_body.rs:155` and `lab/results/construction/diagnostics/reuso-sem-transformacao-2026-10-05.md` precede measured-product reuse: Auto-height measurement discards a product emission rebuilds. `lab/results/construction/diagnostics/block-tabela-fluxo-2026-10-06/before.json` and espaco-terminal-2026-10-06/verification.json.gz preserve state/source/L0/binaries and six tables whose inline sequences break despite one vanilla line at historical pin 9f2b6e871. `measurement.rs:104-113` uses max-width/summed-height for inline sequence, `block.rs:315` excludes Literal separators from width, `tracks.rs:108-113` uses left margin even for a single RTL Auto column. Pinned grid/layouter.rs:967-1100 measures full frame; page_geometry.rs:143-154 separates Literal-auto extent from ink. Wrong remaining wraps/anchors or weak-space/fixed-column/style/line/paragraph regressions refute the hypothesis. `lab/results/construction/diagnostics/bordas-cantos-2026-10-06.md` exploratory Align controls expose Left-RTL one-column origin; `tracks.rs:104-116` limits offset to one column and uses page margin in a subregion.

`lab/results/construction/diagnostics/table-cell-realizacao-d08b3-2026-10-07/{before,additional,order,aliases}.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, historical pin `9f2b6e8715237cb086899a42873660fe744622e8`, UTC/diffstat/status/sources/binaries/arguments/results. Oracle SHA-256 `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`; Tekt `7c0957f45fe40290aa809e3358c9a87979aa1e28058511ad0ee978feea6713a2`. Pinned `layout/grid/resolve.rs:204–278,1500–1530,1665–1703,1945–1988` resolves fields/conflicts/padding/breakability. Tekt `grid_placement.rs:91–112,262–270`, `realize/mod.rs:160–200`, `table.rs:127–152` expose explicit-first/Grid-only placement, bottom-up recipes and discarded wrappers. order measures no cell effects under replaced Table/no Heading effects under hidden cell; aliases measures LOCAL a, OUTER LOCAL a, NEW a. Language/effects, not copied mechanics/bytes/Rust equality. Unknown fields/hidden effects/wrong order refute correction; cache/pagination equivalence is not inferred.

`lab/results/construction/diagnostics/table-cell-realizacao-d08b3-2026-10-07/{after-second,refuters-second,after-fourth,refuters-fourth}.json.gz`, nested-reuse-red.log and effect-order-red.json preserve full pin/binary/HEAD/state/source/UTC/argv/results. show-bare puts CELL/a on separate lines; measurement lacks TableCell at`:374`, and`:21–31` does not certify ShowRecipe in inline Sequence. aliases/show-cell-no-default-escape refute incomplete projection. geometry-fifth.json/local-bool-red.log (binary 59da863f with source/state/argv/glyph/tests) expose SECOND/d and LOCAL/a breaks: `break_selection.rs:24` strict absolute-coordinate comparison can diverge by last bit after transport. `sub_frame.rs:326` zeros terminal width for Table. width-refuter.json (binaryed82be14/tested-seventh/source/argv/UTC) puts OUTER LOCAL/a on Auto lines but one line at explicit 79.167pt; outer-alias-visual.json shows OUTER/space/LOCAL/space/a. Isolated measurement at `measurement.rs:75–92` has no proved equivalence for this transported composite flow.

`lab/results/construction/diagnostics/table-origens-d08b3c2-2026-10-07/baseline.json.gz` records HEAD/working tree/UTC/sources/argv/binaries against historical pin `9f2b6e8715237cb086899a42873660fe744622e8`. Existing ShowRecipe/Located/Realized branches contain the corresponding transparent operation; Source must not leak as observable content. Human approval `confirmo` was received 2026-10-07; contract: `lab/history/construction/records/00_nucleo/materialization/table-origens-d08b3c2-2026-10-07/contract.md`.

additional-debug3 puts FUNC/styled on separate lines: Source is not evidence a composite product is atomic. `lab/results/construction/diagnostics/performance-c2-2026-10-07/table-local-regression.json` and three samples/r*-table-local/samples.json preserve source/argv/UTC/state/releaseac889581 hash and historical vanilla pin: size grows 10%, second column x60.880→38.999 overlaps. `lab/results/construction/diagnostics/table-local-c2r1-2026-10-07/red.log` has failed 10pt/Auto separation with explicit 11pt passing. Pinned typst-eval/src/code.rs:32–43 applies local set declarations only; Tekt expression_dispatch.rs:132 collapses root defaults, style_chain.rs:304–315 roots size11/bold false/italic false, tracks.rs:328 misses standalone Complete Cell. Joint style/projection hypothesis is refuted by remaining source/size/position divergence after local-style isolation/full-visual measurement, without requiring upstream graph/mechanics.

Type-complexity C013 at `tracks.rs:225`: `lab/results/construction/diagnostics/type-complexity-2026-10-15/before.json.gz` preserves HEAD/uncommitted tree/UTC/diffstat/source/owners/hashes; red-clippy.log fails before editing. Positional tuples/repeated FontKey alias/static contracts were distinguished. This is representation maintenance, not AI benefit/functional bug/new parity.

The owner approved insertion-time resolved Table (historical D08B3-A) on 2026-10-07 (`comfirmo`), archived at `lab/history/construction/records/00_nucleo/materialization/table-cell-realizacao-d08b3-2026-10-07.md:3`, manifest `5fec42835e38e9a28ee2ea2714b30135f069f111c140bb5e918a0902a06cc82b`: five public fields, two public carriers, one public facade and logical preparation before Cell show. This supersedes its stale proposed-only gate only within the approved scope. Standalone Cell defaults/generation (historical D08B3-B) were separately ratified/materialized (`confirmo`), archived at `lab/history/construction/records/00_nucleo/materialization/table-cell-isolada-d08b3b-2026-10-07.md:3`, manifest `3375b0a09a4d39d02c2f0bafbcaf3016c6afde27acdf632331da7a98de31e1df`. A did not authorize B's added public field/type; B's separate confirmation did. Neither closes broader incomplete scope.

## Exclusive ownership and current contract

Layer L1. Sole productive consumer: `01_core/src/compiler/layout/grid/tracks.rs`. Own column/row track resolution, keeping Fixed/Auto/Fraction order, constrained cell measurements/insets, page break before fractional-row allocation, auto-height finite fallback and current cursor/style effects. Return widths/starts/heights without changing placement/emission, public contract/phase/default/compatibility/L1 purity.

Return private measurement_cache pool and transfer complete discarded Auto-height product into it after using height; `00_nucleo/prompts/core/compiler/layout/grid/measurement_cache.md` exclusively decides eligibility. Fixed/Fraction/geometric formulas remain. No extra cache policy here.

In finite single-column regions without horizontal override, anchor at lexical chain's End RTL using available width minus resolved-width sum, without changing widths/logical order. Explicit Left/Right/Center/Start/End resolves against outer direction for total column width in any column count, using finite region and current line_start_x. Without override keep single-column refinement and legacy multicolumn policy; mirroring/multicolumn spans need separate measurement. `00_nucleo/prompts/core/compiler/layout/placement.md` owns lexical override install/restore; no duplicated translation in cell emitter. Origins/insets/rules/borders consume existing col_starts. Auto delegates constrained measurement capable of inline Sequence; Fixed/Fraction/cache/pagination/phase stay.

For prepared input measure Complete visual at plan's correct column/row/colspan/rowspan, never chunk raw source cells as a grid or measure replaced raw body. Preserve track types/metrics/styles/formulas/insets/cache and legacy Grid order; no recipe resolution. Prepared visual uses surviving-default render properties through `00_nucleo/prompts/core/compiler/layout/grid/cell_body.md`; total replacement has zero inset, and known lexical Cell is not mutated.

measurement_visual projects every prepared TableCell with known stage, positioned or standalone, through e.visual(); preserve Styled/Source around text. Raw unstaged Cell retains fallback. For measurement recursively remove only Cell snapshots and ShowRecipe wrappers, keeping Styled and complete nested Table boundary. Never traverse/extract nested cells/coordinates; complete nested Table remains atomic and uses already-realized physical subframe without Func. Source/body/zero-metadata traversal in composed_visual discovers actual composite material, not fake atomicity.

A prepared visual with more than one inline material item is measured through a subframe in the causal Layouter instance, with full body, actual bounds and existing restoration. Metadata/Empty do not make it composite. Simple Text keeps static measurement/proven cache; nested Table and physical Bool Raw require physical fallback rather than zero static branch. When terminal subframe width is zero after Table, use real FrameItem bounds through metrics::line_content_right without losing bodies. Never infer width from getter text or abandon subframe-count controls.

Only positive finite Auto widths for prepared plans receive representation-error bound EPSILON × (available width + origin + natural width). This compensates binary transport rounding, not an editorial margin; preserve exact text and legacy Grid. Same projection serves Auto width and rows; external-plan inset/align, paint, placement and cache remain unchanged. No second recipe/callback, hidden-source emission or phase/public/flag change.

Private RowCell names cell_index, borrowed content, column, colspan, rowspan. Keep Vec<Vec<RowCell>> with Clone/Copy of same values/references; construct/destructure by name. Preserve partition/order/spans/bounds/heights/measured-product capture; never clone Content or alter cache/placement.

## Acceptance and limits

L1 suite/build/crystalline-lint pass; extraction proves no performance gain. Internal parity/maintenance uses continuous-flow ADR-0127 with no new public API/trait/entity/flag/default/phase. L0 before RED→GREEN/restricted resealing, build/suites/lint and physical/timing recolection. No intent inference or assumed cache/complex-cell parity.

Require RED→GREEN, suites/build/lint/restricted preservation and D08A/B2, D05/D06/D07/query collections. Accept real language/effects/geometry, not byte equality or whitespace normalization to close render. General Table defaults/fields (table-root-equality), rich style functions/paint/strokes/insets, rich lines/gutters, multipage spans and PDF/UA are not certified. Preserve extra legacy D08B2 casts, syntax/flags and global nonlocatable policy.

Projection/rounding/composite refinements require bilateral geometry/glyph/line/effect-once controls, cache preservation and all original refusals. No whitespace normalization; remeasure after every refuter before certification. Local-style correction covers separated nonoverlapping columns,10/11pt text, local aliases, physical PDF measurements and C/C2 corpus, without mutating realized-plan geometry.

Preserve exclusive ownership/static dispatch without I/O or a new signature/trait/flag or eval↔layout phase. Source-origin tests/C2/C/macro collections/builds/lineage are required before certification.

Type-complexity correction preserves resolved public signatures/default/phase. An alias is allowed only with proved identical expansion; public/new-incompatible types need another gate. Nominal type_complexity exceptions apply only specifically justified items in their package, not module/impl/crate/global threshold or other required corrections. Use unchanged functional expected outputs; selected lint RED→GREEN includes unfulfilled_lint_expectations as error. Revalidate build/Clippy all-targets/full workspace suite/fmt/Rustdoc/lineage/restricted reseal without tests mirroring field names/aliases. One-column and explicit-override refinements do not certify legacy multicolumn mirroring/spans, broader rich cells or global parity.


## V16-033 nominal boundary preservation

### Measurement before decision

Source audit at HEAD `a9f03073809fa15ff11d86c532f2c803ee892e47`, UTC `2026-10-19T16:03:25.152301+00:00`;
exact working-tree diffstat and source/L0 SHA-256 are retained in
`lab/results/v16-corrections-2026-10-19/batch-d/agents/grid/phase1-before.json`.
Evidence: 01_core/src/compiler/layout/grid/tracks.rs:77-97; 01_core/src/compiler/layout/grid/cell_body.rs:18-45. The owning decision is `Layouter::resolve_grid_columns`.
Observed: Non-cell inset None selects grid inset; a prepared TableCell with no surviving default uses zero inset rather than inherited grid inset.
This is source-level evidence of existing behavior, not a new current-pin
vanilla comparison or an inference about upstream intent.

### Decision and refutation

The complement has no outer cell-specific inset. Nested content still participates in measurement. The physical plan controls placement; do not invent metadata from the visual body or reexecute recipes.
Maintain an explicit exhaustive nominal partition at this decision, including
guard-false residuals in their owning variant. Future variants must require
a fresh classification at this site. No wildcard relocation, syntax bypass,
suppression, new conversion, or public signature/default/phase change.
This is continuous-flow internal maintenance under ADR-0127.
Rendering, text, effects, placement and diagnostics are language obligations;
compiler exhaustiveness is an internal maintenance proof under ADR-0107.
Preservation controls must pass before and after the edit; structural RED→GREEN
requires an attributable E0004 at this match after adding a sentinel only in a
disposable copy of `Content`. Another match's error is insufficient.
Any changed accepted/rejected case, lost content, repeated effect, fallback
geometry or diagnostic refutes preservation. Broader parity limitations in
this owner remain open.


The current nominal complement (no outer cell-specific fields) is: `Source`, `ShowRecipe`, `Realized`, `Located`, `Empty`, `Text`, `Space`, `SpaceFromNewline`, `Parbreak`, `Sequence`, `HtmlElem`, `HtmlFrame`, `Par`, `Heading`, `Title`, `Strong`, `Emph`, `Raw`, `ListItem`, `EnumItem`, `Link`, `Equation`, `MathSequence`, `MathIdent`, `MathText`, `MathFrac`, `MathAttach`, `MathPrimes`, `MathRoot`, `MathStretch`, `MathDelimited`, `MathLr`, `MathMid`, `MathOverbrace`, `MathUnderbrace`, `MathUnderbracket`, `MathUnderparen`, `MathUndershell`, `MathOverbracket`, `MathOverparen`, `MathOvershell`, `MathAlignPoint`, `Linebreak`, `MathMatrix`, `MathCases`, `MathAccent`, `MathCancel`, `MathUnderline`, `MathOverline`, `MathVec`, `MathClassOverride`, `MathLimitsOverride`, `MathUnderover`, `MathOp`, `MathStyled`, `Label`, `Ref`, `CounterDisplay`, `CounterUpdate`, `Outline`, `OutlineEntry`, `Figure`, `FigureCaption`, `Image`, `Shape`, `Curve`, `Transform`, `Grid`, `GridHeader`, `GridFooter`, `SetPage`, `PageRun`, `Align`, `Place`, `Flush`, `Styled`, `Divider`, `Terms`, `TermItem`, `Quote`, `Document`, `Asset`, `SmartQuote`, `PdfAttach`, `PdfArtifact`, `Underline`, `Strike`, `Overline`, `SmallCaps`, `Pad`, `Hide`, `HSpace`, `VSpace`, `Pagebreak`, `Colbreak`, `Stack`, `Boxed`, `Block`, `Bibliography`, `Cite`, `Footnote`, `FootnoteEntry`, `TableHeader`, `TableFooter`, `GridHLine`, `GridVLine`, `TableHLine`, `TableVLine`, `Table`, `Repeat`, `Columns`, `Metadata`, `State`, `StateUpdate`, `StateDisplay`, `CounterDisplayCallback`, `ContextBlock`, `Dynamic`.

## V16-034 nominal boundary preservation

### Measurement before decision

Source audit at HEAD `a9f03073809fa15ff11d86c532f2c803ee892e47`, UTC `2026-10-19T16:03:25.152301+00:00`;
exact working-tree diffstat and source/L0 SHA-256 are retained in
`lab/results/v16-corrections-2026-10-19/batch-d/agents/grid/phase1-before.json`.
Evidence: 01_core/src/compiler/layout/grid/tracks.rs:288-308; 01_core/src/compiler/layout/grid/cell_body.rs:18-45. The owning decision is `Layouter::resolve_grid_rows`.
Observed: Non-cell inset None selects grid inset; a prepared TableCell with no surviving default uses zero inset rather than inherited grid inset.
This is source-level evidence of existing behavior, not a new current-pin
vanilla comparison or an inference about upstream intent.

### Decision and refutation

The complement has no outer cell-specific inset. Nested content still participates in measurement. The physical plan controls placement; do not invent metadata from the visual body or reexecute recipes.
Maintain an explicit exhaustive nominal partition at this decision, including
guard-false residuals in their owning variant. Future variants must require
a fresh classification at this site. No wildcard relocation, syntax bypass,
suppression, new conversion, or public signature/default/phase change.
This is continuous-flow internal maintenance under ADR-0127.
Rendering, text, effects, placement and diagnostics are language obligations;
compiler exhaustiveness is an internal maintenance proof under ADR-0107.
Preservation controls must pass before and after the edit; structural RED→GREEN
requires an attributable E0004 at this match after adding a sentinel only in a
disposable copy of `Content`. Another match's error is insufficient.
Any changed accepted/rejected case, lost content, repeated effect, fallback
geometry or diagnostic refutes preservation. Broader parity limitations in
this owner remain open.


The current nominal complement (no outer cell-specific fields) is: `Source`, `ShowRecipe`, `Realized`, `Located`, `Empty`, `Text`, `Space`, `SpaceFromNewline`, `Parbreak`, `Sequence`, `HtmlElem`, `HtmlFrame`, `Par`, `Heading`, `Title`, `Strong`, `Emph`, `Raw`, `ListItem`, `EnumItem`, `Link`, `Equation`, `MathSequence`, `MathIdent`, `MathText`, `MathFrac`, `MathAttach`, `MathPrimes`, `MathRoot`, `MathStretch`, `MathDelimited`, `MathLr`, `MathMid`, `MathOverbrace`, `MathUnderbrace`, `MathUnderbracket`, `MathUnderparen`, `MathUndershell`, `MathOverbracket`, `MathOverparen`, `MathOvershell`, `MathAlignPoint`, `Linebreak`, `MathMatrix`, `MathCases`, `MathAccent`, `MathCancel`, `MathUnderline`, `MathOverline`, `MathVec`, `MathClassOverride`, `MathLimitsOverride`, `MathUnderover`, `MathOp`, `MathStyled`, `Label`, `Ref`, `CounterDisplay`, `CounterUpdate`, `Outline`, `OutlineEntry`, `Figure`, `FigureCaption`, `Image`, `Shape`, `Curve`, `Transform`, `Grid`, `GridHeader`, `GridFooter`, `SetPage`, `PageRun`, `Align`, `Place`, `Flush`, `Styled`, `Divider`, `Terms`, `TermItem`, `Quote`, `Document`, `Asset`, `SmartQuote`, `PdfAttach`, `PdfArtifact`, `Underline`, `Strike`, `Overline`, `SmallCaps`, `Pad`, `Hide`, `HSpace`, `VSpace`, `Pagebreak`, `Colbreak`, `Stack`, `Boxed`, `Block`, `Bibliography`, `Cite`, `Footnote`, `FootnoteEntry`, `TableHeader`, `TableFooter`, `GridHLine`, `GridVLine`, `TableHLine`, `TableVLine`, `Table`, `Repeat`, `Columns`, `Metadata`, `State`, `StateUpdate`, `StateDisplay`, `CounterDisplayCallback`, `ContextBlock`, `Dynamic`.

## V16-035 nominal boundary preservation

### Measurement before decision

Source audit at HEAD `a9f03073809fa15ff11d86c532f2c803ee892e47`, UTC `2026-10-19T16:03:25.152301+00:00`;
exact working-tree diffstat and source/L0 SHA-256 are retained in
`lab/results/v16-corrections-2026-10-19/batch-d/agents/grid/phase1-before.json`.
Evidence: 01_core/src/compiler/layout/grid/tracks.rs:461-491; 01_core/src/entities/content/traversal.rs:678-695. The owning decision is `measurement_visual`.
Observed: None means no replacement now: map_content_pre continues the ordinary recursive walk; it does not drop the node. Table returns itself atomically; staged TableCell projects visual, ShowRecipe projects body.
This is source-level evidence of existing behavior, not a new current-pin
vanilla comparison or an inference about upstream intent.

### Decision and refutation

Other variants must keep their existing reconstruction/traversal, especially Styled/Source and unstaged cells. Table is a deliberate recursion barrier so nested cells/coords are not extracted. A nominal no-replacement class preserves traversal, not zero measurement.
Maintain an explicit exhaustive nominal partition at this decision, including
guard-false residuals in their owning variant. Future variants must require
a fresh classification at this site. No wildcard relocation, syntax bypass,
suppression, new conversion, or public signature/default/phase change.
This is continuous-flow internal maintenance under ADR-0127.
Rendering, text, effects, placement and diagnostics are language obligations;
compiler exhaustiveness is an internal maintenance proof under ADR-0107.
Preservation controls must pass before and after the edit; structural RED→GREEN
requires an attributable E0004 at this match after adding a sentinel only in a
disposable copy of `Content`. Another match's error is insufficient.
Any changed accepted/rejected case, lost content, repeated effect, fallback
geometry or diagnostic refutes preservation. Broader parity limitations in
this owner remain open.

The current nominal complement (no replacement, continue traversal) is: `Source`, `Realized`, `Located`, `Empty`, `Text`, `Space`, `SpaceFromNewline`, `Parbreak`, `Sequence`, `HtmlElem`, `HtmlFrame`, `Par`, `Heading`, `Title`, `Strong`, `Emph`, `Raw`, `ListItem`, `EnumItem`, `Link`, `Equation`, `MathSequence`, `MathIdent`, `MathText`, `MathFrac`, `MathAttach`, `MathPrimes`, `MathRoot`, `MathStretch`, `MathDelimited`, `MathLr`, `MathMid`, `MathOverbrace`, `MathUnderbrace`, `MathUnderbracket`, `MathUnderparen`, `MathUndershell`, `MathOverbracket`, `MathOverparen`, `MathOvershell`, `MathAlignPoint`, `Linebreak`, `MathMatrix`, `MathCases`, `MathAccent`, `MathCancel`, `MathUnderline`, `MathOverline`, `MathVec`, `MathClassOverride`, `MathLimitsOverride`, `MathUnderover`, `MathOp`, `MathStyled`, `Label`, `Ref`, `CounterDisplay`, `CounterUpdate`, `Outline`, `OutlineEntry`, `Figure`, `FigureCaption`, `Image`, `Shape`, `Curve`, `Transform`, `Grid`, `GridHeader`, `GridFooter`, `GridCell`, `SetPage`, `PageRun`, `Align`, `Place`, `Flush`, `Styled`, `Divider`, `Terms`, `TermItem`, `Quote`, `Document`, `Asset`, `SmartQuote`, `PdfAttach`, `PdfArtifact`, `Underline`, `Strike`, `Overline`, `SmallCaps`, `Pad`, `Hide`, `HSpace`, `VSpace`, `Pagebreak`, `Colbreak`, `Stack`, `Boxed`, `Block`, `Bibliography`, `Cite`, `Footnote`, `FootnoteEntry`, `TableHeader`, `TableFooter`, `GridHLine`, `GridVLine`, `TableHLine`, `TableVLine`, `Repeat`, `Columns`, `Metadata`, `State`, `StateUpdate`, `StateDisplay`, `CounterDisplayCallback`, `ContextBlock`, `Dynamic`.
An unstaged `TableCell` continues traversal; keep this residual inside its own arm.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.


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

Keep declared Table selection and per-cell axes consistent in measurement with emission using actual Table placement, without reexecuting recipes, repeating placement for Complete plans, or changing Grid legacy behavior. Preserve dimensions, region/environment restoration and existing cache controls.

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

Migrate only the approved literal additions: raw Table items=None, legacy plans header_groups empty, Header level 1 unless cloning an existing header (preserve its level). Preserve every old semantic assertion and all other data; no new APIs/default/phase. Representation-only test assertions that freeze the superseded duplicate-header rejection must be replaced by positive source-order/range safety acceptance, without weakening unrelated controls.

L0 and restricted reseal precede RED/code. Preserve prior ratifications, purity and
static dispatch. Validate original source order, adjacent/replaced/nonrepeating
groups, effects and no hidden admission, spans/conflicts/padding, finite region
progress, legacy controls, native PDF/SVG/HTML, proportional suites/build and full
forward/reverse lineage/lint. All compilation/tests use only the exclusive RAM
target /dev/shm/typst-crystalline-8954-target; no fallback to disk. Rich interactions
remain bounded; no global parity or PDF/UA claim. Additional public/phase changes
require a new gate; the approved fields are not inferred from diagnostics.

## Issue 8935 — measurement isolation (2026-10-31)

### Measurement before decision

`lab/results/construction/diagnostics/issue-8935-2026-10-31/` retains
baseline-{tekt,vanilla}.json.gz and stage1-before.json.gz with exact source/L0,
HEAD, UTC, dirty stat/status and binary identities. On HEAD3c6b0ce7 the official
case and repeat:false controls fail contextual stability; ordinary footnote
outside Table succeeds. Without a reference, the original non-repeated first
header already emits extra copies of its note body. These are observed language
errors/text, not upstream intent or an obligation to copy its duplicate-label
defect. Pinned footnote.rs:42–48 documents multiple references to one labeled
note; #8954's ratified Table contract retains one logical selected member.

Source tracks.rs:234 and573 measures through layout_sub_frame on the live
Layouter; footnote.rs:203–219 enqueues body/plan/frame. Ordinary subframe restores
reservation but retains queues/positions. The hypothesis is speculative Note
effects leaking into actual emission; a note-free finish after track measurement
and one NOTE after actual Table rendering are independent language refuters.

Classification: ADR-0127 continuous internal correction within existing
measurement/layout and source-owned transactions. No public entity/trait/API,
product mode/default, phase/order, compatibility or source re-evaluation change.
Only the named consumer is authorized by this amendment.

### Exclusive obligation

For physical Auto-column and Auto-row subframe probes whose selected static
subtree contains Footnote, discard the complete speculative causal transaction
through the existing checkpoint owner. Detect presence with the existing borrowed
selected-content visitor; hidden originals remain hidden. Preserve all geometry
products and existing last-subframe result slots for column bounds/cache capture.
Keep pure-text/static measurement and cache eligibility/consumption unchanged;
no new semantic admission, queue, Location or note paint may escape a discarded
measurement. Actual cell emission retains its normal note behavior. A private
helper in this owner may bracket those probes, using the same causal Layouter,
not a fresh engine or copied semantic reconstruction. Do not wrap accepted emission.

L0 and restricted reseal precede behavioral module RED, implementation and GREEN.
Revalidate native original/height/repeat/reference controls and visible note
counts, source coverage, #8954/#8777, prior footnote/cache/checkpoint suites, full
build/tests/lint/forward/reverse seals. Compilation/tests use only the unique
/dev/shm/typst-crystalline-8935-01a191de target, one job,12GiB ceiling,debug0,
incremental0,swap0. All unrelated preexisting/concurrent work stays unchanged;
no commit/push/new branch. Other footnote/layout debts remain explicit.

## Ratified A/B direction defaults — 2026-11-01

### Measurement and approval before code

Source anchors and runtime counterexamples are preserved in
`lab/results/construction/diagnostics/issue-8990-residuals-2026-10-31/`
before receipts, pinned-documentation.json and gate-default-direction-proposal.md.
Current source/owner bytes, exact concurrent diffstat and UTC are fixed in
`lab/results/construction/diagnostics/issue-8990-ab-2026-11-01/before-state.json`.
The same causal paths still read only explicit text.dir or discard Auto; the
operator delegate does not establish a local mathematical base. Those are
language defaults/semantic bidi inputs; font IDs/IR/byte equality are mechanics.
The human explicitly approved A and B on 2026-11-01, preserved in approval.json,
for proposal SHA-256 a2a9737c7960cb400b2899ac60c3b02e04f0823f6a9cc388ceee385663f214ca.
ADR-0127 default gate is satisfied for this bounded package only.

### Exclusive responsibility

Use the paragraph-owned lexical resolver in the existing RTL exterior track anchoring branch. Preserve logical column order, widths, measurements, cache, row/span policies and explicit alignment.

### Acceptance and limits

Require tests first and functional RED before implementation, then GREEN;
measure he/ar/en/absent language, explicit LTR/RTL, Auto reset, inherited
language and scope restoration, geometry/paint and existing RTL #8990 controls.
Keep the six prior physical RTL-Hebrew punctuation negatives separate; this
package does not ratify a new fallback-font policy or general RTL mathematics.
Revalidate core/math/shaper tests, RAM-only build, lint and paired lineage,
with exact source/UTC/diffstat provenance and restricted resealing after a
valid V15/V26 graph. Preserve all concurrent changes and every other owner
responsibility; no commit/push, new public API, Nucleus or phase is authorized.

## List containers (2026-11-24)

An automatic column measures a list container by laying it out.

Approved on 2026-11-24: `00_nucleo/diagnostics/lists-package-2026-11-24.pt-BR.md`.

## Grid and table package

A cell's measured width covers the gutters inside its span. Cell measurement opens a cell frame.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Upstream suite panics

The rounding allowance added to an `auto` column of prepared table cells ignores an infinite available width, so a table on a `width: auto` page keeps a finite width. Fractional columns share an infinite remaining width as zero, as the language does.

Requested on 2026-11-26 (“Corrigir os panics”): `00_nucleo/diagnostics/upstream-suite-panics-2026-11-26.pt-BR.md`.

## Grid lines package

Cell literals carry the new `side_strokes` field: absent where nothing is given per side, and copied from the source cell where a cell is rebuilt from another.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.

## Cell measurement allocates no locations (2026-12-11)

**Measurement.** Base `25fb9507b` (clean tree, debug binary SHA-256 `7f7825f1d8ff264f5defd5154fb86bdc863ad368884a51e1c8af89209787df3f`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), 2026-12-11. The document `#set heading(numbering: "1.")`, `= A <a>`, `#table([*x*])`, `@a` compiles in vanilla and failed with `contextual stability could not be verified`. So did cells holding a reference, a heading, a counter step or a nested table, and tables inside a figure. A fixed row height, which is not measured, and a cell with a footnote, whose measurement was already discarded, compiled.

**Cause.** `01_core/src/compiler/layout/grid/tracks.rs:10–42` measures `auto` tracks by laying the cell out in the live `Layouter`, and restored state only for cells with a footnote. The measured `*x*` took location 4 at y = 9.834pt and the emitted one took location 5. Introspection knows only location 4, so `pagination_stability` (`03_infra/src/pipeline/context_stabilization.rs:1954`) refused the sealed positions. Every later occurrence was shifted as well.

**What must hold.** Measuring a cell, for an `auto` column or an `auto` row, leaves the location allocator where it was, for any cell. The emitted cell then receives the locations introspection gave it, and its final position replaces the one written while measuring under the same location. Only the allocator seed is saved for a cell without a footnote; cells with a footnote keep the complete rollback of issue 8935. Geometry, the measured-product cache and emission are unchanged.

**Limits.** `grid` with content directly after it still lacks block spacing, which overlaps the text. It also happens without references. An `auto` column whose only cell content is a reference or a link measures no width, so its text wraps and overlaps the next column. Both defects exist before this change and are not addressed here.

Vanilla-parity correction under ADR-0127 continuous flow: no contract, default or phase changes.

## A nested grid in an auto column (2026-12-12)

**Measurement.** Vanilla measures an `auto` column by laying out each cell (`lab/typst-original/crates/typst-layout/src/grid/layouter.rs:967`, `measure_auto_columns`), so a cell holding a grid is as wide as that grid. Crystalline sent a nested table, raw text or a term list through the sub-frame measurement (`01_core/src/compiler/layout/grid/tracks.rs:268-276`), but a nested grid reached the static measurement, which gives a grid zero width (`01_core/src/compiler/layout/measurement.rs:769`). `#grid(columns: 2, grid([a], [b]), [c])` put `c` at x = 70.87pt, on top of `a`, instead of 76.29pt.

The measured width was also the right edge of the grid's text: with `inset: 3pt` the inner grid lost its right inset, so `#grid(columns: 3, gutter: 4pt, grid(inset: 3pt, [a], [bbbb]), [c], [d])` put `c` at 38.69pt instead of 41.69pt. In vanilla the grid's frame is as wide as its columns.

**What must hold.** A cell whose visual contains a grid is measured for an `auto` column through the sub-frame, like a nested table, so the column is as wide as the grid it holds. `layout_grid` returns the right edge of its last column, and the frame of a source grid at the top of a cell is at least that wide (`00_nucleo/prompts/core/compiler/layout/grid.md`, section "A nested grid is as wide as its columns"). Other cells keep their measurement.

**Limits.** An `auto` column whose only cell content is a reference or a link still measures no width. When the outer grid also has a fractional column, an `auto` column was measured in its share of the width, not in the whole width as in vanilla; section "Auto columns share the width as in vanilla" corrects this.

Provenance: commit `28cc9cbdb` with no uncommitted changes; pinned vanilla `lab/typst-original/target/release/typst` against the debug product binary built from that commit, comparing word positions from `pdftotext -bbox`.

Approved on 2026-12-12 (“Corrija a coluna auto com grade aninhada”): vanilla-parity correction without a pipeline phase change.

## Auto columns share the width as in vanilla (2026-12-12)

**Measurement.** Vanilla resolves the fixed columns, measures every `auto` column in the width those leave (`available`), then gives the rest to the fractional columns or, when the `auto` columns need more than `available`, shrinks the widest of them to a fair share (`lab/typst-original/crates/typst-layout/src/grid/layouter.rs:915-958`, `lab/typst-original/crates/typst-layout/src/grid/layouter.rs:1115-1147`). Crystalline measured an `auto` column in `available` divided by the number of `auto` and fractional columns when a fractional column existed, and otherwise in what the columns before it left, and never shrank (`01_core/src/compiler/layout/grid/tracks.rs:85-118`). On a 180pt line, `#grid(columns: (auto, 1fr), [long text], [b])` wrapped the text at about 90pt and put `b` at 97.02pt instead of 188.74pt; `#grid(columns: (auto, auto), [long text], [short])` gave the first column the whole line and pushed `short` off the page at 188.74pt instead of 166.68pt; `#grid(columns: (auto, 1fr, auto), ..)` put the last column at 149.74pt instead of 100pt.

**What must hold.** Every `auto` column is measured in the width the fixed columns leave, the same for all of them. When the `auto` columns fit, the fractional columns share the rest as before. When they do not, the `auto` columns no wider than a fair share keep their width and the others take the fair share of what remains, repeated until none changes, as vanilla does. When the fixed columns already exceed the line, the `auto` columns measure nothing. A cell body is measured in that width less the cell's left and right inset, as vanilla lays the cell out with its inset inside that width; measured in the whole width, `#table(columns: (auto, 1fr), [long text], [b])` overflowed the line and left the fractional column empty (`b` at 195pt instead of 173.95pt).

Provenance: commit `7b890be58` with no uncommitted changes; pinned vanilla `lab/typst-original/target/release/typst` against the debug product binary built from that commit, comparing word positions from `pdftotext -bbox`.

Approved on 2026-12-12 (“Corrija a coluna auto ao lado de uma 1fr”): vanilla-parity correction without a pipeline phase change.

## Infinite grid size (2026-12-17)

**What must hold.** `infinite_grid_diagnostic` reports at most one error for a grid with at least one row. The rows are those the cells occupy and, when `rows` is more than the single `auto` track an absent argument is stored as, those it gives; a grid with no row raises nothing, as in vanilla. In order:
1. vanilla fills every empty slot with a cell and lays the rows out in order, so the first slot, row by row and left to right, in a column of infinite width gives `CannotExpandIntoInfiniteWidth`, at the source span of the cell covering it (its own span, else the first span of its body, which for a plain text cell is the text, as in vanilla), at the grid's when the cell has content but no span, and with no span when the slot is empty, since vanilla made the cell up;
2. otherwise, if the column widths and the column gutters add up to an infinite width, `GridInfiniteWidth` at the grid's span;
3. otherwise, if a row or a gutter between two rows has an infinite height, `GridInfiniteHeight` at the grid's span.
Measurement and vanilla source in `00_nucleo/prompts/core/compiler/eval/call_dispatch/contextual_calls.md` (section “Layout size and infinite stacks and grids”, 2026-12-17).

Approved on 2026-12-17 (“O completo”): vanilla-parity correction of the size given to `layout()` and of the errors for stacks and grids of infinite size, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Relative track sizes (2026-12-18)

Column and row resolution read the row track with `TrackSizing::at` (the last track repeats). They receive resolved tracks from `layout_grid`; a `Relative` track that still reached them is measured as `auto`, and the infinite-height check counts it as non-fixed.

Measurement, vanilla source and the full decision are in `00_nucleo/prompts/core/compiler/stdlib/layout/grid.md` (section “Relative track sizes (2026-12-18)”).

Approved on 2026-12-18 (“Pacote 1: trilhas em/%”): vanilla-parity correction of relative grid and table track sizes and of the repetition of the last row track, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Right-to-left alignment and spanning cells (2026-12-24)

**Measurement.** At `cd2c827483` a grid with several columns stayed at the left
of a right-to-left region. An automatic column received a spanning cell's width
in the first column of the span; vanilla measures a spanning cell only in the
last automatic column it covers and subtracts what the other tracks and gutters
already cover (`typst-layout/src/grid/layouter.rs:985-1091`).

**Decided behavior.** In a right-to-left region a grid starts at the right, like
a single-column grid. A spanning cell is measured in the last automatic column it
covers, less the widths of the other tracks and the gutters inside the span. A
prepared table cell gives its position and span itself. A span that covers every
fraction column of a finite region widens no automatic column
(`layouter.rs:1021-1036`).

Prepared on 2026-12-24 after the request (“Sim, grid RTL”): vanilla-parity correction of grid placement, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## Block equations in automatic columns (2026-12-25)

**Measurement.** Measured 2026-12-25 on `2b4f19d0ed` (clean tree) against the pinned vanilla (`e36333ee02be2066…`). An automatic column takes no width from a block
equation: `#grid(columns: 2, $ a $, $ b $)` on an automatic page is 10.692pt
wide in vanilla and 2.91pt here, and the two cells are painted over each other.
`measure_content_constrained` answers `(0, 0)` for a block equation. Vanilla
lays every cell of an automatic column out and takes the frame width
(`typst-layout/src/grid/layouter.rs`, `measure_auto_columns`); an unnumbered
block equation's frame is as wide as the equation
(`typst-layout/src/math/mod.rs`, `layout_equation_block`).

**Classification.** Language: which content a column holds and whether cells
overlap are observable (ADR-0107). Parity correction, continuous flow
(ADR-0127).

**What must hold.** A cell that holds a block equation is measured by laying it
out in its own region with automatic width, so the column is at least as wide
as the equation, or as the available width when the equation is numbered.

**Limits.** `inset` given in `em` is still ignored by the grid, with any
content; `table` or other content inside a formula is unchanged.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

## Height of rows covered by a row span (2026-12-28)

**Measurement.** 2026-12-28, pinned vanilla (binary SHA-256 `e36333ee02be…`) and the release product of `94aa75b165`: 16 cells with row spans at 11 vertical offsets on a 140pt × 120pt page, comparing the page and position of every word. Of 176 cases none is exact in the product and 522 words present in vanilla are missing from its pages. The cause is that the height of a spanning cell is divided by `rowspan` and only counted in the first row it covers, so the rows it spans are too short for it.

**Decided behavior.** A cell with `rowspan` above one does not take part in the height of the row it starts in. After all rows are measured, each such cell grows only the last `auto` row it covers, by what its own height lacks once the other covered rows and the gutters between them are subtracted. A span that covers no `auto` row grows nothing. Spans are applied in the order of the row they grow. The start row and full height of each span travel with the measured cells to the emission.

**Rules touched.**

| Rule | Vanilla | Edges | (1) What it is | (2a) Vanilla lets the user control | (2b) The product honors |
|---|---|---|---|---|---|
| A span only affects its last `auto` row | `typst-layout/src/grid/layouter.rs:1270-1283` | two and three rows, rows of unequal height, two spans ending in different rows, a span not in the first row | arbitrary choice (distribution could be even) | only through fixed `rows` | the same |
| Covered rows and fixed rows are subtracted; fraction rows are ignored | `typst-layout/src/grid/rowspans.rs:625-687` | fixed last row, all rows fixed, `1fr` last row | rule | no | — |
| Gutters inside the span count toward its height | `typst-layout/src/grid/rowspans.rs:906` | `gutter: 5pt` | rule without a page break; with one, vanilla simulates | through `gutter` | yes, without the simulation |

**Limits.** A breakable span is not split between pages. Relative rows keep being measured as `auto` rows.

Prepared on 2026-12-28 as the next grid package requested through the coordinating session: vanilla-parity correction without a protected contract or pipeline phase change.

## Width of automatic columns and cell insets in `em` (2026-12-28)

**Measurement.** 2026-12-28, pinned vanilla (binary SHA-256 `e36333ee02be…`) and the release product of `4973136e13`: 46 cell bodies in six grid and table forms (276 cases), comparing every word position. 134 are exact. The estimate used for simple cells answers zero or a wrong width for `h`, `box`, links, references, underline, strike, inline math, footnotes and others, so the cells are painted over each other, and an inset given in `em` is read as zero.

**Decided behavior.** A cell of an automatic column that holds more than plain text is measured by laying it out in its own region and taking the frame width; plain text keeps the estimate, whose product the emission reuses. The layout runs without the alignment inherited from the cell, the table or a figure, which would count as width. Two cases keep the estimate: content that holds `align` or `pad`, and right-to-left text, where the region width is taken whole. Nested grids, tables, raw text, terms, block equations and composed sequences keep the measurement they already had. The `em` part of an inset is resolved against the font size of the grid, in measurement and in emission.

**Rules touched.**

| Rule | Vanilla | Edges | (1) What it is | (2a) Vanilla lets the user control | (2b) The product honors |
|---|---|---|---|---|---|
| An automatic column is as wide as the widest frame of its cells | `typst-layout/src/grid/layouter.rs:967` | 46 bodies, plain and resolved cells, `columns` mixed with a fixed track | rule | through fixed `columns` | the same |
| Cells are measured with the styles of `show grid.cell: set` | `typst-layout/src/grid/mod.rs:153` | show and set rules on the text size | rule | yes | yes |
| An inset may be relative to the font size | `typst-library/src/layout/grid/resolve.rs` | `1em` on grid and table | rule | yes, `inset` | yes; the font size of the cell content is not used |

**Limits.** A box without a width is still painted above its line. Footnote markers, small capitals, symbols and subscripts may measure a little differently. Inside content holding `align` or `pad`, and in right-to-left text, the widths of the estimate remain.

Prepared on 2026-12-28 as the next grid package requested through the coordinating session: vanilla-parity correction without a protected contract or pipeline phase change.

## A grid that does not fit the rest of the page starts there (2026-12-28)

The move of the whole grid to a new page, made when its fixed and automatic rows did not fit the rest of the current one, now applies only to grids with fractional rows, whose sizes need the final region. Other grids start where they are and break by rows; headers and rowspan blocks are kept by `cell_emission.md`. Vanilla breaks grids by rows (`typst-layout/src/grid/layouter.rs:1233-1300`).

## An unbreakable grid still moves whole (2026-12-29)

**Measurement.** 2026-12-29, pinned vanilla and the release products of `a1746b4813` and `913d5ce825`: a table after text on a 200pt × 140pt page, inside `block(breakable: false)`, under `set block(breakable: false)` and under a show-set rule for tables. Vanilla and the older product move it whole to the next page; `913d5ce825` split it, because the move of the whole grid was also what honored the unbreakable request: the block measures a grid as empty, and the style rule never reaches the block layout.

**Decided behavior.** A grid inside an unbreakable block, or under `block.breakable: false`, that does not fit the rest of the page and fits a page starts on the next one. One taller than a page breaks by rows as before, without losing content. This is language behavior vanilla lets the user control (`block(breakable:)`).

**Limits.** In an unbreakable block with text before the grid, the text stays on the first page, as before.

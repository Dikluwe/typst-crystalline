# L0 — math/layout/matrix
Hash do Código: b0dbac86



**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/math/layout/matrix.rs`

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d


## Consumer evidence

`01_core/src/compiler/math/layout/matrix.rs:21` locates `pub(super) fn layout_matrix(`.
This audit locates the existing consumer; it does not establish language parity.
Historical evidence and unresolved discrepancies are archived in
`lab/results/construction/diagnostics/sanitization-remaining-compiler-history.md`.

## Matrix carrier, alignment and augmentation

Consume complete MathMatrixElem and preserve rows/cells, optional delimiter
sides, alignment, augment, relative gaps and presence metadata.
Derive effective fields by explicit > math.mat StyleChain > defaults;
resolve gaps/stroke against outer style, while cells use shared denominator
style. Default row gap is 0.2em, column gap 0.5em and automatic augment
thickness 0.05em; these are language defaults, not measured PDF adjustments.

Without ampersands, honor start/left/center/right/end alignment. With
MathAlignPoint, split cells late into alternating right/left subcolumns.
Transfer natural class spacing at ampersand boundaries into the left cell's
width, not a normal comma-separated column gap. Preserve unequal split
counts, row order and empty cell morphology.
Physical direction limitations are not a new definition of start/end.

Use shared grid floors, row baselines and 1.1 delimiter target. Axis-center
only grid content before merging already-centered delimiters, with no
redundant horizontal padding. Final ascent/descent includes delimiters;
horizontal composition preserves all component baselines.

Augment accepts multiple horizontal/vertical offsets, preserves duplicates
and order, normalizes negative offsets from the end and accepts borders 0/n.
Horizontal offsets validate against row count, vertical against column count;
out-of-dimension offsets are diagnostic, not silently clamped or ignored.
Line positions, border gaps and the automatic stroke follow the section
of 2026-12-23 below. Auto stroke uses Square cap; explicit/custom folded stroke
preserves thickness, paint and cap. The compatibility wrapper retains its
established Butt behavior and does not redefine public mat defaults.
Do not bake raster/PDF behavior into this owner.

Acceptance checks axis-specific relative gaps, asymmetric alignment, every
offset including negatives/borders/duplicates, invalid dimensions, automatic/
custom/folded strokes, optional delimiters and the complete Content::math_matrix
route. Existing consumer deviations remain pending diagnostics, not exceptions
to these contracts.

## Meaningful local geometry control and unused-wrapper boundary

### Evidence before decision

At HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree,
matrix.rs:543–549 contains the measured fragment. Clippy inventory/owner reading
distinguishes effectless code, deliberate invalid data and empty checks.
`lab/results/construction/diagnostics/controle-fluxo-ci-2026-10-13/before.json.gz`
and companion evidence retain sources/L0/UTC/status/diffstat/commands. This is
neither new parity evidence nor upstream-intent inference.

matrix.rs:21,377,378 contains the historical helper/storage inventory items.
`lab/results/construction/diagnostics/helpers-testes-ci-2026-10-13/before.json.gz`
retains the same HEAD/uncommitted state plus sources/owners/references/UTC/status/
diffstat. Call-site/productive-path research precedes classification, without
new parity/performance evidence.

### Exclusive contract and acceptance

Replace the local always-true test with productive 2×2 matrix layout: no
delimiters, differently sized text, left alignment and explicit absolute gaps.
Verify all four texts in row/column order, shared row baselines, increased column
separation with column gap and increased row separation with row-gap. Expectations
are contract geometry relations, not copied candidate values; empty output or
lost/reordered cells must fail.

Compile internal layout_matrix only under `#[cfg(test)]`, preserving wrapper
signature/body/historical defaults/Butt cap. Production uses complete
layout_matrix_elem; do not transfer wrapper defaults into its carrier. Remove
only the never-read final GridGeometry.row_ascent/row_descent storage, retaining
local vectors and every baseline/height formula in measure. Preserve productive
routes/test names/bodies/external APIs/defaults/phase and expectations. ADR-0127
internal continuous flow requires appropriate suites, all-target build/check,
core/test inventory, Clippy and lineage; remove no expectation to pass.

## Named test-wrapper arity exception

### Evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree, captured
2026-10-15T16:39:18.873477+00:00.
`lab/results/construction/diagnostics/too-many-arguments-2026-10-15/before.json.gz`
retains complete source/prior L0/signatures/hashes/UTC/status/git diff HEAD --stat;
classification.json retains individual classifications/clauses read before
decision. Clippy spans were reconfirmed from prior inventory. C120 at
matrix.rs:22, layout_matrix has eight arguments versus threshold seven.
This is Rust structure, not functional failure or new parity evidence; structural
maintenance is a judgment grounded in those data.

The validated clippy-locais-2026-10-16/clippy-inventory.json has 79 warnings.
`lab/results/construction/diagnostics/clippy-excecoes-2026-10-16/before.json.gz`
retains reconfirmed spans/reasons/signatures/hashes plus HEAD/uncommitted tree/
UTC/diffstat. Concrete functions/data were read first. Arity/type heuristics are
mechanics, not new parity or measured cognitive benefit.

### Exclusive exception and materialized scope

C120 is test-only compatibility: this L0 preserves wrapper signature/body/
historical defaults while production uses layout_matrix_elem's complete carrier.
Do not refactor production due to a test-helper warning. Preserve signature/order/
semantics. Apply exactly this attribute only on layout_matrix:

`#[expect(clippy::too_many_arguments, reason="C120: Compatibilidade exclusivamente cfg(test): o L0 manda conservar assinatura/corpo e defaults históricos do wrapper, enquanto produção usa layout_matrix_elem com carrier completo")]`

The Portuguese reason remains exact machine metadata. Confirm workspace/all-targets
Clippy warning and no unfulfilled_lint_expectations; preserve calls/functional
controls. This named permission supersedes generic suppression bans only for
C120/too_many_arguments. Do not apply at module/impl/crate/configuration, raise
global thresholds or cover another lint. A residual exception after dead-argument
removal depends on that correction. If below threshold, remove/review the
expectation; do not silence unfulfilled_lint_expectations. Other correction duties
remain, including conditional C047/C066 fixes without annotation.

The later batch materializes only already justified direct named C120 metadata,
preserving signature/body/calls/cfg/unrelated attributes. Earlier audit wording
left implementation pending; this later metadata scope supersedes it only for
the named expectation, not pending functional fixes. ADR-0127 flow changes no
public contract/executable body/cfg/default/phase/dependency/architecture.
L0 first and restricted resealing; prove that removing new attributes/header
recovers prior rustfmt-normalized source. Measure RED first, then all-targets
inventory: exactly 46 arity and five test warnings satisfied by 49 expectations,
no new warning and unfulfilled_lint_expectations as error; 11 arities targeted
for correction remain visible. Validate build/fmt/strict/reverse lineage/Tekt
without new errors/warnings, existing Counter tests/coverage, under 12 GiB/
zero swap/one job. Prior full suite remains evidence for identical executable
code; no attribute-mirroring test or new performance trial for metadata.

Private signature corrections migrate callers/L0 before code with owner
language/integration/call controls and unchanged fixtures/tolerances. Any new
public contract/external compatibility need requires a concrete ADR-0127 proposal;
this exception does not preauthorize it. Preserve layers/phase/defaults/static
dispatch and no mutable global state.

## Source-transparent matrix partition

### Evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree;
`lab/results/construction/diagnostics/tekt-v16-math-layout-2026-10-17/before.json.gz`
retains UTC, sources/L0/hashes/configuration, status and exact git diff HEAD --stat;
initial-ten-owners.json.gz preserves the first snapshot. contexts.json,
all-contexts.json and wildcard-inventory.json retain AST/spans from the pinned
CI parser. The previous suite passed on the same input code, reconfirmed by hash.

source-probe-before.json measures inline limits at width 7.2pt versus 12.912pt
with Source. source-family-before.json preserves the first 12 pairs (11
differences). source-family-supplement.json and analysis preserve 23 attributable
pairs (19 differences, 4 equal controls): limits, kerns, Op.text, accents/dotless,
supports, matrix alignment, spacing, sequences, stretch and class.
source-lines-before.json measures the same equation at two lines versus one and
last baseline 16.2 versus 0 under Source despite equal extents. Geometry,
extractable identity and equation metadata are observables; bytes/pointers/Rust
equality are not. The content-source-origin nucleus already requires transparency;
inspection finds helpers classifying wrappers instead of their bodies. Infer no
historical intent or global parity. The supplemental analyzer's 24-versus-23
count error was corrected from valid original stdout without rerunning or
counting the analyzer error as functional RED.

### Exclusive prescription

Normalize cell.source_body() for split_cell_on_align_point classification and
item.source_body() for MathAlignPoint detection. Derived parts retain their own
origin or receive the cell's proven origin through the existing helper, never
a fabricated span. Fallback retains the entire cell.clone(). edge_node borrows
Source.body to find first/last leaf. Preserve signatures/original cells/plan/
alignment/gaps/augment.

Replace only the selected fallback with the current nominal complement of
unconditional arms, preserving bodies/guards/order. Guarded variants remain in
the complement when the guard fails. The attach owner's Option projection is
the sole structural exception: None returns through ?, Some enters a nominal
normalized-Content match without a deep pattern; that remains its own boundary.

L16: matrix.rs:533, split_cell_on_align_point, Content. Exclude only
MathSequence/MathAlignPoint, no guards. Keep the previous fallback outside the
property and broaden classification only by specified Source transparency.

### Acceptance and limits

L0 before code. This ADR-0127 internal parity correction adds no public field/
signature/trait, dependency, product flag/default, compatibility break or phase.
V19 groups share their previous body with per-case justification; notes remain
visible and do not prove execution coverage per alternative. No allow/expect,
threshold increase, @ capture or hidden match in if-let/matches!. Only named
transparency/shallow restructuring changes functional code; do not change
formulas/constants or relax expectations. Require functional Source RED and
structural warning/probe RED before repair; afterwards regression GREEN, zero
emitted-site V16 and future sentinel review of all 36 sites (including new
Content-under-Option projection) using copied Content/Value/MathStyleKind/FrameItem
in a disposable real workspace compiling cfg(test). Current scrutinees/functions/
composition change only as specified; revalidate AST/replay, signatures and other
owners.

Gates: full workspace suite, build, fmt, workspace/all-targets Clippy -D warnings
-D unfulfilled_lint_expectations, Rustdoc -D warnings with four indexes,
strict/reverse V1/V5/V15/V26, full differential SARIF and diff-check. Expected V16
170→152; new V19 only from prescribed groups/new observer; no V20 growth.
Other violations remain pending. Freeze sources during gates; MemoryMax 12 GiB,
zero swap, one Cargo job, heavy commands sequentially. No commit/push/release or
CI pin change. Lint closure does not prove RAM gain, AI-reading benefit or
complete parity.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.


## Issue 8894 — approved Stroke migration

Measurement: the source inventory and previous owner bytes in
`lab/results/construction/diagnostics/issue-8894-2026-10-31/` bind exact
HEAD/dirty diffstat/UTC and each affected source/owner before migration.
`stdlib/layout/stroke.rs:430–434` erases em; geometry.rs:81 carries only f64.
The explicit user approval in approval.json ratifies the public Length field
and occurrence-layout resolution, as specified by
`00_nucleo/prompts/core/entities/geometry.md`. This consumer retains its
exclusive responsibility and all other ratified clauses and controls.

Preserve full Length thickness through eval construction, field access and repr.
Resolve thickness with the effective occurrence font at existing layout consumers
and prepared FrameStroke boundary before scalar geometry/overhang is calculated.
Keep all other values, field-presence, validation/error priority, behavior and
previous approvals. Point-only fixtures retain exactly their numeric values.
The approved public/phase contract is bound in approval.json. RED→GREEN and
full proportional validation plus forward/reverse lineage remain required.

## Approved text gradient package

On 2026-11-24 the owner approved (“Aprovo o pacote”) the scope in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`, including
the measured RED cases and the limits. Augment line color is projected to Solid Paint.
Apply the pinned text-gradient-paint nucleus. Verify a gradient case that asserts
paint, a solid control and the absence of tiling on this route.


## Shape field and block stroke parity (2026-12-08)

Measurement: at HEAD `4d4a2d50d` (clean tree) the base release binary and the vanilla oracle `lab/typst-original/target/release/typst` (pin in `lab/parity/vanilla.json`) ran every section of visualize/*.typ, layout/container.typ, styling/*.typ, layout/flow/*.typ and layout/table.typ with the shared test preamble. Only `visualize/stroke.typ` `stroke-fields-complex` (`shape does not have field "stroke"`) and `styling/show.typ` `show-selector-where` (`unexpected key "left"`) differed among the sections this package concerns. Stroke gained `dash_em` (`entities/geometry.rs`).

What must hold: the augment stroke fold copies `dash_em` together with `dash`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of shape fields and block strokes without a pipeline phase change.

## Alignment points per matrix column (2026-12-22)

Measurement (base commit `742cbf9eb522b3bd51228e6c4dd2e5494ba020fa`, clean tree, release binary SHA-256 prefix `6759b10723591818`; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-22 12:09 UTC−3), page width of the equation alone:

| source | vanilla | base |
|---|---|---|
| `mat(delim: #none, a&, b&; c c, d d)` | 22.84 pt | 37.71 pt |
| `mat(delim: #none, a, b; c c, d d)` | 22.84 pt | 22.84 pt |
| `mat(-1&, 1&, 1&; 1, -1, 1; 1, 1, -1)` | 61.37 pt | 82.25 pt |
| `mat(&"a", &"a a a"; &"a a a", &"a")` | 51.96 pt | 68.07 pt |

The upstream sections `math-mat-align-explicit-{left,right,alternating,mixed}`, `math-mat-align-complex` and `math-mat-align-signed-numbers` show the same: wider matrices, and cells of rows with different numbers of `&` in different columns.

Source: vanilla splits each cell at its alignment points into sub-columns, pads the sub-columns of every matrix column to the same count (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:1155-1162`), and lays out each matrix column on its own: sub-column widths are the maxima down that column, the alignment points are their running sums, the parts alternate right- and left-aligned at those points, and a column without alignment points is aligned by the matrix `align` (`lab/typst-original/crates/typst-layout/src/math/table.rs:131-160,211-221`, `run.rs:113-148,302-359`). The column gap separates matrix columns only. At base the parts of all cells of a row are flattened into one row of grid columns, so widths and column gaps are shared between parts of different matrix columns.

Classification: language (layout of the matrix as the language defines it), vanilla-parity correction; no protected contract, default or pipeline phase changes (ADR-0107, ADR-0127 continuous flow).

What must hold: when any cell of a matrix has an alignment point, each matrix column is composed on its own from its cells' parts as above, and the composed columns are placed with the column gap between them. The spacing at an alignment boundary inside a cell, the row heights and the augmentation lines keep their existing rules, measured on the composed columns. Matrices without alignment points keep their layout.

Limits: see the section of 2026-12-24 below for `cases`, `vec` and the spacing at a boundary.

After (uncommitted working tree on `742cbf9eb5`, files `00_nucleo/prompts/core/compiler/math/layout/{matrix,math_matrix_layout_tests}.md` and `01_core/src/compiler/math/layout/{matrix,math_matrix_layout_tests}.rs`, before `cargo fmt` reflowed three lines; release binary SHA-256 prefix `b74f9065523d9b8e`, against the base binary `6759b10723591818` built from the code of `742cbf9eb5`; full upstream suite, 2026-12-22 12:32–12:33 UTC−3): `math-mat-align-explicit-alternating` and `math-mat-align-signed-numbers` now match vanilla, `math-mat-align-complex` goes from visual (711 px) to near (10 px) and `math-mat-align-explicit-right` from 389 to 358 px; no test changes class for the worse. `math-mat-align-explicit-left` (352 → 361 px) and `math-mat-semicolon` (407 → 416 px) move by a few pixels: their columns now line up as in vanilla, and what remains are narrower word spaces inside quoted cell text and the missing spacing around `+` before the `&` in `1 + &2`, both present at base and outside this package.

Approved on 2026-12-22 (“Continue”): vanilla-parity correction of alignment points in matrices, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Line breaks in cells are ignored (2026-12-23)

Measurement (base commit `21d397c35a`, clean tree; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-23): for `$mat(a \ b \ c)$`, `$vec(a \ b \ c)$` and `$cases(a \ b \ c)$` the base draws three lines and says nothing; vanilla draws `abc` on one line and warns that line breaks are ignored in cells, elements or branches, with the hint to use commas, pointing at the cell.

Source: `lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:1119-1150` (`resolve_cells`).

Classification: language (layout of cells) plus an observable diagnostic. It changes a use the base accepts, so it was put to the user before implementation (ADR-0127); no pipeline phase changes.

What must hold: the line breaks at the top level of a matrix cell are dropped before the cell is measured or split at alignment points. The element keeps its content as written.

After: the sections `math-mat-linebreaks`, `math-cases-linebreaks` and `math-vec-linebreaks` of the upstream suite match vanilla.

Approved on 2026-12-23 (“Sim, com aviso”): matrix, vector and case cells ignore line breaks and warn as vanilla does; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Augmentation line geometry and style (2026-12-23)

Measurement (base commit `dc5d107b4a`, clean tree; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-23), sections `math-mat-augment`, `math-mat-augment-set` and `issue-2268-mat-augment-color` of the upstream suite at 200 dpi: the base draws every line lower than vanilla (vertical lines start at the baseline); lines ignore the text fill; a second `#set math.mat(augment: 2)` loses the stroke of the outer rule; a stroke of the user's own drops the square cap.

Source: `lab/typst-original/crates/typst-layout/src/math/table.rs:33-55` (stroke: unsaid fields come from the automatic stroke, with the text fill), `:100-182` (gaps at bordered sides, line positions); folding of `augment` across set rules.

Classification: language (visible position and style of the lines). No contract, default or phase change.

What must hold: lines are placed from the top left corner of the grid and cover its whole extent. A line on a border opens a gap of its own on that side (the row gap above or below, the column gap before or after). A vertical line lies in the middle of the gap after its column; a horizontal line in the middle of the gap after its row; the top line lies a whole row gap down. The set rules fold from the outermost in, `none` clearing. A field the stroke leaves unsaid takes the automatic value: thickness 0.05em, the text fill, square cap.

Divergence kept on purpose: with a line on the top border, vanilla places the other horizontal lines a row gap too high, over the cells' margins; ours stay in the middle of their gaps.

Limits: an offset outside the matrix is still ignored instead of reported.

Approved on 2026-12-23 (“Sim, pacote augment”): augmentation lines follow vanilla in position and style; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Spacing at alignment points (2026-12-24)

Measurement (base commit `f48e3be65c`, clean tree; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-23/24), sections `math-cases`, `math-mat-align-explicit-left`, `-right`, `-mixed` and `math-vec-align-explicit-alternating` of the upstream suite: the base adds a word space at a `&` even when one side is empty or ends in `quad`; cells passed as `$..$` values do not align on their points; vectors ignore their points; `cases` puts a column gap between the parts of a branch.

Source: `lab/typst-original/crates/typst-layout/src/math/run.rs:72-95` and `:295-345`, `table.rs:119-145`, `lab/typst-original/crates/typst-library/src/math/ir/multiline.rs:118-145` and `resolve.rs:1007-1112`.

Classification: language (visible alignment and spacing).

What must hold: a boundary adds no space when a side has nothing before or after it, or when a side is itself horizontal space. A part spaces itself against the last part before it with something in it. A cell written as an equation aligns on the points of its body. `compose_aligned_columns` also serves `vec` and `cases`; `cases` asks for every part to start at its shared point instead of alternating.

Limits: a binary operator next to a `&` is still spaced by parts laid out alone (`a &+ b`, `a + & b`); quoted text keeps the word space at a boundary even when none was written, because the parts no longer tell.

Approved on 2026-12-24 (“Sim, pacote do alinhamento”): alignment points in matrices, vectors and cases follow vanilla; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## Operators next to an alignment point (2026-12-24)

Measurement (base commit `45615f43b6`, clean tree; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-24), word positions from `pdftotext -bbox` at 10pt: `a &+ b`, `a +& b`, `a + & b`, `a & - b` lose the binary space beside the point; `a & sum b` and `a & & + b` put the space before the point, vanilla after it.

Source: `lab/typst-original/crates/typst-library/src/math/ir/process.rs` (`preprocess` and `spacing`: classes and spacing are decided on the whole row, alignment points included), `multiline.rs` `split_at_align` and `lab/typst-original/crates/typst-layout/src/math/run.rs:81-91` (only the space of a relation or binary operator opening a left-aligned column moves before the point).

Classification: language (visible positions).

What must hold: a variable operator is binary by what precedes it in the row, across `&`; a table cell does not look into another cell. In script size a boundary takes only the space of a large operator, so inline matrix cells have none beside `&`. The space the right side asks for stays after the point, except for a relation or binary operator that opens a left-aligned column; space asked for by the left side stays before it.

Limits: an alignment point inside parentheses (`(a &) + b`) still differs; only operators at the edge of a part are promoted, and not those inside a styled wrapper's own sequence.

Approved on 2026-12-24 (“Sim”, to the operator spacing package): operators next to `&` are classed and spaced as in vanilla; reviewed and approved by the user on 2026-12-24 (“Aprovo”).

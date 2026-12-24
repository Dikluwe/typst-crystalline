# L0 — stdlib/structural/table_lines
Hash do Código: 240d4172

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/structural/table_lines.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/structural/table_lines.rs:30`, `01_core/src/compiler/stdlib/structural/table_lines.rs:40`, `01_core/src/compiler/stdlib/structural/table_lines.rs:81` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own grid/table hline/vline constructors, extract_line_range and default_hline_stroke. Pair table/grid validation and defaults: start integer >=0 default 0, end optional auto, stroke default 1pt and optional none, position auto|top|bottom for horizontal or auto|left|right for vertical. Wrong-axis values retain their exact diagnostic; errors use the existing detached span. Reject zero-thickness; stroke:none is represented as Option::None, not a zero-width Stroke.

Transport line placement based on child order, not absolute coordinates. Container parsing in table_grid resolves row/column; horizontal auto becomes top when first in a row, otherwise bottom, and vertical auto becomes left. Rendering skips None and remains with its render owner. table_grid reuses this unit's default stroke helper; preserve the existing sibling linkage and pure execution.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.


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

## Grid and table package

`hline(y:)` and `vline(x:)` record their track; without it the grid's automatic position applies.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Grid lines package

B. `hline` positions are `top` and `bottom`; `vline` positions are `start`, `left`, `right` and `end`, stored as given and resolved by the text direction at layout (`auto` is `start`). Other alignments fail with ``expected `top` or `bottom`, found <alignment>`` and ``expected `start`, `left`, `right`, or `end`, found <alignment>``. C. A line whose `end` is smaller than its `start` fails with `line cannot end before it starts` at the call.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics of this unit are keyed messages (`NumberMustBeAtLeastZero`, `NumberMustBePositive`, `LineEndsBeforeStart`, `ExpectedFound`), with typed arguments; the English text of each key is the language's text, confirmed against the pinned vanilla, and the invented Portuguese messages were replaced. The unit no longer builds message text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Explicit lines in the borders (2026-12-24)

**Decided behavior.** The stroke of `grid.hline`, `grid.vline`, `table.hline`
and `table.vline` marks only the fields it gives (`specified_stroke`), so that
the others fold with the cells' stroke.

Prepared on 2026-12-24 after the request relayed by the coordinating session (“Chame as conversar para continuarem”): vanilla-parity correction of grid and table lines, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

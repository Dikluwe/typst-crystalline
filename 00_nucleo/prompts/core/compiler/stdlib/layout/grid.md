# L0 — stdlib/layout/grid — grid e tracks
Hash do Código: 28c214c5

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/grid.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` contains this family's logic in `01_core/src/compiler/stdlib/layout.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical decisions, measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/layout.md`.

## Language contract

Tracks preserve auto, length, fraction and integer expansion; grid validates named arguments, cells, gutter, fill, inset and stroke and constructs the same language content.

Extraction preserves signatures, function identity, syntax, morphology, errors and validation precedence. The hub and registry continue to forward calls statically without duplicating algorithms. Preserve public contracts, default behavior and pipeline phase.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity is at the language level under ADR-0107/0108; mechanics may diverge. Preserve exclusive ownership under ADR-0129/0130.

## Exhaustive argument decisions and measured rejection

### Evidence before decision

At baseline `91ea6ee91105b97b1aedf172e34780dddde14c94`, the exact source/L0
hashes and UTC are retained in
`lab/results/v16-corrections-2026-10-19/batch-f/agents/geometry/initial-audit-state.json`.
The baseline eval/query receipts in that directory bind the rebuilt product
SHA to the ratified oracle commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`.
They measure acceptance, diagnostic meaning, supplied-value provenance and
geometry, not Rust representation or rendered bytes. The initial audit separates
source evidence from inferred intent and records refuters.

`layout/grid.rs:11-33,60-61` silently drops unsuccessful track projections;
`structural/table_grid.rs:71-72` shares the operation. Pinned
`layout/grid/mod.rs:455-463` casts each array member fallibly; baseline mixed
`(1pt, true, 2pt)` succeeds locally but errors upstream. Count 0/-1 also wrongly
falls through to omitted-track defaults. The upstream scalar versus array-member
expected-type diagnostics are distinct.

### Contract and limits

Keep the existing crate-private `parse_track_sizing` projection exhaustive over
Value: Float, Length absolute component, Fraction, Auto and the legacy string
`auto` retain their results. Other strings and all other present variants return
None explicitly; future variants require a new decision. Make the existing
crate-private `extract_tracks` fallible and propagate its diagnostics from both
Grid and Table. This is an internal helper ABI, not an external Rust contract;
the native public signatures, entities and phase do not change.

Omission and empty arrays preserve their current Auto defaults. Positive integer
counts expand in order; nonpositive counts report `number must be positive`.
A malformed scalar reports `expected auto, relative length, fraction, integer,
or array, found {type}`; a malformed array member reports `expected auto, relative
length, or fraction, found {type}`. Use vanilla type vocabulary, retaining legacy
Float point tracks and string `auto` even though upstream rejects these extensions.
Validate columns then rows at their existing read sites, before gutter/children.
Use the last matching named occurrence's value_span, then occurrence.span, then
Args.span; array-member errors retain that array value span because Args carries
no per-member provenance. Do not fabricate a narrower location.

Ratio/Relative omissions and Length.em truncation remain explicit RM1 carrier
debt. Preserve their measured existing output, including omission inside arrays,
without reclassifying valid dimensions as malformed. This bounded repair does
not certify dimensional track parity, cardinality for these unsupported forms,
or a new TrackSizing carrier. Every other failed projection must report an error
instead of being silently filtered. A newly added Value must force local review.

Tests cover malformed mixed arrays/scalars, nonpositive counts, supplied-value
spans, columns-before-rows precedence, preserved valid ordering/defaults, and
legacy extensions. Table runs the same shared boundary. RED precedes code; full
tests, paths and lineage follow. No lint suppression or wildcard evasion.

The array-member rejection decision inside the fallible extractor is also
nominal and exhaustive over Value. Ratio/Relative retain only the explicitly
inventoried dimensional omission. Every other variant reports its actual type
if the preceding projection failed; already-successful variants are precluded
by that local invariant but still named so future edits cannot create an open
rejection policy. Add a green-only future-Value E0004 witness at this new match
in addition to the selected parse_track_sizing witness.


## Approved Figure/Grid occurrence amendment (2026-10-19)

### Evidence before specification

Baseline `731f0ffdf4c7c152f590551e72ff63f7bd85ef85` preserves the measured proposal in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, its `agents/contracts/design.md`, semantic partition, independent audit and counter receipts. The fixed oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree `cac836c07e4dec2a89219370428292393a3216b5`. Constructor string kind loses function identity; constructor inference precedes occurrence styles; separated Grid fields lose source order. Typed identity, lexical presence, field traversal and counter results are language semantics/morphology. The chosen Rust carriers are implementation mechanics. The owner explicitly approved the linked public fields, contracts, phases and compatibility changes on 2026-10-19 under ADR-0127; this amendment materializes that bounded decision.

### Exclusive contract

While doing existing Grid positional extraction, record Some(Vec<GridChildOrder>) in original accepted argument order. Every accepted cell/line descriptor has an in-bounds index; Header/Footer exactly once iff present. Recognize transparent Source wrappers for classification without discarding source/provenance or child. Preserve existing line auto row/column behavior, duplicate-header/footer restrictions, footer validation phase/errors, all dimensional parsing/paint/layout contracts. No duplicated source Content snapshot, silent metadata repair, or new invalid-layout acceptance.

### Acceptance and limits

Preserve all unrelated prior obligations and nucleus pins. This amendment supersedes only conflicting Figure/Grid clauses stated above. Require independent semantic RED→GREEN, exhaustive decision extension builds, existing workspace/build/tests/all-targets/Clippy/Rustdoc/fmt, canonical paths, strict forward/reverse lineage and valid V15/V26 before scoped resealing. No suppression, severity downgrade, weakened assertion or global hash repair. The bounded package does not certify full Figure/Grid parity: standalone HTML rendering, complete caption synthesis, supplement-dependent selector preview, external Dynamic enumeration, Grid footer phase and complex Table supplemental target order remain visible debt.

## Grid and table package

`grid` and `table` accept `columns`, `rows`, `gutter`, `column-gutter`, `row-gutter`, `fill`, `align`, `stroke` and `inset` in every language form; arrays and functions apply per cell when realized. A positional child is content, text, a symbol or `none`; any other value fails with `expected content, found T` at its span. The declared surface records the named arguments as written and the gutters. Fields read it in declaration order, with tracks, gutters and sides normalized as the language shows them.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Grid headers and footers package

`grid` refuses `table.header` and `table.footer` children with `cannot use `table.header` as a grid header` and `cannot use `table.footer` as a grid footer`. Without explicit lines, a grid with headers or a footer keeps its children in document order in `cells`, headers and footer included, so several headers with levels are accepted.

Approved on 2026-11-26 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-headers-package-2026-11-26.pt-BR.md`.

## Grid lines package

C. `table.hline` and `table.vline` given to `grid` fail with ``cannot use `table.hline` as a grid line`` and ``cannot use `table.vline` as a grid line``. An automatic `grid.vline` goes after the latest automatically placed cell: after a completed row it sits at the end border, as in the language.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `grid` reports `ExpectedFound`, `UnexpectedNamedArgument`, `NumberMustBePositive`, `TableHlineAsGridLine`, `TableVlineAsGridLine`, `TableHeaderAsGridHeader`, `TableFooterAsGridFooter`, `MoreThanOneFooter`, `FooterMustEndAtLastRow` and the Crystalline-only `OrderedHeadersWithLines` as keyed messages. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Layout feature parity (2026-12-06)

**Measurement.** Vanilla reports "footer must end at the last row" only after cell placement (`lab/typst-original/crates/typst-library/src/layout/grid/resolve.rs:1889`), so a cell written after the footer can still be placed above it. `native_grid` failed eagerly on any item after the footer.

**Decided behavior.** `native_grid` records the span of the first item after the footer (`01_core/src/compiler/stdlib/layout/grid.rs:542`) and fails with `FooterMustEndAtLastRow` only on the path with lines (`grid.rs:676`), which has no placement-time check; without lines the placement owner decides.

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

## Layout and morphology parity (2026-12-06)

**Measurement.** `layout/grid/headers.typ:grid-header-rowbreak-auto-pos`, `-fixed-pos` and `-mixed-pos` compile in vanilla, which keeps lines among the children it resolves (`lab/typst-original/crates/typst-library/src/layout/grid/resolve.rs:1284-1381`). `native_grid` sent a grid with headers or a footer and explicit lines to the path with a single header and failed with `OrderedHeadersWithLines`.

**Decided behavior.** This supersedes the line-dependent split recorded above: every grid with a header or a footer keeps its children in document order in `cells`, lines included with their automatic positions unresolved, and its `hlines` and `vlines` stay empty; layout resolves them. `FooterMustEndAtLastRow` for such grids is decided by placement. Grids without row groups keep the former line handling.

Provenance: base commit `2e3cce6e2` plus the uncommitted working tree of this package (2026-12-06); upstream sections compiled with the standard test preamble and `--root lab/typst-original/tests` against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”, “Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Prepared element parity (2026-12-07)

Evidence: `grid_field` reports only fields given to the constructor (`01_core/src/compiler/stdlib/layout/grid.rs:388` at base); vanilla materializes `set table` values and defaults into the table a show rule receives (measured `#set table(columns: (10pt, auto))` → `columns: (0% + 10pt, auto)`, `rows: ()`, `column-gutter: ()`, `row-gutter: ()`, `inset: 0% + 5pt`, `align: auto`, `fill: none`, `stroke: stroke()`). Decided behavior: `prepared_table_fields` returns every table field in declaration order: the constructor value, else the `table.*` style value (tracks and gutters cast as for the constructor, `gutter` feeding both gutters), else the default. `grid_field` and `grid_fields` keep their meaning.

Measurement, provenance and the field sets are recorded in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (same section): vanilla prepares an element before its show rule (`lab/typst-original/crates/typst-realize/src/lib.rs:353–402`, `:540–600`); at base `1417721e0f262903ace6f9f40c07709a237f250b` Tekt passed the bare located node (`01_core/src/compiler/eval/rules/apply.rs:661`).

Approved on 2026-12-07 (“Aprovar e seguir”): vanilla-parity correction of prepared elements in show rules without a pipeline phase change.

## Grid cell realization parity (2026-12-07)

**Measurement.** Vanilla `grid.cell` fields read in declaration order `body`, `x`, `y`, `colspan`, `rowspan`, `inset`, `align`, `fill`, `stroke`, `breakable`, and a resolved cell shows every one of them; sides that are all equal read as one value, otherwise as a dictionary of `left`, `top`, `right`, `bottom` (`lab/typst-original/crates/typst-library/src/layout/sides.rs:206–231`). At base `fc94ba378` `grid_cell_fields` (`01_core/src/compiler/stdlib/layout/grid.rs:491`) reported only the fields given, with `stroke` before `inset`; `native_grid` (`:596`) classified a line behind a `ShowRecipe` wrapper as a cell, adding cells vanilla does not have.

**Decided behavior.** `grid_cell_fields` reports, for a cell resolved by `00_nucleo/prompts/core/compiler/realize/grid.md` (same section), every field in vanilla order: `inset` as collapsed sides, `align` or `auto`, `fill` or `none`, `stroke` as each side's own stroke folded over its grid stroke, collapsed; an unresolved cell keeps reporting only its given fields, in vanilla order. `native_grid` classifies each child behind evaluation wrappers: a line, a `table.header` or a `table.footer` is classified bare; a `grid.header` or `grid.footer` keeps the wrappers on each of its parts. Measurement and provenance are recorded in the owner named above.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of grid cell fields without a pipeline phase change.

## Table children in a grid (2026-12-17)

**Measurement.** Vanilla casts each grid child before it builds the grid: `table.cell` fails with "cannot use `table.cell` as a grid cell" and hint "use `grid.cell` instead", and `table.hline`, `table.vline`, `table.header` and `table.footer` fail with their messages and the hints "use `grid.hline` instead", "use `grid.vline` instead", "use `grid.header` instead" and "use `grid.footer` instead", each at the child's argument (`lab/typst-original/crates/typst-library/src/layout/grid/mod.rs:486-500`, `:544-560`). At base `native_grid` (`01_core/src/compiler/stdlib/layout/grid.rs:681`) accepted a `table.cell` as an ordinary cell (`#grid(table.cell[])` compiled, upstream section `layout/grid/cell.typ:table-cell-in-grid`) and reported the four other children without their hint.

**What must hold.** `native_grid` rejects a `table.cell` child with `TableCellAsGridCell` at the child's argument value span, and every rejected table child carries the hint `UseCommandInstead` naming its grid counterpart. Children of `grid.header` and `grid.footer` keep their current rejection.

Provenance: base commit `1768c05d1b` (clean tree), crystalline release product binary SHA-256 `a7c43ad96986c3f085f665d6b650b451b4bf450038cd8e77a3a37d660da3509b` and the pinned vanilla `lab/typst-original/target/release/typst`, probes compiled on 2026-12-17 between 20:40 and 21:15 (UTC−3) in the session scratchpad.

Approved on 2026-12-17 (“E2 (grid)”): vanilla-parity correction of grid cell placement errors and of table children used in a grid, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Relative track sizes (2026-12-18)

**Measurement.** Probes compiled on 2026-12-18 between 19:30 and 20:10 (UTC−3) with the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline product built from base `5d7b3fce3e` (clean tree, release binary SHA-256 `f051c239e4867b8b643a12ad06104f8f0db0b148a975050364cf784f1e1ab97d`), page `width: 120pt, height: auto, margin: 10pt`, PDF word coordinates from `pdftotext -bbox`:

- `grid(columns: (3em, 3em), [A], [B])`: vanilla B at x = 43 (10pt text), crystalline B at x = 10: both columns get zero width, because `parse_track_sizing` keeps only `Length.abs` and drops `em` (`01_core/src/compiler/stdlib/layout/grid.rs:14` at base).
- `grid(rows: (3em, 3em), [A], [B])`: vanilla page height 86, crystalline 20 with no visible word.
- `grid(columns: (50%, 1fr))`: vanilla B at x = 60; with `column-gutter: 10pt` at x = 70; with `(25% + 10pt, 1fr)` at x = 45; inside `box(width: 60pt)` with `(50%, 50%)` at x = 40; `table(columns: (50%, 1fr))` second cell at x = 65. Crystalline omits ratio and relative members (the retained RM1 omission at base `:69–72`, `:131`) and lays out one column.
- `#show grid: set text(6pt)` before `grid(columns: (3em, 3em))`: vanilla B at x = 28, the same as `#set text(6pt)`: `em` resolves with the styles of the laid-out grid, not at the call.
- Rows on a fixed page `height: 100pt, margin: 10pt`: `rows: (50%, auto)` puts B at y = 47.4; after `#v(20pt)` at y = 67.4: the ratio is of the region's full height (80pt), not of the remaining space. On an auto-height page the ratio part of a row is zero (A and B on the same line, page height 27.238).
- `repr(grid(columns: (3em, 50%, 1em + 5%, 2pt)).columns)` is `(0% + 3em, 50% + 0pt, 5% + 1em, 0% + 2pt)`; `repr(grid(rows: (3em, 1fr)).rows)` is `(0% + 3em, 1fr)`.
- `grid(columns: 2, rows: (12pt, 25pt))` with eight cells: vanilla rows start at y = 7.64, 19.64, 44.64, 69.64 (12, 25, 25, 25: the last track repeats); crystalline cycles the tracks (12, 25, 12, 25), page 94 instead of 107.

Vanilla source: `lab/typst-original/crates/typst-library/src/layout/grid/resolve.rs:716–720` and `:1965` (a track past the end is the last given track, `auto` when none), `lab/typst-original/crates/typst-layout/src/grid/layouter.rs:927–929` (a relative column resolves with the grid's styles relative to `regions.base().x`) and `:449` (relative rows). This is language (geometry and `repr` of an accepted value), not mechanics.

**Decided behavior.** `parse_track_sizing` accepts `Length`, `Ratio` and `Relative`: a value with no `em` and no ratio stays `TrackSizing::Fixed` in points; any other becomes `TrackSizing::Relative`. The RM1 omission of ratio and relative tracks ends for grid and table tracks: such members keep their position in the array and a scalar ratio or relative value gives one track. `track_value` reports a relative track as that relative length. Gutters keep their existing relative carrier.

**After.** Product built from the staged index of branch `claude/grid-track-rel` on base `5d7b3fce3e` (exported with `git checkout-index`), release binary SHA-256 `574a93b54fee46c939b67a99a44a9cd759fe61cfabd3aba9f1964ba34ad1a90b`; changed files: `01_core/src/entities/layout_types.rs`, `01_core/src/compiler/eval/observation/geometry.rs`, `01_core/src/compiler/stdlib/layout/grid.rs`, `01_core/src/compiler/layout/grid.rs`, `01_core/src/compiler/layout/grid/{tracks,cell_emission,cell_body}.rs`, `01_core/src/compiler/layout/tests.rs`, `01_core/src/compiler/realize/table_cells.rs` and their nine owners. Every probe above matches vanilla except `rows: (50%, auto)` on an auto-height page, where the zero-height row offsets its cell by the margins exactly as `rows: (0pt, auto)` already did at base (a separate pre-existing defect). Upstream suite runner `lab/results/grid-headers-package-2026-11-26/up2.py` run on 2026-12-18 between 20:09:27 and 20:10:48 (UTC−3): 1202 match (base 1197), 965 visual (973), 109 near (106), no section changed to a worse class; the 51 sections with `em` or `%` tracks went from 51 visual to 43 visual, 3 near and 5 match, and those with vanilla's page count and size from 7 to 27.

Approved on 2026-12-18 (“Pacote 1: trilhas em/%”): vanilla-parity correction of relative grid and table track sizes and of the repetition of the last row track, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

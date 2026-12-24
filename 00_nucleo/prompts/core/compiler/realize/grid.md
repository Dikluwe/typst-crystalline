# L0 — realize/grid
Hash do Código: 94257bc1

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/realize/grid.rs`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132.

## Contract

Prepare a `grid` built by its constructor once, at its insertion point.

- Properties not given in the call take their `set grid` declaration. When any does,
  the grid is rebuilt by its constructor from the merged arguments.
- `fill`, `stroke`, `align` and `inset` given as an array or function apply per cell:
  an array by column, cycling; a function called with the cell's column and row.
  `set grid.cell` declarations apply first. A cell's own value always wins.
- Free slots of the occupied rows become empty cells so that they are painted.
- The result is marked prepared and is not prepared again.

## Acceptance

Unit controls for preparation state; CLI controls for arrays, functions, `set grid`
and `set grid.cell` against the pinned reference.

## Evidence

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Grid lines package

D. A per-cell grid stroke from an array, a function or a sides dictionary becomes the cell grid specification instead of the cell own stroke, so the cell keeps its priority only for strokes it was given. Declared `grid.cell` strokes stay the cell own.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch8` (ADR-0133): a per-cell value of the wrong type is the vanilla `ExpectedFound`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Grid cell realization parity (2026-12-07)

**Measurement.** Vanilla resolves every cell before a `grid.cell` show rule sees it: `x`, `y`, `fill`, `align` (the grid's folded under the cell's per axis), `inset`, `stroke` (the cell's folded over the grid's, every side present) and `breakable` (`lab/typst-original/crates/typst-library/src/layout/grid/resolve.rs:298–371`); a cell is breakable by default when it spans an `auto` row or an `auto` gutter between its rows (`resolve.rs:1946–1990`); each free slot gets an empty cell (`lab/typst-original/crates/typst-library/src/layout/grid/mod.rs:870–880`); the cell's own show pads its body by its inset and aligns it (`lab/typst-original/crates/typst-layout/src/rules.rs:708–731`). At base `fc94ba378` Tekt resolved cells only when a per-cell array or function or a `set grid.cell` existed (`01_core/src/compiler/realize/grid.rs:197`) and never set `x`, `y`, `breakable` or the defaults, so `it.fill`, `it.y`, `it.stroke` and `it.breakable` failed with `field "…" in cell is not known at this point`. Grid children arrive behind evaluation wrappers (`Source`, `ShowRecipe`), so a rule applied to the wrapped cell and again to the cell made for it (`X(X(B))`), and a rule product replacing a cell lost its position.

**Decided behavior.** This supersedes the contract bullets "`fill`, `stroke`, `align` and `inset` given as an array or function apply per cell…" and "Free slots of the occupied rows become empty cells so that they are painted": every grid built by its constructor resolves each cell once at preparation (`prepare`, `Resolver::resolve`): declared `grid.cell` values first (several declared strokes fold, outermost first), then the grid's per-cell arrays and functions, then the cell's own values; then `x`, `y`, `colspan`, `rowspan`, `fill` (default the grid's), `align` (folded per axis with the grid's), `inset` (default the grid's), the grid's per-side stroke as the cell's grid specification and `breakable` (default from `auto` rows and gutters, the last track repeating). A child behind evaluation wrappers is lifted to its cell, the wrappers moving onto its body, so each rule applies once. Grids without row groups add a resolved empty cell for each free slot of the occupied rows; grids with headers or footers resolve in document order, lines keeping their resolved positions and each free slot joining the row group that holds its row. When the ordered result does not place back as computed, or when placement fails without per-cell values, the cells stay as given and layout decides. After realization (`settle`), a rule product that is the cell itself keeps the cell with any styles moved onto its body; any other product becomes the body of the cell at the same position, with zero inset and no alignment, and a resolved cell shown inside it displays as its own show does (body padded by its inset and aligned). A standalone `grid.cell` is unchanged and still reports unknown fields. The scope-out of grid cells in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (“Prepared element parity”) is closed by this section.

**Evidence.** Unit controls `grid_cell_rules_receive_resolved_cells` and `grid_cell_rules_apply_once_per_cell` fail at base (unknown field; `X(A) X(X(B)) X() X()`) and pass after. With the standard test preamble and `--root lab/typst-original/tests`, `layout/grid/cell.typ:grid-cell-show-and-override`, `grid-cell-set`, `layout/grid/positioning.typ:grid-calendar`, `layout/grid/rowspan.typ:grid-rowspan-unbreakable-2` and `layout/grid/stroke.typ:grid-stroke-field-in-show` go from error to success, as in vanilla; no section of `layout/grid/*.typ`, `layout/table.typ`, `pdftags/table.typ`, `styling/show*.typ`, `styling/{fold,set}.typ` or `model/figure.typ` changes status otherwise, and no section vanilla rejects is newly accepted. Remaining render differences (vertical alignment of a product body in `grid-calendar`, line-over-cell-stroke priority, `em` tracks) belong to layout and are not decided here.

Provenance: base commit `fc94ba378` (clean tree, product binary SHA-256 `7aaf513ba0b18065dbd141f5509dc03dedf65cc59897dc3149b9e65396d782ab`) and the uncommitted working tree changing `01_core/src/compiler/realize/{grid,mod,recipes}.rs` and `01_core/src/compiler/stdlib/layout/grid.rs` (release binary SHA-256 `b9e9c9cfcf77dccb300ae040149a2ef7e377d3b7981b1bd0d6ddb391d88a8e60`, 2026-12-07); vanilla `lab/typst-original/target/release/typst` at commit `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, binary SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of grid cell fields without a pipeline phase change.

## Gutters, page breaks and set strokes (2026-12-24)

**Measurement.** Base `2bc3860b57`: of two `set grid(stroke: ..)` only the
later one applied, so a thickness declared after a color drew black, and an
explicit `stroke` argument took no field from the declarations.

**Decided behavior.** The declared grid strokes and then the argument fold side
by side, each keeping the fields it did not specify, and `none` replaces the
side, as `Celled<Sides<..>>` folds in the language. Arrays and functions
replace instead of folding.

Prepared on 2026-12-24 after the user's request (“Corrija”): vanilla-parity correction of grid lines and grid set strokes, without a protected contract or pipeline phase change; reviewed and approved by the user on 2026-12-24 (“Aprovo”).

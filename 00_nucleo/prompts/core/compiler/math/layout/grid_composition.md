# L0 — compiler/math/layout/grid_composition
Hash do Código: e9fad04c

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/math/layout/grid_composition.rs`. Original behavior in `01_core/src/compiler/math/layout/mod.rs:1835-2153` at HEAD `51a027f99`, clean tree, 2026-10-01 00:44:23 UTC. This is internal extraction, not new bilateral parity or performance evidence.

## Contract

Own two-pass math-grid measurement and placement, row and column gaps, alignment-boundary spacing, baseline sequence, synthetic-parenthesis floor and item order. Preserve matrix/cases/multiline callers and static dispatch. Preserve the public contract, pipeline phase, defaults, compatibility and L1 purity.

## Acceptance

The L1 suite, `cargo build` and `crystalline-lint .` must pass; extraction does not imply performance gains.

## Multiline rows without the parenthesis floor (2026-12-18)

**Measurement.** `$ a \ b \ c $` at 10pt, page 120pt wide: the pinned vanilla sets the row baselines at y = 6.36, 19.91 and 30.94 pt (steps 13.55 and 11.03 pt, following the ink of each row), the crystalline at y = 9.42, 25.88 and 42.34 pt (constant step 16.46 pt = 6.5 pt leading + the ascent and descent of a `(`). A single-row `$ x $` has the same height in both (24.53 pt page). In the math suite, removing the floor from multiline rows only moves 23 sections from `visual` to `match` and 2 from `visual` to `near`, with no section leaving `match` (base runner `up2.py` restricted to `math/`).

**Source.** Vanilla lays a multiline item out in `crates/typst-layout/src/math/run.rs:39-67`: each row's height is `measure_row` (`run.rs:150-158`), the maximum ascent and descent of its fragments, and rows are stacked with the leading in between (`run.rs:113-148`). The padding with the ascent and descent of a parenthesis exists only for tables (`crates/typst-layout/src/math/table.rs:68-85`: matrices, vectors and cases). The crystalline applied the matrix floor to multiline rows as well (`grid_composition.rs:81-121` through `layout_grid_boxes`, and the baseline sequence in `grid_composition.rs:302-318`). Classification: language level (the layout of an equation written with `\`), vanilla-parity correction under ADR-0107; under ADR-0127 it changes no protected contract, default, pipeline phase or supported use, so it follows continuous flow.

**What must hold.** Rows of a multiline equation (`layout_grid` and its baseline sequence) take the height of their own cells: no row is raised to the ascent or descent of a synthetic parenthesis, and an empty row contributes nothing beyond the leading. Matrices, vectors and cases keep the parenthesis floor.

Provenance: base commit `5d7b3fce3e` (clean tree), crystalline release product binary SHA-256 `db71029dcbbaa42f464b2509b059811fb63baeef7226bb2ac9ac9d159c0d2633` built from that base and the pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), rendered on 2026-12-18 between 18:30 and 19:20 (UTC−3).

After: uncommitted working tree on base `5d7b3fce3e` changing only `00_nucleo/prompts/core/compiler/math/layout/grid_composition.md` and `01_core/src/compiler/math/layout/grid_composition.rs`; crystalline release product binary SHA-256 `8fab574e2eaf9e838cb02475debeb5a4a1f85301954bb699d4db373e540b623a`, full upstream suite run on 2026-12-18 at 19:48 (UTC−3) against the measurement of `5d7b3fce3e`: 24 sections move from `visual` to `match` (23 in `math/`, plus `layout/list.typ:list-baseline-multiline-math`), `math-accent-align` and `issue-4985-up-tack-is-normal-perp-is-relation` move from `visual` to `near`, and no section leaves `match`. `$ a \ b \ c $` now places its row baselines at the vanilla positions.

Approved on 2026-12-18 (“Pacote A (multilinha)”): vanilla-parity correction of the row heights of multiline equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Line breaks in inline and nested math (2026-12-18)

**Measurement.** `q $x + (a \ b)$ q`: the pinned vanilla stacks two rows, `x+(a` at y = 4.87 pt and `b)` at y = 21.33 pt, with the surrounding `q` on the baseline of the last row (page 41.87 pt); the crystalline drops the line break and sets `x+(ab)` on one line (page 26.83 pt). With `#set text(dir: rtl)`, `q $a \ x y z$ q` places `a` at x = 97.18 pt and `xyz` at x = 86.62 pt in vanilla (rows aligned to the right). Nested in a display equation: `$ x_(a \ b) $` sets the subscript rows at y = 8.42 and 15.10 pt in vanilla and at 11.25 and 17.93 pt in the crystalline; `$ (a \ b)/c $` puts `c` at y = 33.65 pt (page 51.82 pt) in vanilla and at 30.82 pt (page 48.99 pt) in the crystalline; `$ x + sqrt(a \ b) $` keeps `x` at y = 16.92 pt, between the radicand rows (10.78 and 24.33 pt), in vanilla and at 10.78 pt, on the first row, in the crystalline.

**Source.** Vanilla makes any run with a line break a multiline item (`crates/typst-library/src/math/ir/process.rs:41-62`, counting line breaks at `process.rs:198-207`), at every size: an inline equation lays a multiline body out as one frame (`crates/typst-layout/src/math/mod.rs:71-75`). Rows without `&` are placed by the resolved horizontal alignment (`crates/typst-layout/src/math/run.rs:55`, `stack_rows` at `run.rs:136-139`): centre inside a block equation, start (left, or right in right-to-left text) inline. A multiline item sets no baseline unless it is centred (`crates/typst-layout/src/math/mod.rs:521-528`), so its frame's baseline is its bottom edge (`crates/typst-library/src/layout/frame.rs:111-113`); only the radicand and multi-line text are centred, on the math axis (`crates/typst-library/src/math/ir/resolve.rs:324,1238`). The crystalline stacked rows only in block equations (`sequence_composition.rs:26`, `mod.rs:1199`, and the `lr` row views in `delimited.rs:236,260,413`), always centred them, and kept the first row's baseline for nested rows (`grid_composition.rs:247`). Classification: language level (the layout of equations written with `\`), vanilla-parity correction under ADR-0107; under ADR-0127 it changes no protected contract, default, pipeline phase or supported use, so it follows continuous flow.

**What must hold.** A math run with a line break is laid out in rows in inline equations as in block equations, including the `lr` row view. Rows without `&` are centred in a block equation and aligned to the start inline: left, or right when the paragraph direction is right-to-left. The rows of an inline equation and of a nested run with a line break sit on the bottom edge of their frame (baseline at the bottom, no descent); a multiline radicand is instead centred on the math axis. A top-level block equation keeps its first row as baseline. A nested run with `&` but no line break keeps its previous layout (matrix and vector cells place `&` themselves). Not covered: `set align` inside math, which the crystalline does not apply yet, and multi-line text strings.

Provenance: base commit `1d70d7d84c` (clean tree); crystalline release product binary SHA-256 `8fab574e2eaf9e838cb02475debeb5a4a1f85301954bb699d4db373e540b623a`, built from the working tree later committed as `1d70d7d84c` with identical code (only the L0 text and the lineage hash header differ); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); rendered on 2026-12-18 between 19:55 and 20:20 (UTC−3) at 10pt on a 120pt-wide page.

After: uncommitted working tree on base `1d70d7d84c` changing only the six owners of this package and their L0s (`00_nucleo/prompts/core/compiler/math/layout/{grid_composition,sequence_composition,mod,delimited,root}.md`, `00_nucleo/prompts/core/compiler/layout/equation.md` and the matching `.rs` files); crystalline release product binary SHA-256 `d63ebea42fb98b754b6349c4aaadcc6c5003f7717fc89bf3d2e6bd65d43fd031`, rendered on 2026-12-18 at 20:33 (UTC−3). Every measurement above now gives the vanilla positions (`x+(a` / `b)` at 4.87 / 21.33 pt, right-to-left rows at 97.18 / 86.62 pt, subscript rows at 8.42 / 15.10 pt, `c` at 33.65 pt, `x` at 16.92 pt beside a multiline radicand). Full upstream suite against base `1d70d7d84c`: `math-attach-limit` moves from `visual` to `match`, `math-attach-followed-by-func-call` and `math-style` from `visual` to `near`, eight more `visual` sections lose differing pixels or a page-size difference (`math-cases-linebreaks`, `math-mat-semicolon`, `math-mat-linebreaks`, `math-root-large-body`, `math-size`, `math-style-fallback`, `math-style-exceptions`, `math-vec-linebreaks`), and no section leaves `match` or gains differing pixels.

Approved on 2026-12-18 (“Seguir para o pacote B”): vanilla-parity correction of the line breaks of equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Neighbour across empty columns (2026-12-24)

At a `&` boundary of a row, the spacing is measured against the last non-empty part before it (`9 && "dado"` keeps the space before the text). `layout_grid_rows` remains only for the tests that measure grid placement, as `cfg(test)`. See `matrix.md`, section of 2026-12-24.

Approved on 2026-12-24 (“Sim, pacote do alinhamento”): alignment points in matrices, vectors and cases follow vanilla; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## Text with line breaks (2026-12-24)

Measurement (base commit `479fcd45bf`, clean tree; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-24), sections `math-multiline-string`, `math-multiline-string-alignment` and `issue-1948-math-text-break` of the upstream suite: the base draws a string with newlines on one line.

Source: `lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:312-327` (split at newlines, drop one trailing empty line, more than one line becomes centred rows) and `lab/typst-original/crates/typst-layout/src/math/mod.rs:521-528` with `run.rs:43-60` and `:113-148` (baseline at half height plus the axis; paragraph leading, 0.25em in scripts).

Classification: language (visible lines).

What must hold: `\r\n` counts once; lines are centred on each other and stacked by the extent of their ink with the leading between them; the whole is centred on the math axis.

Limits: the lines stay centred even where an alignment is set on the equation.

Approved on 2026-12-24 (“Sim, pacote das quebras”): text with line breaks in math follows vanilla; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## Operators next to an alignment point (2026-12-24)

Multiline equations class and space each row with `promote_across_points` and `space_boundary`. See `matrix.md`, section of 2026-12-24.

Approved on 2026-12-24 (“Sim”, to the operator spacing package): operators next to `&` are classed and spaced as in vanilla; reviewed and approved by the user on 2026-12-24 (“Aprovo”).

## Rows stack by signed descent (2026-12-26)

**Measurement.** Measured 2026-12-26 on `f73c14da38` (clean tree) against the
pinned vanilla (`e36333ee02be2066…`), 10pt text. A multiline equation with a row
made only of signs above the baseline is taller here: `$ a \ - $` and
`$ - \ a $` 2.5pt, `$ - \ - $` 4.5pt. The suite sections
`math-stretch-nested`, `math-stretch-lr-nested-horizontal` and
`issue-4187-alignment-point-affects-row-height` differ in size for this reason.

**Vanilla source.** `typst-layout/src/math/run.rs:150-158`: a row takes the
largest ascent and the largest descent of its fragments, signs kept, and
`stack_rows` adds both to the height.

**Classification.** Language: where lines and following content stand
(ADR-0107). Parity correction, continuous flow (ADR-0127).

**What must hold.** Outside matrices, a row's descent is the largest descent of
its non-empty cells, and a cell made only of glyphs set on the baseline, all of
them above it, contributes its negative descent. This replaces the limit recorded
on 2026-12-25 about lines of a multiline equation.

**Limits.** Matrix and `cases` rows keep a floor of zero and the parenthesis
floor. A numerator or denominator still reserves the space down to the baseline.

Prepared on 2026-12-26; reviewed and approved by the user on 2026-12-28 (“Sim, aprovo”).

## Rows of a display run (2026-12-31)

`layout_run_rows` returns the same box and baselines as `layout_grid_with_baselines`, plus the item end, ascent and descent of each row, taken from the row's cells before placement.

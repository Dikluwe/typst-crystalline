# L0 — compiler/math/layout/grid_composition
Hash do Código: 392bce17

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

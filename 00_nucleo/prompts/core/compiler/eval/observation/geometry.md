# L0 — compiler/eval/observation/geometry
Hash do Código: 407a70f7

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/eval/observation-relation.toml sha256:6f6d86b0ee72d314a84d86b12f9524b2959e075b29f99fcf6d2de9f30a4b338a

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/eval/observation/geometry.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Source evidence

The current exclusive consumer defines the following owned boundaries:

- `01_core/src/compiler/eval/observation/geometry.rs:11` — `impl ObservationEq for crate::entities::layout_types::Align2D {`.
- `01_core/src/compiler/eval/observation/geometry.rs:19` — `impl ObservationEq for crate::entities::layout_types::HAlign {`.
- `01_core/src/compiler/eval/observation/geometry.rs:45` — `impl ObservationEq for crate::entities::layout_types::VAlign {`.
- `01_core/src/compiler/eval/observation/geometry.rs:63` — `impl ObservationEq for crate::entities::color::SpotColorant {`.

## Contract

Own observation of geometry, alignment, relative/absolute measures, colors,
paints, strokes, paths, gradients and tilings by variant and causal fields.
Do not rasterize, normalize units, resolve layout or replace language equality.
Delegate IEEE-bit float comparison to the observation hub. Early and late
covered differences produce Different without rendering.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Grid lines package

Observe `CellStrokes` by its own and grid per-side specifications.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.


## Shape field and block stroke parity (2026-12-08)

Measurement: at HEAD `4d4a2d50d` (clean tree) the base release binary and the vanilla oracle `lab/typst-original/target/release/typst` (pin in `lab/parity/vanilla.json`) ran every section of visualize/*.typ, layout/container.typ, styling/*.typ, layout/flow/*.typ and layout/table.typ with the shared test preamble. Only `visualize/stroke.typ` `stroke-fields-complex` (`shape does not have field "stroke"`) and `styling/show.typ` `show-selector-where` (`unexpected key "left"`) differed among the sections this package concerns. Base `observation/geometry.rs:215-235` related every Stroke field; the new `dash_em` carrier of `entities/geometry.rs` must be related too.

What must hold: Stroke observation compares `dash_em` with the other fields, so strokes that differ only in an em dash length are different.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of shape fields and block strokes without a pipeline phase change.

## Relative track sizes (2026-12-18)

The observation relation of `TrackSizing` compares two `Relative` tracks by their relative length and reports a `Relative` track as different from every other variant.

Measurement, vanilla source and the full decision are in `00_nucleo/prompts/core/compiler/stdlib/layout/grid.md` (section “Relative track sizes (2026-12-18)”).

Approved on 2026-12-18 (“Pacote 1: trilhas em/%”): vanilla-parity correction of relative grid and table track sizes and of the repetition of the last row track, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

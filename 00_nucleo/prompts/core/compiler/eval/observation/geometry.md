# L0 — compiler/eval/observation/geometry
Hash do Código: 829a2b33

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

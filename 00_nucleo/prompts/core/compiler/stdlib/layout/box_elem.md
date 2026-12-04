# L0 — stdlib/layout/box_elem — box
Hash do Código: d22fa041

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/set/declared-properties.toml sha256:f6c29c882bcf71b8a9c01b5821c5de90850ae02f92c81cc18162cdfd6299a5db

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/box_elem.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` contains this family's logic in `01_core/src/compiler/stdlib/layout.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical decisions, measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/layout.md`.

## Language contract

box preserves sizing, width_fraction, height, inset/outset, baseline, radius, fill, clip and stroke with existing defaults. width_fraction provenance is retained in the archived original for this owner.

Extraction preserves signatures, function identity, syntax, morphology, errors and validation precedence. The hub and registry continue to forward calls statically without duplicating algorithms. Preserve public contracts, default behavior and pipeline phase.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity is at the language level under ADR-0107/0108; mechanics may diverge. Preserve exclusive ownership under ADR-0129/0130.

## Approved shapes package

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/shapes-package-2026-11-24.pt-BR.md`.
Parse through one function shared by the constructor and declarations. Keep relative
parts of width, height, inset, outset and baseline, an aligned baseline, per-side and
dictionary strokes, and the lexical named arguments. `auto` sizes equal omission.
Gradient and tiling paint stay rejected here and warn in set. Own the pure projection
that applies declarations and resolves relative parts against given region sizes.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `box` reports `ExpectedFound`, `UnexpectedArgument`, `UnexpectedNamedArgument`, `ExpectedTopHorizonBottomFound` and `NegativeUnsupported` as keyed messages. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/layout/box_elem.rs:289-300` accepted only a color fill. Vanilla `lab/typst-original/crates/typst-library/src/layout/container.rs:84` has `fill: Option<Paint>`. Probe: `#box(fill: gradient.linear(red, blue))[x]`, suite `visualize/tiling.typ:tiling-small`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** The fill is any paint through the shared `parse_paint`.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

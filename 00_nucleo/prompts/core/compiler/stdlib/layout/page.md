# L0 — stdlib/layout/page — page e geometria
Hash do Código: 57240aa4

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/page.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` contains this family's logic in `01_core/src/compiler/stdlib/layout.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical decisions, measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/layout.md`.

## Language contract

page preserves paper, flipped, binding, margins, canvas, numbering and named-argument validation. Positional paper and horizontal binding helpers preserve their Boolean decisions.

Extraction preserves signatures, function identity, syntax, morphology, errors and validation precedence. The hub and registry continue to forward calls statically without duplicating algorithms. Preserve public contracts, default behavior and pipeline phase.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity is at the language level under ADR-0107/0108; mechanics may diverge. Preserve exclusive ownership under ADR-0129/0130.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `page` reports keyed messages with the vanilla accepted types (`ExpectedFound`, `Expected` for an unknown paper size, `UnexpectedKeyValid` for margin and bleed keys, `InsideOutsideExclusive`, `NumberMustBePositive`, `ExpectedTopBottomFound`, `MissingArgument`, `UnexpectedArgument`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/layout/page.rs:262-269,300-312` rejected `auto` inside a margin dictionary (`expected relative length, found auto`). Vanilla `lab/typst-original/crates/typst-library/src/layout/page.rs:168` takes `Margin<Smart<Rel<Length>>>`. Probe: `#page(margin: (top: 10pt, rest: auto))[x]`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** An `auto` side in the margin dictionary is the automatic margin.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

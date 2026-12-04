# L0 — stdlib/layout/spacing — spacing and line breaks
Hash do Código: 3cf47ecf

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/spacing.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` contains this family's logic in `01_core/src/compiler/stdlib/layout.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical decisions, measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/layout.md`.

## Language contract

h/v preserve fraction, length, weak and validation; linebreak preserves justify, arity and the resulting content element.

Extraction preserves signatures, function identity, syntax, morphology, errors and validation precedence. The hub and registry continue to forward calls statically without duplicating algorithms. Preserve public contracts, default behavior and pipeline phase.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity is at the language level under ADR-0107/0108; mechanics may diverge. Preserve exclusive ownership under ADR-0129/0130.

## Layout family package

`v(fr)` is a fractional block without spacing; `v` accepts negative amounts. `h` keeps rejecting them.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `h`, `v` and `linebreak` report `ExpectedFound`, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument` and `NegativeUnsupported` as keyed messages. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/layout/spacing.rs:51-56` rejected a negative `h` amount after truncating the ratio of a relative length, so `h(100% - 3.1em)` failed with `negative values are not supported for amount`. Vanilla `lab/typst-original/crates/typst-library/src/layout/spacing.rs:37` accepts the relative length.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** A relative amount with a nonzero ratio is not rejected for its truncated absolute part; the existing rejection of plainly negative `h` lengths is unchanged.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

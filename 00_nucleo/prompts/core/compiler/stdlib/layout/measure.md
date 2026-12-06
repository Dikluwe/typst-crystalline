# L0 — stdlib/layout/measure — layout e measure
Hash do Código: 475d632b

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/measure.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` contains this family's logic in `01_core/src/compiler/stdlib/layout.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical decisions, measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/layout.md`.

## Language contract

extract_measure_body preserves body selection; layout preserves the callback; measure keeps isolated measurement in its existing phase and preserves the language value/diagnostic.

Extraction preserves signatures, function identity, syntax, morphology, errors and validation precedence. The hub and registry continue to forward calls statically without duplicating algorithms. Preserve public contracts, default behavior and pipeline phase.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity is at the language level under ADR-0107/0108; mechanics may diverge. Preserve exclusive ownership under ADR-0129/0130.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `measure` reports `ExpectedFound`, `MissingArgument`, `UnexpectedArgument` and `UnexpectedNamedArgument`; an indirect call of `layout` or `measure` reports the Crystalline-only `LayoutCalledIndirectly` or `MeasureCalledIndirectly`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Layout feature parity (2026-12-06)

**Measurement.** Vanilla `measure` has the named parameters `width` and `height` (`lab/typst-original/crates/typst-library/src/layout/measure.rs:62-75`); Crystalline rejected every named argument.

**Decided behavior.** `extract_measure_body` accepts `width` and `height` (`01_core/src/compiler/stdlib/layout/measure.rs:28`) and still rejects other named arguments.

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

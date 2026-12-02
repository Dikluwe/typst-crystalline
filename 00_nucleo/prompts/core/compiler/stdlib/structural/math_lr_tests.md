# L0 — core/compiler/stdlib/structural/math_lr_tests
Hash do Código: 1ea2b1fc

Layer: L1 (test-only)
Exclusive consumer: `01_core/src/compiler/stdlib/structural/math_lr_tests.rs`

## Evidence and classification

The consumer's `@prompt` at `01_core/src/compiler/stdlib/structural/math_lr_tests.rs:2` establishes this exclusive ownership. Implementation inspection is not a new bilateral parity measurement; original historical qualifications remain in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Test obligations

Verify public math.lr; zero/one/many positionals create Content::MathLr and canonical body, with mathematical commas for multiple inputs preserving order. Relative size preserves value/presence including explicit 100%; repr lr(size?, body: ...) and cascade do not fabricate fields. Nested lr preserves identity and ObservationEq distinguishes size. Boundary class inherits body; explicit size wins cascade, omitted inherits it; geometric short-fall is exactly 0.1em for percentage/em routes. Integer body, invalid size, unknown named, body: and duplicates fail closed. Equality/walkers preserve and distinguish body/size/presence; mechanical MathDelimited remains a distinct variant. Missing identity, build failure, timeout or opaque observation is Unknown, not success. Own tests only.

## Limits

Preserve existing public observations and metadata. This documentary revision does not authorize productive-code, test-code, signature, default, pipeline-phase or compatibility changes. Respect exclusive ownership and pinned shared claims under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

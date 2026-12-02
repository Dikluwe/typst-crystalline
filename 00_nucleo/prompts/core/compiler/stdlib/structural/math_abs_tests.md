# L0 — core/compiler/stdlib/structural/math_abs_tests
Hash do Código: 0b9e1926

Layer: L1 (test-only)
Exclusive consumer: `01_core/src/compiler/stdlib/structural/math_abs_tests.rs`

## Evidence and classification

The consumer's `@prompt` at `01_core/src/compiler/stdlib/structural/math_abs_tests.rs:2` establishes this exclusive ownership. Implementation inspection is not a new bilateral parity measurement; original historical qualifications remain in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Test obligations

Verify public math.abs and exactly one content-convertible positional creating Content::MathLr. Missing/extra/body:/unknown named/Int fail closed. Body is exactly the morphology sequence "|", body, "|", preserving nesting without MathDelimited conversion. none/Str/Symbol/located content/spreads follow general casts. Relative size preserves value/presence including explicit 100%. repr projects lr(size?, body: sequence([|], ..., [|])) while the public function is named abs. Carrier .func() remains lr; body is always projected and size only when explicit. Bare/qualified routes share the builder, evaluate each occurrence once and preserve diagnostics/carrier. Cascade, 0.1em short-fall, layout/equality/walkers retain the MathLr expectations of `00_nucleo/prompts/core/compiler/stdlib/structural/math_lr_tests.md`. Own tests only.

## Limits

Preserve existing public observations and metadata. This documentary revision does not authorize productive-code, test-code, signature, default, pipeline-phase or compatibility changes. Respect exclusive ownership and pinned shared claims under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

# L0 — core/compiler/stdlib/structural/math_mid_tests
Hash do Código: fce0a8e8

Layer: L1 (test-only)
Exclusive consumer: `01_core/src/compiler/stdlib/structural/math_mid_tests.rs`

## Evidence and classification

The consumer's `@prompt` at `01_core/src/compiler/stdlib/structural/math_mid_tests.rs:2` establishes this exclusive ownership. Implementation inspection is not a new bilateral parity measurement; original historical qualifications remain in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Test obligations

Verify public math.mid; exactly one content-convertible positional creates Content::MathMid. Missing/extra positional, body:, unknown named and Int fail closed; none/Str/Symbol/located content/canonical spreads follow general casts/expansion. repr always mid(body: ...), including empty/nested values. Equality/ObservationEq/plain_text/map_content preserve identity/body; map_text is terminal. Boundary/effective item class is Relation. Outside lr retain natural body size; in nearest lr every stretchable body delimiter uses that group's vertical target and 0.1em short-fall; inner lr blocks the outer target. Non-locatable and terminal in the declared approximate walkers. Own tests only.

## Limits

Preserve existing public observations and metadata. This documentary revision does not authorize productive-code, test-code, signature, default, pipeline-phase or compatibility changes. Respect exclusive ownership and pinned shared claims under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

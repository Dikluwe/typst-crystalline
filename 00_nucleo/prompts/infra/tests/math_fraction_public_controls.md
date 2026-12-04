# L0 — Public math fraction integration controls
Hash do Código: 3b0873d5

**Layer:** L3 (integration tests)
**Exclusive consumer:** `03_infra/tests/math_fraction_public_controls.rs`

## Current evidence

- `03_infra/tests/math_fraction_public_controls.rs:84`, `:101`, `:129`, `:164` — retained route, diagnostic, MATH and binomial controls.
- `03_infra/fixtures/fonts/NewCMMath-Book.otf` — the MATH fixture.
- `00_nucleo/prompts/infra/tests/math_fraction_representation_provenance.md` — the distinct repr/causal-state observer owner.

These are current local source anchors, not a new upstream parity measurement.

## Contract

Own the retained controls: public bare/slash/qualified route convergence, all sixteen attributable signature negatives, productive MATH extraction and binom isolation. Do not infer expected language behavior by inspecting the candidate implementation.

Valid fraction routes retain their shared semantics and route-specific slash provenance. binom does not inherit frac style or acquire a fraction bar/slash. FontBookMetrics must extract fixture skewed gaps 96/350, preserving present zero independently in each entry. Direct ttf-parser reads are fixture controls, not substitutes for productive extraction.

Decoded public repr/style-cascade observation and num/den causal parenthesis bits are owned by `00_nucleo/prompts/infra/tests/math_fraction_representation_provenance.md`, not duplicated in this suite. Both suites are necessary to cover their distinct observables. No SVG byte/source-spelling equivalence or general mathematical-engine equivalence is authorized.

## Verification boundary

Failures, timeouts and unreadable observations are Unknown and block acceptance. Existing test names and fixture cases remain unchanged.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch3` (ADR-0133): the diagnostics of `math.frac` are keyed messages, so this test describes each diagnostic as `Key(args)` instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

The test helpers that render a keyed message as `Key(args)` cover the new `MessageArg::QuotedAnd` argument, and the tests that asserted syntax errors as text (`External(duplicate argument: x)`, `no text within stars`) assert their keys (`DuplicateArgument(x)`, `NoTextWithinStars`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `finalC`: The tests read a message through `Message::debug_description`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Removal of unused production code (L3 package A)

The test compiled through `compile_to_html_string_with_features`, which was removed from `03_infra/src/pipeline/html.rs` (owner `infra/pipeline/html.md`; no production caller). It now calls `compile_to_html_string_with_features_and_serialization` with the same world, source and features plus `HtmlSerializationMode::Crystalline`; assertions are unchanged.

Approved on 2026-12-03 (“Aprovo A”).

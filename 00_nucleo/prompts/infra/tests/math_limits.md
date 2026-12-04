# L0 — Public math limits integration tests
Hash do Código: 0d908c44

**Layer:** L3 (integration tests)
**Exclusive consumer:** `03_infra/tests/math_limits.rs`

## Current evidence

- `03_infra/tests/math_limits.rs` — public limits/scripts cases.
- `00_nucleo/prompts/core/compiler/stdlib/structural/math.md`, `00_nucleo/prompts/core/compiler/eval/math.md` and `00_nucleo/prompts/core/compiler/eval/repr.md` — productive owners observed by the test.

These are current local source anchors, not a new upstream parity measurement.

## Contract

Bare syntax and qualified math.limits calls converge in public repr for omitted inline, inline:true and inline:false, preserving explicit presence of the default. Qualified calls retain all five existing signature diagnostics. Bare and qualified scripts remain convergent and do not acquire a named inline parameter.

Use HTML only to expose the public string. DOM structure, bytes, fonts and HTML rendering are not acceptance. Failure, ambiguous or unreadable output receives no credit. No productive or external-artifact contract is owned by this test.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch3` (ADR-0133): the diagnostics of `math.limits` are keyed messages, so this test describes each diagnostic as `Key(args)` instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

The test helpers that render a keyed message as `Key(args)` cover the new `MessageArg::QuotedAnd` argument, and the tests that asserted syntax errors as text (`External(duplicate argument: x)`, `no text within stars`) assert their keys (`DuplicateArgument(x)`, `NoTextWithinStars`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `finalC`: The tests read a message through `Message::debug_description`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Removal of unused production code (L3 package A)

The test compiled through `compile_to_html_string_with_features`, which was removed from `03_infra/src/pipeline/html.rs` (owner `infra/pipeline/html.md`; no production caller). It now calls `compile_to_html_string_with_features_and_serialization` with the same world, source and features plus `HtmlSerializationMode::Crystalline`; assertions are unchanged.

Approved on 2026-12-03 (“Aprovo A”).

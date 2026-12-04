# L0 — Public math root integration tests
Hash do Código: 97dbd13e

**Layer:** L3 (integration tests)
**Exclusive consumer:** `03_infra/tests/math_root.rs`

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9

## Current evidence

- `03_infra/tests/math_root.rs:59`, `:68`, `:80`, `:97` — root convergence, index states, diagnostics and sqrt controls.
- `00_nucleo/prompts/core/entities/elements/math_root.md` and `00_nucleo/prompts/core/compiler/eval/math.md` — observed productive contracts.

These are current local source anchors, not a new upstream parity measurement.

## Contract

Own only the public integration test, not pipeline implementation. Compile real programs to prove causal/morphological convergence between root(3, x) and math.root([3], [x]). Distinguish absent sqrt index, explicit none and empty index. Preserve the existing eight public negative diagnostic cases in the consumer.

Bare sqrt and math.sqrt remain controls with absent index/false explicit-presence state, without inventing explicit index:none. Keep route-specific children: qualified [x] is Text content, while bare x is now native Symbol under the approved batch E declaration. Both represent as [x]; the differing element identity remains observable. Convergence means the same causal state and square-root semantics without collapsing those native variants.

Use isolated temporary worlds. Identity errors, timeout, crash, OOM, truncated output or ambiguous extraction are Unknown and block acceptance. Do not turn such outcomes into evidence of parity.

## Verification boundary

The prompt's missing legacy code-seal metadata is recorded in `lab/results/construction/diagnostics/sanitization-infra-wiring-history.md`; sanitation does not invent a seal or alter the test header.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
The pinned oracle and candidate1 math_root failure show that bare sqrt now retains a native Symbol x, with repr [x]. Update that representation expectation only; absent-index state, qualified Text morphology and all diagnostics remain controls.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch3` (ADR-0133): the diagnostics of `math.root` are keyed messages, so this test describes each diagnostic as `Key(args)` instead of reading `.message`; the bare `root(x)` form still reports text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch6` (ADR-0133): the tests of this unit assert the keyed messages (`Key(args)`) of the eval `bindings`, `call_dispatch` and `math` migration instead of their former English text; no production message of this unit changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

The test helpers that render a keyed message as `Key(args)` cover the new `MessageArg::QuotedAnd` argument, and the tests that asserted syntax errors as text (`External(duplicate argument: x)`, `no text within stars`) assert their keys (`DuplicateArgument(x)`, `NoTextWithinStars`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `finalC`: The tests read a message through `Message::debug_description`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Removal of unused production code (L3 package A)

The test compiled through `compile_to_html_string_with_features`, which was removed from `03_infra/src/pipeline/html.rs` (owner `infra/pipeline/html.md`; no production caller). It now calls `compile_to_html_string_with_features_and_serialization` with the same world, source and features plus `HtmlSerializationMode::Crystalline`; assertions are unchanged.

Approved on 2026-12-03 (“Aprovo A”).

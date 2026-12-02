# L0 — compiler/stdlib/tests/math
Hash do Código: 3179baad

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/math.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the math regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch4`: the tests of this owner read the diagnostics of `panic`, `assert` and the other migrated stdlib functions through `described`, and assert their key and arguments instead of their text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

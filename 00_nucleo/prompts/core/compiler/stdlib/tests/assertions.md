# L0 — compiler/stdlib/tests/assertions
Hash do Código: 616da0b1

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/assertions.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the assertions regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the tests of this owner read the diagnostics of `panic`, `assert` and the other migrated stdlib functions through `described`, and assert their key and arguments instead of their text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

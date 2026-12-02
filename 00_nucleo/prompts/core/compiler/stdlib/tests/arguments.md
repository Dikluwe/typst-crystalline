# L0 — compiler/stdlib/tests/arguments
Hash do Código: 0b6a2cc9

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/arguments.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the arguments regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Diagnostic catalog migration (ADR-0133)

The tests of this owner read keyed diagnostics through the test helper `described`; no message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

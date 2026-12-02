# L0 — compiler/stdlib/tests/bibliography
Hash do Código: e170d3ad

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/bibliography.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the bibliography regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Diagnostic catalog migration (ADR-0133)

A path read error comes from `read_path_value` as a keyed diagnostic (`ExpectedFound` or `External`); this owner only places it at the call span. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

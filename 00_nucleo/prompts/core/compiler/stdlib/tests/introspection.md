# L0 — compiler/stdlib/tests/introspection
Hash do Código: 80f32b08

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/introspection.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the introspection regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Locatable selectors of locate and query (2026-12-12)

**What must hold.** The `query` and `locate` tests of this owner call them in a known context and pass element functions, labels or selectors instead of strings; a string is refused as text that is not locatable, and `locate` reports a missing or repeated target instead of `none` (`compiler/stdlib/foundations/query.md`, same date, with the measurement).

Approved on 2026-12-12 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of the locatable selectors of locate and query; reviewed and approved by the user on 2026-12-12 (“Sim, aprovo”).

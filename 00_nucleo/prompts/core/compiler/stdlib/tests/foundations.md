# L0 — compiler/stdlib/tests/foundations
Hash do Código: 40b10b10

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/foundations.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the foundations regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla `lab/typst-original/crates/typst-library/src/foundations/repr.rs:56-84` (`format_int_with_base`) writes a negative number with the minus sign U+2212; `str(-255, base: 16)` gives `−ff` in vanilla and `-ff` in the crystalline base (`p495_str_base_negativo`).

Provenance: base commit `9e1942291` (clean tree); measured against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline binaries built from that commit and from the uncommitted working tree of this package.

**Decided behavior.** `p495_str_base_negativo` expects `\u{2212}ff`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

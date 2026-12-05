# L0 — compiler/stdlib/tests/layout_spacing
Hash do Código: 5444a575

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/layout_spacing.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the layout_spacing regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Argument and value parity (2026-12-05)

**Measurement.** `native_h_rejeita_amount_negativo` (`01_core/src/compiler/stdlib/tests/layout_spacing.rs:376-387` at the base) asserted the crystalline-only rejection of `h(-1pt)`; vanilla accepts it (`lab/typst-original/crates/typst-library/src/layout/spacing.rs:37`; `layout/transform.typ:transform-tex-logo`).

**Decided behavior.** The test becomes `native_h_aceita_amount_negativo` and asserts acceptance.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

# L0 — compiler/stdlib/tests/eval
Hash do Código: 551b188e

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/eval.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the eval regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the tests of this unit assert the keyed messages (`Key(args)`) of the eval `bindings`, `call_dispatch` and `math` migration instead of their former English text; no production message of this unit changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Script-evaluation parity (2026-12-05)

**Measurement.** `#show raw: it => eval("[" + it.text + "]")` over a block calling `move` failed with `unknown variable` in crystalline and compiles in vanilla (`foundations/eval.typ:eval-in-show-rule`): the closure runs with an `EvalContext` whose builtin graph is unresolved and `Scopes` without a base.

Provenance: base commit `9e1942291`; probe compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with crystalline release binaries built from the uncommitted working tree of this package before and after the fix.

**Decided behavior.** `script_evaluation_eval_without_resolved_library_sees_stdlib` calls `native_eval` with `EvalContext::new()` and `Scopes::new(None)` and expects `upper("a") + str(type(move(dy: 1pt)[x]))` to give `"Acontent"`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

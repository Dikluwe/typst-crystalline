# L0 — compiler/eval/bindings/value_methods/counter
Hash do Código: 51467199

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/eval/bindings/value_methods/counter.rs`. Internal extraction measured at HEAD `ce27af795` with a clean tree at 2026-09-30 23:12:44 UTC. The source is this unit's parent consumer; extraction is neither a bilateral parity measurement nor performance evidence.

The extracted logic was in `01_core/src/compiler/eval/bindings/value_methods.rs:256-627` at the indicated HEAD. This is an internal behavior extraction, not a new parity decision.

## Contract

Own Counter instance and static method adapters, display argument validation and label syntax preservation. Preserve argument order, spans and counter observations. Preserve the public contract, pipeline phase, default behavior and compatibility.

## Acceptance

L1 tests, `cargo build` and `crystalline-lint .` must pass. Do not infer performance gains from structural separation.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the diagnostics of this unit (variable and field access, destructuring, method dispatch, counter/state/selector/color methods, element `where`) are keyed messages, with the vanilla English text measured on the pinned binary; text from outside the compiler is carried as `External`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Invalid values at evaluation (2026-12-11)

**Measurement.** Base `bdda106e1` (clean tree; release binary equivalent to it, SHA-256 `ce26244fedc02976432a7ddcfa1687f5ba4a7137ffd57ea5c0b1322414fd88d8`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-11, comparing acceptance, message, hints and position. `counter(..).at(<label>)` outside of a context was accepted, and a string was taken as a label name. Vanilla needs a context to resolve the selector (`lab/typst-original/crates/typst-library/src/introspection/counter.rs:455-466`).

**Decided behavior.** `at`, as a method and in its static form, checks the argument first: a string is `TextNotLocatable` and a wrong type `ExpectedFound`, both at the argument. A valid selector then needs a context (`ContextRequired`) before its label is looked up. `counter.display(at:)`, which only crystalline has, is unchanged.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of invalid values at evaluation; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

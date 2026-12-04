# L0 — compiler/eval/bindings/value_methods/counter
Hash do Código: d978b84d

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/eval/bindings/value_methods/counter.rs`. Internal extraction measured at HEAD `ce27af795` with a clean tree at 2026-09-30 23:12:44 UTC. The source is this unit's parent consumer; extraction is neither a bilateral parity measurement nor performance evidence.

The extracted logic was in `01_core/src/compiler/eval/bindings/value_methods.rs:256-627` at the indicated HEAD. This is an internal behavior extraction, not a new parity decision.

## Contract

Own Counter instance and static method adapters, display argument validation and label syntax preservation. Preserve argument order, spans and counter observations. Preserve the public contract, pipeline phase, default behavior and compatibility.

## Acceptance

L1 tests, `cargo build` and `crystalline-lint .` must pass. Do not infer performance gains from structural separation.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the diagnostics of this unit (variable and field access, destructuring, method dispatch, counter/state/selector/color methods, element `where`) are keyed messages, with the vanilla English text measured on the pinned binary; text from outside the compiler is carried as `External`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

# L0 — compiler/eval/math/native_dispatch
Hash do Código: 1ed4b7ee

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/eval/math/native_dispatch.rs`. The original logic was in `01_core/src/compiler/eval/math/expression_call.rs:181-766` at HEAD `4e2a321ce`, clean tree, 2026-09-30 23:49:20 UTC. This is internal extraction; inspection is neither new parity evidence nor a performance measurement.

## Contract

Own exhaustive static dispatch for recognized bare math function names. Delegate scripts/limits/attach syntax to `00_nucleo/prompts/core/compiler/eval/math/native_attachments.md`. Delegate over/under decoration and vector constructors to `00_nucleo/prompts/core/compiler/eval/math/native_decorations.md`. Preserve constructor validation, argument order, span and morphology. Delegate unrecognized/global/symbol behavior to call_fallback without changing precedence. Preserve public contracts, pipeline phase, defaults, compatibility, static dispatch and L1 purity.

## Acceptance

L1 tests, `cargo build` and `crystalline-lint .` must pass. Do not infer performance gains.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the diagnostics of this unit (math arguments, delimiters, `scripts`/`limits`/`sqrt`/`root`/`floor`/`ceil`/`norm`/`bar` arity, unknown math variables and their hints, symbol deprecation warnings) are keyed messages, with the vanilla English text measured on the pinned binary; the deprecation text of a symbol is carried as `External`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

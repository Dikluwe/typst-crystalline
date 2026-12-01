# L0 — compiler/eval/math/native_decorations
Hash do Código: d4931732

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/eval/math/native_decorations.rs`. Original behavior in `01_core/src/compiler/eval/math/native_dispatch.rs:338-452` at HEAD `51a027f99`, clean tree, 2026-10-01 00:44:23 UTC. This is internal extraction, not new bilateral parity or performance evidence.

## Contract

Own the recognized over/under decoration and vec mathematical call family. Preserve name-specific constructor, argument order, style defaults, spans, output morphology and exact fallback boundary. Preserve the public contract, pipeline phase, defaults, compatibility and L1 purity.

## Acceptance

The L1 suite, `cargo build` and `crystalline-lint .` must pass; extraction does not imply performance gains.

## Math calls package

The syntactic `vec` casts each positional child to content as the language does: content, string, symbol and none are accepted; any other value fails with `expected content, found TYPE` at the child.

Approved on 2026-12-01 (“Aprovo A–D”): `00_nucleo/diagnostics/math-calls-package-2026-12-01.pt-BR.md`.

# L0 — compiler/eval/math/native_decorations
Hash do Código: 867d2aab

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/eval/math/native_decorations.rs`. Original behavior in `01_core/src/compiler/eval/math/native_dispatch.rs:338-452` at HEAD `51a027f99`, clean tree, 2026-10-01 00:44:23 UTC. This is internal extraction, not new bilateral parity or performance evidence.

## Contract

Own the recognized over/under decoration and vec mathematical call family. Preserve name-specific constructor, argument order, style defaults, spans, output morphology and exact fallback boundary. Preserve the public contract, pipeline phase, defaults, compatibility and L1 purity.

## Acceptance

The L1 suite, `cargo build` and `crystalline-lint .` must pass; extraction does not imply performance gains.

## Math calls package

The syntactic `vec` casts each positional child to content as the language does: content, string, symbol and none are accepted; any other value fails with `expected content, found TYPE` at the child.

Approved on 2026-12-01 (“Aprovo A–D”): `00_nucleo/diagnostics/math-calls-package-2026-12-01.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the diagnostics of this unit (math arguments, delimiters, `scripts`/`limits`/`sqrt`/`root`/`floor`/`ceil`/`norm`/`bar` arity, unknown math variables and their hints, symbol deprecation warnings) are keyed messages, with the vanilla English text measured on the pinned binary; the deprecation text of a symbol is carried as `External`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Option contents (2026-12-11)

**What must hold.** A named option of `vec(..)` is reported at the span of its value, as the pinned vanilla does, and no longer at the call; measured with `vec(1, 2, delim: ..)` in `compiler/stdlib/structural/math/vector.md` of the same date.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of option contents; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

## Line breaks in cells are ignored (2026-12-23)

Measurement, source and classification: see “Line breaks in cells are ignored (2026-12-23)” in `00_nucleo/prompts/core/compiler/math/layout/matrix.md`.

What must hold: each element of `vec` with a line break warns “linebreaks are ignored in elements” at its span.

Approved on 2026-12-23 (“Sim, com aviso”): matrix, vector and case cells ignore line breaks and warn as vanilla does; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

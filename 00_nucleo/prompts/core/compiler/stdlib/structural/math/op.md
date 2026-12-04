# L0 — compiler/stdlib/structural/math/op
Hash do Código: a7f06a8e

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/structural/math/op.rs`
**Governance:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Measurement before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-math-restante-2026-09-30-before.json.gz` places this behavior in `01_core/src/compiler/stdlib/structural/math.rs`. The full core baseline passed 6,401 tests with 2 ignored before movement. This is a structural regression baseline, not a new bilateral vanilla measurement or benchmark. Historical language measurements and pin qualifications remain in the parent L0.

## Language contract

Own the global `op(text, limits:)` native and the pure predefined `op_value` constructor. Text accepts Content or String; only named limits is allowed. Explicit Bool overrides style-chain `math.op.limits`; explicit None gives false; omitted checks the style chain, then defaults false. Preserve diagnostics, detached spans, native-with-engine signature and MathOp carrier. The parent owns only the static catalog of predefined operator names and calls this child's `op_value`.

The parent `math.rs` retains only static registration and shared catalog orchestration. Existing `compiler::stdlib` bridges retain their names and visibility via direct reexports. No public signature, default, pipeline phase or compatibility change is authorized.

## Acceptance

Existing core regressions remain green. The full core suite, `cargo build` and `crystalline-lint .` pass; header ownership is 1:1. No speedup is claimed without separate measurement.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics of this unit are keyed messages (`MissingArgument`, `UnexpectedNamedArgument`, `ExpectedFound`), with typed arguments; the English text of each key is the language's text, confirmed against the pinned vanilla, and the invented Portuguese messages were replaced. The unit no longer builds message text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/structural/math/op.rs:34-41` cast the text of `op` from content or string only. Vanilla content casts accept symbols (`lab/typst-original/crates/typst-library/src/foundations/value.rs:644-649`). Probe: suite `math/op.typ:math-op-large-stretch` (`op(\/)`).

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** A symbol becomes symbol content.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

# L0 — stdlib/calc/numeric
Hash do Código: 6d4be2ec

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/calc/numeric.rs`
**Governance:** ADR-0101, ADR-0107, ADR-0127, ADR-0129, ADR-0132.

## Contract

Own the private numeric projections shared by the calc children:

- Int/Float conversion to f64, with its existing type error.
- `DecNum`, the closed projection of a positional argument to Int, Float or
  Decimal. Any other type fails at that argument's value span with
  `expected integer, float, or decimal, found TYPE`, TYPE being the canonical
  long name. Decimal and Int combine as Decimal, Int and Float as Float. Decimal
  and Float never combine: `cannot apply this operation to a decimal and a float`
  with the hint `if loss of precision is acceptable, explicitly cast the decimal to a float with `float(value)``.
- Checked Float to Int conversion of an already rounded value: NaN fails with
  `the result is not a real number`, the closed-open interval [-2^63, 2^63) converts exactly, anything else fails with
  `the result is too large`.
- The NaN-result rejection `the result is not a real number`, only for the
  owners that name it. There is no general finite-result guard.
- The value span of the nth positional occurrence, detached when origins are absent.

Preserve native signatures, binding, phase, eager argument order and the
operands' kinds stated above. No I/O or mutable global state. Errors not named
here keep their current text; the message language is a separate decision.

## Acceptance

Cover each projection, both mixed-kind orders, the i64 boundaries, NaN and
infinities, and origin selection with and without occurrences.

## Evidence

Package approved by the owner on 2026-11-24 (“Aprovo A–F”). Measurement, causes,
scope and retained divergences: `00_nucleo/diagnostics/calc-numeric-package-2026-11-24.pt-BR.md`.
The previous text of this owner, with its extraction and earlier repair records,
is `00_nucleo/prompts/core/compiler/stdlib/calc/numeric.md` at commit `f2c737125`.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `calc/numeric.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Float bound and error position of rounding calls (2026-12-17)

**Measurement.** Vanilla converts a rounded float with `convert_float_to_int`, which fails when `f <= i64::MIN as f64 - 1.0 || f >= i64::MAX as f64 + 1.0` (`lab/typst-original/crates/typst-library/src/foundations/int.rs:474-479`); both bounds round to ±2^63 in f64, so the float -2^63 is rejected like 2^63, because an f64 cannot tell it from a smaller literal. `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo` return `StrResult`, so "the result is too large" and "cannot apply this operation to a decimal and a float" are reported at the whole call (`lab/typst-original/crates/typst-library/src/foundations/calc.rs:801-863`, `:1210-1240`). At base `float_to_int` (`01_core/src/compiler/stdlib/calc/numeric.rs:126`) accepted [-2^63, 2^63), so `#calc.floor(-9223372036854775809.5)` (upstream `foundations/calc.typ:calc-floor-float-smaller-than-min-int`), `calc.ceil`, `calc.trunc` and `calc.quo` of that value returned `int.min`, and these errors were reported at the argument list. `int()` already rejects the float -2^63 (`00_nucleo/prompts/core/compiler/stdlib/foundations/cast.md`).

**What must hold.** The checked conversion of an already rounded float converts the open interval (-2^63, 2^63) exactly; NaN keeps failing with `the result is not a real number` and anything else fails with `the result is too large`. This replaces the closed-open interval stated above.

**Limits.** Not changed here, and still different from vanilla: arity errors of these calls have no position (vanilla reports a missing argument at the call and an unexpected one at the argument); `calc.rem` and the other division functions report a decimal with a float at the argument list; `decimal("1e3")` is accepted where vanilla rejects it; and NaN fails by the owner decision of 2026-11-24 where vanilla returns 0.

**After.** Uncommitted working tree over `04099839a1` changing `01_core/src/compiler/stdlib/calc/numeric.rs`, `01_core/src/compiler/stdlib/mod.rs`, `01_core/src/compiler/eval/call_dispatch/arguments.rs`, `03_infra/src/pipeline/tests.rs` and `04_wiring/tests/language_and_export_contract.rs` (with their owners and the owners of `round` and `integer`), release product binary SHA-256 `20c00c6d8d36b32d91d06bc8afc074bf8459fc8d46c70760fc8b0167059a2adf`, measured on 2026-12-17 between 22:25 and 22:32 (UTC−3). The 30 probes (`cprobes.txt`, SHA-256 prefix `137a3cab92bf48ea`) match vanilla in 23 cases instead of 7; the other seven are the limits above. The upstream suite with the standard test preamble moves `foundations/calc.typ:calc-floor-float-smaller-than-min-int` from accepted to the vanilla error (sections where only vanilla errs: 2 → 1), and no other section changes class; the message of `foundations/eval.typ:eval-path-resolve-relative` changed because that section reads `./eval.typ` relative to the runner's temporary directory, which held such a file during this run, not because of this package.

Provenance: base commit `04099839a1` (clean tree), crystalline release product binary SHA-256 `dc48c4c1b1b3fed5f7896c52bf7abd6b3114be7ad36404a4fa6ab934d80a5a86` (built from the same code before its approval-line reseal) and the pinned vanilla `lab/typst-original/target/release/typst`; 30 probes (session scratchpad `cprobes.txt`) compiled on 2026-12-17, 7 matching vanilla.

Approved on 2026-12-17 (“Siga com o E1”): vanilla-parity correction of the float bound and the error position of `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo`, replacing the owner statement of 2026-11-24 that the float -2^63 is accepted, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

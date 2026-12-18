# L0 — stdlib/calc/round
Hash do Código: 61429d33

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/decimal-rounding.toml sha256:dcf8dc8e474613bab33bbf5dff39124b8711f2facb85b731e5d63363a347e6d3

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/calc/round.rs`
**Governance:** ADR-0101, ADR-0107, ADR-0127, ADR-0129, ADR-0132.

## Contract

`floor`, `ceil` and `trunc` return Int. Int is identity. Float rounds and then
uses the checked conversion of `numeric`; -2^63 is accepted. NaN fails
with `the result is not a real number`: the reference returns 0, a cast artifact that
names a wrong integer, and is not reproduced (owner decision of 2026-11-24).
Decimal rounds and converts. Out of i64 range fails with `the result is too large`
at the call's argument span. Never saturate.

`round` keeps Int, Float and Decimal kinds. `digits` accepts Int, saturates to
i16 for Int/Float and i32 for Decimal and never truncates modularly. Int with
negative precision rounds away from zero with checked overflow. Finite Float
rounding follows the pinned decimal-rounding claims, and a result that overflows
to infinity is returned. Non-finite Float operands are returned unchanged for
every precision. `fract` keeps its kind; fract(Int) is Int 0.

Preserve native signatures, binding, phase, eager argument order and the
operands' kinds stated above. No I/O or mutable global state. Errors not named
here keep their current text; the message language is a separate decision.

## Acceptance

Native argument path RED→GREEN for values at and beyond both i64 bounds,
infinities, NaN, Decimal out of range, round with non-finite operands and
overflow, extreme digits in the three kinds, ties and signed zero. Expectations
must not repeat the implementation's formula.

## Evidence

Package approved by the owner on 2026-11-24 (“Aprovo A–F”). Measurement, causes,
scope and retained divergences: `00_nucleo/diagnostics/calc-numeric-package-2026-11-24.pt-BR.md`.
The previous text of this owner, with its extraction and earlier repair records,
is `00_nucleo/prompts/core/compiler/stdlib/calc/round.md` at commit `f2c737125`.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `calc/round.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Float bound and error position of rounding calls (2026-12-17)

**Measurement.** Vanilla converts a rounded float with `convert_float_to_int`, which fails when `f <= i64::MIN as f64 - 1.0 || f >= i64::MAX as f64 + 1.0` (`lab/typst-original/crates/typst-library/src/foundations/int.rs:474-479`); both bounds round to ±2^63 in f64, so the float -2^63 is rejected like 2^63, because an f64 cannot tell it from a smaller literal. `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo` return `StrResult`, so "the result is too large" and "cannot apply this operation to a decimal and a float" are reported at the whole call (`lab/typst-original/crates/typst-library/src/foundations/calc.rs:801-863`, `:1210-1240`). At base `float_to_int` (`01_core/src/compiler/stdlib/calc/numeric.rs:126`) accepted [-2^63, 2^63), so `#calc.floor(-9223372036854775809.5)` (upstream `foundations/calc.typ:calc-floor-float-smaller-than-min-int`), `calc.ceil`, `calc.trunc` and `calc.quo` of that value returned `int.min`, and these errors were reported at the argument list. `int()` already rejects the float -2^63 (`00_nucleo/prompts/core/compiler/stdlib/foundations/cast.md`).

**What must hold.** Float rounding in `floor`, `ceil` and `trunc` fails for the float -2^63, replacing the sentence “-2^63 is accepted” above. `the result is too large`, for Float and Decimal, is reported at the whole call, which `00_nucleo/prompts/core/compiler/eval/call_dispatch/arguments.md` (same date) gives as the argument span, replacing “at the call's argument span” above. NaN keeps failing with `the result is not a real number`, now also at the whole call; type and arity errors keep their positions.

Provenance: base commit `04099839a1` (clean tree), crystalline release product binary SHA-256 `dc48c4c1b1b3fed5f7896c52bf7abd6b3114be7ad36404a4fa6ab934d80a5a86` (built from the same code before its approval-line reseal) and the pinned vanilla `lab/typst-original/target/release/typst`; 30 probes (session scratchpad `cprobes.txt`) compiled on 2026-12-17, 7 matching vanilla.

Approved on 2026-12-17 (“Siga com o E1”): vanilla-parity correction of the float bound and the error position of `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo`, replacing the owner statement of 2026-11-24 that the float -2^63 is accepted, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

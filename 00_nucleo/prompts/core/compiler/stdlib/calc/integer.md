# L0 — stdlib/calc/integer
Hash do Código: 6bc53ad5

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/calc/integer.rs`
**Governance:** ADR-0101, ADR-0107, ADR-0127, ADR-0129, ADR-0132.

## Contract

Implement even, odd, rem, rem-euclid, div-euclid, quo, gcd and lcm.

The four division functions take two DecNum arguments, dividend first. A zero
divisor fails with `divisor must not be zero` at the divisor's value span. rem
follows the dividend's sign; rem-euclid is nonnegative; div-euclid is Euclidean;
quo is floored and always Int. Int uses checked operations and fails with
`the result is too large`; the remainder of the minimum Int by -1 is 0. Decimal
uses the checked operations of `00_nucleo/prompts/core/entities/decimal.md`:
remainder failure is `dividend too small compared to divisor`, quotient failure
is `the result is too large`. Float follows IEEE. quo of Float or Decimal outside
i64 fails with `the result is too large`; a NaN quotient fails with
`the result is not a real number`.

even and odd accept only Int. gcd(0,0) is 0; lcm with zero is 0; lcm overflow is
checked.

Preserve native signatures, binding, phase, eager argument order and the
operands' kinds stated above. No I/O or mutable global state. Errors not named
here keep their current text; the message language is a separate decision.

## Acceptance

RED→GREEN for Decimal with Decimal and Int in both orders, Decimal with Float and
its hint, zero divisors of each kind with span, signs, exact negative multiples,
minimum Int by -1, quo bounds and NaN, and the existing integer controls.

## Evidence

Package approved by the owner on 2026-11-24 (“Aprovo A–F”). Measurement, causes,
scope and retained divergences: `00_nucleo/diagnostics/calc-numeric-package-2026-11-24.pt-BR.md`.
The previous text of this owner, with its extraction and earlier repair records,
is `00_nucleo/prompts/core/compiler/stdlib/calc/integer.md` at commit `f2c737125`.

## Upstream suite panics

`calc.gcd` takes the remainder with overflow checks and the absolute value last; `calc.lcm` returns the absolute value when both are equal and otherwise divides by the gcd before multiplying. Any overflow reports `the result is too large`, as the language does.

Requested on 2026-11-26 (“Corrigir os panics”): `00_nucleo/diagnostics/upstream-suite-panics-2026-11-26.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `calc/integer.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Float bound and error position of rounding calls (2026-12-17)

**Measurement.** Vanilla converts a rounded float with `convert_float_to_int`, which fails when `f <= i64::MIN as f64 - 1.0 || f >= i64::MAX as f64 + 1.0` (`lab/typst-original/crates/typst-library/src/foundations/int.rs:474-479`); both bounds round to ±2^63 in f64, so the float -2^63 is rejected like 2^63, because an f64 cannot tell it from a smaller literal. `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo` return `StrResult`, so "the result is too large" and "cannot apply this operation to a decimal and a float" are reported at the whole call (`lab/typst-original/crates/typst-library/src/foundations/calc.rs:801-863`, `:1210-1240`). At base `float_to_int` (`01_core/src/compiler/stdlib/calc/numeric.rs:126`) accepted [-2^63, 2^63), so `#calc.floor(-9223372036854775809.5)` (upstream `foundations/calc.typ:calc-floor-float-smaller-than-min-int`), `calc.ceil`, `calc.trunc` and `calc.quo` of that value returned `int.min`, and these errors were reported at the argument list. `int()` already rejects the float -2^63 (`00_nucleo/prompts/core/compiler/stdlib/foundations/cast.md`).

**What must hold.** `quo` of Float fails for a quotient whose floor is -2^63, and its `the result is too large` and `cannot apply this operation to a decimal and a float` errors are reported at the whole call, given as the argument span by `00_nucleo/prompts/core/compiler/eval/call_dispatch/arguments.md` (same date). The divisor-zero error keeps the divisor's span; the other integer functions are unchanged.

Provenance: base commit `04099839a1` (clean tree), crystalline release product binary SHA-256 `dc48c4c1b1b3fed5f7896c52bf7abd6b3114be7ad36404a4fa6ab934d80a5a86` (built from the same code before its approval-line reseal) and the pinned vanilla `lab/typst-original/target/release/typst`; 30 probes (session scratchpad `cprobes.txt`) compiled on 2026-12-17, 7 matching vanilla.

Approved on 2026-12-17 (“Siga com o E1”): vanilla-parity correction of the float bound and the error position of `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo`, replacing the owner statement of 2026-11-24 that the float -2^63 is accepted, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

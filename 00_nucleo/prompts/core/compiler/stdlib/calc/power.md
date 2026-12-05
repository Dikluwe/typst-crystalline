# L0 — stdlib/calc/power
Hash do Código: 208d8e01

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/calc/power.rs`
**Governance:** ADR-0101, ADR-0107, ADR-0127, ADR-0129, ADR-0132.

## Contract

`pow` validates base then exponent before every guard. Base accepts Int, Float or
Decimal; exponent Int or Float. A Decimal exponent is rejected with
`expected integer or float, found decimal` and the exact hint
`if loss of precision is acceptable, explicitly cast the decimal to a float with `float(value)``.
Reject 0^0, an Int exponent outside i32 and a non-normal Float exponent other than
zero. Int to nonnegative Int is checked Int; Int to negative Int is Float; Decimal
to Int is checked Decimal; Decimal to Float has its dedicated error and hint; the
rest is Float. An infinite result is returned. A NaN base or result fails
with `the result is not a real number`; the reference turns a NaN base with an Int
exponent into 0.0 or infinity, which is not reproduced.

`sqrt` rejects negatives and otherwise returns the IEEE root, NaN and infinity
included. `root` takes the radicand then an Int index: index zero fails, a negative
radicand requires an odd index and gives the negative real root; results follow IEEE.

Project Value to the private closed base and exponent enums; numeric dispatch is
exhaustive and the nonnumeric group stays explicit, so a future Value forces
classification. No V16 suppression; the nonnumeric V19 group is intentional.

Preserve native signatures, binding, phase, eager argument order and the
operands' kinds stated above. No I/O or mutable global state. Errors not named
here keep their current text; the message language is a separate decision.

## Acceptance

Preserve the base-before-exponent, Decimal hint, kind, 0^0 and overflow controls.
RED→GREEN for infinite results with sign, NaN result, sqrt and root of non-finites.

## Evidence

Package approved by the owner on 2026-11-24 (“Aprovo A–F”). Measurement, causes,
scope and retained divergences: `00_nucleo/diagnostics/calc-numeric-package-2026-11-24.pt-BR.md`.
The previous text of this owner, with its extraction and earlier repair records,
is `00_nucleo/prompts/core/compiler/stdlib/calc/power.md` at commit `f2c737125`.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `calc/power.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla `calc.pow` (`lab/typst-original/crates/typst-library/src/foundations/calc.rs:172-222`) computes a float power with `libm::exp` when the base is exactly `e`, `libm::exp2` when it is `2`, `Scalar::powi` (NaN to zero) for an integer exponent and `libm::pow` otherwise. The NaN-to-zero step of `Scalar` is not copied: the divergence declared above (a NaN base fails with `the result is not a real number`) stays, so an integer exponent uses `powi` directly. Crystalline used `powf` (`01_core/src/compiler/stdlib/calc/power.rs:75-103`), so `calc.pow(calc.e, 2)` was `7.3890560989306495`, not `calc.exp(2) == 7.38905609893065` (`foundations/calc.typ:calc-pow-log-exp-ln`).

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** Every non-integer result goes through `float_power`, which applies that order; integer and decimal arms are unchanged. RED-first test: `script_evaluation_power_of_e_and_two`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

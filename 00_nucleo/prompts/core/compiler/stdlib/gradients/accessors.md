# L0 — compiler/stdlib/gradients/accessors
Hash do Código: 257ce403

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/stdlib/gradients/accessors.rs`. At HEAD `b2705f23fe5bfb53e623fd3b65f8b4ea50815560` with a clean tree, `01_core/src/compiler/stdlib/gradients.rs:132-278` contains the extracted behavior. SHA-256, time and initial state are recorded in `lab/results/construction/diagnostics/atomizacao-gradients-stdlib-2026-09-30-before.json.gz`.

## Contract

Validate the receiver and arguments and query gradient attributes through native wrappers. Preserve signatures, defaults, diagnostics and semantics from `00_nucleo/prompts/core/compiler/stdlib/gradients.md`. Extraction remains internal to L1 with static dispatch and without I/O or mutable global state.

## Acceptance

Preserve the L1 suite and gradient tests; `crystalline-lint .` must validate ownership and hashes. Do not infer performance gains.

## Diagnostic catalog migration (ADR-0133)

The gradient constructors, accessors and modifiers report keyed messages: `GradientTwoStops` (hint `TryFillingSingleColor`), `GradientOffsetAllOrNone`, `GradientOffsetsMonotonic`, `GradientFirstStopZero`, `GradientLastStopFull` (with their `TryAddingOffsetToAllStops`, `TrySettingStopZero` and `TrySettingStopFull` hints), `GradientOffsetRange`, `GradientFocalRadius`, `GradientFocalCircle` (hints `TryFocalRadiusZero`, `TryFocalCenterAuto`), `GradientSharpTwoStops`, `GradientSmoothnessRange`, `GradientRepeatOnce`, `RatioOutOfRange`, `Expected`, `ExpectedFound`, `MissingArgument`, `UnexpectedArgument` and `UnexpectedNamedArgument`. The invented Portuguese messages now carry the vanilla text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

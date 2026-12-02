# L0 — compiler/stdlib/gradients/parsing
Hash do Código: dead3a93

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/stdlib/gradients/parsing.rs`. At HEAD `b2705f23fe5bfb53e623fd3b65f8b4ea50815560` with a clean tree, `01_core/src/compiler/stdlib/gradients.rs:606-802,952-970` contains the extracted behavior. SHA-256, time and initial state are recorded in `lab/results/construction/diagnostics/atomizacao-gradients-stdlib-2026-09-30-before.json.gz`.

## Contract

Parse common arguments, stops, color space, relative and ratio. Preserve signatures, defaults, diagnostics and semantics from `00_nucleo/prompts/core/compiler/stdlib/gradients.md`. Extraction remains internal to L1 with static dispatch and without I/O or mutable global state.

## Acceptance

Preserve the L1 suite and gradient tests; `crystalline-lint .` must validate ownership and hashes. Do not infer performance gains.

## Methods and dates package

A gradient stop that is not a color or array reports `expected color or array, found T`.

Approved on 2026-11-25 (“Aprovo A–D”): `00_nucleo/diagnostics/methods-dates-package-2026-11-25.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

The gradient constructors, accessors and modifiers report keyed messages: `GradientTwoStops` (hint `TryFillingSingleColor`), `GradientOffsetAllOrNone`, `GradientOffsetsMonotonic`, `GradientFirstStopZero`, `GradientLastStopFull` (with their `TryAddingOffsetToAllStops`, `TrySettingStopZero` and `TrySettingStopFull` hints), `GradientOffsetRange`, `GradientFocalRadius`, `GradientFocalCircle` (hints `TryFocalRadiusZero`, `TryFocalCenterAuto`), `GradientSharpTwoStops`, `GradientSmoothnessRange`, `GradientRepeatOnce`, `RatioOutOfRange`, `Expected`, `ExpectedFound`, `MissingArgument`, `UnexpectedArgument` and `UnexpectedNamedArgument`. The invented Portuguese messages now carry the vanilla text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

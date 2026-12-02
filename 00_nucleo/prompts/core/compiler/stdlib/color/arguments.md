# L0 — stdlib/color/arguments
Hash do Código: 90960b25

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/stdlib/color/arguments.rs`. At HEAD `a5c6b93c258acb7cb378b9b147a8c6cd0e8d17b9` with a clean tree, `01_core/src/compiler/stdlib/color.rs:246-324` contains the extracted behavior. SHA-256, time and state are recorded in `lab/results/construction/diagnostics/atomizacao-color-2026-09-30-before.json.gz`. This is internal separation by behavior.

## Contract

Validate Color, Ratio and ColorSpace arguments and map ColorSpaceError to existing diagnostics. Do not convert disallowed types.

Detailed rules, historical evidence, parity limits and diagnostics remain in `00_nucleo/prompts/core/compiler/stdlib/color.md`. Extraction preserves public signatures, defaults, phase and compatibility. No I/O or mutable global state is permitted.

## Acceptance

Preserve the L1 suite and color tests, build, and pass `crystalline-lint .` with correct ownership and hashes. Do not infer performance gains.

## Diagnostic catalog migration (ADR-0133)

The color operators report keyed messages: `ExpectedFound` (with the `rgb`, `luma`, ... space list), `MissingArgument`, `UnexpectedNamedArgument`, `CmykNoAlpha`, `SpotNoAlpha`, `CannotSaturateSpot`, `CannotDesaturateSpot`, `CannotSaturateGrayscale`, `CannotDesaturateGrayscale` (with the `TryUsingFallbackColor` and `TryConvertingToRgb` hints), `CannotConvertProcessToSpot`, `CannotConvertSpotToDifferentSpot`, `HueRotationUnsupported`, `MixWeightNeedsTwoColors`, `MixTooManyColorsHue`, `MixWeightsNotPositive`, `ExpectedColorOrPair`, `SpotTintNegative`, `SpotTintTooLarge` and `SpotWhereProcessRequired`. The invented Portuguese argument messages now carry the vanilla `expected ..., found ...` and `missing argument: ...` text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

# L0 — stdlib/shapes/coordinates
Hash do Código: c35edb58

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/stdlib/shapes/coordinates.rs`. At HEAD `a5c6b93c258acb7cb378b9b147a8c6cd0e8d17b9` with a clean tree, `01_core/src/compiler/stdlib/shapes.rs:507-632` contains the extracted behavior. SHA-256, time and state are recorded in `lab/results/construction/diagnostics/atomizacao-shapes-2026-09-30-before.json.gz`. This is internal separation by behavior.

## Contract

Validate and extract coordinate pairs, Length vertices and CurvePoint/Length. Preserve constructor-specific acceptance and type diagnostics.

Detailed rules, historical evidence, parity limits and diagnostics remain in `00_nucleo/prompts/core/compiler/stdlib/shapes.md`. Extraction preserves public signatures, defaults, phase and compatibility. No I/O or mutable global state is permitted.

## Acceptance

Preserve the L1 suite and shapes tests, build, and pass `crystalline-lint .` with correct ownership and hashes. Do not infer performance gains.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: vertex and curve point extraction reports `ArrayTwoItems` with `ArrayAxesHint`, `ExpectedFound` and the Crystalline-only `RelativeCoordinateUnsupported` as keyed messages. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

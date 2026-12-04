# L0 — stdlib/shapes/coordinates
Hash do Código: d408fd9d

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/stdlib/shapes/coordinates.rs`. At HEAD `a5c6b93c258acb7cb378b9b147a8c6cd0e8d17b9` with a clean tree, `01_core/src/compiler/stdlib/shapes.rs:507-632` contains the extracted behavior. SHA-256, time and state are recorded in `lab/results/construction/diagnostics/atomizacao-shapes-2026-09-30-before.json.gz`. This is internal separation by behavior.

## Contract

Validate and extract coordinate pairs, Length vertices and CurvePoint/Length. Preserve constructor-specific acceptance and type diagnostics.

Detailed rules, historical evidence, parity limits and diagnostics remain in `00_nucleo/prompts/core/compiler/stdlib/shapes.md`. Extraction preserves public signatures, defaults, phase and compatibility. No I/O or mutable global state is permitted.

## Acceptance

Preserve the L1 suite and shapes tests, build, and pass `crystalline-lint .` with correct ownership and hashes. Do not infer performance gains.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: vertex and curve point extraction reports `ArrayTwoItems` with `ArrayAxesHint`, `ExpectedFound` and the Crystalline-only `RelativeCoordinateUnsupported` as keyed messages. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/shapes/coordinates.rs:119-134` rejected ratios and relative lengths in curve points (`expected relative length, found ratio`). Vanilla `lab/typst-original/crates/typst-library/src/visualize/curve.rs` points are `Axes<Rel<Length>>`. Probe: `curve.move((0%, 0%))`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** Ratios and relative lengths are accepted; the ratio part truncates to zero, the convention of `extract_length` (relative-to-region resolution is not modelled for curves).

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

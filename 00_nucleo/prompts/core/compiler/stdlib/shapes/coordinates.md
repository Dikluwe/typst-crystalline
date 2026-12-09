# L0 — stdlib/shapes/coordinates
Hash do Código: 0ef9e6f5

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

## Relative polygon vertices (2026-12-09)

**Measurement.** Vanilla `lab/typst-original/crates/typst-library/src/visualize/polygon.rs:48` stores `vertices: Vec<Axes<Rel<Length>>>`; `lab/typst-original/crates/typst-layout/src/shapes.rs:308-323` (`layout_polygon`) resolves each vertex at layout with `resolve(styles)` and `relative_to(region.size)` and sizes the frame by the largest vertex from the origin, failing with `cannot create polygon with infinite size`. At the base, `01_core/src/compiler/stdlib/shapes/coordinates.rs:57-82` rejected `Ratio` and `Relative` components with `RelativeCoordinateUnsupported` and `01_core/src/compiler/stdlib/shapes/polygon.rs:27` converted every vertex to points during evaluation, dropping `em`. Four upstream sections failed only in crystalline with “a relative coordinate cannot be resolved at evaluation time”: `visualize/polygon.typ` `polygon`, `layout/hide.typ` `hide-polygon`, `visualize/tiling.typ` `tiling-relative-polygon` and `layout/grid/grid.typ` `issue-grid-skip`. Vanilla probes: `repr(polygon((0pt, 0pt), (100%, 5pt), (50%, 1em + 10%)).vertices)` is `((0% + 0pt, 0% + 0pt), (100% + 0pt, 0% + 5pt), (50% + 0pt, 10% + 1em))` and two such calls are equal; with 10pt text `measure(polygon((0pt, 0pt), (1em, 1em)))` is 10pt by 10pt (base: 0pt by 0pt); `polygon((0pt, 0pt), (100%, 0pt), (50%, 100%))` in a 30pt by 20pt box fills the box; in an auto-height page a vertical ratio resolves to zero.

Provenance: base commit `f2e71ac7e` (clean tree; release product binary SHA-256 `12b27e90708f428b88514cdf7948058d7f87f120586c5e18e260ce7657b1a4b7`); after: the uncommitted working tree of this package (2026-12-09, files listed by `git diff HEAD --stat`); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`). Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard test preamble and `--root lab/typst-original/tests` from a scratch directory under that tree, removed afterwards.

**What must hold.** A polygon vertex is an array of two `Rel<Length>` values: `Length`, `Ratio` and relative lengths keep their ratio, absolute and `em` parts; any other value reports `expected relative length, found …`. This replaces “Validate and extract coordinate pairs, Length vertices and CurvePoint/Length” for vertices, and the `RelativeCoordinateUnsupported` key of the batch5 sentence is no longer produced. Curve points are unchanged.

Approved on 2026-12-09 (“Polígonos relativos”): relative polygon vertices resolve at layout as in vanilla; reviewed and approved by the user on 2026-12-09 (“Aprovar e commitar”).

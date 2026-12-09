# L0 — compiler/stdlib/tests/shapes
Hash do Código: e0bfd6d4

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/shapes.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Evidence before specification

`lab/results/construction/diagnostics/value-compacto-memoria5-2026-10-08/` before.json.gz/inventory.json freezes this consumer's Value::Stroke occurrences; sizes.json external model 272→144 bytes is not RSS evidence. Public carrier is solely owned by `00_nucleo/prompts/core/entities/value.md`. Human “confirmo”2026-10-08 ratifies manifest `6badf07a4f58f08e7c60ad2e34dfb9a14a3a6ba55db90045afe046be8e988237`, satisfying the earlier candidate gate only for this package.

stroke-paint-2026-10-14/before/results.json.gz preserves HEAD/dirty tree/diffstat/UTC/sources/owners/commands/both binary hashes. Named paint is Color-only; old shape caster accepts Length/Color/Stroke and rect discards Dict. Uniform control draws 1pt black; Gradient/Tiling/Auto named and circle Gradient reject despite oracle acceptance. Empty Dict draws black versus no stroke in oracle. Pinned stroke.rs:236-243/sides.rs:238-258 separates smart Paint/empty/uniform Dict. square(size:...) fails dimensions, so proves nothing about stroke casting; those defaults/dimensions remain open.

Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

## Exclusive test contract


Own only the shapes regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.



Adapt only Value Stroke argument construction through existing From; retain owned Stroke geometry comparison and every expectation.

Add independent RED→GREEN for direct Gradient/Tiling paints, rich uniform rect/square dictionaries, empty Dict with no fallback and invalid uniform Dict. Check full Paint/thickness/cap/actual absence; preserve omission/none controls. Per-side dictionaries are not closure evidence.

## Acceptance and limits

Preserve local/integration tests, public paths/observable results, all fixtures/tolerances/assertions and 1:1 ownership/nucleus/lineage; this test consumer authorizes no extra production change. For ratified shared payload, add relevant new-isolation RED→GREEN where needed, retain tests/oracles/restricted owner reseal/revalidation without semantics/default/phase expansion. Internal ADR-0127 continuous-flow parity correction: L0 first, meaningful RED→GREEN, restricted reseal/build/suite/lineage, PDF/raster/error recollection retaining uncorrected differences. Paint meaning/available form is acceptance, never binary equality. No public API/entity/default/phase expansion.


## Issue 8894 — approved Stroke migration

Measurement: the source inventory and previous owner bytes in
`lab/results/construction/diagnostics/issue-8894-2026-10-31/` bind exact
HEAD/dirty diffstat/UTC and each affected source/owner before migration.
`stdlib/layout/stroke.rs:430–434` erases em; geometry.rs:81 carries only f64.
The explicit user approval in approval.json ratifies the public Length field
and occurrence-layout resolution, as specified by
`00_nucleo/prompts/core/entities/geometry.md`. This consumer retains its
exclusive responsibility and all other ratified clauses and controls.

Migrate this consumer's declarative Stroke literal thickness from scalar
points to Length::pt without changing their value or other fields. FrameStroke
remains scalar. Keep all existing semantic assertions; update only their
representation as necessary. Producers preserve full Length; layout consumers
resolve against effective font size before scalar geometry. Repr preserves
absolute/em components. RED→GREEN, build/tests and scoped lineage are required.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: the shape tests assert the keys of the migrated polygon, line and curve messages. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Argument and value parity (2026-12-05)

**Measurement.** The test `polygon_sem_pontos_gera_erro` (`01_core/src/compiler/stdlib/tests/shapes.rs:305-318` at the base) asserted the crystalline-only `PolygonNeedsVertex`; vanilla accepts `polygon()` (`lab/typst-original/crates/typst-library/src/visualize/polygon.rs:48`, `visualize/polygon.typ:polygon`).

**Decided behavior.** The test becomes `polygon_sem_pontos_e_vazio`: `polygon()` is a shape with an empty path.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Relative polygon vertices (2026-12-09)

**Measurement.** Vanilla `lab/typst-original/crates/typst-library/src/visualize/polygon.rs:48` stores `vertices: Vec<Axes<Rel<Length>>>`; `lab/typst-original/crates/typst-layout/src/shapes.rs:308-323` (`layout_polygon`) resolves each vertex at layout with `resolve(styles)` and `relative_to(region.size)` and sizes the frame by the largest vertex from the origin, failing with `cannot create polygon with infinite size`. At the base, `01_core/src/compiler/stdlib/shapes/coordinates.rs:57-82` rejected `Ratio` and `Relative` components with `RelativeCoordinateUnsupported` and `01_core/src/compiler/stdlib/shapes/polygon.rs:27` converted every vertex to points during evaluation, dropping `em`. Four upstream sections failed only in crystalline with “a relative coordinate cannot be resolved at evaluation time”: `visualize/polygon.typ` `polygon`, `layout/hide.typ` `hide-polygon`, `visualize/tiling.typ` `tiling-relative-polygon` and `layout/grid/grid.typ` `issue-grid-skip`. Vanilla probes: `repr(polygon((0pt, 0pt), (100%, 5pt), (50%, 1em + 10%)).vertices)` is `((0% + 0pt, 0% + 0pt), (100% + 0pt, 0% + 5pt), (50% + 0pt, 10% + 1em))` and two such calls are equal; with 10pt text `measure(polygon((0pt, 0pt), (1em, 1em)))` is 10pt by 10pt (base: 0pt by 0pt); `polygon((0pt, 0pt), (100%, 0pt), (50%, 100%))` in a 30pt by 20pt box fills the box; in an auto-height page a vertical ratio resolves to zero.

Provenance: base commit `f2e71ac7e` (clean tree; release product binary SHA-256 `12b27e90708f428b88514cdf7948058d7f87f120586c5e18e260ce7657b1a4b7`); after: the uncommitted working tree of this package (2026-12-09, files listed by `git diff HEAD --stat`); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`). Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard test preamble and `--root lab/typst-original/tests` from a scratch directory under that tree, removed afterwards.

**What must hold.** `p741_polygon_relative_vertex_resolves_at_layout` replaces the scope-out test: a vertex `50%` evaluates to a polygon that keeps the relative vertex for layout.

Approved on 2026-12-09 (“Polígonos relativos”): relative polygon vertices resolve at layout as in vanilla; reviewed and approved by the user on 2026-12-09 (“Aprovar e commitar”).

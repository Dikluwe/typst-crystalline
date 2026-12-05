# L0 — compiler/stdlib/tests/stroke
Hash do Código: f63da451

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/stroke.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Evidence before specification

`lab/results/construction/diagnostics/value-compacto-memoria5-2026-10-08/` before.json.gz/inventory.json freezes this consumer's Value::Stroke occurrences; sizes.json external model 272→144 bytes is not RSS evidence. Public carrier is solely owned by `00_nucleo/prompts/core/entities/value.md`. Human “confirmo”2026-10-08 ratifies manifest `6badf07a4f58f08e7c60ad2e34dfb9a14a3a6ba55db90045afe046be8e988237`, satisfying the earlier candidate gate only for this package.

stroke-paint-2026-10-14/before/results.json.gz preserves HEAD/dirty tree/diffstat/UTC/sources/owners/commands/both binary hashes. Named paint is Color-only; old shape caster accepts Length/Color/Stroke and rect discards Dict. Uniform control draws 1pt black; Gradient/Tiling/Auto named and circle Gradient reject despite oracle acceptance. Empty Dict draws black versus no stroke in oracle. Pinned stroke.rs:236-243/sides.rs:238-258 separates smart Paint/empty/uniform Dict. square(size:...) fails dimensions, so proves nothing about stroke casting; those defaults/dimensions remain open.

Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

## Exclusive test contract


Own only the stroke regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.



Use preserved From<Stroke>; retain type/repr/constructor/fields/errors/dash/cap/join/specification assertions and current language expectations.

Add independent local-fixture RED→GREEN for named Gradient/Tiling, Auto with unspecified paint, None/integer rejection and measured message. Check full paint/explicit thickness/specified/overhang. Never derive expectations from candidate output.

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

Batch `batch5`: the stroke paint test asserts the `ExpectedFound` key. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Argument and value parity (2026-12-05)

**Measurement.** `p227_native_stroke_thickness_negativo_rejeita` and `p227_native_stroke_thickness_zero_rejeita` (`01_core/src/compiler/stdlib/tests/stroke.rs:81-99` at the base) asserted rejection; vanilla accepts any thickness and paints nothing for a non-positive one (`lab/typst-original/crates/typst-library/src/visualize/stroke.rs:120`, `typst-pdf/src/shape.rs:49`; `visualize/stroke.typ:stroke-zero-thickness`).

**Decided behavior.** Both tests assert acceptance and are renamed `*_aceita`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

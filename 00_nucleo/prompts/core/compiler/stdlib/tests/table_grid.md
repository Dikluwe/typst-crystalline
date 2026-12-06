# L0 — compiler/stdlib/tests/table_grid
Hash do Código: 77db8d45

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/table_grid.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the table_grid regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.


## Ratified State reader test integration

### Evidence before decision

HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted working tree;
before.json.gz and final-freeze.json.gz under
`lab/results/construction/diagnostics/lote-a1-callbacks-reflexao-seletores-2026-10-17`
preserve UTC/status/diffstat/sources. state-counterproof.json.gz records bilateral
RED: readers initialized to 1/10 with the same key require 2/11 after +1; an
unread callback never executes; reused updates execute per occurrence. Pin:
`bd5ebec285505889e8ff1d4f68804ab147a699f3`; upstream
introspection/state.rs:226–245,419–455,477–520. The reader's init starts the
sequence; document order, not the Location integer, orders it. The measured
method treats Func as Set and eager postprocessing loses that semantics. These
are language values/errors, not Rust equality or a mandated algorithm.
The earlier State proposal was withdrawn; the owner ratified the object-reader
runtime gate in that session. Review:
`lab/history/construction/records/00_nucleo/materialization/state-reader-runtime-2026-10-17/review.md`,
SHA-256 `6d6a176b8e27cc53c38fe6650c03c217448059f4e7287fd8848fe54e80247fa4`.

### Exclusive responsibility and partial supersession

Migrate only calls to the two native State helpers to the Engine ABI, using
existing with_engine/Scopes fixtures. Preserve inputs, names, expected values/
errors and controls for absent key/label, init and materialized updates. Add no
productive exceptions to pass a test. Only the historical State phase is
superseded by the ratified reader contract.

### Acceptance and boundaries

The object-reader gate is ratified for its five signatures and read phase.
L0 first, functional RED before code; GREEN against the stated pin for language
and independent controls for Tekt extensions. Do not broaden other public
contracts. Validate build/workspace/doctests, strict Clippy/Rustdoc, fmt,
V1/V5/V15/V26 and reverse lineage; no increase in V16. Limits:
MemoryMax 12 GiB/High 8 GiB/swap0/jobs1; heavy tasks sequentially. Measure consumption
without inferring global benefit from representation alone.


## Issue 8894 — approved Stroke migration

Measurement: the source inventory and previous owner bytes in
`lab/results/construction/diagnostics/issue-8894-2026-10-31/` bind exact
HEAD/dirty diffstat/UTC and each affected source/owner before migration.
`stdlib/layout/stroke.rs:430–434` erases em; geometry.rs:81 carries only f64.
The explicit user approval in approval.json ratifies the public Length field
and occurrence-layout resolution, as specified by
`00_nucleo/prompts/core/entities/geometry.md`. This consumer retains its
exclusive responsibility and all other ratified clauses and controls.

Migrate this consumer's original point-only Stroke test values/assignments
to Length::pt while preserving exact numeric values and all assertions. When
a prepared scalar is compared to its declarative source, explicitly resolve
that source with the fixture font; do not relax expected geometry or tolerance.
This test migration implements only the approved field representation change;
existing non-stroke obligations and prior approvals remain intact.

## Grid headers and footers package

Empty table headers and footers are accepted. A grid with headers or a footer and no explicit lines keeps them among its cells in document order.

Approved on 2026-11-26 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-headers-package-2026-11-26.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch5`: the grid footer test asserts the `FooterMustEndAtLastRow` key. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Argument and value parity (2026-12-05)

**Measurement.** `p242_native_block_radius_negativo_rejeita` (`01_core/src/compiler/stdlib/tests/table_grid.rs:1363-1371` at the base) asserted rejection of a negative block radius; vanilla accepts it (`lab/typst-original/crates/typst-library/src/layout/container.rs:312`).

**Decided behavior.** The test becomes `p242_native_block_radius_negativo_aceita` and asserts acceptance.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Layout feature parity (2026-12-06)

**Measurement.** Vanilla checks the footer position after placement (`lab/typst-original/crates/typst-library/src/layout/grid/resolve.rs:1889`).

**Decided behavior.** `p822_native_grid_footer_fora_do_fim_rejeita` (`01_core/src/compiler/stdlib/tests/table_grid.rs:109`) asserts that `native_grid` accepts a cell after the footer and that placement then fails with `FooterMustEndAtLastRow`.

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

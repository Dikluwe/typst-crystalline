# L0 — stdlib/layout/casting — dimension and side conversions
Hash do Código: c15b32ed

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/casting.rs`

## Evidence before specification

L1 exclusive consumer `01_core/src/compiler/stdlib/layout/casting.rs`; uncommitted layout.rs snapshot `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` preserves extraction baseline 6401 L1 pass/2 ignored, structural/no benchmark or new parity. Parent `00_nucleo/prompts/core/compiler/stdlib/layout.md` retains boundary criteria. Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

Compact-Value before/inventory/sizes in `lab/results/construction/diagnostics/value-compacto-memoria5-2026-10-08/` freeze Stroke occurrences; external model 272→144 bytes does not prove RSS. Public carrier is solely `00_nucleo/prompts/core/entities/value.md`; human “confirmo”2026-10-08 ratifies `6badf07a4f58f08e7c60ad2e34dfb9a14a3a6ba55db90045afe046be8e988237`, satisfying former gate.

`lab/results/construction/diagnostics/tekt-v16-figure-casts-2026-10-17/` before.json.gz/before-expanded-measurement.json.gz preserves dirty HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC/status/stat/sources/L0/config/binaries and 130 CLI pairs (oracle binary `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`). Figure body/caption/kind silent fallbacks differ, causal body→caption→kind order is observed; pinned figure.rs:666-681 admits Element/EcoString. casting.rs:24-53 preserves block Rel but generic length truncates Relative.abs/Ratio 0; h/Box numeric admission and fields remain debt. Current public Spacing::Absolute(Length)/BoxedElem.width:Option<Length>/FigureElem.kind:Option<String> cannot carry all language data; evolution/synthesis requires separately audited ADR-0127 proposal, no neutral/name/phase simulation.

## Exclusive contract

Length/Block-Box width-height/sides/corners/Stroke conversions preserve casts/defaults/precedence/relative kinds/diagnostics. extract_stroke/extract_corners_length_value remain available to structural consumers; static hub registration does not duplicate algorithms. Extract owned Stroke through shared payload reference retaining return type and overhang/paint/cap/join/dash/miter/specification, no mutation/deep payload workaround.

extract_length/extract_block_width explicitly enumerate Value. Existing Length/Float/Int/Relative/Ratio RHS stay unchanged; explicit other 34-variant group returns None for caller validation, not neutral length. This common no-cast V19 policy requires future compiler classification. Keep Block/Fraction owners and height/Box adapters; no global Float/Int/percentage rejection because callers differ. Current truncation remains debt awaiting public carrier evolution, not final language semantics; two structural V16 removals do not certify complete parity.

## Acceptance and remaining scope

Preserve signatures/identity/syntax/morphology/errors/order/default/phase/compatibility, no unmeasured performance. L0 first; functional RED→GREEN for real rejection/valid cases with causal messages/spans/order/no duplicate evaluation. Cast controls cover affine lengths/relative Block/type families without legitimizing truncation. Structural probes extract productive patterns and reject future variant at both matches; erased RHS/stub payloads are not functional equivalence.

Repeat 130 pairs classifying intended corrections/controls/debts, no universal JSON/fields/reflection claim. Audit carrier consumers before API proposals. FG1 typed Figure kind/synthesis-recursion and RM1 relative-measure transport/per-consumer casts remain nonmaterializable follow-ups in `lab/results/construction/diagnostics/tekt-v16-figure-casts-2026-10-17/follow-ups.md`, requiring their own gate. Preserve TS1/RG1/protected candidates and separate scopes. V15/V26 before two-owner restricted reseal/build/workspace/strict Clippy including unfulfilled/Rustdoc four indexes/fmt/strict-reverse lineage/diff/SARIF; sequential 12GiB/High 10GiB/swap 0/jobs 1. No Typst release/merge/commit/push.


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

## Grid lines package

A. `extract_stroke` also accepts a stroke dictionary, a gradient and a tiling through `positional_stroke`, the same conversion `rect` uses, with the user overhang. D. `stroke_sides` reads a sides dictionary (`left`, `top`, `right`, `bottom`, `x`, `y`, `rest`, with the language precedence rest < axis < side) into per-side specifications: an omitted side stays unspecified, `none` removes the side, `auto` leaves it unspecified, and any other value is a stroke. A dictionary without side keys is not a sides dictionary. Side strokes keep which fields were given, like `specified_stroke`, so that they fold like the language. `cell_stroke_value` turns any cell stroke value into per-side strokes: a sides dictionary per side, `none` removes every side, `auto` leaves every side unspecified, and any other value is the same stroke on every side.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: the casting helpers report `ExpectedFound` with the vanilla accepted types, `UnexpectedKey`, `UnexpectedKeyValid`, `NegativeUnsupported` and `StrokeThicknessNotPositive` as keyed messages; `page_type_error` takes a list of accepted type names. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla `inset`, `outset` and `radius` of `box`, `block` and the shapes are `Sides`/`Corners` of `Option<Rel<Length>>` without sign checks (`lab/typst-original/crates/typst-library/src/layout/container.rs:94-141`, `visualize/shape.rs:109`); the layout clamps a corner radius into `0..=half the shorter side` and draws no arc for a non-positive one (`lab/typst-original/crates/typst-layout/src/shapes.rs:628-634`, `:1168-1176`). `box.with(outset: (y: 2.5pt))`, `block.with(outset: -3pt)` and `square(radius: -10pt)` compile (`styling/show.typ:show-selector-where`, `visualize/square.typ:square-rect-rounded`). Crystalline `extract_sides_from_value` and `extract_corners_length_value` (`01_core/src/compiler/stdlib/layout/casting.rs:151-176`, `:417-441` at the base) rejected negative sides and corners. A stroke of zero or negative thickness is also accepted by vanilla (`visualize/stroke.typ:stroke-zero-thickness`); `extract_stroke` (`casting.rs:249-255` at the base) rejected it with `StrokeThicknessNotPositive`.

**Decided behavior.** Negative inset, outset and corner radii are accepted as declared; the render clamps a negative resolved radius to zero (owner `compiler/layout/mod.md`). A stroke of zero or negative thickness is accepted; the layout paints no stroke for it (owner `compiler/layout/tiling.md`). Tests: `stdlib/layout/block.rs::negative_height_width_inset_and_outset_are_accepted`, `stdlib/shapes/rect.rs::negative_radius_is_accepted`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

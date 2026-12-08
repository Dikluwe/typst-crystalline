# L0 — tiling
Hash do Código: 9651f5bb

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/svg-preparation.toml sha256:fe0ab743c1021c51893406cde3ae40925535e1739888ef9b8287f66edfdaf896
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff
- 00_nucleo/prompts/_nuclei/tiling-placement.toml sha256:d6e2fba3d2143daec23bcf7a8d959ce59600f3b8ccc5fa35a853c4f6831e51e0

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/tiling.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

The current consumer implements the operations specified below at `01_core/src/compiler/layout/tiling.rs:15`, `01_core/src/compiler/layout/tiling.rs:124`, `01_core/src/compiler/layout/tiling.rs:144`.

Source inspection establishes current behavior and mechanical ownership; it is not a new bilateral parity measurement or evidence of upstream intent. Observable text, morphology, geometry and errors remain language-level obligations; buffer layout and traversal structure are implementation mechanics. Historical probes and their snapshot-specific qualifications are recorded in `lab/results/construction/diagnostics/sanitization-layout-history.md`. Historical pins do not certify current ratified `bd5ebec285505889e8ff1d4f68804ab147a699f3` without new measurement.

Full historical numerical/coverage/render observations and failed intermediate adapters remain in `lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/compiler/layout/tiling.md`. `lab/results/construction/diagnostics/geometria-numerica-ci-2026-10-13/before.json.gz` preserves source/owner/config/libm/compiler/UTC/status/diffstat at HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree. Host 4,968-case comparison found 69 trig/atan2 differences<=1 ULP, unchanged class/zero sign and matching sampled powers/hypot, not universal/new vanilla parity. Former diagonal libm::hypot 0.2.11 method was superseded by inverse-corner coverage, never a current required algorithm or permission for overflow-prone sqrt(w*w+h*h).

`lab/results/construction/diagnostics/tiling-cobertura-2026-10-14/before/results.json.gz` preserves source/owners/same HEAD/dirty diffstat/binaries/UTC at historical pin `9f2b6e8715237cb086899a42873660fe744622e8`, full-canvas Poppler 144dpi. Empty painted unexpectedly, dense coverage/cell-width/origin/offset controls failed. tiling.rs:35 used baseline origin,`:47` terminal cursor rather than Shape width,`:57` rejected no-items,`:76` used origin-centered square not inverse target corners. These were causal hypotheses needing RED/recollection, not prior parity.

`lab/results/construction/diagnostics/tiling-transformacao-2026-10-14/before/results.json.gz` preserves corresponding state/binaries/pin.90°+offset(3,5) yields vanilla SVG matrix(0 1 -1 0 3 5) versus rotated offset(-5,3). Pinned visualize/tiling.rs:173-174,375-377/layout/transform.rs:334-343 describes rotation about offset and T*R. render-comparison.json.gz distinguishes targets: quarter/no-offset Tekt PDF/SVG matches vanilla SVG while vanilla PDF differs 414 pixels>16; quarter-offset SVG differs 1,764. Full 240×192 white canvas uses librsvg/Poppler without approving crops/tolerances. Do not copy vanilla PDF defect or claim composed-parent/all-PDF parity.

The human approved manifest`d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d` for historical T1–T3; receipt: `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`. Bilateral Parent evidence and Solid controls remain in the approved contract; structural inspection does not replace them. `lab/results/construction/diagnostics/paint-root-2026-10-14/before/results.json.gz` preserves sources, dirty state, HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC, diffstat and binary hashes; it covers containers, Place and Rotate with Solid and Gradient Parent. The before-source/syntax-nodes inventory records this consumer's Group constructions/destructurings before editing: [85, 130, 147, 153]. `layout_types.rs:531–539` does not distinguish roots from technical groups; `helpers.rs:253–269` rebuilds Group and must preserve the field. Box groups background/body; Block leaves body flat except for clipping. Preserving coordinates is a language requirement; envelope form is mechanics. Approval does not close previously measured general Rotate/Box geometry divergences.

`lab/results/construction/diagnostics/tiling-preparacao-2026-10-14/before.json.gz` preserves HEAD/UTC/tree/diffstat/source-owner bytes/hashes. tiling.rs:35–81 mixed cell layout/validation/placement with target coverage,`:124–145` capped/cloned lattice; frame_paint.rs:40–48 already has approved TilingFrame; sub_frame.rs:358 returns causal width and checkpoint.rs:192,311 restores runtime. Pinned visualize/tiling.rs:235–299 validates size/spacing/offset/angle before/after layout and distinguishes empty Auto. Messages below come from that source where matching; pitch/legacy-body bridges are explicit Tekt choices, not inferred intent.

checkpoint.rs:409–415 clears suffix transaction/replay/depth on restore, while flow_suffix.rs:41–43 increments/decrements parent depth. tiling-preparacao-2026-10-14/isolation-red.log refutes initial extraction that erased parent's transaction. Preparation must preserve the surrounding envelope independently of unchanged shared checkpoint protocol.

`lab/results/construction/diagnostics/tiling-nativo-2026-10-14/before.json.gz` records HEAD, working tree, diffstat/UTC and sources/owners before migration. `layout_types.rs:510–511` still transports Paint/Stroke; `shape.rs:151–191` materializes only fill in groups; `tiling.rs:85` limits/clones the grid. `prepare_cell` already returns TilingFrame once per occurrence. Probes `tiling-preparacao-2026-10-14/{before,after}-renders/results.json.gz` establish that dense-open and stroke-open still diverge in all three targets. The contract was approved in manifest `d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d`; receipt: `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`. Preparation/object counts are transport mechanics; render, contours, text, geometry and diagnostics are observable language obligations.

## Exclusive ownership and current native preparation contract

Own only `01_core/src/compiler/layout/tiling.rs`, pure layout-phase Paint/Stroke preparation and one-cell TilingFrame, never exporter rendering/rasterization or Paint language mutation. Human-approved transport manifest `d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d` and pinned nuclei govern exact scope.

Private prepare_cell returns SourceResult<TilingFrame>, receives no target dimensions and enumerates no repetitions. Store one visual cell with physical size, signed spacing, offset resolved against pitch, angle and RelativeTo (Auto/Itself→Self_; Parent stays Parent). Lay out Content once at geometric origin, text installing its own baseline. Auto width combines causal width/item line_content_right extent with legacy terminal advance; height uses subframe extent. Establish local cell parent_bbox during layout and restore parent; Auto keeps legacy parent_bbox None until final implicit cell-root dimensions are known. TilingFrame itself is implicit paint root regardless of body groups.

Checkpoint existing flow/runtime, without labels/positions/counters duplicated or promoted into document page. Suspend parent transaction pending/active/rejected/checkpoint/replay/depth, prepare under neutral local envelope, then restore every field after checkpoint even on body diagnostic. Do not change checkpoint owner contract. Return newly produced causal body errors without consuming earlier document errors. Preserve visual items; annotation filtering/specialized resource collectors belong to native exporters.

Before body, reject explicit size nonpositive/nonfinite with `tile size must be non-zero and non-infinite`; nonfinite spacing with `tile spacing must be finite`; font-relative offset with `tile offset must not be font-relative`; nonfinite components/resolved offset with `tile offset must be finite`; nonfinite angle with `tile angle must be finite`. Nonpositive/nonfinite pitch gives `tile pitch must be positive and finite`, checked before body when explicit size permits. Auto empty/zero gives `tile size must be non-zero`, hint `try setting the size manually`; nonfinite Auto uses nonfinite-size message. Valid explicit size with empty body is successful transparent cell. Current Rust Tiling lacks source span, so detached span remains boundary; invent no source position. Return SourceResult, never representative color/transparent success on unsupported invalid input.

Legacy Image body bridges to Content::Image and same layout. Color/Gradient require explicit size and become rectangular original-paint Shape without fallback sampling; absence errors `tile size must be explicit for a color or gradient body`. This L1 bridge supersedes Content-only scope only as specified, never a general From<Paint> conversion.

Private prepare_paint/prepare_stroke preserve all Solid/Gradient data; Tiling calls prepare_cell and Arc without copy lattice. FrameStroke retains every geometric field/presence. Register causal SourceResult errors at emission rather than substitute color.

Final approved native transition removes materialize_fill and 10000-copy limit from productive path, replacing old temporary Group/clip lattice. Earlier Content-only/Some-empty-Group/declared-fill fallback/repeated-cell algorithms survive as archived construction, not current productive instructions. Do not raise old limit or restore copy-grid tests as production proof; replace mechanical grid tests with cell/placement/transport and preserve all visual refuters in native corpus. The one-cell preparation/isolation obligations remain.

## Placement, paint roots and exporter boundary

Pinned tiling-placement geometry remains language obligation independent of old lattice: `translate(offset - suppliedShapeOriginForParent) * rotate(angle)`; Self/Auto subtract no origin and parent origin is not rotated with grid. Periodic normalization transforms translation into inverse-rotation basis, reduces by pitches and returns to placement basis preserving linear coefficients, with finiteness checks first. This preserves large-offset periodic phase rather than saturating indices. Native target/cell coverage uses transformed geometry without body relayout; historical inverse-four-corner target coverage and candidate validation explain old adapter, not a newly imposed copy loop.

Preserve cell clipping/enclosing shape clip, paint order and actual size/spacing/offset/angle. Technical Groups/legacy fixtures use paint_root:false; reconstruction retains received value rather than inferring from dimensions/clip/matrix. Legacy copied cells were local roots while outer mask/matrix groups technical; current TilingFrame root is implicit. Do not reset true→false during projection/marker removal/rebase. Shape owns invocation and stroke geometry; exporters consume prepared paints/root/resources without moving layout into L3. Composed Parent/Place/nested coordinate parity requires its own bilateral proof, not merely local available origin/transport metadata.

## Acceptance and incomplete scope

Internal numeric/geometric corrections use ADR-0127 continuous flow with L0 first/RED→GREEN/restricted reseal, no new public signature/default/phase outside recorded approval. Preserve finite/positive validations, layout once and transformation order. Compare measured SVGs before/after declaring differences; host probe/structural transport does not certify every platform/global parity or compiler-byte identity. Build/all targets/core/Clippy/lineage pass without suppression.

Cell controls cover origin, Auto/explicit/empty, signed spacing, relative offset, angle/Parent, prebody validation, flow/runtime/transaction isolation and error propagation plus Image/Color/Gradient bridges without reduction. Count body once per occurrence, no target-area repetition cost. Keep transparency/Shape-auto-width/dense-below-old-limit/inverse-clip coverage/large-offset periodicity/rotation-pivot/cell-and-target clip/invalid-input/no-extra-layout historical refuters in native corpus. Old rotated-offset expected output is corrected only to invariant pivot under measured source, not a new tolerance. Recollect full bilateral PDF/SVG/canvas and validate workspace/build/fmt/lineage.

Preparation tests cannot substitute for integrated fill/stroke/resources/clipping/affine Parent/native targets/Solid-Gradient/page semantics and complete suite/build/doc/fmt/lineage. Metadata alone closed neither stroke transport nor native PDF/SVG/raster patterns; final native migration supersedes temporary-adapter incompleteness only when all approved transport/integration/verification are demonstrated. No production/tiling parity from build or one-cell structure alone. Remaining publication scope is separate.

Apply the pinned nucleus.Ratification supersedes older clauses awaiting approval or requiring declarative Paint/Stroke inside Shape only within the approved contract. Preserve all other existing behavior. L0 comes first, followed by RED→GREEN; explicitly migrate fixtures/consumers without a total From<Paint> conversion, PartialEq on carriers or a solid fallback merely to obtain a green build. Do not raise the old limit or move layout into L3. Validate fill/stroke transport, resources, clipping, affine Parent, native targets, Solid/Gradient controls, page semantics and the complete suite/build/doc/fmt/lineage. Prepared transport, native target integration and verification (historical T1c/T2/T3) are complete only together; a broken or partial intermediate state does not certify production. The remaining historical T4 scope and publication remain outside this package.


## Planned replay fixture compatibility

The actual core cfg compilation in `lab/results/set-page-header-implementation-2026-10-21/domain-red/receipt.json` fails before executing semantic assertions: the private flow replay list now retains `(Content, Option<source cursor>)`, while the existing tiling isolation fixture supplies bare Content and reads plain_text directly. This is a harness migration, not semantic RED. The approved opaque physical-page protocol changes no tiling behavior or public API. Migrate only that existing cfg fixture to `(original Content, None)` and project tuple Content when asserting the unchanged exact `outer replay` value. Preserve every count, expectation and productive algorithm, including transaction isolation.


## Issue 8894 — approved Stroke migration

Measurement: the source inventory and previous owner bytes in
`lab/results/construction/diagnostics/issue-8894-2026-10-31/` bind exact
HEAD/dirty diffstat/UTC and each affected source/owner before migration.
`stdlib/layout/stroke.rs:430–434` erases em; geometry.rs:81 carries only f64.
The explicit user approval in approval.json ratifies the public Length field
and occurrence-layout resolution, as specified by
`00_nucleo/prompts/core/entities/geometry.md`. This consumer retains its
exclusive responsibility and all other ratified clauses and controls.

Preserve full Length thickness through eval construction, field access and repr.
Resolve thickness with the effective occurrence font at existing layout consumers
and prepared FrameStroke boundary before scalar geometry/overhang is calculated.
Keep all other values, field-presence, validation/error priority, behavior and
previous approvals. Point-only fixtures retain exactly their numeric values.
The approved public/phase contract is bound in approval.json. RED→GREEN and
full proportional validation plus forward/reverse lineage remain required.


## Approved PNG byte source — first raster subset

Evidence: `lab/results/construction/diagnostics/image-input-scope-2026-10-31/`
contains bilateral source/format/reflection/render probes before this decision.
`lab/results/construction/diagnostics/png-bytes-2026-10-31/approval.json` binds
the explicit human approval and exact public proposal. ADR-0127 public/compatibility
gate is satisfied only for path:Option<String>, source:Option<Value> and PNG bytes
with original source. Raster phases, defaults and public constructor signatures
remain. SVG/PDF and format/raw pixels stay pending. JPEG/GIF/WebP byte admission and the measured WebP decode correction are completed by the subsequent explicit user request below.
The partial constructor is incomplete: temporary task admissao-png-bytes owns this
subset; admissao-demais-raster-bytes and cor-webp-pdf complete the named remaining
raster subsets. No claim of full image parity or #8996 closure.

Migrate only existing ImageElem literals to the approved optional file path and explicit source absence for legacy synthetic/test images. Preserve the previous path presence/value as Some, unless it is already a known synthetic empty path, which becomes None. Keep every render/layout/tiling/flow behavior and foreign change. Clones retain the original source; do not add a source from a fabricated filename.


## JPEG, GIF and WebP byte admission — completion

Evidence and explicit user request: `lab/results/construction/diagnostics/raster-bytes-2026-10-31/`.
The original ImageElem schema gate remains ratified. This extension adds no public
field, signature, trait, default, phase or compatibility change. ADR-0127 continuous
flow covers raster admission and the measured internal WebP color correction.
PNG behavior and source invariants remain; SVG/PDF and format/raw pixels stay out.

Extend the existing admitted byte raster set to JPEG/PNG/GIF/WebP while preserving the ratified optional path and original source semantics. The previous temporary pending subset admissao-demais-raster-bytes is completed here; original source contract and legacy absence remain. No new public schema, phase, flag or vector support.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Migrate legacy image literals to the approved optional format/SVG metadata; do not synthesize original source. Preserve format on reconstruction, existing frame geometry and raster behavior.

## Approved image-body storage adaptation — 2026-11-06

The owner explicitly authorized TilingBody::Image(Box<ImageElem>) in this
chat, as specified by the entity owner. Adapt existing construction sites
with Box::new and borrow/clone the contained ImageElem at the legacy bridge.
Preserve every image field, data/source/origin/format, body selection, existing
assertion, layout and export behavior. Do not change the old admitted-input
set, source acquisition, phases or defaults as part of this storage repair.
This clause authorizes only this consumer's mechanical adaptation; entity
representation is exclusively owned by core/entities/tiling.md.

## Diagnostic catalog migration (ADR-0133)

Batch `batch8` (ADR-0133): a zero tile size is `TileSizeZero` with the hint `TrySettingTileSize`; the finiteness and pitch checks (`TileSpacingFinite`, `TileOffsetFinite`, `TileAngleFinite`, `TilePitchPositive`, `TileSizeExplicit`) are Crystalline-only. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Locatable elements parity (2026-12-04)

See the measurement and evidence in
`00_nucleo/prompts/core/compiler/introspect/locatable.md` (same section).

Evidence: a tiling image body is laid out as `Content::Image`, now
locatable; `tiling_preparation_image_is_laid_out_once_and_preserves_resource`
found a position marker as the cell's first item. The cell checkpoint
already discards its captures and Locator steps.

Decided behavior: `prepare_cell` removes position markers from the cell
items, which no longer index a capture.

Approved on 2026-12-04 (“Sim, corrija”): vanilla-parity correction of locatable elements.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla rejects only a zero or infinite tile size (`lab/typst-original/crates/typst-library/src/visualize/tiling.rs:240-247`) and reports no degenerate pitch; `tiling(size: (-2pt, -2pt))` compiles (`visualize/tiling.typ:tiling-negative-area`). Vanilla PDF export paints no stroke of non-positive thickness (`lab/typst-original/crates/typst-pdf/src/shape.rs:49`). Crystalline `valid_size`, `prepare_cell` and `validate_placement` (`01_core/src/compiler/layout/tiling.rs:196-212`, `:258-275` at the base) rejected negative sizes and non-positive pitches, and `resolve_stroke` passed a zero-thickness stroke to the exporters, which draw a hairline.

**Decided behavior.** An explicit tile size is valid when finite and non-zero; the auto-size zero check and its hint are unchanged; a non-positive pitch is no longer an error. `resolve_paint` and `resolve_stroke` drop a prepared tiling whose cell width, height or pitch is not positive, so the shape paints nothing with it and the PDF exporter's placement invariant (`03_infra/src/export/tiling.rs:31-48`, which panicked in `03_infra/src/export/pdf_tiling.rs:66` on the first probe) still holds; `resolve_stroke` also drops a stroke whose resolved thickness is not positive. RED-first test: `negative_tile_size_and_zero_stroke_are_not_errors`; the `TilePitchPositive` case left the invalid-placement table.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.


## Shape field and block stroke parity (2026-12-08)

Measurement: at HEAD `4d4a2d50d` (clean tree) the base release binary and the vanilla oracle `lab/typst-original/target/release/typst` (pin in `lab/parity/vanilla.json`) ran every section of visualize/*.typ, layout/container.typ, styling/*.typ, layout/flow/*.typ and layout/table.typ with the shared test preamble. Only `visualize/stroke.typ` `stroke-fields-complex` (`shape does not have field "stroke"`) and `styling/show.typ` `show-selector-where` (`unexpected key "left"`) differed among the sections this package concerns. Base `tiling.rs:50` copied `dash` into the prepared stroke; em parts of a dash were lost before this point.

What must hold: `prepare_stroke` resolves the dash with `Stroke::resolve_dash` at the occurrence's font size, as it does for thickness. `FrameStroke` keeps its point-valued `DashPattern`; exporters are unchanged.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of shape fields and block strokes without a pipeline phase change.

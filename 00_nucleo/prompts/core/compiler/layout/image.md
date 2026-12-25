# L0 — image
Hash do Código: 96eefea9

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/flow-frame-width.toml sha256:0684f5fcab7844d2ac81dd302d9afc7c12595cf5651a9f4c7c91daea8166b3f7
- 00_nucleo/prompts/_nuclei/layout/horizontal-space-paragraph.toml sha256:bbcb7c79c93e3d2da4580dfbc5586174a9698f02e3d3579ea886a1ff2608ed4b
- 00_nucleo/prompts/_nuclei/layout/position-frame-carriers.toml sha256:1f0c020521a9654478f7ba3325005ba621fe5f26b307b56dc49e8c526fceb59f
- 00_nucleo/prompts/_nuclei/svg-preparation.toml sha256:fe0ab743c1021c51893406cde3ae40925535e1739888ef9b8287f66edfdaf896


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/image.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

The current consumer implements the operations specified below at `01_core/src/compiler/layout/image.rs:18`, `01_core/src/compiler/layout/image.rs:22`, `01_core/src/compiler/layout/image.rs:25`.

Source inspection establishes current behavior and mechanical ownership; it is not a new bilateral parity measurement or evidence of upstream intent. Observable text, morphology, geometry and errors remain language-level obligations; buffer layout and traversal structure are implementation mechanics. Historical probes and their snapshot-specific qualifications are recorded in `lab/results/construction/diagnostics/sanitization-layout-history.md`. Historical pins do not certify later snapshots. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for a new comparison.

The equivalent-input pinned SVG probes in
`lab/results/construction/diagnostics/font-demand-geometry-study/results.json` show that an
initial standalone non-text block moves when only text top-edge changes in
Tekt, while the pinned vanilla position remains the region's physical top.
This is observable geometry, not a requirement to copy upstream algorithms.
Those earlier controls do not cover the root Place regressions measured below; legacy subframe conventions remain unchanged outside the bounded correction.

Inspection of the subframe path in the owned consumer shows that cap-height is
queried before a branch whose ordinary positioning uses cursor_y directly.
`lab/results/construction/diagnostics/font-demand-geometry-study/catalog-counts/results.json`
records remaining actual Place catalog access; it does not prove every accessor
call is a catalog scan. The no-typography descendant controls discriminate the
unused query from the shared subframe's actual origin acquisition.

The five `place_regression_*` refutators in `03_infra/src/integration_tests.rs:5690` reproduce loss of configured empty-page dimensions, image clipping, text top edge, and unwanted catalog acquisition. `01_core/src/compiler/layout/helpers.rs:185` discards clip_rect; `sub_frame.rs:143` and `placement.rs:327` acquire unconditional ascenders. `mod.rs:1978` skips the initial empty page. The raster test at `03_infra/src/export/line_cap_tests.rs:204` uses an A4 viewport at 16 pixels per point for a single isolated line. Provenance and RED logs are recorded in `lab/results/construction/diagnostics/correcao-falhas-2026-09-28/`. These observations justify internal parity and fixture corrections, not a new public contract or a general speedup claim.

`box-contexto-2026-10-14/probe.json.gz`preserves sources/binaries/HEAD/working tree/UTC: Box, inset2pt, prefix and nesting publish (0,0) despite displaced paint. The direct-context baseline difference is separate; do not copy vanilla merely because it differs. `mod.rs:1131-1148/1180-1200` writes local points to runtime.positions; Box groups its body in another coordinate system; `finish.rs:295-302` seals the map without recomposing those points. Realized writes through or_insert; labels have a parallel map. HTML already carries private markers through the frame at `html_frame.rs:30-199`. Preserve single-pass registration and per-sub-store sealing under ADR-0073/0074 position/hybrid-model sections; do not adopt vanilla global introspection. Inspection of coordinates and its owners found absolute uses in Grid and explicitly local uses in Place/Box; nucleus qualification preserves both and requires page transformation without doubled origin. Earlier snapshot: `posicoes-compostas-2026-10-14/before.json.gz`. Geometry/identity are observables; carrier/index are mechanics.

`block-auto-width-2026-10-14/before/results.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC/diffstat/status/sources/binaries/argv and historical pin 9f2b6e871. The initial extractor sought blue as #0000ff; blue-geometries-corrected.json reads actual #0074d9 from the same SVGs without rerun. For Shape, Empty, Place-only, Grid and Stack, Tekt backing width is 160 versus pin54,14,14,68,68 respectively. `block.rs:222,416,453` uses available width; `line_commit.rs:753` loses cursor on closure; `sub_frame.rs:354` saves terminal cursor only. Pinned `flow/block.rs:145–166,281–290,339–363` distinguishes Auto from expansion. Geometry is language; witness structure is internal mechanics. Place contaminating width, leaking scopes, lost literal advances or changed explicit-container dimensions refute the hypothesis.

## Ownership and contract

This prompt owns only the named consumer. State storage and general coordination remain in `00_nucleo/prompts/core/compiler/layout/mod.md`; the contract below defines this unit's operations, not ownership of that hub.

Own the pure image dimension calculator and block-layout adapter. Read intrinsic pixels, DPI and EXIF orientation through injected ImageSizer, not a decoder or filesystem. Use DPI fallback 72 and convert by 72/dpi; metadata precedence is the sizer owner's responsibility. Preserve unknown-size fallback 100pt square. Orientations five through eight swap dimensions used for aspect/layout but retain original intrinsic pixel dimensions for export.

Dimension overrides preserve the current Float/absolute-Length projection. With both axes, retain the target rectangle and fit: stretch uses it directly; cover/contain preserve aspect according to the current wide-image branch. Center the transformed image in the target, clip only cover, and use target height for cursor/fitting. One-axis overrides preserve aspect with no target clip; no overrides use converted intrinsic dimensions.

Close pending text and apply the existing main-flow block spacing/collapse protocol, preserving the source's image spacing constant of 1.2em, matching the canonical default in `00_nucleo/prompts/core/compiler/layout/vanilla_defaults.md`. Keep the distinct post-text baseline anchor versus first/post-block cap-height anchor; subframes bypass this main-flow protocol. Preserve ordinary pre/post overflow requests and emit original bytes, intrinsic dimensions, orientation and alt without synthesis, keeping None distinct from Some(empty). Geometry follows the shared coordinate convention, not the old prose's upward-Y assertion. No renderer or PDF matrix policy is owned here.

When main-flow layout still has its initial baseline pending and no pending line,
place the first block at the physical region origin without acquiring typography
merely to add and subtract an artificial baseline. Mark that initial state handled;
retain the existing post-block cursor/margin protocol so later text can request its
own metrics. Explicit text top-edge must not move this block. Preserve pending-text
and subframe paths, dimensions, clipping/paint and existing overflow behavior except
that first-block fitting uses its actual geometric extent. Tests in this consumer
must discriminate explicit top edges and prove this path needs no FontMetrics query.
This internal parity repair does not change public API or pipeline phases.

Ordinary subframe block positioning must not query cap-height when the result is
unused. Preserve the current subframe origin and cursor/extent protocol. For a
shape whose actual extent triggers the existing new-page branch, resolve the
needed cap-height before transitioning pages, preserving its original style and
fallback coordinates. Image subframe positioning/extent does not use cap-height.
Keep the main-flow typography-dependent paths unchanged. This removes unnecessary
queries, not the subframe owner's initial catalog demand; no speedup is asserted.

A first image with an initial baseline pending and an empty line consumes a geometric origin in the dedicated root Place sublayout as well as in main flow. It must not request typography for that origin. Existing baseline-origin sublayouts still clear the pending flag before dispatch and retain their positions.

For fresh-block admission, a pending line with only direct position carriers is equivalent to empty. Preserve meaning of every other item and all dimension/fit/pagination rules.

Publish causal width of the layout target, or natural dimension without a target, at logical position. Cover overflow does not enlarge causal width.

## Acceptance and limits

Preserve the unit's current rendered content, morphology, causal positions/pages, styles and diagnostics, including the explicitly documented limits. Follow the existing static descendant interface without altering public signatures, defaults, compatibility or pipeline phase. This documentation does not authorize implementation of unresolved proposals.

Composed-position correction follows ADR-0127 with no public API/field/flag/default/phase change. L0 precedes RED→GREEN for coordinates, no fictitious paint/height, identity/order/visual clones/rollback; revalidate HTML, geometry, context/queries and complete suite.

This internal parity correction under ADR-0127 adds no public contract/default/phase. L0 precedes RED→GREEN/restricted resealing. Causal width is only part of the ongoing block-region/width/transport correction: Auto height/backing, late alignment, fractions, fragmentation, outset and PDF Parent retain their own criteria. Testing a carrier alone does not approve render. Preserve full bilateral controls/refuters, suite/build/doc/fmt/lineage/inventories.


## Batch D V16 measurement (2026-10-19)

Evidence precedes the decisions below. The exact HEAD, uncommitted file list,
UTC, source bytes, argv, source/output/binary SHA-256 and pinned oracle recipe
are recorded in `lab/results/v16-corrections-2026-10-19/batch-d/agents/measurement/probes/png-before.json`.
The oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, binary SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
SVG geometry is evidence of occupied layout space, not a byte-equality contract.
These observations establish behavior; they do not infer upstream intent.
`image.rs:139-144` accepts Float and the absolute component of Length;
`compiler/stdlib/figure_image.rs:431-432` forwards arbitrary axis Values without
typed validation. Thus unsupported values are reachable, not impossible. The
additional `axis-absolute-before.json` preserves source and diagnostics: boolean
and Float axes compile in product but are rejected by the oracle. Relative/em
axes have separate geometry debt; the current public calculator lacks region
and font-size inputs. This audit does not turn that debt into accepted language.
`calculate_dimensions` remains the owner of DPI, EXIF, intrinsic fallback and fit.

### Decision and refuters

At extract_pt, explicitly classify every current Value variant: Float and Length
retain existing projection; all other types retain None at this private bounded
projection. Auto means no explicit axis; other unsupported values are not a
proof of valid source syntax. Do not broaden this helper, silently coerce types,
or change a public signature to discharge V16. Axis source validation and
font/region-relative resolution remain open debts; a caller resolving them into
supported values would refute the claimed loss. Preserve target-vs-image bounds,
clip behavior and fit/aspect/DPI/orientation. Future Value variants must force a
new decision at this exact match. ADR-0127 continuous internal flow applies.

## Image flow and horizontal paragraph correction — 2026-10-27

Measurement precedes this correction: `lab/results/construction/diagnostics/image-flow-cause-2026-10-27/{baseline.json,results.json,refuters.json,completion.json}` binds HEAD212aed044, uncommitted inputs/diffstat/UTC, pinned64c5e8c0/tree483bd6f1/SHA22897f93 and received Tekt SHA2941a5ba. Direct PDF streams show image1 at y5 and images2–16 at y13.2; vanilla has eight30x20pt images per page at step46.4. Removing h gives vanilla step33.2 but retains Tekt overlap. Margin30 still resets later images to13.2; a60x40pt image does too. Source `image.rs:198,325–335` advances cursor without publishing the physical end consumed by `cursor.rs:128–169`. Vanilla `rules.rs:771`, realization `lib.rs:1061–1087` and flow `collect.rs:162–188,240–285` distinguish image blocks and h-only paragraph gaps. These are language/geometry observations, not a requirement to copy buffers, PDF bytes or upstream execution structure. No upstream intent is inferred.

Classification: private parity repair, continuous flow ADR-0127. No public fields/signatures/trait methods, new product mode, phase change, dependency or compatibility break. Keep all received footnote/R11–R13/JPEG work. New shared obligations are pinned in the horizontal-space-paragraph Nucleus; this owner authorizes only its exclusive consumer.

### Exclusive correction

Place each main-flow image from the physical preceding frame end plus one collapsed above/below gap, not from a stale text baseline. Do not invoke generic block-to-text admission just to place another image. Before placement close pending h-only paragraph through its owner; distinguish actual causal line from zero-paint paragraph closure. Publish image target end to existing baseline/descent/flow-end witnesses; keep below pending, not physical height. Use target bounds for fitting, natural bounds without target; preserve cover/contain clip, intrinsic/DPI/orientation/alt/original bytes. Fit actual candidate top+height against the region and recover geometric top after transition; pending below alone must not create terminal pages. Keep first-block no-typography and ordinary subframe contracts. Existing after-text behavior and inline containers need independent controls, not a universal certificate.

Add assertional module RED before implementation: repeated plain images, changed margin/height, sixteen images separated by h(1pt)/h(0pt), exact image-fit without terminal blank, first fresh block metrics, and checkpoint/subframe isolation of the h cause. Require the original sixteen images at all distinct correct rectangles and8+8 pages; no acceptance by page count alone.

Require targeted RED→GREEN, bilateral PDF/SVG<=0.001pt, source order/complete image counts, all source-margin/size/spacing refuters, prior R8–R13/notes and A–H/R1–R7, full build/tests/Clippy/fmt/Rustdoc and full lint without warning/error. Preserve known tracking/paint limits; remeasure JPEG latency/RSS against received/legacy/oracle and retain R6 resource bounds. Snapshot provenance and preserve unrelated inputs/historical receipts. Validate V15/V26 before restricted resealing; no commit/push.

### Margin refuters and precedence refinement

The same before-fix `image-flow-cause-2026-10-27/results.json` records par-spacing0 and block-spacing0 reducing vanilla image steps to20pt while received Tekt remains at13.2 positions. Pinned Block margin collection distinguishes explicit block values from Auto's paragraph fallback; `layout/raw.rs:168–190,200–225` already implements this existing style-chain priority. Measure before deciding: these data supersede the older unconditional1.2em image-margin clause only for this correction. Resolve each edge from block.above/below, then block.spacing, with Auto stopping lookup and falling back to par.spacing/default1.2em. Preserve explicit zero and negative values. Explicit block margins outrank adjacent weak paragraph margins; equal-priority neighbors collapse to max. Store existing prev_margin_is_parbreak according to Auto versus explicit below, not a new public state. Add a RED assertion covering zero/Auto/asymmetric style margins before changing this formula. No new public setting or signature.

### Measured lexical horizontal scope refinement

The candidate2 frozen state and pilot/geometry.json in image-flow-fix-2026-10-27 show mixed-h-scopes and siblings-h-scopes differ by43.2pt at the third image, while sole-h-scope and wrapper-h-scopes match. Equal styled siblings do not establish a shared lexical paragraph wrapper. Resolve h-only paragraph spacing from the nearest actual common StyleChain ancestor of all producers. Preserve the original anchor and monotonically narrow to its ancestor; do not infer lexical scope from equal values. Existing raw_deltas supplies identity without a public contract change. The private pending state stores an Arc-backed source chain and ancestor depth; normal one-producer closure resolves directly, mixed scope may reconstruct only the ancestor suffix for resolution. Checkpoint clones, subframes save/clear/restore, region reset and real-line absorption apply to this complete state. No public API, source reevaluation, paint, dependency or phase change. Require RED→GREEN for mixed outer/sibling scope and sole/wrapped controls, then rerun full validation.

Terminal h test projection: PagedDocument::plain_text joins physical pages with a newline even when each page has no text items. Assert exactly that structural separator for the required second empty page, while retaining strict page counts, image y5/y18.2 and no synthetic painted text. A page separator in this utility is not a fabricated glyph or Content. The first terminal GREEN attempt failed only this incorrectly empty projection after the required page began to exist; retain that attempt.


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


## Approved SVG/SVGZ extension — 2026-11-01

Human ADR-0127 approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Exact contract and phase: `lab/results/construction/diagnostics/svg-image-gate-2026-10-31/proposal.md`. This scoped extension supersedes earlier SVG scope-out/prohibitions only for this feature; preserve unrelated contracts.

Supersede the raster-only byte-emission clause only for SVG. At each effective image occurrence after show/styles, invoke ImageSizer::prepare_svg with retained origin/span and effective family chain/fallback. L3 performs the preparation; L1 only coordinates the injected port, diagnostics and geometry. Convert fractional CSS pixels by 72/96, use existing fit/flow/clip/alt logic, and emit prepared bytes plus Svg format. Source reflection remains original. Attach preparation failures to retained source span via existing layout_errors, warnings via existing warning carrier; never silently emit an empty image for a preparation failure. Public calculate_dimensions and raster 72-DPI/EXIF path remain unchanged.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Apply the approved SVG extension while preserving original source and existing raster behavior.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Migrate legacy image literals to the approved optional format/SVG metadata; do not synthesize original source. Preserve format on reconstruction, existing frame geometry and raster behavior.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Transport the approved selected image format and SVG provenance through existing constructors/clones without changing raster behavior or inventing source. Legacy literals use explicit absence; reconstruction preserves the existing format.

## Diagnostic catalog migration (ADR-0133)

Batch `batch8` (ADR-0133): a decode failure is `FailedToDecodeImage`, with the decoder text as `External`. A failed SVG preparation is `FailedToDecodeImage` with the keyed preparation error as a `Nested` argument. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Layout feature parity (2026-12-06)

**Measurement.** Vanilla bounds the natural image size by the available region when neither `width` nor `height` is given, keeping the aspect ratio (`lab/typst-original/crates/typst-layout/src/image.rs:43-52`). Crystalline laid out the natural size even past the text width (`image-decode-svg`).

**Decided behavior.** `bounded_natural_size` (`01_core/src/compiler/layout/image.rs:108`) scales the natural size down to the available width when no axis is given (`image.rs:304`). An infinite available width leaves the size unchanged.

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

## Equation font (2026-12-17)

**What must hold.** The warnings of SVG preparation enter `layout_warnings` as warning diagnostics with a detached span, as the pipeline built them before. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/equation.md` (section of the same date).

Approved on 2026-12-17 (“C2 completo”): vanilla-parity correction of the equation font, its fallback and its diagnostics; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Relative sizes — 2026-12-25

### Measurement

Pinned `typst-layout/src/image.rs` sizes an image inside the region given by its
declared width and height, relative values included. This consumer read only
fixed values, so `width: 50%` or `width: 100%` drew the natural size.

### Decided behavior

A ratio or relative width is resolved against the available width and a ratio or
relative height against the region height, before the existing override and fit
rules. Against an unbounded extent the value is ignored as before. This
supersedes the fixed-value projection of the contract above.

Prepared on 2026-12-25 after the request (“Sim, nova rodada”): vanilla-parity
correction of geometry, without a protected contract or pipeline phase change;
reviewed and approved by
the user on 2026-12-25 (“Sim, aprovo”).

**After.** Base `caa872db6b`, both packages of this round together, binary
`cbbd9f39c93b…` against `7015247d3beb…`, 3829 upstream sections: no section changes to a worse
class; no section depends on this correction alone to match.

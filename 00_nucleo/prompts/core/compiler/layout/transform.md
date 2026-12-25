# L0 — transform
Hash do Código: 27c522b6


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/transform.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/element-form-b.toml sha256:7510f3bba27256221d4447db608839af562ac71b4eacc0c042f693b531a95184
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/layout/text-separators.toml sha256:88391e330334a2221170109c82b5dbf1fb60c4d2f6e2660e732df24b67554d9f
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff
- 00_nucleo/prompts/_nuclei/transform-semantics.toml sha256:6345ad9c825988872fb53b94c574f61e85a7c21074597400c33bd13ae6a3f68d


## Evidence before specification

The consumer was inspected at `01_core/src/compiler/layout/transform.rs:26`. Current behavior and ownership inspection is not upstream intent or new bilateral certification. Semantics/syntax/morphology, positions, advances and diagnostics are language observables; upstream enum/struct shape and speculative measurement steps are mechanics. Historical `9f2b6e8715237cb086899a42873660fe744622e8` probes below do not certify current `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Full measurements and former wording remain in `lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/compiler/layout/transform.md`.

`lab/results/construction/diagnostics/transformacoes-2026-10-14/before.json.gz`, results.json.gz, controls/results.json, binding-controls/results.json and context-controls/results.json preserve HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, dirty tree, UTC/diffstat, sources, commands and binary hashes. Local entities/stdlib reduced operations and arguments to matrix/body; pinned `typst-library/src/layout/transform.rs` and `typst-layout/src/transforms.rs` preserve native identity, styles, region, origin and reflow. Probes distinguish fields, func, explicit defaults, native equality, Scale axis overrides, Move percent/em, unknown lexical fields and contextual getters. The first contextual labels targeted a wrapper and are invalid; context-controls fixes that. HTML upstream warns/drops bodies, while the Crystalline strict HTML contract rejects the operation. Human receipt `lab/history/construction/records/00_nucleo/materialization/transformacoes-tipadas-2026-10-14/approval-receipt.json` approves manifest `960f20a8593874da3f3588281dbefa535e4e0ade8109ae117acbd4f5a038281d` for implementation/tests of the typed family and its integration; publication is excluded.

The same diagnostic's after-first probes and inspected unaligned images separate real percentage regions from pagination sentinels, and native block semantics from generic Rust Matrix; pinned `typst-layout/src/rules.rs:725-739` supplies language evidence. refuters-first/results.json.gz and implementation/reflow-before.json.gz show Scale/Rotate wrapping discrepancies; pinned transforms.rs:40-46,80-88,205-218 measures under an adjusted region. refuters-second exposes Block's Auto-height sentinel hiding a finite exterior region. png-afim/validation/followup-architecture.log identifies private classifier defaults. logical-before-complete/results.json.gz measures long-word/wide-shape/inline overflow reflection and weak-versus-literal terminal spaces; pinned flow/distribute.rs:650-651 limits logical frame dimensions without clipping children. shape-dim-before-complete and implementation/shape-dim-green-final.log refute using root width rather than Block80/inset5 inner 70: Rotate0/Rect50% needs 35pt, not 37.5pt. Sources, exact dirty state, UTC and binaries are retained in these receipts.

Source→PDF RED probes in `lab/results/construction/diagnostics/fatia-funcional-tekt-2026-09-28/` and inspection of this consumer's FrameItem handlers precede textual-separator changes. Public-contract approval in `00_nucleo/prompts/core/entities/layout_types.md` was received on 2026-09-28 and recorded in materialization provenance.

Bilateral probes/exact state in `lab/results/construction/diagnostics/identidade-hifen-discricionario-2026-09-28/initial.json` and before/ measure U+002D versus SHY with coincident geometry in eight controls. This consumer's FrameItem traversal is archived in approved-before/. The owner confirmed `00_nucleo/prompts/core/entities/layout_types.md`.

The human approved manifest`d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d` for historical T1–T3; receipt: `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`. Bilateral Parent evidence and Solid controls remain in the approved contract; structural inspection does not replace them. `lab/results/construction/diagnostics/paint-root-2026-10-14/before/results.json.gz` preserves sources, dirty state, HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC, diffstat and binary hashes; it covers containers, Place and Rotate with Solid and Gradient Parent. The before-source/syntax-nodes inventory records this consumer's Group constructions/destructurings before editing: [149,303]. `layout_types.rs:531–539` does not distinguish roots from technical groups; `helpers.rs:253–269` rebuilds Group and must preserve the field. Box groups background/body; Block leaves body flat except for clipping. Preserving coordinates is a language requirement; envelope form is mechanics. Approval does not close previously measured general Rotate/Box geometry divergences.

AST spans, patterns/guards/bodies and complements were checked before code. `lab/results/construction/diagnostics/tekt-frame-items-2026-10-16/before.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC, sources/L0/configuration, hashes, status and git diff HEAD --stat. classification.json records 70 cases/complements across 26 owners using pinned CI-parser tree. Relevant L0 clauses were read with source; this proposes neither new architecture nor inferred upstream intent. Rust patterns/exhaustiveness are mechanics; product semantics/morphology/geometry/effects/diagnostics remain unchanged.

Covered FrameItem AST sites are F036/F037 `layout_matrix` at 183/197 and F038 at 273.

## Exclusive ownership and current contract

Own only the declared consumer; hub state and coordination remain in `00_nucleo/prompts/core/compiler/layout/mod.md`, and private HTML marker extraction/removal in `00_nucleo/prompts/core/compiler/layout/html_frame.md`. The typed Move/Rotate/Scale/Skew rules below supersede conflicting generic-matrix rules only for those native variants. Explicitly consume TransformOperation; keep Matrix in its own legacy arm, never as fallback for native variants. Preserve private signatures, static topology, Group/local children and nested fixup paths. Keep technical Group paint_root false and preserve received paint_root during reconstruction without inferring it from dimension/clip/transformation. Keep other fields, drawing and resources. Carrier migration alone does not certify exporter integration, Parent painting or production tiling.

For generic Matrix, retain existing measured-subframe pivot, inline extent and reflow behavior. Ignore only direct private HTML markers when measuring bounds/pivot, but transport them as transformed children. Centered reconstruction includes matrix.tx/ty as well as pivot terms; never lose Move translation, derive bounds from marker coordinates or apply parent origin twice.

Transport TextSeparator position, consumed advance, style and origin in child order without new ink, baseline or advance. Exclude it from the second inline AABB max_x after sub_items rebase: a carrier must not enlarge orig_w_exact or move the pivot. Treat TextReplacement as a transparent visual envelope in this owner's traversals; descend into children preserving text, order, coordinates and existing calculations, without a new algorithm or advance. The pinned text-replacement nucleus shares invariants only; this prompt owns only its declared consumer.

Native operations measure the body's actual logical frame and baseline, including spaces, Box and empty content. Ink bbox or font edges are not universal substitutes. Ignore private HTML marker bounds without removing their transport; retain fixup paths, separators, Source, TextReplacement, resources and collectors.

Move resolves Rel<Length> against the actual usage region and em against current font style, translates paint while retaining logical size/baseline/advance. Rotate/Skew resolve angles/defaults. Scale resolves Ratio directly, Length against measured logical body dimension; one Auto axis follows the other's factor, and two Auto axes yield exactly `x and y cannot both be auto`, including through set. Preserve zero and negative factors without identity normalization; measure degeneracies before choosing diagnostics and invent no convenient limits. Preserve lexical unknown fields, native identity and defaults, and partial style folding rather than baking derived style.

Resolve each origin axis over the logical frame, using frame top rather than arbitrary baseline: T(pivot)*M*T(-pivot). Start/End use effective direction; partial alignments fold with inherited/default axes. Apply parent position once. Do not infer reflow from orphaned alignment, body type or matrix coefficients.

Reflow false keeps the body's logical box/baseline and changes only paint, including block/place/nested/inline contexts. Reflow true transforms all four frame corners, translates by their minimum and updates size/advance. Scale without vertical flip preserves the transformed baseline; Skew preserves the transformed baseline line at frame midpoint; Rotate/vertical flip use measured observables rather than an invented universal font baseline. Keep labels/text/clips/resources/reading order.

Approved unit resolution moves from premature eval extraction to layout. Evaluate body effects and diagnostics only once: speculative sublayout uses existing checkpoint restoration for cursors, collectors and context, without globals. Exporters neither evaluate arguments nor need TransformOperation. Keep errors preventing region determination; successful effective composition produces effects once.

All four native language functions are block units in flow, including within Place. Outer Box establishes an inline occurrence. Close the preceding line, collapse current block above/below, register logical end/width and preserve internal frame baseline. Matrix retains legacy flow. Reflow false does not make a native function inline; origin/bbox do not include external margin. Move uses the actual percentage region rather than a pagination sentinel. Explicit finite Block height wins, otherwise use saved relative_region_size, then the page at root; retain infinity if the actual exterior region is unbounded.

For reflow true, measure under the transformed region: Scale divides each regional dimension by absolute factor, Rotate uses the inverse-rotation region bbox, Skew its shear bbox. Preserve infinite dimensions and zero factors without replacing them by identity. Resolve Length against the original logical body size before adjusting the region; Auto follows the other factor. Compose under the measured logical-size region. Reflow false and Move retain original region. Do not deduce width from ink bbox. Speculation must not duplicate labels/counters/notes/collectors/diagnostics and must preserve blocking measurement errors.

Private first_baseline and terminal_native classifiers enumerate nominal alternatives lacking baseline/native-terminal status, so new variants require compiler decisions. Preserve measured results, existing wrapper transparency and Matrix behavior.

Use the subframe's causal logical width capped by regional width; terminal cursor and descendant ink must not enlarge it. Overflow children still paint, with no implicit clip. Origin/reflection/absolute Scale use that logical width. Preserve terminal literal text advances and explicit h, exclude terminal weak markup spaces; Place/overlays add no flow width. Within active Block, block_place_region's inner width takes priority over root available_width for native body measurement/composition, including absolute Scale; outside Block retain available_width. Matrix legacy is unchanged.

Replace only F036/F037 fallback patterns by FrameItem::TextReplacement/Semantic/Link and F038 by FrameItem::TextReplacement/TextSeparator/Semantic/Line/Link. Preserve complete prior bodies, earlier arms, guards, transforms, calls, returns and order. Preserve callbacks/effects/metadata/clipping/fonts/positions/paint/width under their current owners. This work does not expand traversals, turn wrappers into leaves or substitute text/ActualText for geometry. Test helpers preserve fixtures/expected outputs/tolerances/counts/Unknown failure; cleanup cannot accept missing observation. Nominal alternatives retain the prior shared body and visible informative V19 notes; one arm's execution does not prove every alternative.

## Acceptance and limits

Require causal geometry/default/partial/extreme origins, reflow false/true, Scale x-only/factor override/absolute-auto, Move percent/em, Skew/nesting, inline math/text baseline, following content, page breaks, RTL, empty/zero/flip, clips, Parent gradients and resources. Compare source→PDF/SVG/PNG and fields before/after realization; do not align images to hide position. Strict HTML outside islands keeps its owner's diagnostic without dropped bodies. Refute lost field presence/identity, baked style, wrong origin, lost error, false-reflow advance changes or body loss.

Require RED→GREEN on Scale 200% word wrapping, negative factors, absolute x/Auto y, Rotate reflow, set/aliases, false-reflow controls, explicit/nested relative regions, spacing, siblings, rollback, long words and oversized Shape/Box, literal-versus-markup terminal spaces, isolated h, nested transformations and Block80/inset5/Rect50%. Check actual content/positions, not image counts. Baseline of boxes, RTL and other independently measured corpus divergences remain open; paint-root carrier/build does not close general Rotate/Box or tiling parity.

Preserve observable text/geometry, adjacency controls and pinned invariants. TextReplacement acceptance covers text/boxes, causal tests, recursive transport and literal-hyphen controls, never PDF bytes or new selection.

L0 comes first, with RED→GREEN and restricted resealing. Preserve geometry/text in source→PDF/SVG controls and revalidate suite/build/doc/check/fmt/lineage. This metadata migration neither replaces Shape.fill/stroke with FramePaint nor implements PDF/SVG/raster patterns. Prepared paint transport, native exporter integration and verification (historical T1c/T2/T3) remain explicitly open and already authorized. Build success does not establish tiling parity or production readiness.

Internal continuous-flow ADR-0127 maintenance introduces no enum/field, trait method/public signature, default, dependency, compatibility or phase. Do not materialize historical pending proposals. L0 precedes restricted bilateral resealing. Add no suppression, threshold change or match→if-let rewrite to hide V16.

Before code, run new FrameVisitor control and workspace suite with unchanged expected outputs, and establish structural RED for 70 family warnings through AST reading. Afterwards require zero covered-family V16 and no new warning, retaining external V16 as pending. For productive core matches reached by cargo check -p typst-core, use a disposable copy with a sentinel FrameItem variant to measure absent E0004 barriers before/present after. The probe covers only compiled sites, not cfg(test) helpers or L3 blocked by dependency. Across the whole package replay patterns/guards/bodies, verify unchanged enum/signatures, real build/tests and no stub bodies.

Revalidate full workspace suite, cargo build, Clippy workspace/all-targets -D warnings and -D unfulfilled_lint_expectations, fmt, Rustdoc -D warnings with four HTML indexes, strict/reverse V1/V5/V15/V26 lineage, SARIF and diff --check. Freeze sources/L0/configuration during commands. Heavy commands run sequentially with MemoryMax 12GiB/MemorySwapMax 0/CARGO_BUILD_JOBS1. Structural cleanup does not establish new global parity, memory gain or measured AI benefit.

## Source-owned physical page child transport

### Measurement and approved scope

At the implementation baseline, `transform.rs:49–58 and :640–657` selects the
actual body/subframe or deferred-body operation. Exact source/L0 texts, full
SHA-256, UTC, HEAD and working-tree state before this amendment are archived in
`lab/results/set-page-header-implementation-2026-10-21/agents/realization/child-adapters/before.json`.
The approved review SHA-256
cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039
and human `approval.json` under the implementation evidence ratify this finite
physical-page source-routing phase. Existing geometry is preservation, not a new
claim of upstream intent, global page parity or completed historical proposals.

### Exclusive routing contract

The legacy Matrix body uses TransformBody in the ordinary-origin planned subframe; the actual native transform composition uses TransformBody in the geometric planned subframe. Native preliminary measurement stays unplanned, never consumes a resolution or publishes semantic packets. Preserve operation/reflow/region/pivot/baseline/clip/decor and final affine formulas exactly.

Use private parent-descendant protocol helpers with explicit typed source edges;
no new public API, entity field/variant, generic mapper, callback execution,
source re-evaluation, result cache or layout-from-Frame semantic reconstruction.
Retain legacy behavior when the planned cursor is absent. Actual source packets,
source parentage and physical placement remain distinct; measurement cannot
publish actions, consume transcripts or leak tentative diagnostics. Preserve
existing current styles, original/visual identity, per-store position sealing and
all stated geometry/effect/error limits. In particular, deferred footnote/float
causality versus later physical placement requires source-bound language controls;
this routing amendment does not declare that universal paint order is semantics.

Require actual nested source Context/Figure/label/counter cases, repeated pages,
no-paint children, wrong-edge/foreign cursor rejection, measurement inertness,
retained/deferred/rollback and existing geometry/baseline/clip/float/note tests.
No old assertion, fixture, diagnostic or explicit pending limitation is weakened.
L0-first source-current RED→GREEN, scoped lineage/graph/seals and full established
gates remain mandatory before completion.


## Measured nonexpanding Repeat alignment — 2026-10-22

### Evidence before decision

`lab/results/remaining-parity-2026-10-22/repeat-refuters-before/measurement.json.gz`
retains exact source/font/binary/build inputs, UTC2026-10-22T12:02:34.973885+00:00
through12:02:51.345977+00:00, uncommitted HEAD
`cf21f47a3b63f0e9fc5308925e1d0b67925e7227` and its dirty-file stat. Product
SHA-256 `9f696f72294ea255cb5ef499e1882265c52e73b2d91dc1ca0bf76768ea803fcb`
and ratified oracle commit`bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, executable
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`
are pinned. The eight-source manifest and full matrix are in the adjacent
`agents/repeat/` evidence. Nested fixed-child center/right and unequal-width
multiline center/right fail; decorated multiline also loses line paint.
Direct Shape, natural text and an explicit inner-left override are GREEN.
Repeat clears inherited alignment before composing its piece; pinned upstream
`typst-layout/src/repeat.rs:19,55–59` preserves lexical styles and separately
places copies. `shape.rs:251–283` emits flow geometry without line alignment,
refuting global translation. Nested-only inheritance does not fix the measured
multiline defect. Language geometry/paint are required; data structures and
iteration mechanics are free under ADR-0107. Classification and pre-edit hashes
are preserved in `agents/repeat/classification-before-L0.json`.

### Private contract

Preserve decoration metadata through existing transforms and translations without deriving identity from geometric values. Completed independent local scopes resolve their own line association. No transform formula or public API changes.

Require genuine declared-metric RED→GREEN for nested center/right, unequal-width multiline and decorated multiline; preserve direct Shape/natural-text/inner-left controls, source effects once, rollback, complete bilateral PDF/SVG geometry at the unchanged bound, all tests and both lineage directions. No warning suppression, ignored case, threshold relaxation, fake source identity or public/phase expansion.

## Explicit optional absence and closed-domain preservation — 2026-10-23

### Evidence before decision

The exact source and owner bytes, HEAD, dirty-tree stat and initial nine V16
findings are preserved in
`lab/results/v16-option-exhaustiveness-2026-10-23/before-state.json`,
`before/` and `before-v16.sarif`. The parser source
`tekt-linter/03_infra/rs_parser.rs:1605–1621` classifies every bare identifier
pattern as a catch-all, including the Option unit variant `None`. The Rust
compiler resolves that name to the unit variant; qualification makes that
existing nominal meaning explicit to both tools. These are mechanical
coverage observations, not a newly discovered runtime failure or new vanilla
parity claim.

### Exclusive correction and acceptance

`transform.rs:469–474` already enumerates Auto/Ratio/Length TransformScale and absence. Qualify only the absence pattern as `Option::None`; preserve identity factor on omission, Auto axis following, absolute-length basis, zero/negative factors, diagnostics and reflow. Retain the exhaustive match rather than introducing a wildcard or conditional rewrite.

Use ADR-0127 continuous internal flow: no public contract, default, phase or
compatibility changes. Add no lint exception, allow/expect attribute, severity
change, suppression or match-to-if rewrite. Preserve all existing assertions
and pending limitations. The initial V16 gate is structural RED; preservation
tests may already pass before implementation and must not be misreported as
behavioral RED. Require the final unfiltered linter, tests, strict Clippy,
rustdoc, formatting, canonical paths and both lineage directions.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Diagnostic catalog migration (ADR-0133)

Batch `batch8` (ADR-0133): `scale` with both factors `auto` is `TransformBothAuto`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Natural width of a body with a block equation (2026-12-25)

**Measurement.** Measured 2026-12-25 on `d1128e8546` (clean tree) against the
pinned vanilla (`e36333ee02be2066…`), on a 160pt page with 10pt text.
`#rect($ b $)` is 78pt wide against 16pt in vanilla, and `square`, `circle`
and `ellipse` grow with it; a numbered equation gives 78pt where vanilla fills
the 140pt region. The body is measured with the equation centred in the region,
so its width reaches the centred right edge. Vanilla sizes an auto shape by the
body's own frame (`typst-layout/src/shapes.rs:503-540`).

**Classification.** Language: what the document shows (ADR-0107). Parity
correction, continuous flow (ADR-0127).

**What must hold.** A native body with a block equation among its flow parts is
measured and composed at its natural width, so the shape around it fits the
equation; a numbered equation still takes the whole region.

**Limits.** A block equation under `align` inside an auto shape still takes the
whole region. `quote`, `figure` and the spacing of `pad` are not covered.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

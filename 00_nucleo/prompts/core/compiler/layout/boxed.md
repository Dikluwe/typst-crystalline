# L0 — boxed
Hash do Código: daef9829


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/boxed.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/element-form-b.toml sha256:7510f3bba27256221d4447db608839af562ac71b4eacc0c042f693b531a95184
- 00_nucleo/prompts/_nuclei/layout/installed-line-ascent.toml sha256:993c94c8c186448b35b1ba8a0d84c1aadd95e9db0a09b19394fe95b08db52c7e
- 00_nucleo/prompts/_nuclei/layout/nonexpanding-math-frame.toml sha256:8e6bd0ef718cc6d7e11292996777437b7f0fdb88c3c39d9d441c721459758563
- 00_nucleo/prompts/_nuclei/layout/optical-overhang.toml sha256:8c4e3b767247e54f966c3a86be1b528b030dc4c8d05ea9b358533351720a3cf2
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/layout/position-frame-carriers.toml sha256:1f0c020521a9654478f7ba3325005ba621fe5f26b307b56dc49e8c526fceb59f
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/layout/text-separators.toml sha256:88391e330334a2221170109c82b5dbf1fb60c4d2f6e2660e732df24b67554d9f
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff


## Evidence before specification

`01_core/src/compiler/layout/boxed.rs:17,387,415` was inspected. It establishes current behavior/ownership, not upstream intent or new parity. Historical probes do not certify current oracle `bd5ebec285505889e8ff1d4f68804ab147a699f3`. All chronological measurements remain in `lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/compiler/layout/boxed.md`; language geometry/text/styles/errors govern, representation mechanics may diverge.

box-dimensoes-2026-10-13/probe.json.gz, containers-clip-2026-10-13 and box-composicao-2026-10-13/before.json.gz preserve sources, exact HEAD/dirty tree/status/diffstat/UTC, binaries and pinned oracle. They refute missing right inset, tail-only collection/double Shape translation, added outset advance, vertical-only clip/no radius and proxy baseline. Measured upstream container.rs:96-127, inline/box.rs:26-50 and flow/block.rs:255-295 support full-frame composition. stroke/before/results.json, first-validation.json.gz, stroke/after/results.json and radius-legacy-before.json.gz distinguish mask inner stroke edge and external/central/internal radii; pinned shapes.rs:617-662,1163-1178 supplies source evidence. The constrained-measurement agreement is separately owned by `00_nucleo/prompts/core/compiler/layout/measurement.md`.

`lab/results/construction/diagnostics/caminhos-residuais-ci-2026-10-13/before.json.gz` inventories the unused local at 263; no new parity follows. Installed-line-ascent and position-frame-carrier probes distinguish geometric first baseline from fictitious font strut and sealed document coordinates from paint-only observation.

Source→PDF RED probes in `lab/results/construction/diagnostics/fatia-funcional-tekt-2026-09-28/` and inspection of this consumer's FrameItem handlers precede textual-separator changes. Public-contract approval in `00_nucleo/prompts/core/entities/layout_types.md` was received on 2026-09-28 and recorded in materialization provenance.

Bilateral probes/exact state in `lab/results/construction/diagnostics/identidade-hifen-discricionario-2026-09-28/initial.json` and before/ measure U+002D versus SHY with coincident geometry in eight controls. This consumer's FrameItem traversal is archived in approved-before/. The owner confirmed `00_nucleo/prompts/core/entities/layout_types.md`.

The human approved manifest`d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d` for historical T1–T3; receipt: `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`. Bilateral Parent evidence and Solid controls remain in the approved contract; structural inspection does not replace them. `lab/results/construction/diagnostics/paint-root-2026-10-14/before/results.json.gz` preserves sources, dirty state, HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC, diffstat and binary hashes; it covers containers, Place and Rotate with Solid and Gradient Parent. The before-source/syntax-nodes inventory records this consumer's Group constructions/destructurings before editing: [299,330,525,555,576,717]. `layout_types.rs:531–539` does not distinguish roots from technical groups; `helpers.rs:253–269` rebuilds Group and must preserve the field. Box groups background/body; Block leaves body flat except for clipping. Preserving coordinates is a language requirement; envelope form is mechanics. Approval does not close previously measured general Rotate/Box geometry divergences.

AST spans, patterns/guards/bodies and complements were checked before code. `lab/results/construction/diagnostics/tekt-frame-items-2026-10-16/before.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC, sources/L0/configuration, hashes, status and git diff HEAD --stat. classification.json records 70 cases/complements across 26 owners using pinned CI-parser tree. Relevant L0 clauses were read with source; this proposes neither new architecture nor inferred upstream intent. Rust patterns/exhaustiveness are mechanics; product semantics/morphology/geometry/effects/diagnostics remain unchanged.

AST sites: F002 first_baseline at 623; F003 frame_items_have_text_baseline at 668; F004 inspect at 763. Prepared Shape transport is covered by the approved tiling package, without carrier-only rendering certification.

`lab/results/construction/diagnostics/par-box-fronteira-2026-10-17/` before.json.gz, before-measurement.json.gz, before-analysis.json, supplement-before-measurement.json.gz and finite-before-measurement.json.gz preserve HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, dirty tree, UTC/status/stat, sources/argv/binaries and historical `9f2b6e8715237cb086899a42873660fe744622e8`. EmptyPar/Block boundaries refute normalized calibration for nonfractional Box; finite60–70 exposes lost AFTER and terminal extra pages, and first Box45/region 30 must not create an empty page. Pinned inline/box.rs:35-68 and flow/distribute.rs:321-373 admit actual frame geometry. regions-before-measurement.json.gz identifies the old CLI binary separately from observed source tree and regions-before-analysis.json records pdftocairo per-page argv/SHA. Native SVG template output literally writes {p}/only first page, so cannot measure later-page geometry; that CLI issue remains open. Regional RED exposes stale weak margin selecting legacy calibration without an active chain.

TS1 evidence in `lab/results/construction/diagnostics/text-argumentos-2026-10-17/` precedes human approval of manifest `771f5fd3d36545eb4b4fb7f0c0f2c91061470d1f010fc9a887b001a636d8feba`: typed full text-size implementation/tests under 12GiB/zero swap, no release/merge/push. Size/em folding, typed arguments and contextual values are separate from refuted styled-equality assumptions/RG1.

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

## Exclusive ownership and current contract

Own inline Box geometry: dimensions/inset/outset/baseline shift/clip/radius/fill/stroke/parent bbox. General hub state remains in `00_nucleo/prompts/core/compiler/layout/mod.md`. Nonfractional boxes compose the full body once through isolated geometric-origin subframe, including committed items and pending tail, without parent's pending line/cursor/fractions/natural widths/repeats. Measure using existing constrained helper, obtain actual baseline/inline extents from composition. Explicit dimensions are total before outset, inset reduces inner region and positions body; Auto uses real union/advance plus inset. Outset changes paint only, never advance/ascent/descent. No probe number becomes a typography formula.

First effective text baseline, including wrappers/transforms, plus top inset determines natural baseline; nontext uses box bottom. Apply existing shift without clamping baseline inside the box; aggregate nonnegative ascent/descent. At a first pending geometric line, nonfractional Box does not preinstall font ascent: compose body, install max(baseline,0), and position top as origin+installed_ascent-baseline. Existing baselines retain their route. Textless origin does not acquire a font strut.

Keep backing/body/clip on the same inline box during line movement. Logical frame dimension can be smaller than painted region. Clip always constrains both axes, including Auto height, with resolved radii; body mask does not clip backing/stroke. Insets/outsets are explicit local translations, without reflecting or adding parent origin twice. Preserve Semantic/Link/Image wrappers and local parent bbox; restore outer bbox/width afterward. Own bbox only when both dimensions are explicit remains a bounded legacy policy, not complete relative-gradient parity.

For represented uniform stroke, inset mask by half nonnegative thickness and shrink each dimension by full thickness, clamped nonnegative. Body global position stays fixed by relative clip compensation. Resolve external radius capped at half smaller painted dimension plus half thickness; derive central/internal radii by concentric contour distance, clamped nonnegative. Backing ShapeKind uses central radius, mask internal radius: external 4/stroke 2 requires internal 2, not 3. Outset remains paint-only. Preserve total constrained measurement agreement through its canonical owner.

Restore parent pending-line/fraction/repeat state and retain observable repeat associations. The nonfractional geometric subframe isolates its local pending state. Fractional bodies retain the source-bound inline adapter and rebase child-local boundaries by the parent prefix once, preserving queue order and repeat associations. Fractional Box registers its outer boundary only after body emission and records provisional natural occupancy once; `00_nucleo/prompts/core/compiler/layout/line_commit.md` replaces occupancy with allocation rather than adding both. The measured correction below supersedes only the empirical vertical calibration and outer-font ascent proxy; it does not certify unresolved inner allocation, repeat expansion or fractional backing width. A stale paragraph flag without an active causal chain cannot choose a calibrated coordinate route.

Reinsert decoration segments at body origin and resolve known-size local fixups without indexing parent line using child-relative paths. Only direct private HTML markers are ignored when deciding empty line. Treat TextReplacement as a transparent visual envelope in this owner's traversals; descend into children preserving text, order, coordinates and existing calculations, without a new algorithm or advance. The pinned text-replacement nucleus shares invariants only; this prompt owns only its declared consumer. Transport TextSeparator position/style/origin/consumed advance without ink/baseline/new advance, retaining child order. After gathering body and prefix, State::interrupt ends lexical tracking continuity: inline Box is an object barrier even if emitted as transparent text leaves. Do not add an outside gap or alter nominal advance/dimensions/clips/fr/repeats/SHY.

For nonfractional Box at line start after an active Block chain, enter at prior causal boundary plus pending margin. Weak paragraph margin collapses against active-size par.spacing; strong uses previous margin alone. Clear consumed chain/margins and leave baseline pending at geometric top for actual Box ascent; outside chain retain ordinary admission. Whole-line settlement aggregates real top/descent even for baseline outside box.

An empty ordinary finite root after a region transition may replace prepared typography baseline with useful geometric top and clear inherited weak margin only with no current line/causal unit, flow witness/last flush, subframe/cell/columns, floats/reservations, exterior decoration collector or transaction/checkpoint. Literal causal separators/current-region units forbid recertification. This is not generalized to excluded regional mechanisms, which retain their own protocols.

In nonfractional composition, wrap body including technical clip in paint_root of total box_w/box_h at local zero before inset; outer positioning/baseline Group remains technical and backing is preceding sibling outside because it uses parent. Fractional provisional mask is not a certified full root. Preserve received paint_root and prepare backing stroke through Layouter in both paths before emission; Color fill becomes FramePaint::Solid without widening Box.fill. Retain geometry, clipping, advance, baseline, decoration and the bounded gradient policy. Each current path owns its actual Box height and inner dimensions under the measured contract below; never restore a reference-font height proxy.

F002 nominal complement is TextSeparator/Line/Image/Shape; F003 TextSeparator/Line/Image/Shape/Link; F004 TextSeparator/Line/Glyph/Image. Replace only wildcard patterns with in-scope FrameItem alternatives, preserving prior body/arms/guards/transforms/calls/returns/order. The historical F003 evidence describes the fractional inline helper and its non-recursion through Link; it does not override the current effective-baseline language contract. Preserve exhaustive nominal classification in the retained inline adapter and first-baseline traversal, including its existing Link, Semantic and TextReplacement transport. Do not infer arbitrary wrapper parity from execution of one variant. Preserve callbacks/effects/metadata/clipping/fonts/positions/paint/width under their current owners. This work does not expand traversals, turn wrappers into leaves or substitute text/ActualText for geometry. Test helpers preserve fixtures/expected outputs/tolerances/counts/Unknown failure; cleanup cannot accept missing observation. Nominal alternatives retain the prior shared body and visible informative V19 notes; one arm's execution does not prove every alternative.

TS1 changes only this owner's test fixtures/adapters from Style::Size(Pt) to Size(absolute Length), and StyleDelta.size expectations to Option<Length>; preserve language geometry rather than taking representation snapshots. Exterior slot checks use effective current-line bounds for hanging; isolated inline body does not inherit generic indent. Subframe owns local context; an already-present Box receives only relevant exterior application.

## Acceptance and explicit remaining scope

Require RED→GREEN for dimensions/inset/outset, committed Shape+Text collection, prefix/suffix baselines, horizontal clip/Auto height/radius/stroke and no-clip controls. Preserve complete stroke and logical dimensions, compare actual constrained measures with explicit totals. Older flat/no-mask tests measure language geometry/content rather than defective mechanics. Include sealed positions through located body/inset/prefix/nesting/Shape/labels in final document and ensure private carriers cannot escape; paint alone is insufficient. Compare source→PDF/SVG/PNG, unchanged expected values/tolerances and causal marker positions.

Finite root admission includes EmptyPar boundaries, finite60–70, larger following font, first tall Box, regional small/textual-tall Box, textual prefix, double breaks and inline controls, with no lost/duplicated body. Baseline offsets, strong margins, font changes, late settlement, positions, reservations and rollback refute expansion. Fractional width:1fr zero-width versus 145.849609pt remains an explicit refutation; composition/clip/inset/outset/paint-root completion is still assigned to the fractional follow-up recorded in `lab/history/construction/records/00_nucleo/materialization/box-frame-composition-2026-10-13.md`. Finite certification excludes columns/floats/reservations/pending transactions/checkpoints/external decoration collectors. General relative gradients, tiling/resource integration and unrelated Box/Rotate baseline/RTL failures retain their own gates; the SVG page-template defect remains open.

Preserve observable text/geometry, adjacency controls and pinned invariants. TextReplacement acceptance covers text/boxes, causal tests, recursive transport and literal-hyphen controls, never PDF bytes or new selection.

L0 comes first, with RED→GREEN and restricted resealing. Preserve geometry/text in source→PDF/SVG controls and revalidate suite/build/doc/check/fmt/lineage. This metadata migration neither replaces Shape.fill/stroke with FramePaint nor implements PDF/SVG/raster patterns. Prepared paint transport, native exporter integration and verification (historical T1c/T2/T3) remain explicitly open and already authorized. Build success does not establish tiling parity or production readiness.

This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin1279707, under 12GiB/High8GiB/swap0/jobs1. No publication.

Internal continuous-flow ADR-0127 maintenance introduces no enum/field, trait method/public signature, default, dependency, compatibility or phase. Do not materialize historical pending proposals. L0 precedes restricted bilateral resealing. Add no suppression, threshold change or match→if-let rewrite to hide V16.

Before code, run new FrameVisitor control and workspace suite with unchanged expected outputs, and establish structural RED for 70 family warnings through AST reading. Afterwards require zero covered-family V16 and no new warning, retaining external V16 as pending. For productive core matches reached by cargo check -p typst-core, use a disposable copy with a sentinel FrameItem variant to measure absent E0004 barriers before/present after. The probe covers only compiled sites, not cfg(test) helpers or L3 blocked by dependency. Across the whole package replay patterns/guards/bodies, verify unchanged enum/signatures, real build/tests and no stub bodies.

Revalidate full workspace suite, cargo build, Clippy workspace/all-targets -D warnings and -D unfulfilled_lint_expectations, fmt, Rustdoc -D warnings with four HTML indexes, strict/reverse V1/V5/V15/V26 lineage, SARIF and diff --check. Freeze sources/L0/configuration during commands. Heavy commands run sequentially with MemoryMax 12GiB/MemorySwapMax 0/CARGO_BUILD_JOBS1. Structural cleanup does not establish new global parity, memory gain or measured AI benefit.


## Ratified Circle constructor origin

### Evidence and approval before implementation

At HEAD `954d13185e26a1ed90f6d7c60f6ba27760ca9889`, the source/owner audit in
`lab/results/v16-corrections-2026-10-19/circle-origin/l0-before.json` freezes
UTC, exact diffstat and hashes. The approved proposal
`lab/results/v16-corrections-2026-10-19/batch-f/agents/geometry/circle-deferred/proposal/review.md`
(SHA-256 `5b7136bc18f419004113d8d83c9c54adb816e3b70389039aeeed35e1c6f772e8`)
binds the baseline equality and rejected full-Length candidate receipts.
`stdlib/shapes/ellipse.rs:92-104` erased the em component;
`entities/elements/shape.rs:21-29` used one geometry carrier for both constructors.
Those observations concern language identity and geometry, not mandatory upstream
Rust structure. The explicit user approval is recorded in
`lab/results/v16-corrections-2026-10-19/circle-origin/approval-receipt.json`;
it satisfies ADR-0127 section 2 for exactly this public type/field and migration.

### Exclusive approved responsibility

Migrate this consumer's existing generic ShapeElem literals to explicit
`ShapeOrigin::Geometry`, preserving every other field, fixture, expectation,
argument, algorithm and output. Equal axes or Ellipse kind do not infer Circle.
This is only the required migration for the approved field, not a new geometry
behavior or permission to materialize any unrelated pending proposal. Full-target
compilation and existing tests must retain all current observations/tolerances.

## Source-owned physical page child transport

### Measurement and approved scope

At the implementation baseline, `boxed.rs:231–241 and :497–507` selects the
actual body/subframe or deferred-body operation. Exact source/L0 texts, full
SHA-256, UTC, HEAD and working-tree state before this amendment are archived in
`lab/results/set-page-header-implementation-2026-10-21/agents/realization/child-adapters/before.json`.
The approved review SHA-256
cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039
and human `approval.json` under the implementation evidence ratify this finite
physical-page source-routing phase. Existing geometry is preservation, not a new
claim of upstream intent, global page parity or completed historical proposals.

### Exclusive routing contract

Fractional bodies descend through BoxedBody with the existing planned inline adapter; sized/nonfractional bodies use the geometric planned-subframe adapter. Both receive the actual source body once and preserve source authority, dimensions, inset/outset, baseline, clip, pending fractional/repeat associations, decoration and marker composition. The measured fractional vertical correction below introduces no phase or body re-evaluation. Constrained measurement keeps the ordinary unplanned route and admits no packets.

Use private parent-descendant protocol helpers with explicit typed source edges;
no new public API, entity field/variant, generic mapper, callback execution,
source re-evaluation, result cache or layout-from-Frame semantic reconstruction.
Retain the ordinary unplanned source route when the planned cursor is absent. Actual source packets,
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


## Current fractional Box geometry — 2026-10-21

### Measurement before the decision

`lab/results/cmyk-box-corrections-2026-10-21/box-before-qualified/measurement.json.gz`
(SHA-256 `255fb431ac3883dea94de2a0321f22f723a0e166f1b56e9954a2152f591dfdb3`)
records HEAD `cf21f47a3b63f0e9fc5308925e1d0b67925e7227`, dirty-file stat,
source archive, exact executable/font hashes and commands, UTC
2026-10-21T23:28:13.346919–23:28:52.068089. Its separate
`binary-source-qualification.json` binds the preserved executable to the
certified old source, distinguishing L0-only edits at observation time. The
oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, executable SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
All twenty sources compile to PDF without warnings. The untemplated two-page
vanilla SVG invocation failed as an observer command; the complete PDF was
observed. Retain that failed invocation, never infer source rejection or SVG
parity from it.

At 11pt DejaVu Sans, the paragraph-to-Box word-bound y gap is 29.540120pt in
Tekt versus 21.557422pt in the oracle. Paragraph spacing 0pt/40pt leaves Tekt
unchanged but gives oracle 8.357422pt/48.357422pt. Changing single-line paragraph
leading to 0pt/20pt does not change that oracle boundary distance. Eight/22pt
and Liberation Serif controls refute a universal reference-font fit; fixed
Box/plain-text controls already follow actual paragraph spacing. Tall body
ascent is 16.71484375pt versus outer 11pt ascent 8.357421875pt, with the same
oracle geometric top 29.557421875pt. These are measured language geometry,
not productive constants or inferred upstream intent. Pinned upstream
`inline/box.rs:24–48,73–85`, `inline/line.rs:562–570,580–591,616–633` and
`flow/collect.rs:162–187,192–235` corroborate actual child baseline and resolved
paragraph spacing. Global line-commit exclusion of transformed Group styles
is intentional isolation and cannot be relaxed to compensate for Box.

The seven supplemental inputs and certified baseline observations are in
`lab/results/cmyk-box-corrections-2026-10-21/agents/box/supplement-before-2/measurement.json.gz`
and its `fixture-manifest.json`, with exact font/source/command provenance.
Baseline product `01802238278d24a6291fb5f6a235f92b5544a723330891169ea638bb724b3cc7`
is bound to its archived build receipt/source archive, not the later worktree.
Unequal outer 1:2 sibling positions already agree. Explicit height 24pt with
3pt inset incorrectly adds 6pt; outset incorrectly moves body x by 4pt.
Nested inner allocation and repeat expansion are already oracle RED, not
accepted desired behavior. The seven synthetic actual-metric assertions are
recorded RED in `lab/results/cmyk-box-corrections-2026-10-21/box-red/{receipt.json.gz,test.log}`
and their saved specification/source manifest in `agents/box/red-ready.json`.

Rejected candidate `90d348465b4b23e7f8ff3a808ec8d5d2e15ea2e7652ba7616cc37e3fbd66d8a4`
and its build/source receipt remain under
`lab/results/cmyk-box-corrections-2026-10-21/final/candidate-build/`.
Its `final/box-supplement/measurement.json.gz` moves B to x311.853352864pt
on a 240pt page, losing visible PDF B; it reduces actual repeated B/C copies
from 6/14 to 1/1. Removing false duplicate INNER copies is an improvement,
but it does not excuse those losses. The oracle has A29/B23/C29 and INNER
once, 98 total glyphs; baseline's 63 glyphs and duplicate INNER are not a goal.
`agents/acceptance/final-observer-facts.json` binds these exact observations,
UTC and both source states. Further rejected iterations and their failed
P1502 gate remain in `box-fraction-green/test.log` and the lab review records,
not as normative alternative implementations.

Two observer limitations are separate from those real regressions:
`final/observer-refutation/receipt.json` preserves the invalid raw-CTM check,
its counterexample and corrected affine placement comparison at unchanged
1e-8; equivalent translation/use offsets do not change glyph geometry under
ADR-0107. `final/validation/tests-domain-infra.log` records p1408 middle x zero;
its `p1408_text_x` helper ignores Group transforms and can report a local zero
instead of the document coordinate. This is a latent observer limitation,
not independent proof of a semantic ratio defect. Neither observation permits
relaxing its test bounds, altering fixtures or hiding genuine copy/position RED.

The narrower preserved-inline candidate in
`lab/results/cmyk-box-corrections-2026-10-21/narrow-final/box-parity/measurement.json.gz`
passes nineteen primary controls but exposes the committed geometric body:
its actual rectangle bounds already equal the oracle's
(8,29.557421875)–(15,39.557421875), yet Tekt page height is 24.3574pt versus
oracle 53.557423pt. The body Shape was committed outside the pending Box line,
so final line extent accounting omitted it and clipped visible paint. The
complete source/binary/font/time/dirty-state measurement remains in that
receipt; this is a new observable RED, not permission to alter an expected
height or add calibrated page padding. The correction must retain committed
body geometry in Box line ownership with its real total height and preserve
all pending child/parent boundary associations.

### Decision and exclusive causal contract

At an empty pending line after an active causal Block/paragraph chain, derive
Box geometric top from the prior causal boundary and pending margin. Weak
paragraph margin collapses with current paragraph spacing; strong margin uses
its explicit value. Consume that chain once and leave actual ascent pending.
A stale paragraph flag alone cannot choose a coordinate route. No measured gap,
reference font, family coefficient, exterior-font ascent floor or synthetic
leading offset is a productive geometry formula.

Keep the certified fractional source-bound inline adapter and its parent
line/fraction/natural-width/repeat isolation, child-boundary rebasing and
original wrapping. Register the outer fractional boundary after body emission
and pair its provisional natural occupancy once in queue order. Existing line
close replaces occupancy by allocation; it does not add both. Child indices
must not address unrelated parent items, pending repeats must retain their
observable associations, and no visible body/copy/sentinel may disappear.
Do not impose the rejected locally settled/zero-Group protocol. Sized and
nonfractional Box retain their existing geometric subframe path unchanged.

Both paths descend once through the typed BoxedBody source edge. Measurement
remains inert and unplanned; no callback/source admission/body replay occurs
from measuring or visually copying a frame. Preserve source parentage,
positions, labels, causal page/order and retained authority through existing
carriers, restoration and checkpoints. No public type/field/signature, flag,
default, compatibility change, source reconstruction, cache, dependency or new
pipeline phase is authorized.

At a pending geometric origin add top inset before the actual fractional body
composition and let the body's own text install its baseline. Derive real first
baseline and inline extents from produced body/state, including committed
items where relevant; direct text uses its own injected FontMetrics rather
than exterior size as a floor. The Box baseline follows geometric top plus
actual natural baseline minus the existing shift. Textless content uses Box
bottom. Record installed zero distinctly from absent installation, publish
nonnegative ascent/descent, and let existing sibling settlement remain
responsible for the parent line. Preserve body paint relative to its frame;
adjust only body-owned items/carriers when needed, not prefix/suffix or source
identity. Real global origins must not receive Box origin twice.

Explicit dimensions remain totals including inset; inset positions content
within that total and outset is paint-only, never nominal advance or a body/
suffix displacement. Preserve clipped/committed content, decoration, markers,
positions, RTL, prepared strokes/radii, inherited parent bbox and bounded
paint-root/gradient rules. Restore parent region, cursor, style/source context
and pending associations through their owning protocols. This correction does
not assert general fractional backing stretch or complete inner allocation.

### Acceptance and explicit limits

Preserve every old assertion/tolerance and the complete seven new tests:
`fractional_box_paragraph_spacing_uses_actual_face_not_calibration`,
`fractional_box_body_face_owns_ascent_and_explicit_total_height`,
`fractional_box_safe_baseline_shift_preserves_body_geometric_top`,
`fractional_box_inset_reduces_body_region_within_total_height`,
`fractional_box_outset_is_paint_only_for_body_and_suffix`,
`fractional_box_stale_paragraph_flag_without_chain_is_neutral`, and
`fractional_box_published_body_position_follows_actual_geometric_top`.
Their expectations derive from declared synthetic metrics/input lengths, not
exporter decimal fits. Preserve existing first/zero/negative/nested Box ascent,
nonfractional paragraph/spacing restoration, finite-region movement, suffix,
label/position, clip, fraction/repeat, callback/effect and rollback controls.

Replay all twenty original sources and seven supplements against the new
certified candidate and pinned oracle, with exact fixture/observer/font/source
provenance, empty diagnostics, complete PDF pages and separately qualified SVG
page coverage. For the twenty primary sources and the declared passing/corrected supplemental
scope, require unchanged geometric bounds, glyph multiplicity/world origins/
linear transforms, text/page sequence/counts, dimensions and the real
geometric-body rectangle at the existing 1e-8 observer bound. First/inline/
explicit-break/fixed/plain and unequal-sibling passing controls must remain
passing; require the newly specified total-height/inset and paint-only-outset
language behavior, not just a page-count coincidence.

The three existing nested allocation/repeat oracle failures must retain RED
evidence. Compare their horizontal origins, glyph/copy counts and visible
PDF sequence against the certified baseline to detect scope regressions; do
not turn baseline defects into desired output or call this full parity.
No new lost B, off-page body, removed valid repeated copy or duplicate source
occurrence is acceptable. General inner allocation/Repeat parity, fractional
painted backing width/relative gradients, uncertified regional reservations/
columns/floats/notes/transactions and generic transform/RTL debts stay open
unless separately measured and corrected. Preserve SVG observer errors and
resource/tiling limitations under their original owners.

ADR-0127 continuous internal flow remains L0 first, meaningful RED→GREEN,
restricted reseal after ownership/Nucleus preflight, fresh source-bound parity,
full tests/build/Clippy including unfulfilled expectations/rustdoc/fmt, Hash,
unsuppressed Tekt lint and direct/reverse lineage. Freeze inputs during commands
and retain the existing serial one-job/12GiB/zero-swap limits. No suppression,
ignored failure, threshold increase or semantic/contract relaxation is allowed.


## Source-owned final inline allocation (2026-10-21)

Fresh `lab/results/nested-fractions-repeat-2026-10-21/{original-before,box-before}/`
measurements reproduce the nested A/B and parent/suffix budget failures before
this specification. The exact certified product/source and oracle identities
are in this task's baseline and measurement receipts; the rejected prior
provisional-width candidate remains historical and cannot authorize reuse.

When the existing actual Box dispatch receives its own certified private
Fraction assignment, consume that width once and use the actual geometric
body composition path with that total width minus inset as the body region.
The opaque body is actually dispatched once through BoxedBody, at its final
known budget; retain all eight current actual-metric/committed-frame tests,
real baseline/height/clip/decor/markers and paint-only outset behavior.
Do not mutate BoxedElem, execute it during preflight, replay callbacks, inherit
a parent's width inside an explicit fixed child, or enqueue an already
assigned outer fraction again. Body subframes start fresh allocation scopes.
No-plan/uncertified fractional cases retain the existing certified inline
adapter and queue protocol until separately measured, with no unknown zero.
This precisely scoped known-width route supersedes the earlier prohibition
of geometric fractional composition only where final width is already
proved; it does not accept the rejected provisional full-region route.

The private construction/eligibility owner is
`00_nucleo/prompts/core/compiler/layout/sequence/inline_allocation.md`.
Preserve original source identities and visible copies/sentinels. New nested
spacing, parent h fractions and recursive Box tests must fail before the
implementation and pass with expected coordinates derived from actual
synthetic metrics, not exporter decimal values. Full prior controls, root
source-bound parity and complete validation remain mandatory. No public
API, phase, default, dependency, suppression or weaker test is authorized.

## Source-scope refinement measurement (2026-10-21)

`lab/results/nested-fractions-repeat-2026-10-21/prototype-1/scope-refuters/measurement.json.gz`
records exact source/font bytes, UTC, HEAD, dirty state, commands, diagnostics,
PDF/SVG and source-bound prototype binary
`380224b96e7d12e15f7d8ee02ad2200d96664eb14f0bbe879fbd3eb265bd96d7`
against the same ratified oracle commit/tree/SHA above. All six sources compile
without errors. Global-flow-tail paints joined PAB and Q at134.05884 in the
prototype, versus PA and BQ at215.79541 in the oracle. Fraction-rounding-residual
paints joined AB and Q at226.88379, versus A at8, B at36.686947 and Q at225.4.
These are source-language positions; PDF token grouping alone does not certify
source deletion. Zero-width controls retain the visible source body and fixed
sibling, including coincident A/Q; an empty zero Box has its own real baseline.

`eval/markup_stream.rs:305` adds `eval.flow.scope` to a complete lexical tail;
`layout/paragraph_prepare.rs:65–99` already positively classifies bounded text
fields/channels. Rejecting every custom delta propagates Blocked into such a
complete tail. The initial arithmetic model in
`agents/box/rounding-certificate-analysis.json` is withdrawn as a causal proof:
Python's compensated builtin sum did not model the current Rust ordered sum.
`agents/box/rounding-ordered-fold-correction.json` preserves that refutation
and a separate provisional ordered-fold analysis; it is not compiler evidence.
`lab/results/nested-fractions-repeat-2026-10-21/corrected-certificate-red/`
retains the exact input/source state, UTC, full test log and receipt. Its
corrected scope test fails at actual29.8 versus expected133.2, while fourteen
controls, including the
rounding geometry control, pass. Preserve their exact test inputs/tolerances.
No arithmetic correction follows from the refuted model or its passing control;
retain the existing normalized ratios and strict cursor<=right proof unchanged.

### Refinement decision and refuters

Consume a certified zero width as a real total width, compose its body once
at that region and retain overflowing visible source glyphs and the empty
Box's real baseline. A zero assignment cannot fall through to absent-width
legacy layout or consume the body's natural exterior advance. Complete
positively certified lexical tails use the same actual geometric route; no
per-source override or relaxed tolerance is allowed. Preserve all eight
actual-metric tests and the three initial nested tests unchanged.

## Prepared-body baseline measurement (2026-10-21)

`lab/results/nested-fractions-repeat-2026-10-21/prototype-1/zero-source-after/measurement.json.gz`
binds the same prototype380224b9 source/archive, HEAD, dirty state, UTC, exact
source/fonts/commands and full PDF/SVG to the pinned oracle above. Membership
requires its separate physical observation gate: no zero-copy source body may
remain solely to carry geometry. BEFORE/TAIL baseline displacement is separately
observed, not an instruction to subtract a measured offset.
`agents/repeat/zero-baseline-audit/review.md` and read-state.json retain the
bounded source audit. Pinned repeat.rs:19–29 transfers the prepared piece's
baseline before copies; inline/box.rs:32–47,79–89 retains that real body
baseline while resizing and applying only explicit shift. First-flow-frame
precedence is at flow/distribute.rs:689–699. Current Box scans painted Text and
uses box bottom when none exists, losing a real unpainted prepared baseline.

### Baseline decision and acceptance

Consume the completed private subframe baseline before another body can
replace it. The result is tri-state: None is an uncertified legacy result and
retains the existing recursive paint fallback; Some(None) is an authoritative
first frame with no baseline and uses Box bottom; Some(Some(y)) is a real local
baseline and uses top inset+y. Apply the existing explicit baseline shift once.
Do not select a later painted Text over an earlier authoritative unpainted or
baseline-absent frame, synthesize font metrics, retain fake source ink, change
height/inset/outset/clip or run the body again. The subframe/checkpoint/flow
owners publish and restore this private witness; no public entity or phase
changes. This is continuous ADR-0127 flow with L0 first and actual RED→GREEN.

Use the independent Repeat audit's declared fixture metrics:10pt glyph width,
6pt top,8pt total height,−2pt bottom,12pt paragraph spacing and10pt margin.
Require zero copies and a positive-copy control, preceding actual Text,
unpainted-first Repeat followed by Text, nested actual insets and explicit
shifts, and preserved empty/Shape bottom-baseline semantics. A first Shape
without baseline must not borrow a later Text baseline. Existing tests and
language tolerances remain unchanged; bilateral source counts/positions and
all previous finite-region/source-effect/geometry controls must pass.


The baseline RED gate is
`lab/results/nested-fractions-repeat-2026-10-21/baseline-witness-actual-red/` (root-owned
exact state/UTC/log receipt): four cases fail and three controls pass. The
legacy fractional adapter temporarily removes its parent's pending line before
the one body dispatch. Save/take/restore the parent's active first-flow witness
at that same boundary, even when the child closes local lines or commits a
Repeat. Child admission cannot consume or replace the parent witness. This
bounded LIFO isolation does not change the existing inline queue protocol,
body geometry/occurrences, allocation formula or source evaluation phases.


## Baseline witness coverage and rejected fixture model

`lab/results/nested-fractions-repeat-2026-10-21/baseline-core-green-attempt/`
retains the full actual7831-pass/one-failure result and exact receipt/source
state/UTC. The remaining failure is the new Shape→Text fixture's A19 versus
unproved37 expectation; its decisive BEFORE/TAIL50 assertions already pass.
`shape.rs:270–280` and its owning L0 retain ordinary subframe geometry: advancing
the declared9pt Shape does not install a main-flow12pt paragraph gap and6pt
strut. Correct only that new A assertion to declared margin10+Shape9. Do not
change Shape geometry, existing expectations, the decisive50 baseline checks or
any tolerance. This refutes a fixture model, not the first-frame contract.

Root's producer audit shows first-flow metadata is deliberately incomplete for
opaque Grid/Table/Stack/Columns/Transform/Image and other unintegrated owners.
An unknown first producer can be followed by an observed Text/Repeat producer;
that later witness does not certify the whole body's first frame. Therefore
consume tri-state metadata only after a private, closed, exhaustive
baseline_body_is_certified(Content) proves the complete original body consists
of integrated producers and verified transparent/neutral transports. Recurse
through every admitted body, including Repeat, Box, Block and sequence, so an
opaque prefix or piece cannot be hidden by later text or wrapping. Unknown
nominal classes must return false, never zero/absent baseline.

For a refused complete body preserve the exact existing recursive affine
first_baseline paint fallback. For an admitted body retain tri-state behavior,
including authoritative no-baseline Shape and real unpainted Repeat. The gate
inspects Content only, executes no body, uses no source identity, paint scan,
cache or heuristic, changes no public API/phase and has no open Content arm.
Keep existing baseline tests and add an opaque two-line Stack followed by Text
control, both directly and as a Repeat piece: BEFORE/TAIL must retain the first
painted S baseline under the legacy fallback. Require genuine RED before adding
the gate; source/font/geometry and all counters remain unchanged.


`lab/results/nested-fractions-repeat-2026-10-21/opaque-baseline-actual-red/`
retains the exact staged inputs, UTC, source state and full receipt: the opaque
Stack prefix fails at44.2 versus16, with eighteen controls green. This is the
genuine gate before the complete-body certificate, not a waived old debt.

The bounded admitted class is Source/ShowRecipe/Located/Realized visual,
Styled/Strong/Emph/Label transported through their one existing body route;
Sequence/Par/Box/Block/Repeat recursively; actual Text, Empty, Space/newline,
Parbreak/Linebreak, HSpace/VSpace and Shape; and dispatcher-neutral
Metadata/State/StateUpdate/CounterUpdate/ContextBlock/Document/Asset.
`references.rs:29–46` proves Label delegates one unchanged body and adds only a
position record. ShapeElem has no Content body field; its actual producer
publishes authoritative no-baseline. ShowRecipe layout delegates its prepared
body without replaying realization. Every other Content nominal class is
explicitly refused, including Align/Link/Grid/Table/Stack/Columns/Transform/
Image and callbacks. Require the entire recursive body; known later text or
Repeat cannot certify an opaque earlier producer or piece. Refused bodies keep
the byte-for-byte existing affine paint fallback and all old scope limits.


## Actual page-style tree measurement (2026-10-21)

`lab/results/nested-fractions-repeat-2026-10-21/prototype-2/original-after/measurement.json.gz`
and `prototype-2/eval-content-probe/receipt.json.gz` retain the frozen candidate,
source/archive/rlib binding, HEAD/dirty state, UTC, exact programs/fonts/commands,
full diagnostics and actual Content trees. The original three main debts remain
RED despite synthetic core controls. `01-source.content.txt` is exactly root
Sequence[SetPage, Styled(page channels, Sequence[Space, Styled(text.font,
Sequence[Empty, BEFORE, Parbreak, fractional Box[A,hfr,B], Space, AFTER,
Space])])]. Its outer page delta contains four Float8 margins, Auto height,
Float240 width and eval.flow.scope=true. `02-source.content.txt` confirms the
same real page/text wrappers around parent and child fractions. Paragraph
preparation refuses Box/Repeat atomically; it does not authorize their dispatch
without this allocation owner. The current text-only Styled class rejects the
whole page-style tail and propagates Blocked after the actual SetPage installs
the new region. That is the measured source route missing from prior tests.

### Page-boundary decision and acceptance

A fresh complete Sequence scope may prepare its full remaining ORIGINAL suffix
again immediately after its existing direct typed SetPage dispatch has installed
actual geometry. Preserve original typed source indices and every preceding
source occurrence; a plan-base offset affects assignment lookup only. An
inherited subpath/Blocked capability may not restart a partial suffix and drop
exterior siblings. Inert preflight encountering SetPage must refuse geometry for
all following parts, including after a Parbreak, until that actual dispatch.
Admit only the explicit proved page.width/page.height/four page.margin-* style
transport channels alongside the existing positive text delta class. They carry
lexical metadata and cannot themselves predict or apply future page geometry.
Unknown page/style channels still refuse honestly; no page/phase/default changes.

Test the exact dumped tree with initial360pt page/10pt margin and actual SetPage
to240pt/8pt, and a prior OLD prefix on the old page. Derive final A/B/AFTER bounds
from declared11pt*0.6 metrics and the real224pt region, retaining the exact final
source weak newline. Existing metrics::line_content_right excludes weak
TextSeparator at the terminal edge; that source token is not a second fixed
suffix word. Preserve all prior tests and tolerances. These main-case tests must
fail before implementation and become green with the original three bilateral
sources; the page wrapper is not an uncertified-path waiver for those cases.

## Auto-height preservation around prepared Repeat frames

### Measurement before decision

`lab/results/nested-fractions-repeat-2026-10-21/prototype-3/parity-matrix.json`
and its source-bound candidate receipt retain exact dirty HEAD, input archive,
UTC, oracle pin and observations. The immutable `nested-fixed-repeat` and
`two-fraction-repeat-siblings` sources have matching glyph world origins and
text, but product auto height43.86484375 differs from vanilla28.357421875.
Prototype2 had matching height28.357421875 for those sources; its sibling
case still had incorrect glyph placement. `single-source-effect` already
had the same height-only discrepancy in prototype2. The source archive diff
shows the new complete page/style certificate makes formerly refused outer
fractional Boxes enter the sized isolated body route. This is a routing
observation, not yet proof of the internal height cause.

### Bounded test and diagnostic contract

Add source-equivalent complete page/font/eval.flow.scope scenes for a
fractional Box containing a fixed Box/Repeat and for unequal fractional
Repeat siblings. Exercise existing planned dispatch and ordinary dispatch
with declared deterministic metrics. Require preserved unique outer text,
matching actual text baselines, and auto page height equal to the actual
terminal causal text baseline plus the bottom margin when the declared
text bottom edge is zero. A prepared following baseline or computational
child frame must not inflate the document height. The genuine RED receipt in `repeat-auto-height-red/` identifies a trailing
weak-space edge-crossing close with no recorded terminal bottom; the exact
private diagnostic is archived in the lab. Preserve wrapper material
classification and physical source coverage. Subsequent real text must
replace the earlier terminal bottom normally. The whitespace owner in
`00_nucleo/prompts/core/compiler/layout/space.md` owns that causal publication.
No public API, phase, tolerance, source fixture or contract is changed here.


## Remaining inline source correction — 2026-10-22

### Measurement before specification

`lab/results/remaining-parity-2026-10-22/baseline-nine/measurement.json.gz` (SHA-256 `320e226fc9eb1b606cb155c4bfcba26046c2398f6fe0339102f1fd870ebd2aa1`, UTC 2026-10-22T11:48:44.824207+00:00–2026-10-22T11:49:15.381299+00:00)
records the exact nine immutable sources, ratified oracle commit/tree/executable,
source-bound baseline product `9f696f72294ea255cb5ef499e1882265c52e73b2d91dc1ca0bf76768ea803fcb`,
HEAD/dirty stat/source archive, font bytes, commands and full PDF/SVG observations.
The exact inspected L0/source hashes are preserved in
`lab/results/remaining-parity-2026-10-22/agents/inline/investigation-state.json`.
These are source-language geometry/text observations, not required execution
mechanics. Preserve all historical refusals and failed candidates as evidence;
only the explicitly measured subsets below supersede their conservative limits.

### Owning Box acceptance

The allocation owner `00_nucleo/prompts/core/compiler/layout/sequence/inline_allocation.md`
positively certifies the measured Shape-delimited, finite signed/zero and
uniform Latin RTL subsets. This owner still composes each actual body exactly
once at the supplied actual total share, including assigned0, through the
existing isolated sized path. It does not infer a share from paint or change
public fields, source identity, phase, inset/height/baseline/clip.

Retain four source-shaped declared-metric tests: actual Shape flow prefix
followed by a fractional child A/hfr/B and outside P/Q; standalone-1fr; uniform
Latin RTL; and a paragraph after a40pt inline Box. All visible body/sentinels
appear once. Derive final local positions and next paragraph baseline from
actual regional shares and physical Box bottom, retaining exact tolerances.
The final paragraph witness belongs to the existing paragraph/cursor boundary
protocol; it does not authorize hardcoded font ascent or changes to body
composition. These tests must fail meaningfully on baseline, then pass with
unchanged full source parity controls and all prior Box acceptance.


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

Preserve resolved decoration metadata in the existing body-to-parent translation. Keep inherited lexical alignment in the independently sized child frame and do not use the parent Repeat outer-line scope inside it. Box width/baseline/inset/fill formulas are unchanged by this transport.

Require genuine declared-metric RED→GREEN for nested center/right, unequal-width multiline and decorated multiline; preserve direct Shape/natural-text/inner-left controls, source effects once, rollback, complete bilateral PDF/SVG geometry at the unchanged bound, all tests and both lineage directions. No warning suppression, ignored case, threshold relaxation, fake source identity or public/phase expansion.


The allocation owner's bounded known weak-boundary selection must be verified
here with the complete P/Box[A,hfr,B]/Q plus STATE1/COUNTER1/LABELS1 source
scope, never a partial tail. Preserve B-to-Q local share and every glyph once;
LABELS1 begins at the actual next-line edge. Existing no-wrap, local child,
source/height/baseline and opaque-refusal criteria remain unchanged.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.


## R13 — approved ShapeElem literal migration

The source inventory in lab/results/construction/diagnostics/relative-lines-r13-2026-10-25/migration-owners.json identifies this consumer. Owner approved the public ShapeElem.relative_line addition (proposal SHA-256 d8c9a01413232bac7113d1148af3c1b3bcd671bb37eeca68a94d5749d671db00). Initialize that field to None in existing constructors and fixture literals, preserving all geometry, paint and behavior. No other implementation change is authorized here. Full existing tests, build and lineage must pass.

## Natural block mathematics in horizontal Stack — 2026-10-27

### Measurement before classification

`lab/results/construction/diagnostics/math-stack-width-fix-2026-10-27/before.json`
freezes HEAD212aed0449150dd296ceea13fc2be665cc5db01a, uncommitted diff/stat/status,
2167 inputs and received release SHA d141e2ee123c262b37d0bf7e7c83fd00429504782b9f8f3c030072cd834cbdf1.
The source inputs exactly match the previous Stack completion. The ratified oracle
is commit64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1 and executable
SHA22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34.
Fresh bilateral `before3/{receipt.json,geometry.json}` retains sources, hashes,
UTC, argv and physical PDF/text observations. At400pt the following image starts
at210.146 rather than18.292pt; at200pt it starts110.146 rather than18.292pt.
A fixed100pt Block matches, but an Auto Block differs187.354pt, Auto Box194.354pt,
compound math/text173.0715pt and finite wrapped prose10.266pt. Fixed Box differs
2.5pt and a fixed inset Block3pt in equation position. Root/vertical/inline
controls match. Numbered LTR instead requires a full390pt child: image402 rather
than received210.146; blindly shrinking every equation is refuted.

`stack.rs:128-146` supplies the finite available region to each child;
`equation.rs:309-313` centers against that region using page margins, then
`:586-590` advances cursor through the displaced extent. `line_commit.rs:184-205`
records that right edge. `sub_frame.rs:289,357,569,614` isolates finite regions,
auto-width intent and the causal width witness. `block.rs:310,358-373` already
settles generic deferred X paths against completed allocation; `boxed.rs:496-535`
composes once and settles local paths after deriving Auto size. Pinned upstream
`stack.rs:173-179` disables child expansion on the stacking axis while retaining
finite region size; `math/mod.rs:204-209` returns raw unnumbered frames and
`:230-244` allocates numbered frames using region width. These are observed
language geometry/accepted content; Rust algorithms/bytes need not match. No
upstream intent is inferred. A following image shifted by region size, changed
finite wrapping, duplicate effects, moved fixed-width math, or changed root/
vertical controls refutes the candidate.

### Classification and preservation

ADR-0127 continuous internal parity flow. Keep public signatures/entity fields,
traits, dependencies, features, default modes, pipeline phases and compatibility.
Only existing layout-time frame policy changes. Private purpose/adapter arguments
may carry natural-width intent; no new Layouter field or independent dispatcher.
Keep received JPEG validation/streaming/dedup and the target alignment recipe byte
identical. Preserve all received notes/image/h/Stack/counter work. Invalid initial
multi-letter abc fixtures were rejected by both compilers; corrected a b c is the
usable control. `phantom` is rejected by the oracle and remains an explicit
out-of-scope binding refuter; the preexisting Repeat/math mismatch is retained,
not qualified or used to claim width parity. Probe completion, not an assumed
hang, is recorded; no process was stopped.

### Exclusive responsibility

For the existing sized geometric body route choose the private Auto-width adapter only when total width is unspecified; assigned/explicit width stays fixed. Preserve one composition, body constraint, original source cursor, height/inset/outset/clip/baseline/paint and fractional routes. Derive Auto width before visual pending centering using existing body geometry/advance, then settle returned local paths through the existing fixup protocol. No new public Box field, style or constructor behavior beyond the measured mathematical geometry correction.

### Acceptance

Add module-level functional RED before implementation for natural width independent
of200/400pt constraint, LTR/RTL placement, different-width display lines, compound
prose and finite wrapping, Auto/fixed Box and Block allocation, numbered reservation,
exterior/root/vertical/inline preservation and state/source effects once. Compare
complete source PDF and SVG geometry/pages/text at the unchanged0.001pt gate and
independent raster; keep refuters explicit. Revalidate all previous Stack/image/h,
Here/counter/footer, math/notes/relative-line and A-H/R1-R13 controls. Require all12
technical gates, unfiltered lint zero warnings/errors, V15/V26 before restricted
resealing and frozen source/L0/configuration during execution. Repeat JPEG17922,
frozen timing/CI/Luma and nine-case RSS bounds plus direct received comparison,
R6 normalized size/RSS/repeatability/math-time limits. Use one job,12GiB,zero swap;
no competing build during resource timings. Preserve raw previous receipts and
unrelated received inputs. No commit/push or new universal container parity claim.

## Terminal optical policy and existing line ownership

optical-isolation-red.json/source.json.gz binds exact dirty HEAD212aed0449, UTC,
diffstat and source inputs. The actual parent-line test emits bb. at45pt rather
than48pt after an isolated child with overhang:false returns. This refutes
restoration of the new private policy; no break/cost/default/public/phase change
is authorized. Source swaps are documented in optical_margin.md.

After completing either sized or fractional Box, clear exterior terminal-text
certification: the Box allocation itself is opaque to optical admission even
when its paint contains text. Do not clear it before a possible exterior wrap
that still closes the old parent line. Preserve inner real text policies,
existing one-body composition, allocation, baselines and source plan routing.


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


## Issue 8583 — approved consumer obligation

Measurement and explicit public/phase approval are bound by before/combined
source archives, baseline.json and approval.json under
`lab/results/construction/diagnostics/issue-8583-2026-10-31/`.
The radius caster at casting.rs:31–39 erases ratios and rect.rs:44–56 drops
side dictionaries. These are language geometry/paint losses.

Migrate only this consumer's ShapeElem literal/destructure: legacy rect_radius
and rect_stroke are None (or explicitly bound/observed for observation). Preserve
all existing values, expectations and other APIs; public addition is approved.
Do not materialize unrelated square/container features.

## Approved shapes package

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/shapes-package-2026-11-24.pt-BR.md`.
Project the box at entry with the chain and the inline region: declarations, relative
sizes and baseline become concrete before any existing reader. An aligned baseline of
top, horizon or bottom places that part of the frame on the line's baseline. Sides
with different strokes paint through the rectangle owner. The declared fraction width
keeps its constructor-only effect.

## Layout family package

Test literals carry layout presence bits.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/layout/boxed.rs:465,675,696` emitted the box fill as a solid color. With `fill: Option<Paint>` it goes through `tiling::resolve_paint`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** Gradients and tilings are prepared like shape fills; the per-side stroke outline keeps the paint unchanged.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla first places the baseline at `at` and then subtracts the shift (`lab/typst-original/crates/typst-layout/src/inline/box.rs:79-90`). Crystalline (`01_core/src/compiler/layout/boxed.rs:617-624` at the base) ignored the shift when a vertical alignment was given.

**Decided behavior.** The box baseline is the `at` position (or the natural baseline) minus the absolute and relative shift. Verified by `layout/measure.typ:measure-baseline-box-shifted` (baseline `15pt`, same image as vanilla); the owning stdlib test is `stdlib/layout/box_elem.rs::baseline_accepts_an_at_and_shift_dictionary`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Uncertified fractional Repeat leader — 2026-12-12

### Measurement before decision

Product HEAD 1e587c11b (clean tree), built with `cargo build --locked -p
typst-wiring`. Vanilla pin lab/parity/vanilla.json: commit
a6dcd82927b2a44bb089bc9151e29566e84e7d5a, executable SHA-256
e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b (matched).
Word boxes come from `pdftotext -bbox` on the default page, with the line `A
#box(width: 1fr, repeat[.]) 1`:

| context | vanilla A / dots / 1 (x pt) | product |
|---|---|---|
| `#set par(justify: true)` | 71 / 81–517 / 519 | dots 71–524, `1` at 84 |
| `#text(tracking: 1pt)[…]` | 71 / 82–516 / 519 | dots 71–524, `1` at 86 |
| `#text(tracking: 1pt, block[…])` | 71 / 82–516 / 519 | dots 71–524, `1` at 86 |
| wrapped paragraph, box on line 2 | dots after last word, `9` at 519 | dots from 71 to 524, `9` after the word |
| same, `par(hanging-indent: 2em)` | dots 198–517, `9` at 519 | dots from 71 to 524, `9` at 201 |

`#box(width: 1fr)[x]` in the same contexts already matches. The inline
allocation certificate refuses these lines (tracking, justification, literal
multiword wrapping, hanging wrap), so the Box takes the uncertified adapter.
Its Repeat body is a prepared full-width flow frame (repeat.md): it fills the
whole region at the line start, and that width becomes the Box's natural
occupancy. The line then has no free space, the suffix moves back over the
dots and no share is left to distribute.

### Decision

ADR-0127 continuous flow: vanilla-parity correction with no contract,
default, phase or public signature change.

In the uncertified branch only, a fractional Box is a leader when all of these
hold:
- its body, through Source/Located transports, is exactly one Repeat with a
  finite nonnegative gap;
- it has no explicit width, height, inset, outset, fill, stroke, clip or
  baseline shift, and no region-resolved extra part;
- the chain direction is LTR;
- the Repeat is justified, or it has no explicit line alignment other than
  Left/Start.

For a leader:
1. Measure the Repeat body's piece width through the existing constrained
   measurement at the current paragraph width. If it is not finite and
   positive, keep the existing adapter.
2. Compose the Box once through the known-width geometric route
   (`layout_sized`) at exactly that piece width. The Repeat therefore makes
   exactly one copy, with its own source identity, markers and baseline.
3. Register the Box's outer fraction boundary after it, with that width as its
   provisional natural occupancy.
4. Register the Box's single line item as the legacy PendingRepeat range,
   ending at that boundary.

`line_commit.md` already replaces the occupancy with the share and expands the
range to that fractional fill. It uses vanilla's count
floor((fill + gap) / (width + gap)) and its justified gap. Every other
uncertified fractional Box keeps the existing adapter unchanged. This route does
not reuse the rejected provisional full-region body.

### Acceptance

RED→GREEN in `03_infra/src/pipeline/tests.rs`
`uncertified_fractional_repeat_box_fills_only_its_line_share`: for the five
contexts above, every dot lies strictly between the preceding word and the
suffix, on the suffix's line, and the suffix reaches the right edge. The
measured rows must match vanilla. Certified, plain-text and inline-allocation
controls must stay unchanged.

## Inline boxes that do not fit start the next line (2026-12-22)

Under `00_nucleo/prompts/core/compiler/layout/equation.md` (“Inline items that do not fit start the next line (2026-12-22)”), which holds the measurement and the vanilla source: before an inline box without a fractional width is laid out, its width (the explicit width, or the measured body width, plus the left and right insets) is checked against the line by the rule a word uses (`break_selection::should_wrap`). If it does not fit and the line already holds content past its start, the current line is closed as a continued line and the box starts the next line. A box with a fractional width keeps its line, as its width is a share of the line.

Approved on 2026-12-22 (“P completo”): vanilla-parity correction of line breaks around inline equations and boxes, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

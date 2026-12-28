# L0 — decorations
Hash do Código: 6a3c2f23

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/element-form-b.toml sha256:7510f3bba27256221d4447db608839af562ac71b4eacc0c042f693b531a95184
- 00_nucleo/prompts/_nuclei/layout/intrinsic-piece-alignment.toml sha256:8af39497a64b3dba29c94647c57301b023766aaa012268687421cf1fe6e4ecfb
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/decorations.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

The current consumer implements the operations specified below at `01_core/src/compiler/layout/decorations.rs:21`.

Source inspection establishes current behavior and mechanical ownership; it is not a new bilateral parity measurement or evidence of upstream intent. Observable text, morphology, geometry and errors remain language-level obligations; buffer layout and traversal structure are implementation mechanics. Historical probes and their snapshot-specific qualifications are recorded in `lab/results/construction/diagnostics/sanitization-layout-history.md`. The former reference `9f2b6e8715237cb086899a42873660fe744622e8` and older vanilla pins are historical snapshots. They do not certify later snapshots. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for a new comparison.

The 12 SVG pairs in `bibliography-hanging-2026-10-18/deco-before.json.gz`, with corrected line/path primitive reading in `deco-inspection.json`, use the same binary/freeze as the initial 9026 suite and pinned bd5ebec oracle. In overline h10, second-line text is at x18 while the stroke is at x8; vanilla starts the stroke at x18. h0 already has y/thickness/tail differences, which this horizontal correction neither hides nor closes. Local source: `decorations.rs:43–45,76–78` uses global cursor/line_start_x; `line_commit.rs:615–619` and `sub_frame.rs:350–354` capture global start. This is language geometry, without an obligation to copy vanilla buffers. The negative preview may be less than the real cursor before any admission; therefore end > preview alone does not prove a segment.

## Ownership and contract

This prompt owns only the named consumer. State storage and general coordination remain in `00_nucleo/prompts/core/compiler/layout/mod.md`; the contract below defines this unit's operations, not ownership of that hub.

Dispatch the body under a temporary decoration collector and restore the outer collector. Preserve wrap segments and the final still-pending segment. Resolve offset and extent against the active font size; defaults are underline `0.10em`, strike `-0.25em`, overline `-0.80em`, thickness `max(0.05em, 0.4pt)`. Explicit stroke color takes precedence over active fill. Emit the existing butt-capped lines with matching segment geometry. Do not create a parallel line-commit or page algorithm.

Capture start_x_initial through the private cursor_start preview. After wraps, the last segment uses the effective left edge from `00_nucleo/prompts/core/compiler/layout/paragraph_indent.md`, not global line_start_x. Do not advance baseline/admission, alter offset/thickness/extent or rerun body; preserve nested collectors and a terminal segment without flush.

Expose only a private read-only applied query in the paragraph-indent owner. Here, when preview differs from the actual initial cursor and no segment has been flushed, the final segment requires an origin actually applied. Do not start a scope/admission to satisfy decoration or create paint/height from an empty body. This private parity correction follows continuous flow under ADR-0127, with no new phase/API.

## Acceptance and limits

Preserve the unit's current rendered content, morphology, causal positions/pages, styles and diagnostics, including the explicitly documented limits. Follow the existing static descendant interface without altering public signatures, defaults, compatibility or pipeline phase. This documentation does not authorize implementation of unresolved proposals.

Refutation cases include duplicated origin, premature compensation consumption, and changes to baseline, end, thickness, text or region outside the prescribed horizontal delta. Add RED tests for empty decoration after a break with negative h, including empty body, metadata and empty Par. This horizontal refinement certifies LTR only; complete decoration geometry and RTL remain unmeasured, without a universal claim.


## Planned source-child transport

The approved physical-page protocol is recorded in `lab/results/set-page-header-2026-10-21/review.md`; baseline source/owner evidence and actual semantic RED are preserved in `lab/results/set-page-header-implementation-2026-10-21/`. This consumer already dispatches the source child named below; ordinary layout_content intentionally isolates generated content and therefore cannot transport its source packet.

In a planned pass, descend by UnderlineBody, StrikeBody or OverlineBody selected by the actual decoration constructor. Preserve one actual source occurrence, its source authority and inherited deferred anchor. Known generated render output remains unplanned and cannot acquire source membership. Measurements and repeated visual copies do not execute or admit the source again. Preserve all existing geometry, wrappers, diagnostics, cache behavior, zero-render cases and unplanned entrypoints. No new public API/default or phase is authorized here.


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

Transport the private source-line association from collected and final decoration segments to their actual emitted Line items in an active piece scope. Final-line segments use the pending actual line association; previous-line segments retain their recorded association. Do not guess by coordinates or label strings, move source effects, or change stroke metrics.

Require genuine declared-metric RED→GREEN for nested center/right, unequal-width multiline and decorated multiline; preserve direct Shape/natural-text/inner-left controls, source effects once, rollback, complete bilateral PDF/SVG geometry at the unchanged bound, all tests and both lineage directions. No warning suppression, ignored case, threshold relaxation, fake source identity or public/phase expansion.


## Approved font-backed underline metrics — 2026-10-22

### Evidence and public-contract gate

The fresh paired sources and exact source/font/binary/UTC/dirty-state provenance
are in `lab/results/remaining-parity-2026-10-22/underline-before-font-scoped/measurement.json.gz`
(SHA-256 `db81849f43eaa92212629aeaddce587ba5fff8465fd878a22890cd05e894a838`).
DejaVu at 11pt requires downward offset 0.21484375pt and thickness
0.4833984375pt; Nimbus at 11pt requires 1.386pt and 0.55pt. Both 17pt
witnesses preserve the actual table scaling. These measured differences
refute a universal fixed-font coefficient. Noto's numeric equality does not
waive the separately measured SVG open-line fill failure. Exact font-table
hashes and reads are retained in the sibling
`agents/inline/underline-font-table-measurement.json`; rendered pairs and
source language geometry govern, rather than a required Rust representation.

The human approved the exact additive contract and bounded integration in
`lab/results/remaining-parity-2026-10-22/agents/inline/underline-contract-proposal.md`,
SHA-256 `e7f3db142865646f13f9041f36f572582802cd302f1aebb7f8b42bb0610f2c6f`.
Approval is recorded in `lab/results/remaining-parity-2026-10-22/underline-approval.json`.
This satisfies ADR-0127 section 2.1 for exactly the method below; it supersedes
only this addition's earlier no-new-public-method restriction. No new entity,
FrameItem field, phase, dependency, mode or unrelated API is authorized.

### Bounded actual-run Underline integration

Only Underline adopts the approved method; Strike and Overline retain their
existing policy. After exactly one actual body dispatch, positively certify
a no-flush inline result: newly committed items must all be existing neutral
markers, a material exterior prefix must remain unflushed, and no unresolved
fraction/repeat queue may remain. Decorate only the exact newly appended
current-line slice. Recurse through its actual local Group/Link/Semantic/
TextReplacement envelopes; insert line paint beside the corresponding Text
so ancestor transforms transport both consistently. Respect actual Box
baseline and its frame region; preserve link target and annotation bounds.

Coalesce text runs only through represented separator advances at equal
typography/baseline; unrepresented H-space gaps are not underline ink. Use
actual run text, font size/style and injected underline metrics. Explicit
offset and color retain priority; extent resolves at that actual run size.
Default color remains the text's existing optional fill. Unknown/multiline
results retain the existing collector route and explicit limitations. Preserve
outer collector restoration and the Repeat owner's private line association
metadata; never fabricate a new source or paint marker for this correction.

Require a meaningful consumer RED with an injected non-default offset and
thickness, explicit signed offset/color/extent, adjacent text plus real
separator coalescing, separated fractional Box body runs with no line over
free space, and unchanged prefix/source events. Full immutable decorated-link
source must pass complete glyph/paint/annotation assertions at the unchanged
1e-8 bound. Preserve all existing multiline/Grid/Place/nested collection tests.


### Declared-size test precondition correction

The exact stage-2 receipt/log in
`lab/results/remaining-parity-2026-10-22/red2-core-underline/` records both
new consumer tests failing an earlier width assertion. Inspection of
`layout/mod.rs:954–976` establishes that Layouter::new intentionally ignores
the historical font-size argument and installs the default 11pt chain.
The tests expected their declared 12pt input without installing it, so these
failures do not count as consumer semantic RED. Install the actual typed
12pt style/chain explicitly in this test fixture before dispatch. Preserve
every expected width, metric, offset, extent, color and tolerance unchanged;
rerun the corrected tests before changing the consumer implementation.


## Uniform actual multiline Underline metrics and initial baseline

`lab/results/remaining-parity-2026-10-22/repeat-refuters-before/measurement.json.gz`
and the exact `agents/repeat/refuters/decorated-multiline-center.typ` record
first stroke y11.1 versus native18.572265625 and second34.96484375 versus
34.0796875, with old thickness0.55 versus actual0.483398438. The existing
collector overwrites its first settled text baseline with the initial
geometric top. These are actual paint coordinates and remain separate from
Repeat's causal horizontal line alignment.

Keep the same collector and private piece-line metadata. If no material
exterior prefix existed, and the exact newly emitted flat ASCII text runs
across committed/pending output all have one actual TextStyle, resolve
Underline metrics with the approved provider and that actual style. Unknown,
mixed, transformed/opaque or nested-painted output retains its prior route.
When initial baseline was pending, preserve the collector's actual settled
first baseline rather than overwriting it with the former geometric top;
ordinary already-installed midline baseline handling remains. Never replay
body, infer source identity from paint or alter line positions/height/callbacks.

Require an injected-metric multiline RED: WIDE, explicit linebreak, X, with
actual12pt style. Each stroke follows its corresponding actual text baseline
by the injected offset, has the exact injected thickness and word advance,
and retains both lines. The existing complete measured multiline source must
retain its full paint criteria; no fill or geometry waiver. Strike/Overline
remain unchanged. This is within the approved Underline method integration
and continuous-flow parity scope, without any further public/phase change.

## Completed-frame source sequence regression control

figure-frame-build2/figure-geometry-extra-after2 retain exact source/binary/UTC
and oracle64c5e8c0. Underline around Figure leaves TAIL at caption baseline
and x22.75pt instead of the following paragraph x20pt. Direct dispatch tests
with and without SpaceFromNewline pass; Sequence bookkeeping is absent there.
Require a joined actual Sequence RED before changing this owner. A committed
flow body's decoration must not manufacture pending inline text/line material
that clears its actual Block below margin. Preserve inline and existing actual
multiline collectors, source count, baseline and stroke policies; a zero paint
or empty source cannot invent a closed-flow result. Do not infer source
membership from a Group or rerun the body. Native source paint gates remain.

figure-boundary-red1 confirms joined Underline(Figure)/SpaceFromNewline/TAIL
failure: CAP and TAIL share119.3661417pt despite the earlier separate controls.
For Underline only, positively certify a new committed flow body: no material
exterior prefix, actual closed Block chain/end, new committed items, no causal
current line and all returned segment associations resolved. Preserve those
segments' actual start/baseline; the old first-inline-prefix patch is inapplicable.
Use existing font-backed underline metrics if the actual committed identity
Groups/transparent carriers yield uniform eligible ASCII Text; discard no text
or styles, ignore only graphical Shape/Image without text, reject transformed/
clipped groups, shaped/opaque/mixed/math/tracking/script and already painted
Line results. This proof authorizes typography only, not source reconstruction.

Completed-flow line paint goes with its already committed frame. When exactly
one new identity Group plus neutral markers represents that completed output,
append the line in that Group's local coordinates, preserving pending parent
transport; otherwise append committed paint at existing coordinates. Do not
create pending inline material, a new source element or another body dispatch.
Unresolved-piece, prefix/ordinary inline/multiline and Strike/Overline keep their
old routes. Add actual CAP stroke geometry assertions (10pt FixedMetrics:
start CAP x, end x+18, y CAP baseline+1, thickness0.5) as well as following TAIL;
require real source PDF/SVG and wider Auto-parent with complete paint.

## Approved text gradient package

On 2026-11-24 the owner approved (“Aprovo o pacote”) the scope in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`, including
the measured RED cases and the limits. In the bilateral SVG probe on the gradient-package candidate over HEAD `88672ddc7d4e50019564ba14b7a6476e4cd35209`, the glyphs in strike and overline with a local gradient are painted correctly but the lines stay black. Underline already follows the actual local runs. Inherit paint from the materialized decorated text. Emit separate line paint over runs with different fills on the settled inline path, preserving the existing strike and overline offsets and thickness. Preserve outer extent and exact single-paint segment geometry. Uniform committed text can also supply its paint to the existing collector. An explicit stroke takes precedence over inherited paint. Keep the established fallback for geometry that cannot be identified from the existing frame material.
Apply the pinned text-gradient-paint nucleus. Verify a gradient case that asserts
paint, a solid control and the absence of tiling on this route.

### Keep text-run decoration on its physical line and page

The 2026-11-24 review on `f2c737125edd822ed6a8a1e4552607b2eee5db19`,
recorded in `lab/results/text-gradient-recheck/{svg,pages}-probes.json`, shows
that the collector emits earlier pages' segments on the current page
(`decorations.rs:205–232`), and that the ASCII and no-flush gates
(`decorations.rs:91–115,426–439`) lose local paint on accented and wrapped
text. Explicit page breaks and ordinary overflow reproduce the first defect
with all three decorations, with both solid and gradient fill.
The accented fixture also has a represented, default-colored space between
two painted runs. The reference paints that space separately on the same line.

Use committed page/line material and the pending line of the one body dispatch
when its owned flat text boundaries can be established. A run uses its actual
position, text advance and local fill. Add the stroke in the same page or
current region as that run. Exclude the preexisting committed and inline prefix
from the first slice, and keep marginal content and existing unrelated lines
outside it. Handle explicit and automatic breaks, unambiguous left-to-right
Latin text with accents, and consecutive runs with different paints. Use the
existing Underline metrics, Strike/Overline geometry, separator advance and
explicit stroke precedence. Keep the existing collector for settled cases
already covered and for opaque geometry. Preserve material order, link and
repeat ownership, layout phase, API and page admission.
Allow a represented separator with a different fill to form a run when two
adjacent text runs on the same baseline bound it. Keep terminal spaces,
line breaks and unrepresented gaps outside this rule.

This correction stays within the approved decoration behavior. Require real
SVG RED→GREEN in each decoration type for explicit and automatic pagination,
mixed accents and line breaks, an exterior prefix, and explicit stroke
precedence. Compare paints and page ownership with the pinned Typst and retain
the existing paragraph, subframe, repeat, underline and line geometry tests.

## Review of the paginated text runs — 2026-12-27

### Measurement

Base `72564108b1` (release binary `0a52be44f031`) against the package build (`b3d334a0ac6b`), pinned vanilla, 2026-12-27. 24 SVG probes comparing the number and paint of the strokes per page, over Underline, Strike and Overline with explicit page breaks, overflow, accents, `linebreak` and automatic wrapping: 0 equal in the base, 21 in the package. Headers, footers, page numbering and page background or foreground gain no stroke. The upstream suite shows no section with a different class or difference. The new contract tests fail with the base module and pass with the package.

### Remaining differences

None of these is introduced here; each is the same on the base binary.

- Underline does not skip descenders: vanilla splits the line around `Q` and `g` (`evade`), also on a single page. This accounts for the three remaining probes. It needs glyph outlines, which the font metrics interface does not provide.
- A footnote pending before the decorated text keeps the old collector, so the strokes of earlier pages still land on the last one.
- Nested decorations across a page break lose the outer line of earlier pages.
- A space before an explicit `linebreak` is underlined.
- Strike and overline use a fixed thickness and offset instead of the font metrics.

Prepared on 2026-12-27 for the request relayed by the coordinating session to prepare the correction of stroke pages and paints: vanilla-parity correction, without a protected contract or pipeline phase change; reviewed and approved by
the user on 2026-12-27 (“Sim, aprovo”).

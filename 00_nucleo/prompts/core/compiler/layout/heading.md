# L0 — heading
Hash do Código: ce8304c6

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/block-place-region.toml sha256:ad1c3b199f21c8a84384ff679c5c79a9b9e7cbbcc8d49e2d3f30a288fa210c47
- 00_nucleo/prompts/_nuclei/layout/block-margin-priority.toml sha256:67e2de824eb08850828b20d39da52b8d33c59ced2138ddb4e8a2a9113aaa3cf1
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/set/declared-properties.toml sha256:f6c29c882bcf71b8a9c01b5821c5de90850ae02f92c81cc18162cdfd6299a5db
- 00_nucleo/prompts/_nuclei/text-size-affine.toml sha256:c8570ec5f4f32c0805587230cafc796f35e5ee7c9f8e634e13d807db2afb6e00

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/heading.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

The current consumer implements the operations specified below at `01_core/src/compiler/layout/heading.rs:28`.

Source inspection establishes current behavior and mechanical ownership; it is not a new bilateral parity measurement or evidence of upstream intent. Observable text, morphology, geometry and errors remain language-level obligations; buffer layout and traversal structure are implementation mechanics. Historical probes and their snapshot-specific qualifications are recorded in `lab/results/construction/diagnostics/sanitization-layout-history.md`. The former reference `9f2b6e8715237cb086899a42873660fe744622e8` and older vanilla pins are historical snapshots. They do not certify later snapshots. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for a new comparison.

`01_core/src/compiler/layout/heading.rs:114` contains unused/visibility items reported by compiler. Usage search and active dispatchers before editing are in `lab/results/construction/diagnostics/caminhos-residuais-ci-2026-10-13/before.json.gz`, with sources/L0/HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC/status/diffstat. This is no new bilateral parity measurement.

Resolved-size bridge evidence: TS1 after-extended.json.gz/analysis.json refutes initial S4 closure: affine Heading 37.8 versus 36.6. heading_size Pt is installed only in layouter.style while chain retains unscaled base; descendant relative style reads that old base through style_scope. A16.8/B33.6 over 12pt and A36.6/B73.2 with show-set2em+3pt test the hypothesis and must fail before the bridge. Do not infer size from appearance/font name. Full baseline and owner/consumer hashes are in TS1 before.json.gz.

`lab/results/construction/diagnostics/bibliography-margins-2026-10-18/before.json.gz` and before-sources.json.gz preserve HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, diffstat/status/UTC/sources/argv/binaries. Its 78 pairs use oracle `bd5ebec285505889e8ff1d4f68804ab147a699f3` (binary `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`). At par.spacing 2em, Block below0→Block above auto yields BODY y37.064 in Tekt versus 13.064; below3 yields 37.064 versus 16.063996. Heading→Block auto yields BODY40.004 versus 25.004; Block auto→Heading TITLE35.7128 versus 33.312804. Bibliography 2em title 35.7128 versus 33.31281, first body 71.9 versus 54.5. Explicit/explicit, auto/auto and auto→explicit controls match. Bidirectional differences refute a bibliography-specific offset and establish priority before magnitude. `block.rs:170–176` handles strong entry only after weak margin; `heading.rs:62` uses unconditional max. Pinned `typst-layout/src/flow/collect.rs:253–260` assigns different weakness to Auto/explicit relative margins; `distribute.rs:244–259` compares priority before magnitude. `typst-library/src/model/heading.rs:305–312` sets above/below explicitly. Position is language, without copying Rust enums/algorithm or inferring intent. Explicit zero, inverse orders, equal margins, wrappers, par.spacing, continuation, fractions and terminal regressions refute closure; measure rather than add constants.

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

## Ownership and contract

This prompt owns only the named consumer. State storage and general coordination remain in `00_nucleo/prompts/core/compiler/layout/mod.md`; the contract below defines this unit's operations, not ownership of that hub.

Scale the active body size through the helper's level mapping and create a bold Heading TextStyle that retains the other outer fields, including inherited italic. Resolve above spacing against the body size (`1.8em` at level one, `1.44em` otherwise) and below (`0.75em`); collapse entry against the preceding block's physical bottom and pending margin, without empirical offsets. A top-of-region heading starts at margin plus its own top edge. Number only when the chain enables heading numbering: format the causal hierarchical counter with the supplied pattern and append one space, or retain the formatted-counter compatibility prefix with its period. Dispatch and close the body, record its causal baseline and pending below margin, clear stale paragraph/equation collapse state, and restore the outer style. A forced `italic: false` clause in older prose is superseded by the actual inherited-style consumer, not a new behavior change.

Remove discarded post-body text_edges acquisition/heading_descent only: they feed no baseline/spacing/geometry. Keep necessary metrics queries and flush. Call count is not a language observable and proves no speed gain.

After existing heading_size resolution, bind that Pt as absolute Length in a local chain delta before body dispatch, restoring original chain together with style. Descendant relative styles then read effective size without multiplying declared em again. Do not change scale, other fields/fonts/numbering/spacing formulas. This is the internal bridge for already-resolved size, extended after validation, without a new public field/signature/phase. Preserve absolute-control geometry.

At entry after an active block boundary, collapse own explicit above against prior margin through the private helper owned by `00_nucleo/prompts/core/compiler/layout/block.md`. Preserve prev_bottom, scale/bold/top-edge/numbering/lexical scope/flush and explicit below. Automatic prior margin yields; a larger explicit prior margin still wins. No change for heading at region top. This supersedes prior unconditional max only for different priorities in the existing protocol; do not broaden private prev_margin_is_parbreak or close hanging, vspace/sticky or mixed-metrics gaps.

Isolate body as an inline fragment for generic hanging after the already-closed boundary, restoring context after flush. Preserve newly corrected margins, scale, numbering, style bridge and realization order.

This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

## Acceptance and limits

Preserve the unit's current rendered content, morphology, causal positions/pages, styles and diagnostics, including the explicitly documented limits. Follow the existing static descendant interface without altering public signatures, defaults, compatibility or pipeline phase. This documentation does not authorize implementation of unresolved proposals.

Internal continuous-flow ADR-0127 corrections preserve public signatures/defaults/phases, language output and existing expected tests. Do not suppress warnings instead of removing dead calculations. Validate all targets/core suite/build/Clippy/lineage.

Owner RED→GREEN: Heading after automatic Block stays fixed when weak par.spacing exceeds own above; a larger explicit below still moves Heading by the legitimate delta. Cover levels 1/2/3, initial Heading and restored-style invariance. Revalidate Heading→Block bilaterally; rerun 78 pairs, nested/regional controls, bibliography without/with title, colors and prior corpus. Require workspace/doctests, strict Clippy, Rustdoc/fmt, V1/V5/V15/V26/reverse and differential Tekt under 12GiB/High8GiB/swap0/jobs1/debug0/incremental0. Do not delete notes or certify the whole objective.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin1279707, under 12GiB/High8GiB/swap0/jobs1. No publication.


## Approved physical page occurrence protocol

### Evidence before decision

At baseline HEAD `63b7b96b99109b61655b373dc0d248beb7838f86`, the complete source/owner snapshot and applicable ADRs are retained in `lab/results/set-page-header-2026-10-21/agents/core/source-evidence.json.gz` and its supplement. `baseline-parity/receipt.json` there binds current-pin physical query/state/counter/page observations and inert overwritten templates. `ambient-baseline/receipt.json` refutes freezing creation10pt styles: insertion uses actual page20/30pt ambient style. These are language observations; the source plan, packet transcript and rollback representation are mechanics. The exact five facades, opaque types and Paged discovery/realization/source-construction phase were explicitly approved in `lab/results/set-page-header-2026-10-21/review.md` (SHA-256 `cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039`), recorded in `lab/results/set-page-header-implementation-2026-10-21/approval.json`. Only conflicting no-new-phase clauses for this exact protocol are superseded; legacy signatures/defaults and unrelated limits remain.

### Exclusive protocol responsibility

Route the actual body through `HeadingBody` under its source plan, preserving canonical root and derived post-child facts on their accepted physical pages. Generated numbering/decorations and all preflight measurement remain unplanned. Keep every existing style/geometry/margin/strategy/restore formula and static delegation; do not use source equality or a wrapper Location to recover a missing route.


## Readiness: sequential heading flow (2026-10-28)

### Measurement before decision

`lab/results/construction/diagnostics/readiness-fixes-2026-10-28/before.json`
and `source-before.json.gz` bind HEAD 212aed0449150dd296ceea13fc2be665cc5db01a,
uncommitted tree, exact diffstat/UTC and source/owner hashes. All productive
inputs match the readiness receipt. The pinned current oracle is
64c5e8c02fe0394d913ead36e42ef8c1334d2107 (tree
483bd6f1d8ac8810db47b65336d402647955fd17); older pins above are historical.
The preserved readiness bbox/control-heading-numbering XML measures second
heading yMin 17.9892 versus 57.9742, overlapping prior prose. First prose is
36.863 versus 35.587. `heading.rs:59-80` selects page top whenever the block
chain is inactive, without closing the preceding inline paragraph;
`heading.rs:129-132` discards the heading's lower edge. `cursor.rs:109-143`
may also consume an active preceding chain during the already-positioned body.
These are observable ordering/geometry defects, not JPEG or Rust structure.
The hypothesis is refuted by controls with multiline headings, successive
headings, preceding prose/blocks, region transitions and restored style.

### Exclusive correction and acceptance

Close a material preceding paragraph through its existing paragraph boundary
before computing heading entry; do not reset a mid-region heading to page top.
Once own baseline is installed, consume the preceding block chain before
numbering/body admission. After flush, use the actually committed final line
baseline and its physical lower edge for the existing below collapse. Preserve
numbering, source routing, margin priority, outer style and chain restoration.
No new public signature/field/default/phase: continuous ADR-0127 parity repair.
Tests must fail before implementation for prose→heading order and the heading
lower edge before following prose. Revalidate numbered/unnumbered controls,
outline/article/table/raw, previous margins, math/image/JPEG controls and full
gates; compilation alone does not close readiness.


RED confirmation: heading-red.json rejects prose→heading order; heading-red2.json
also rejects explicit descender lower edge (default baseline edge control passed).
`line_commit.rs:575-587,715-720,988-995` can reconcile the assumed ascent and
change a baseline during flush; a pre-flush cursor is not the committed baseline.
Install the heading's own top as assumed ascent and retain the final flush's
baseline/end instead of overwriting it with the pre-flush cursor. For an empty
body without a committed line retain the installed baseline. These observations
refine the hypothesis above; do not infer a nonzero default bottom edge.


Number gap evidence: heading-candidate/receipt.json now measures matching vertical
coordinates for control-heading-numbering (prose yMin35.587, second heading
57.9742, following prose75.429), but title x35.5232 versus36.2932 and second
x43.3112 versus43.9712. Current-pin typst-layout/src/rules.rs:245-246,292-295
explicitly defines a weak 0.3em gap; the current generated trailing text space
is font-dependent. Replace only that generated separator with weak h(0.3em),
keeping formatted numbering and body unchanged. Test its actual text positions
before code, then remeasure text/pages/geometry and independent painting. This
supersedes the earlier append-one-space clause; no public/phase change.

## Readiness: first Heading uses the actual enclosing Block origin

### Measurement before decision

readiness-fixes-2026-10-28/heading-block-source-evidence.json binds source/owner/
Nucleus hashes, HEAD212aed0449150dd296ceea13fc2be665cc5db01a dirty stat/UTC and
the number2-build/source archive with exact paired heading-numbering-local-none
receipt. Its original nested source retains all words but differs by18.18299pt.
Oracle64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17,
executable22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34;
product92c6346f8562438618e2cd7ba57166423316ee26fc08aa597ac357c482859fd7.
block.rs:199-212 deliberately clears the preceding parent's flow/chain before
its child; :282-295 retains the actual inner origin after inset in its scoped
private geometric region. The Block owner already requires a fresh child
baseline at that origin. heading.rs:65-80 instead selects the page margin when
no earlier child flow exists. This is a source-supported origin hypothesis;
actual nested/inset functional REDs precede implementation. Geometry and
source order are language observations, not buffer/machine parity.

### Exclusive correction and acceptance

Only in Heading's existing no-prior-flow/chain branch, read the existing scoped
Block region's inner-origin Y when present, otherwise retain page margin top.
Add the same own text top metric once. Consume no parent gap or inset again;
all existing prior-flow collapse, effective font/bold/size, numbering/gap, flush,
source routing and restoration remain. No new field, facade, scope, pipeline
phase, marker, callback or source evaluation. The existing Block region remains
owned/installed/restored/isolated/invalidated by its current owners; Heading only
consumes its origin while valid, as pinned by the existing Nucleus.

Stage actual Heading→Block(Heading)→Heading REDs using the real Block path,
including nonzero top inset, preserved original words once and parent/outgoing
restoration. Require the nested title below its predecessor and exactly the
inset delta without moving preceding content or double-counting inset. Then
revalidate the original local-numbering-none source, initial and sequential
headings, nested/inset/region transitions, tables/outline/raw and all earlier
controls at original words/pages/0.001pt plus independent PDF/SVG paint. Any
remaining metrics/layout difference remains a negative; no margin fitted from
18.18299pt. Full lineage/lint/technical/historic/JPEG gates remain mandatory.
ADR-0127 continuous internal origin-formula/parity correction; separate from
the pending physical-phase gate.

## Declared set properties

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/set-contract-package-2026-11-24.pt-BR.md`.
Read above and below from heading.block.above, below and spacing, resolved at the
heading's own text size; without them keep the existing defaults. An ambient set
block does not change heading spacing.

## Grid and table package

Inside a cell frame a heading starts at the frame's top, not at the page margin.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Layout family package

A heading after weak spacing starts at that spacing exactly.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Fractional flow spacing parity (2026-12-08)

Measurement: `BlockElem` gained the field `fractions: FlowFractions` (fractional `above`/`below` and the `v(fr)` weakness marker), owned by `00_nucleo/prompts/core/entities/elements/block.md`; vanilla `layout/container.rs` keeps `above`/`below` as `Smart<Spacing>`. Every struct literal of `BlockElem` in this consumer must state the field.

What must hold: literals use `fractions: Default::default()` (no fractional spacing) unless they construct flow spacing; behaviour of this consumer is unchanged.

Provenance: base commit `e91b0cc2b` (clean tree). Every section of layout/*.typ, layout/flow/*.typ, model/*.typ and visualize/*.typ (and, as a wider control, every other suite file) was compiled with the shared test preamble by the pinned vanilla `lab/typst-original/target/release/typst`, the base release binary and the release binary of the uncommitted working tree of this package (`git diff HEAD --stat`: entities/elements/block.rs, stdlib/layout/block.rs, stdlib/layout/spacing.rs, layout/sequence.rs, layout/sequence/fractional_preflight.rs, eval/observation/elements.rs, content/construction/layout.rs and BlockElem test literals); renders were compared with pdftoppm and word positions with pdftotext.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of flow spacing without a pipeline phase change.

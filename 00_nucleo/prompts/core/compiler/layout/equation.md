# L0 — equation
Hash do Código: 64e4cfcd

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/fonts/shaped-face-identity.toml sha256:06ae067763e4c77876f7d999903f2e5e4144df34eb799eb62f2c52a31d8a030b
- 00_nucleo/prompts/_nuclei/layout/installed-line-ascent.toml sha256:993c94c8c186448b35b1ba8a0d84c1aadd95e9db0a09b19394fe95b08db52c7e
- 00_nucleo/prompts/_nuclei/layout/nonexpanding-math-frame.toml sha256:8e6bd0ef718cc6d7e11292996777437b7f0fdb88c3c39d9d441c721459758563
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/layout/text-separators.toml sha256:88391e330334a2221170109c82b5dbf1fb60c4d2f6e2660e732df24b67554d9f
- 00_nucleo/prompts/_nuclei/math/bare-insertion.toml sha256:c54d66589196680f0db26d0b6328d20c5d28d474458f0661275e871139d07d9b
- 00_nucleo/prompts/_nuclei/math/callback-realization.toml sha256:4e7dbee80ff21b100bdac46801ecf462152c6743aad29b6cb6119d409c8db030
- 00_nucleo/prompts/_nuclei/paragraph-bidi-origin.toml sha256:a4a76bdb3fa5069232468af724106217bcd1dc85231c9d2cf54b4da69e241425
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/equation.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

The current consumer implements the operations specified below at `01_core/src/compiler/layout/equation.rs:158`, `01_core/src/compiler/layout/equation.rs:479`, `01_core/src/compiler/layout/equation.rs:871`, `01_core/src/compiler/layout/equation.rs:38`, `01_core/src/compiler/layout/equation.rs:658`, `01_core/src/compiler/layout/equation.rs:673`.

Source inspection establishes current behavior and mechanical ownership; it is not a new bilateral parity measurement or evidence of upstream intent. Observable text, morphology, geometry and errors remain language-level obligations; buffer layout and traversal structure are implementation mechanics. Historical probes and their snapshot-specific qualifications are recorded in `lab/results/construction/diagnostics/sanitization-layout-history.md`. The former reference `9f2b6e8715237cb086899a42873660fe744622e8` and older vanilla pins are historical snapshots. They do not certify the ratified reference `64c5e8c02fe0394d913ead36e42ef8c1334d2107` without a new measurement; fresh source-bound measurements for the current corrections are recorded below.

Source→PDF RED probes in `lab/results/construction/diagnostics/fatia-funcional-tekt-2026-09-28/` and inspection of this consumer's FrameItem handlers precede textual-separator changes. Public-contract approval in `00_nucleo/prompts/core/entities/layout_types.md` was received on 2026-09-28 and recorded in materialization provenance.

Bilateral probes/exact state in `lab/results/construction/diagnostics/identidade-hifen-discricionario-2026-09-28/initial.json` and before/ measure U+002D versus SHY with coincident geometry in eight controls. This consumer's FrameItem traversal is archived in approved-before/. The owner confirmed `00_nucleo/prompts/core/entities/layout_types.md`.

The ratified bidi-carrier inventory `lab/results/construction/diagnostics/bidi-contexto-2026-10-05/inventory.json` identifies this unit's references and 1:1 owners; manifest `1ae7513e` was confirmed.

`lab/results/construction/diagnostics/identidade-fonte-shaped-2026-10-05/{initial.json.gz,probe.txt,bilateral.json}` distinguishes regular GIDs from Oblique selection. The human confirmed public TextShaped.font: Option<Font> in `00_nucleo/prompts/core/entities/layout_types.md` (SHA `f4a17206500baf5952f898135944d55f9fca905285eafc995315ead1121dd409`). This round's snapshot/inventory are in `lab/results/construction/diagnostics/identidade-fonte-shaped-implementacao-2026-10-05/`.

`lab/results/construction/diagnostics/math-bare-2026-10-06/{before,additional,refuters}.json.gz` and `lab/results/construction/diagnostics/math-bare-medicao-2026-10-06.md` preserve HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/UTC/diff/status/sources/binaries and historical vanilla `9f2b6e8715237cb086899a42873660fe744622e8`. Bare frac/mat/sqrt/lr/op have one vanilla Equation versus zero Tekt; math.bold([x])/ordinary text zero both; nested/nested-equation one both; reuse two vanilla. block-style/local-block/number-style probe insertion scope, show-generated/context-generated repeat gap. Explicit Equation retains fraction render; vanilla rejects it.body with `maximum show rule depth exceeded` while it is valid; later show affects only second insertion. Raw frac/original label versus explicit Equation are refuters.

Pinned `typst-realize/src/lib.rs:245–265,302–334` normalizes Mathy before show outside math; `equation.rs:680–689` projects bare math to text; `realize/mod.rs:155–199` prepares show/identity without math normalization; `content/traversal.rs:14–108` is bottom-up into math body; `rules/apply.rs:564–607` handles only existing locatables. Semantics/morphology/render are language, without vtable/buffer/Rust-equality/PDF-byte requirements. Human confirmation 2026-10-06 and completed bounded materialization are recorded at `lab/history/construction/records/00_nucleo/materialization/math-bare-2026-10-06.md:3`, receipt `lab/history/construction/records/00_nucleo/materialization/math-bare-aprovacao-2026-10-06.json`, manifest `149d6535b442a9275aa6612647ad79eac460351808ea1858175d09d1cf07e1f6`. This supersedes the stale proposal-only gate only for approved measured scope.

The human approved manifest`d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d` for historical T1–T3; receipt: `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`. Bilateral Parent evidence and Solid controls remain in the approved contract; structural inspection does not replace them. `lab/results/construction/diagnostics/paint-root-2026-10-14/before/results.json.gz` preserves sources, dirty state, HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC, diffstat and binary hashes; it covers containers, Place and Rotate with Solid and Gradient Parent. The before-source/syntax-nodes inventory records this consumer's Group constructions/destructurings before editing: [440, 450, 484, 935]. `layout_types.rs:531–539` does not distinguish roots from technical groups; `helpers.rs:253–269` rebuilds Group and must preserve the field. Box groups background/body; Block leaves body flat except for clipping. Preserving coordinates is a language requirement; envelope form is mechanics. Approval does not close previously measured general Rotate/Box geometry divergences.

FrameItem F005 at equation.rs:814 (formula_group), F006 at:841 (text_x).

AST spans, patterns/guards/bodies and complements were checked before code. `lab/results/construction/diagnostics/tekt-frame-items-2026-10-16/before.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC, sources/L0/configuration, hashes, status and git diff HEAD --stat. classification.json records 70 cases/complements across 26 owners using pinned CI-parser tree. Relevant L0 clauses were read with source; this proposes neither new architecture nor inferred upstream intent. Rust patterns/exhaustiveness are mechanics; product semantics/morphology/geometry/effects/diagnostics remain unchanged.

## Ownership and contract

This prompt owns only the named consumer. State storage and general coordination remain in `00_nucleo/prompts/core/compiler/layout/mod.md`; the contract below defines this unit's operations, not ownership of that hub.

Own block/inline Equation dispatch, the current math fallback, math-to-FrameItem composition, Formula carrier, equation number placement and deferred equation fixups. Mathematical node layout and callback occurrence matching belong to their existing math owners, not to this prompt.

Install math=true, the font and weight given by the section “Equation font” (2026-12-17) (New Computer Modern Math and 450 by default) and Display/Text math-size according to blockness, inheriting the existing outer style fields. Keep the current lexical chain and supplied stable equation Location, effective region height and attempt-wide callback pass when constructing MathLayouter. A directly constructed Layouter retains its callback-free fallback pass. Do not load fonts (asking `FontMetrics::math_family` is not loading), call Func, allocate a second equation Location or reconstruct math callback indexes here.

Lay out and measure the math body once. Use that same raw extent and returned items for composition. Block numbering may extend ascent to the active top edge; preserve collapse state across mathematical measurement. Inline equations stay on the text baseline, not displaced by the math axis. Resolve their paragraph contribution once as the current bound/text-edge ascent/descent versus raw extent minus 0.7 times effective paragraph leading, with nonnegative descent, then submit it to Cursor's canonical inline-extents aggregator. Do not rescan glyphs or lay out again to estimate line bounds.

Block equations close pending text, center within the available finite width (including a negative offset for an overwide equation), and preserve the current region-top suppression of above spacing and the ordinary block boundary/collapse protocol elsewhere. Default above/below is resolved from `00_nucleo/prompts/core/compiler/layout/vanilla_defaults.md`; track equation descent for subsequent blocks. Auto width defers centering/number placement to this owner's pending fixups rather than using infinite coordinates.

Translate supported math FrameItems into the actual equation baseline/origin, then wrap them in an identity Group whose inner width/height are the logical measured extent, inside a Formula Semantic envelope with Inline/Block placement and the supplied String alt or no alt. Keep prescripts/negative child coordinates and trailing logical extent: cursor advance is based on the full extent, not a sum of Rust glyph advances or a first-child bound. The envelope does not create layout twice or change visual order.

For an enabled block number, consume pre-realized equation-numbering Content from the introspector, with the current causal pattern/counter fallback and empty fallback; this is not layout-time function execution. Preserve the current plain-text width projection and marginal Text emission for numbering; rich function-produced numbering is not newly guaranteed by this cleanup. Resolve number-align's physical start/end with direction and top/bottom/horizon against the actual measured multi-line equation baselines/extent. Keep finite alignment and the existing number/gutter reservation interface with `00_nucleo/prompts/core/compiler/layout/page_geometry.md`. Deferred fixups apply after final page width is known, preserving indexes/reference frame and clearing their buffers once.

Bare supported Math variants use this math bridge without inventing a new native dispatcher or interpretation for Lr/Mid/Primes/Stretch/Underover. MathAlignPoint outside that structured context remains the explicit central no-op. Direct private HTML markers do not make a pending material line. Unmeasured layout/callback/rich-numbering combinations remain limitations, not success inferred from a non-empty frame.

Transport TextSeparator position, consumed advance, style and origin without new paint/baseline/advance; preserve child order. In foreign equation content, translate carrier without adding advance to cursor.

Treat TextReplacement as a transparent visual envelope in this owner's traversals; descend into children preserving text, order, coordinates and existing calculations, without a new algorithm or advance. The pinned text-replacement nucleus shares invariants only; this prompt owns only its declared consumer.

Ratified carrier migration uses None for uncertified constructors and `..` in read patterns, preserving language observables. Transformations obey the pinned origin nucleus without broadening phase/API.

Migrate only this owner's shaped-face references: legacy constructors use None, transformations preserve font, and shaped comparison/join discriminates face/axes. The shaper owner's emission provides effective-font clone also on cache hit, without changing semantics/style to induce selection. Collectors/subset/CMap/PDF bind the same original face with style coordinates; PNG/SVG prepare local bindings and instantiate once per face/request before render, keeping original resource index distinct from instantiated bytes. None retains legacy resolution; existing public API/FontKey remain. No artificial fonts, unsafe, globals or new phase. Private functions may receive explicit font/bindings.

Shared shaped-face-identity invariants govern these cross-owner boundaries: associate original face bytes plus axis request rather than name/slot. Export-local tables preserve supplied resource order and append missing faces; multifont distributes items once by binding before per-font collection, never sharing global GIDs/CMap across faces. This owner remains 1:1 and materializes only its own references; the shared nucleus owns common claims.

Consume automatic Equation through the exact explicit Equation bridge/MathLayouter, same font/math-size/Formula/style/Location/region/callbacks/counters. Layout creates no wrapper or Location. Realization owns normalization; for normalized insertions only, this supersedes productive bare-math textual fallback. Private legacy-caller fallback proves no parity and must not silence productive preparation failure. Preserve bridge signature/formula/fonts/numbering/geometry rather than compensating normalization. The approved gate supersedes prior phase restrictions only at named insertion boundaries, never universal parity/D07/math-label/other debt.

Migrate Group constructions/patterns to approved paint_root. New technical groups and legacy fixtures use false; reconstructions transport the received value rather than inferring root status from dimensions, clipping or transformation. Preserve other fields and drawing/resource behavior. Exporter pattern use of this metadata is a separate integration boundary, not certified here. Capture/reinsert paint_root unchanged in Group reconstruction, including projection/marker removal/rebase; never reset true to false.

F005 formula_group and F006 text_x replace only wildcard with nominal FrameItem TextSeparator/Text/TextShaped/Line/Glyph/Image/Shape groups. Preserve complete existing fallback body, prior arms, guards, transforms/calls/returns/order and cases failing preceding guarded/restricted fields. F005's SemanticKind::Formula restriction and F006 guard do not cover the whole variant; retain failed cases in fallback.

Preserve callbacks/effects/metadata/clipping/fonts/positions/paint/width under their current owners. This work does not expand traversals, turn wrappers into leaves or substitute text/ActualText for geometry. Test helpers preserve fixtures/expected outputs/tolerances/counts/Unknown failure; cleanup cannot accept missing observation. Nominal alternatives retain the prior shared body and visible informative V19 notes; one arm's execution does not prove every alternative.

## Acceptance and limits

Preserve the unit's current rendered content, morphology, causal positions/pages, styles and diagnostics, including the explicitly documented limits. Follow the existing static descendant interface without altering public signatures, defaults, compatibility or pipeline phase. This documentation does not authorize implementation of unresolved proposals.

Preserve observable text/geometry, adjacency controls and pinned invariants. TextReplacement acceptance covers text/boxes, causal tests, recursive transport and literal-hyphen controls, never PDF bytes or new selection. Shaped-face controls require RED→GREEN/bilateral miss/hit/VF without promised gain. Automatic insertion requires RED→GREEN and bilateral approved-scope revalidation plus D05/query regressions, no broader public/phase changes without another concrete gate. Existing math/callback/rich-number limitations remain.

L0 comes first, with RED→GREEN and restricted resealing. Preserve geometry/text in source→PDF/SVG controls and revalidate suite/build/doc/check/fmt/lineage. This metadata migration neither replaces Shape.fill/stroke with FramePaint nor implements PDF/SVG/raster patterns. Prepared paint transport, native exporter integration and verification (historical T1c/T2/T3) remain explicitly open and already authorized. Build success does not establish tiling parity or production readiness.

Internal continuous-flow ADR-0127 maintenance introduces no enum/field, trait method/public signature, default, dependency, compatibility or phase. Do not materialize historical pending proposals. L0 precedes restricted bilateral resealing. Add no suppression, threshold change or match→if-let rewrite to hide V16.

Before code, run new FrameVisitor control and workspace suite with unchanged expected outputs, and establish structural RED for 70 family warnings through AST reading. Afterwards require zero covered-family V16 and no new warning, retaining external V16 as pending. For productive core matches reached by cargo check -p typst-core, use a disposable copy with a sentinel FrameItem variant to measure absent E0004 barriers before/present after. The probe covers only compiled sites, not cfg(test) helpers or L3 blocked by dependency. Across the whole package replay patterns/guards/bodies, verify unchanged enum/signatures, real build/tests and no stub bodies.

Revalidate full workspace suite, cargo build, Clippy workspace/all-targets -D warnings and -D unfulfilled_lint_expectations, fmt, Rustdoc -D warnings with four HTML indexes, strict/reverse V1/V5/V15/V26 lineage, SARIF and diff --check. Freeze sources/L0/configuration during commands. Heavy commands run sequentially with MemoryMax 12GiB/MemorySwapMax 0/CARGO_BUILD_JOBS1. Structural cleanup does not establish new global parity, memory gain or measured AI benefit.


## Planned direct Equation source bridge

### Measurement before correction

`lab/results/set-page-header-implementation-2026-10-21/route-probes11/receipt.json`
records the source-bound diagnostic11 product and the pinned vanilla
`bd5ebec285505889e8ff1d4f68804ab147a699f3`. Actual public syntax
`math.equation(metadata("equation-child"))` and
`math.equation(figure([EQUATION CHILD], caption: none))` both succeed in the
oracle and fail source-plan verification in the product. Ordinary `$a + b$`
succeeds with equal typed observations in both. Exact before source/L0 bytes,
hashes, UTC and working-tree provenance are archived in
`agents/layout/equation-bridge-before.json.gz` under that implementation root.

The source plan already declares EquationBody and recursively plans the direct
body according to the existing semantic partition. The equation painter calls
MathLayouter without that cursor; its external bridge creates an isolated
unplanned Layouter. Therefore required direct-body facts cannot be admitted by
actual painting. This is a missing internal handoff within the human-approved
physical-page phase, not authorization to open terminal MathSequence subtrees.

### Exclusive correction

For an installed source plan, inspect exactly the declared EquationBody subtree
for required operations. Without such operations retain the existing math path.
Otherwise paint the transformed direct body once through the parent Layouter's
existing planned subframe before constructing the borrowing MathLayouter. This
preserves the actual tracked introspector, image sizer, callback transcripts,
queues, diagnostics, source pass and append-only position capture namespace in
one existing transaction. Save and restore lexical chain/style and margin-collapse
state. Project the same math TextStyle onto the actual lexical chain; apply the
math-default transformation once. Compose that actual frame through the existing
math width/anchor/extent algorithm without a second painter. Final outer marker
projection supplies physical positions. Preserve public signatures, Formula,
stable Equation Location and callback budget; no synthetic semantic admission.

### Acceptance

Require actual metadata and Figure direct-body source admissions exactly once,
complete trace, actual second-page positions and a once-only visible Figure body.
Retain terminal MathSequence behavior with no newly admitted opaque descendants
and unchanged rendered text. Replay the two actual public-syntax RED programs,
callback/geometry controls, full lineage and strict validation. This finite repair
does not establish general embedded math/callback/footnote parity.

The direct nonlocatable zero-paint CounterUpdate control compares the actual
Formula frame extent with the unchanged unplanned equation painter, while
requiring its actual source admission. Authenticated packet markers must remain
available for final projection without becoming visible ink or math-axis ascent.
This control does not reinterpret inherited Metadata Location-marker geometry as
a newly measured regression or promise general hidden-math parity.

The planned external path transports its returned Image and Link FrameItems and
translates Semantic children into the same equation origin as other items. The
legacy unplanned Image/Link branches remain unchanged. This preserves the actual
painter output and authenticated position markers rather than substituting text
or retaining external local coordinates as final physical positions.


## Opaque physical trace storage

The source-bound Clippy RED in
`lab/results/set-page-deferred-corrections-2026-10-21/candidate-2/validation-remainder/clippy.log:83–113`
identifies oversized private pass variants and the public result's opaque trace
storage. Exact before texts, SHA-256, UTC and working-tree state are in
`lab/results/set-page-report-blockers-2026-10-21/agents/layout/trace-callers-before.json.gz`
and `agents/layout/before.json.gz` under that evidence root.

The trace owner retains every existing source, admission, request, sealed geometry
and completeness value behind one compiler-private owning payload Box. Access
those same fields through `trace.data`; preserve exact mutation/read order,
cloning, authority, geometry, verification and acceptance. This is private storage
indirection only: the public opaque PageRunningTrace and all public fields and
function signatures stay unchanged. No new semantic fact, source traversal, phase,
callback, diagnostic suppression or relaxed gate is authorized.

## Measured display-equation continuation — 2026-10-23

### Evidence before decision

`lab/results/math-continuation-2026-10-23/{baseline.json,baseline-source.json.gz,before/receipt.json}`
retain UTC, uncommitted HEAD, exact dirty stat, sources/configuration, commands,
inputs and binaries. Pre-D product is frozen C, SHA-256
`c63a1efdab3870f883c7a8511afccabc4fcb92a1e354151dabf7253571af4fe6`.
Oracle remains commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, executable SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
The original 35 expressions distribute 6/7/6/6/6/4 versus 6/6/6/6/6/5.
The first formula on page two is 6.72358pt too high by the PDF observer.
Thirteen expressions retain the transition. On a 100pt page, four simple
fractions distribute 3+1 versus 2+2, with the resumed formula too high.

`equation.rs:197–223` submits normalized inline extent only for !block;
block placement uses raw extent, but the Formula's Group is intentionally
opaque to `line_commit.rs:105–138`. Its ordinary root admission at 580–615
therefore sees only an exterior strut, missing the full descent and installing
that strut on migration. `equation.rs:591–608` also discards block-collapse
bookkeeping when flush changes the page and retains the old captured baseline
for later numbering. Pinned `math/mod.rs:115–190` measures display frames and
`flow/distribute.rs:369–399` admits the complete block height. Language geometry,
line/page membership and spacing govern acceptance, not upstream machinery.
A changed fitting first page, inline slack, duplicate body/callback, misplaced
number, lost source position, broken rollback or no-progress overflow refutes
this correction.

### Exclusive internal correction

For block equations only, pass the already measured raw ascent/descent to the
existing canonical line-extent aggregator after the block baseline is installed;
record that actually installed ascent, including zero. Preserve the inline
0.7-leading normalization exactly. Do not inspect Formula children to recover
metrics or add a second page-admission algorithm, new state, glyph measurement,
body evaluation or public interface. Ordinary/reserved-region and rollback
policies remain with their owning line/region protocols.

After closing a block equation, use its settled baseline in the actual region
for block-below/descent state and equation-number placement even when closure
moved it. Preserve explicit top suppression, first-page geometry, centering,
auto-width fixups, source-owned occurrences, once-only callbacks and numbering.
Do not compensate with page-specific offsets, alter the oracle or discard pages.

Require genuine geometry/continuation and following-text-spacing RED→GREEN;
bilateral original/reduced/small-page equations, inline/block, fractions/roots,
leading/gaps, numbers, overflow and existing rollback/source controls. Retain
all PDF-box failures at the original threshold and independently check SVG
geometry; this does not close separate export precision or multiline-math debt.
ADR-0127 continuous flow applies: no public contract/default/phase/compatibility
change. L0 precedes code; reseal only this owner with valid ownership/Nucleus
graph, then complete the full validation gates under one job/12GiB/high8GiB/no
swap while preserving prior changes.

The same before matrix's explicit-break case preserves words/pages but starts
its second fraction at y31.505 instead of y5.996: root region transition resets
collapse state but the equation reuses the previous region's baseline. At a
truly empty root region only, with no causal flow placement or block chain,
use the geometric region top plus raw ascent. Consult existing physical-empty
witnesses (including unpainted material and deferred insertions), never infer
emptiness from lack of visible glyphs alone. Columns/subframes and deliberate
vertical flow remain under their existing protocols. Revalidate explicit/weak
breaks and VSpace/hidden-material controls; no new page-intent state is needed.

## Measured R3 geometry correction — 2026-10-23

### Measurement before decision

`lab/results/math-geometry-r3-2026-10-23/{baseline.json,baseline-source.json.gz,before/receipt.json,reductions/receipt.json}` retain the received R2 state, UTC, dirty HEAD/stat, full source map, exact inputs, binary hashes and commands. Oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree `cac836c07e4dec2a89219370428292393a3216b5`, SHA-256 `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`. Seven of 19 render probes fail 0.001 pt: five at 0.92119 pt vertical, unicode at 2.136005 pt, and selected-multichar at 0.492 pt. Isolated alpha without show has the same vertical error; adjacent ordinary text refutes a show-specific cause. Markup base and variation form both select NewCMMath rather than oracle FreeMono. Symbol arrow has omitted per-letter italic correction; sum happens to match.

Pinned `math/mod.rs:49–102` admits the normalized inline frame; `math/ir/resolve.rs:326–358` resolves each Symbol grapheme to a glyph; `inline/shaping.rs:929–936` uses ordinary fallback without inferring math from a font table. Current `equation.rs:49–52` installs the outer text strut before measurement, `math/layout/mod.rs:1354–1373` treats an entire Symbol as one glyph run, and `shaper/font_selection.rs:66–70` injects math fallback for ordinary DejaVu Sans because it has MATH. Coordinates, selected visual glyphs and source identity are observable output; storage/algorithm are mechanics. These are internal parity corrections under continuous ADR-0127, with no public contract/default/phase/compatibility change. Refutation requires bilateral PDF and SVG coordinates, adjacent-text, ordinary base/variation and grapheme controls; a passing glyph count alone is insufficient.

### Exclusive obligation
For inline equations admit the already measured normalized ascent through existing ensure_line_baseline, before placement, instead of first installing the outer text top. Keep the existing canonical maximum for mixed text, 0.7-leading slack, bounds edges, block continuation, actual callback/source bridge and Formula envelope. Do not add a coordinate compensation, reread glyph geometry, new state or phase. Test initial math-only baseline and mixed before/after text using distinct injected font edges, then replay all prior continuation controls.

Require actual RED→GREEN, scoped resealing with valid V15/V26, full workspace validation, unchanged 0.001 pt bounds and preservation of received changes.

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

Honor existing automatic-width intent for block equations. For unnumbered formulas publish the same measured raw logical width at the local line origin, compose there and enqueue one generic center fixup for its exact Formula envelope before line drain. Preserve finite wrapping; defer visual slack until the owning frame knows its width. The equation's own flush must not independently apply paragraph RTL/explicit alignment to an already owned deferred block position; save/restore that lexical setting around this flush. Numbered block formulas retain finite available-region logical allocation and their current number/callback protocol. Finite immediate centering uses actual line origin and regional available width, not global page margins; root origin remains equivalent. Existing infinite-root page fixups, inline math, raw extent, height and numbering semantics otherwise remain. Do not change font selection, mathematical layout, callback occurrence matching, counters or source identity.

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

## Regional origin and exterior RTL refuters

Measurement before refinement: `lab/results/construction/diagnostics/math-stack-width-fix-2026-10-27/attempt1/`
retains the complete frozen first candidate, release SHA66edef6720050e9e955a3912ff29c1b00473617337a4287b95fd3c35453cd1ea,
source archive, UTC/argv and all42 PDF sources. It qualifies36/42 and fixes natural
advance, but Auto/fixed inset Block math is still3pt too high: same preexisting
Y as before3, discarding active inset. `equation.rs:215-232` resets an empty
subframe baseline to raw ascent even when block_place_region supplies inner Y3;
`block.rs:289-309` already owns that actual local region. The first finite
text-dir RTL row instead needs the whole43.292pt Stack placed at351.708pt:
vanilla math/image x351.708/365 versus candidate5/18.292. This is exterior frame
alignment, distinct from formula centering. No intended upstream policy follows
from those observations; these are finite layout/source parity corrections.

Classification remains ADR-0127 continuous. Preserve prior positive geometry,
public contracts, phases and JPEG recipe. Add functional RED for active Block
inset origin and exterior RTL/nested-frame composition before changing code.

Exclusive refinement: the existing empty-subframe block baseline uses the active
block_place_region's Y plus raw equation ascent; if no such Block region exists,
retain the existing zero-origin policy. Do not add a font baseline or inset twice,
change ordinary vertical gaps, or create another region/source pass. The existing
Block owner continues to resolve its allocation and inset transport.


## Geometric continuation after closed block mathematics (2026-10-27)

### Measurement before classification

`lab/results/construction/diagnostics/block-math-vertical-advance-fix-2026-10-27/`
contains before.json, exact dirty file list/diff HEAD --stat, before-source.json.gz,
UTC and frozen2168 inputs, source-bound received release5c6e11a8f386a4d6e6d087188f72721fe9e729d74b07661f7861b7c920907226,
and oracle64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17,
SHA22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34.
The36 bilateral PDF/SVG probes and36 public-position queries complete before this
specification. Strict SVG currently qualifies21/36. Stack/Auto/fixedBox lines after
display math differ by1.188pt at11pt; size8 differs0.864pt, size20 differs2.160pt.
Par leading0/20 yields5.962/14.038pt absolute differences. The public second-equation
position repeats those errors while its painted formula is repositioned correctly.
Root shape placement already uses the block-chain physical end and qualifies.
Three root-inset3pt controls and the inline-equation/line control are explicit
preexisting refuters, not evidence for a blanket container/inline rewrite.

At equation.rs:623-651 the own flush closes the formula through line_commit.rs:975-996,
which prepares next text top + text descent + par leading. The equation restores
raw descent/below fields and physical terminal bottom but leaves that text cursor.
shape.rs:259-268 takes cursor_y directly inside a subframe; realized.rs:311-316
records the same cursor as the next object's public origin. cursor.rs:107-174 already
admits subsequent prose from raw block end + collapsed gap + its own text ascent.
Pinned math/mod.rs:104-209 and flow/collect.rs:253-285 compose a measured block frame
with block above/below; this source observation does not infer upstream intent.

### Classification and scope

Positions, geometry and finite-page continuation are observable language behavior
(ADR-0107/0108). A transient cursor is mechanics, not an API requirement. This is
an internal parity/formula correction under ADR-0127 continuous flow; no public
signature/entity/trait, default mode, phase or compatibility change. It supersedes
the earlier scope-out of ordinary post-math gaps only for this measured causal
continuation. Keep inline admission and unrelated root-inset refuters explicit.

### Exclusive responsibility

After the display equation's own flush has settled/migrated its baseline, publish
the pending next geometric origin as that settled baseline plus raw equation
descent plus the existing pending block below gap. Keep last_flush_advance coherent
with this prepared origin rather than the discarded text-line advance. Preserve
the raw terminal physical bottom separately: pending spacing is not painted height
and must not enlarge a terminal Auto page or force a blank next page. Let the next
prose/inline object use its existing admission for its own ascent; never add text
edges or par leading to this geometric origin. Do not hardcode1.188pt, mutate the
math extent/font or shift already-painted formula glyphs/numbers. Preserve equation
numbering, horizontal natural-width/deferred centering, inset policy, context/source
identity, callback occurrence, spacing collapse and page/column admission owners.

### Acceptance

Functional module RED before implementation for line after block math across font
sizes/leading, independence from body text edges, empty paragraph preservation,
and numbered continuation; retain positive prose and terminal Auto-page controls.
GREEN then complete12 technical gates, build, full lint zero warnings/errors,
V15/V26 before scoped resealing, frozen source/L0/config throughout. Repeat all36
source PDF/SVG/queries and the previous42 width corpus/eight public-position probes:
close the two relative-line Y refuters and the second public equation origin at
unchanged0.001pt, preserving prior positives and explicitly classifying unrelated
refuters from actual before/after observations. Independently render/inspect.
Repeat prior Stack77SVG/32PDF/math6, effects/Here/footer, images/h/boundaries,
A-H/R1-R13 replay, language matrices, R6 size/RSS/repeatability/math-time and full
JPEG17922/936-paired/CI/Luma/nine-RSS/direct-received bounds. Keep JPEG validator,
Cargo recipe and every unrelated received input unchanged. One job,12GiB,zero swap;
no competing builds during timings. Preserve historical receipts; no commit/push.


## Active root Block origin exposed by geometric continuation

Measurement precedes this refinement: preflight-build/receipt.json and its complete
source archive bind the first corrected candidate to36 PDF/SVG/position sources
and5 edge sources in this task's raw diagnostics directory. SVG improves21/36 to32/36;
all11 targeted post-display line variants and ordinary second-equation origins close.
Three root Block(inset:3pt) controls retain a3pt painted omission. Their second
public equation origin goes from1.812pt error to3pt because the old1.188pt text
advance accidentally compensated part of the missing inset. The fresh-root arm
at equation.rs:234-245 still uses global page.margin.top even though Block has
already installed block_place_region.y (block.rs:289-309); the earlier subframe arm
already honors that region. This is an actual active-origin omission, not a reason
to reintroduce text advance. Root heights29/30/40/45 preserve complete SVG/page
geometry and now close all public origins. The columns-boundary fixture is an
explicit preexisting column-assignment refuter (max202.8pt both candidates), with
its post-first-equation Y corrected but no new column/pagination policy inferred.

This extends the earlier root-inset scope-out only for that measured first-block
origin. ADR-0127 remains continuous/private layout-formula correction. Before code,
add a functional RED using a real root Block with3pt inset. The fresh-root block
baseline takes the active Block's geometric Y when present, falling back to the
existing page margin only when there is no active Block region. Do not apply the
inset twice, alter the Block's own sizing/transport, or change inline math/column
assignment. Preserve every prior positive. Final ordinary complete SVG and public
origins must qualify35/36, leaving only the identical inline control negative;
four physical-page edge cases qualify and the columns refuter remains explicit.


## Rebind the certified physical end after changing its prepared cursor

Measurement before refinement: release-attempt1/relocation.json preserves the
complete failed release, frozen source/L0, build receipt, binary and all outputs.
The36 new sources close display math (35 SVG/positions, inline refuter retained),
but the42-source width preservation gate rejects fixed-block-control: the image
after Block(width:100pt,[$ x $]) is at18.2pt rather than23.18298pt, whereas the
received5c6e11a8 release qualified. The missing height is the4.98298pt raw formula.
At place.rs:112-120, the existing private end witness binds physical end to the
current prepared cursor and is valid only while that cursor is unchanged.
line_commit.rs:995 binds it before Equation replaces the text cursor. The new
origin therefore invalidates the witness; block.rs:349-353 correctly sees no
body end and allocates zero causal height. The consumer Block is not the owner
of this producer omission and must not grow a special-case repair.

Keep this as an internal ADR-0127 correction under the same exclusive owner.
Before code add a functional RED for a root fixed-width Block ending in a display
formula followed by a geometric flow object, deriving expected gap from the
actual painted formula frame. After publishing the new cursor, rebind the raw
physical equation bottom through the existing record_flow_placement_end helper.
Do not bind the pending gap as physical height or change the witness representation,
Block's sizing logic, phase, public contracts or any unrelated consumer. Preserve
the entire failed release and rerun module GREEN, exact old width/image controls,
all new observations, JPEG performance/compatibility and the complete validation
on a freshly frozen and rebuilt final release. There are now8 new tests in this
owner, including this distinct producer-witness regression.


The frozen geometry candidate passes, but its JPEG resource RED and qualified
same-source compiler controls are recorded in this task's timing-attempt1 and
decoder-opt3-qualification receipts. The earlier unchanged-Cargo restriction is
superseded solely by the measured package recipe specified in the exclusive
`00_nucleo/prompts/wiring/main.md` owner. Keep decoder productive bytes and all
other configuration unchanged; final gates must use the actual rebuilt default
recipe, not the experimental artifact. Equation geometry/contract is unchanged.


Integral lint acceptance also covers the new cfg(test) frame collectors. The
first full twelve-gate validation and JPEG qualification passed, but the extra
unfiltered lint rejected two `_ => {}` collector arms (V16, equation.rs:1511/1661),
recorded in lint-attempt1. Keep their semantic search unchanged: recurse through
containers; explicitly enumerate non-container FrameItem variants and continue.
Do not hide a wildcard empty arm or suppress V16. Reseal after V15/V26 and rerun
module/full validation and observations on the new frozen test/source state.

The collector terminal list refers strictly to FrameItem: TextSeparator, Text,
TextShaped, Line, Glyph, Image and Shape. Url/Destination belong to LinkTarget
and are not frame alternatives; the rejected compile is retained in
collector-compile-attempt1. No test expectation or productive algorithm changes.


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

## Ratified A/B direction defaults — 2026-11-01

### Measurement and approval before code

Source anchors and runtime counterexamples are preserved in
`lab/results/construction/diagnostics/issue-8990-residuals-2026-10-31/`
before receipts, pinned-documentation.json and gate-default-direction-proposal.md.
Current source/owner bytes, exact concurrent diffstat and UTC are fixed in
`lab/results/construction/diagnostics/issue-8990-ab-2026-11-01/before-state.json`.
The same causal paths still read only explicit text.dir or discard Auto; the
operator delegate does not establish a local mathematical base. Those are
language defaults/semantic bidi inputs; font IDs/IR/byte equality are mechanics.
The human explicitly approved A and B on 2026-11-01, preserved in approval.json,
for proposal SHA-256 a2a9737c7960cb400b2899ac60c3b02e04f0823f6a9cc388ceee385663f214ca.
ADR-0127 default gate is satisfied for this bounded package only.

### Exclusive responsibility

Use the paragraph-owned lexical resolver for equation-number Start/End placement only. Do not derive mathematical content direction from surrounding prosa; operator direction belongs to math/layout/op. Keep numbering realization, scripts, extents, callbacks and phase.

### Acceptance and limits

Require tests first and functional RED before implementation, then GREEN;
measure he/ar/en/absent language, explicit LTR/RTL, Auto reset, inherited
language and scope restoration, geometry/paint and existing RTL #8990 controls.
Keep the six prior physical RTL-Hebrew punctuation negatives separate; this
package does not ratify a new fallback-font policy or general RTL mathematics.
Revalidate core/math/shaper tests, RAM-only build, lint and paired lineage,
with exact source/UTC/diffstat provenance and restricted resealing after a
valid V15/V26 graph. Preserve all concurrent changes and every other owner
responsibility; no commit/push, new public API, Nucleus or phase is authorized.

## Approved text gradient package

On 2026-11-24 the owner approved (“Aprovo o pacote”) the scope in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`. Math inherits the effective text Paint, including a fill declared by set. The measured RED showed solid red math painted black under set text while upstream painted it red.
Verify a gradient case that asserts paint and a solid control.

## Equation font (2026-12-17)

**Measurement.** Base `44138eb435` (clean tree), Crystalline release binary SHA-256 `a8204c0272cd8d2a876452533357e2096fd874021ef7f5280d7450e1335fd94b`, pinned vanilla `e36333ee…bb3b`; fonts embedded in each binary plus the system fonts of the measuring machine.

| Source | Vanilla | Crystalline before |
|---|---|---|
| `#show math.equation: set text(font: "DejaVu Math TeX Gyre")` | DejaVu Math | New Computer Modern Math |
| `#show math.equation: it => { set text(font: "DejaVu Math TeX Gyre"); it }` | DejaVu Math | New Computer Modern Math |
| `#text(font: "DejaVu Math TeX Gyre")[$a$]`; `#set text(font: "Cambria Math", fallback: false)` before `$ a $` | New Computer Modern Math, no error | same |
| show-set `font: "Cambria Math", fallback: false` with `$ a $`, `$ $` or an inline equation | error `no font could be found` at the equation | accepted |
| show-set `font: "Cambria Math", fallback: true`, or `("Nope", "New Computer Modern Math")` | New Computer Modern Math | same |
| show-set `font: ("Nope", "Libertinus Serif")` | warning `font family is not designed for math: Libertinus Serif`, hint `rendering may be poor`, at the equation | no warning, New Computer Modern Math |
| show-set `font: "Nope"` (fallback on) | New Computer Modern Math, no math warning | same |
| show-set `font: "DejaVu Sans", fallback: false` with `$a ∑ 𝔸$` | only DejaVu Sans | New Computer Modern Math |
| `$a #text(font: "DejaVu Sans")[b] c$` under a math show-set | DejaVu Sans for `b` | DejaVu Sans for `b` |

Upstream suite: `math/text.typ` sections `math-font-error` and `math-font-fallback-class` are accepted by Crystalline and fail in vanilla.

**Vanilla source.** `crates/typst-library/src/math/equation.rs:204-217` (the element's own show-set: font New Computer Modern Math, weight 450); `crates/typst-library/src/math/mod.rs:260-279` (math families: the font list, then New Computer Modern Math, Libertinus Serif and the emoji families when `fallback` is true); `crates/typst-layout/src/math/mod.rs:49-62,116-117,618-651` (base font is the first family found for the variant, else `no font could be found` at the equation; a base font without MATH table warns).

**What must hold.**
- The font and weight of an equation are New Computer Modern Math and 450, unless a show-set rule of that equation or a set rule in the output of its show rule declares them. A `set text` outside the equation, in the document or in `text(..)[$..$]`, does not reach them. Realization marks the boundary of the equation's show rules with the custom key `equation.font-scope` set to `true`, outside their output; the layout reads font and weight declared between the equation and that marker, and marks its own body with `false`, so a nested equation never reads the outer one's declarations.
- The families are the font list, then, if `text.fallback` in effect at the equation is true, New Computer Modern Math, Libertinus Serif, Twitter Color Emoji, Noto Color Emoji, Apple Color Emoji and Segoe UI Emoji. The base font is the first family available for the equation's variant, asked through `FontMetrics::math_family`.
- With no family available, layout reports `no font could be found` (key `NoFontFound`) at the equation's span. A base font without MATH table gives the warning `font family is not designed for math: <family>` (the family name of the font, as the font book gives it) (key `FontNotDesignedForMath`) with the hint `rendering may be poor` (key `RenderingMayBePoor`) at the equation's span. Each is reported once per equation.
- The math style receives the available families of the font list, in order and without the missing ones; when none of them is available, it receives the available fallback families instead, and New Computer Modern Math alone when there is none (after the error). The math fallback chain of shaping follows them unless `fallback` is false. With `fallback: false` it also sets `TextStyle::no_fallback`, and shaping and metrics then use only those families: a character none of them covers is not drawn from another font.
- Text inside the equation with its own `text(font:)` keeps that font, as before.

**Limits.**
- A font change inside an equation (vanilla `crates/typst-layout/src/math/mod.rs:440-456`) is not checked for a missing font.
- MATH constants come from the first candidate that has a MATH table; vanilla takes them from the base font.
- The Crystalline-only warning `TextFallbackSvgOnly` still follows every `set text(fallback:)`.
- `fallback: false` keeps its earlier, unsupported, meaning outside equations.
- Vanilla stops at the first equation without a font; Crystalline reports each such equation once.
- Crystalline embeds `typst-assets` `c0ae970`, whose New Computer Modern Math Regular maps `cal` letters with U+FE00 to chancery forms; the pinned vanilla embeds `94dcb99`, whose Regular face has no such sequence. With `weight: 400` the faces now match vanilla, so the upstream section `issue-8520-script-stylistic-set` differs by the font data alone.

**After (2026-12-17).** Measured on an uncommitted working tree over `44138eb435` (the owners and L0s of this section, `02_shell/locales/{en,pt-BR}.json` and the tests), release binary SHA-256 `9cafbde2d2916abf90329d4b14a0253c2251f9b0b4897a76d7c3f9ca6bbdd925`, pinned vanilla `e36333ee…bb3b`. Of 25 probes (diagnostics, hints and PDF fonts, Libertinus Serif left out because Crystalline already embedded it in every document), 23 match vanilla; the two left (`set text(fallback: false)` on plain text, and `text(font:)` around an equation inside math) diverged in the same way before. Pixel differences to vanilla at 72 ppi: DejaVu Math show-set 69 (244 before), show rule with a set rule 0 (31 before). Upstream suite: `tekt-accepts` 13 → 11 (`math-font-error`, `math-font-fallback-class` now fail as vanilla does, with the same message); `issue-8520-script-stylistic-set` goes from match to visual for the font-data reason above; three math sections change only their pixel count (`math-op-set-font` 34→33, `math-style-script` 92→47, `math-text-single-grapheme-cluster` 68→38).

Approved on 2026-12-17 (“C2 completo”): vanilla-parity correction of the equation font, its fallback and its diagnostics; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Line breaks in inline and nested math (2026-12-18)

**What must hold.** The equation layout passes to the math layouter whether the paragraph direction is right-to-left, so that rows without `&` of an inline equation start on the right. Transport for the line-break package; behaviour and measurement in `00_nucleo/prompts/core/compiler/math/layout/grid_composition.md` (section “Line breaks in inline and nested math”, 2026-12-18).

Provenance: base commit `1d70d7d84c` (clean tree); crystalline release product binary SHA-256 `8fab574e2eaf9e838cb02475debeb5a4a1f85301954bb699d4db373e540b623a`, built from the working tree later committed as `1d70d7d84c` with identical code (only the L0 text and the lineage hash header differ); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); rendered on 2026-12-18 between 19:55 and 20:20 (UTC−3) at 10pt on a 120pt-wide page.

Approved on 2026-12-18 (“Seguir para o pacote B”): vanilla-parity correction of the line breaks of equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Inline items that do not fit start the next line (2026-12-22)

**Measurement.** Base commit `c649f14e9afebbafeccb1974069c431b29a644e2` (clean tree); crystalline release binary SHA-256 prefix `1d7de33f942b4a29`, built from the working tree later committed as `c649f14e9a` with identical code; pinned vanilla SHA-256 prefix `e36333ee02be2066`; upstream tests on a 120pt-wide page, 2026-12-22 22:40 (UTC−3). In `math-linebreaking-in-box`, `#box(line(length: 80pt))#box($a+b$)` puts the second box on a new line in vanilla (page height 67 px) and leaves it overflowing the first line in crystalline (54 px). The inline equations of `math-linebreaking-lr`, `math-linebreaking-after-binop-and-rel` and `math-linebreaking-trailing-linebreak` also overflow their line in crystalline.

**Source.** Vanilla gives every inline item an object replacement character in the paragraph text (`lab/typst-original/crates/typst-layout/src/inline/collect.rs:22,92`), and that character offers a break opportunity before and after it (`lab/typst-original/crates/typst-layout/src/inline/linebreak.rs:754-775`), so an inline equation or box that does not fit after earlier content starts the next line. At base the incremental equation layout places an inline equation at the cursor without checking the line width.

**Classification.** Language (line breaking around inline items), vanilla-parity correction; no protected contract, default or pipeline phase changes (ADR-0107, ADR-0127 continuous flow).

**What must hold.** Before placing an inline equation, if its measured width does not fit between the cursor and the line's right edge and the line already holds content past its start, the current line is closed as a continued line, by the same rule a word uses (`break_selection::should_wrap`), and the equation starts the next line. An equation alone on its line is placed even when it overflows. Breaks inside the equation are outside this section.

**After.** Uncommitted working tree on `c649f14e9a`, files `00_nucleo/prompts/core/compiler/layout/{equation,boxed,tests}.md` and `01_core/src/compiler/layout/{equation,boxed,tests}.rs`; release binary SHA-256 prefix `dcf2f04243fc331b`, against the base binary `1d7de33f942b4a29` built from the code of `c649f14e9a`; full upstream suite, 2026-12-22 23:04 (UTC−3), for this section and the section of the same date in `boxed.md`. `math-at-line-start`, `math-linebreaking-in-box`, `issue-4278-par-trim-before-equation`, `show-text-regex-character-class` and `color-spaces` now match vanilla, and no test changes class for the worse. Two tests that already differed now wrap their inline boxes and differ in more pixels. In `transform-skew-both-axes` (807 to 1190 px) the measured width of a reflowed skewed box leaves out the skew, so two boxes share a line where vanilla puts one. In `columns-rtl` (2336 to 2397 px) one inline box moves to the next right-to-left line. `math-linebreaking-between-consecutive-relations` and `math-spacing-weak` change size class to a pixel count. A trailing `\` at the end of a paragraph adds an empty line at base and after this change, also after plain text; that is outside this section.

Approved on 2026-12-22 (“P completo”): vanilla-parity correction of line breaks around inline equations and boxes, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Inline equations break after binary operators and relations (2026-12-22)

**Measurement.** Base commit `1893b8e0e012f6f2b8fddd5865257577c9fb07f6` (clean tree); crystalline release binary SHA-256 prefix `dcf2f04243fc331b`, built from the working tree later committed as `1893b8e0e0` with identical code; pinned vanilla SHA-256 prefix `e36333ee02be2066`; upstream tests on a 120pt-wide page, 2026-12-22 23:12 (UTC−3). In `math-linebreaking-after-binop-and-rel` vanilla ends lines with `e^(pi i) + 1 =` and `e^(pi i) +` and puts the rest on the next line (page height 161 px); crystalline moves each whole equation to the next line or lets it overflow (160 px). `math-linebreaking-lr`, `math-linebreaking-trailing-linebreak`, `math-linebreaking-between-consecutive-relations` and `math-linebreaking-after-relation-without-space` differ in the same way.

**Source.** Vanilla lays out an inline equation that is not multiline as several paragraph items (`lab/typst-original/crates/typst-layout/src/math/mod.rs:71-75`). The run is cut after each top-level binary operator not followed by a closing delimiter and after each top-level relation not followed by a relation or a closing delimiter; the spacing after the cut becomes a paragraph space, and each piece keeps its own ascent and descent (`lab/typst-original/crates/typst-layout/src/math/run.rs:173-250`). The paragraph then breaks lines at those pieces like at any inline item.

**Classification.** Language (line breaking of inline math), vanilla-parity correction; no protected contract, default or pipeline phase changes (ADR-0107, ADR-0127 continuous flow).

**What must hold.** When an unplanned inline equation in a left-to-right paragraph has inline fragments (`00_nucleo/prompts/core/compiler/math/layout/mod.md`, same date) and does not fit in the rest of the line, it is emitted in parts. Each part is the longest run of whole fragments that fits between the cursor and the line's right edge; the space between two parts is dropped and the next part starts the next continued line. When no fragment fits and the line already holds content, the line is closed first (“Inline items that do not fit start the next line (2026-12-22)”); at the start of a line a fragment that does not fit is placed alone. Each part is its own formula group with the width, ascent and descent of its fragments.

**After.** Uncommitted working tree on `1893b8e0e0`, files `00_nucleo/prompts/core/compiler/layout/{equation,tests}.md`, `00_nucleo/prompts/core/compiler/math/layout/{mod,sequence_composition,spacing,tests}.md` and the paired `01_core/src/compiler/layout/{equation,tests}.rs` and `01_core/src/compiler/math/layout/{mod,sequence_composition,spacing,tests}.rs`; release binary SHA-256 prefix `86a727eb25b82ce0`, against the base binary `dcf2f04243fc331b` built from the code of `1893b8e0e0`; full upstream suite, 2026-12-22 23:44 (UTC−3). `math-linebreaking-after-binop-and-rel` now matches vanilla, and no test changes class for the worse. In `math-linebreaking-between-consecutive-relations` and `math-linebreaking-after-relation-without-space` the equations now break where vanilla breaks them; their pages stay taller, because a line holding only a box after a forced line break is taller than in vanilla when the next line wraps, also without math (`x\` then `#box(line(length: 95pt))aaa`: 52.74 pt against 46.16 pt, the same at `c649f14e9a`). `math-linebreaking-lr` still differs: vanilla also breaks inside parentheses (`(a +` then `b)`), which this section does not cover.

Approved on 2026-12-22 (“P completo”): vanilla-parity correction of line breaks inside inline equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Math content outside equations (2026-12-23)

**Measurement.** Product `68a9be3c27` (release binary SHA-256 prefix `9ed4a3cbc0fc0874`, built from the same code) against the pinned oracle of `lab/parity/vanilla.json`, `context measure` widths in pt, 2026-12-23: `$x y$.body` 13.805 against 11.055, `$a + b$.body` 22 against 16.5, `$x^2$.body` 11.29 against 16.20, `$sqrt(2)$.body` 14.66 against 29.06. In `math-call-pass-to-box`, `box(x y^z, ..)` draws the literal text `xy^z`.

**Vanilla source.** Outside math, realization wraps a mathy element in an equation and turns a symbol into text (`lab/typst-original/crates/typst-realize/src/lib.rs:329-345`); spaces of the content stay.

**Classification.** Morphology of the language: parity under ADR-0107.

**What must hold.** Math content met by the layout outside an equation is not flattened to its plain text: a sequence lays out its children one by one, with their spaces, and a mathy element is laid out as an inline equation (the same elements as `00_nucleo/prompts/core/compiler/realize/bare_math.md`). Other math nodes keep the plain-text rendering.

**After.** Product built from the staged index of branch `claude/math-multiline-rows` on base `68a9be3c27`, release binary SHA-256 prefix `fe6b122377d1cebe`; base binary `9ed4a3cbc0fc0874`. Upstream suite: `std-math` and `math-call-pass-to-box` now match, no matching test stops matching. `cases-content-symbol` goes from 29 to 37 px: its symbols now keep their spaces, and `lower` still does not reach math symbols, as before.

Approved on 2026-12-23 (“Seguir para o box com math solta (F)”): vanilla-parity correction of math content laid out outside equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Horizontal alignment of block equations (2026-12-24)

A block equation reads `equation.align` (`eval/rules/show.md`, same date), `Start` and `End` following the text direction, centred by default. Aligned to the same side as its number, it leaves the number's width plus 0.5em free on that side, as vanilla's `add_equation_number` does.

Limits: lines of a multiline equation without alignment points stay centred among themselves; on an automatic page width, a numbered equation aligned right is still placed as centred.

Approved on 2026-12-24 (“Só equações”): a show-set `align` reaches block equations; `set align` in general stays out of scope; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## A block equation that opens a cell (2026-12-25)

**Measurement.** Measured 2026-12-25 on `2b4f19d0ed` (clean tree) against the pinned vanilla (`e36333ee02be2066…`). The first block equation of a sub-frame starts at local
`y = 0`. In a cell the body top is the sub-frame's start minus the style's top
edge, so the equation was placed off its cell.

**Classification.** Parity correction, continuous flow (ADR-0127).

**What must hold.** Without an owning block, the first block equation of a
sub-frame starts at `sub_frame_top_y`: the cell's body top in a cell, zero
elsewhere.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

## One alignment for a block equation (2026-12-25)

**Measurement.** Measured 2026-12-25 on `5267fafd71` (clean tree) against the
pinned vanilla (`e36333ee02be2066…`), on a 160pt page with 10pt text. A block equation is placed at its own
side and its line is then aligned again by an enclosing `align`, which adds a
second offset. Vanilla: a block equation carries its own `align(center)`
(`typst-library/src/math/equation.rs:203-207`).

**Classification.** Language: where the document shows the content (ADR-0107).
Parity correction, continuous flow (ADR-0127).

**What must hold.** Closing the line of a block equation applies no alignment
of the surrounding flow to it.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

## Images of an equation (2026-12-25)

**Measurement.** Measured 2026-12-25 on `2bbd19651b` (clean tree) against the
pinned vanilla (`e36333ee02be2066…`), on a 160pt page with 10pt text. The equation drops the image items of
its formula unless they come from the planned route.

**Classification.** Language: what the document shows (ADR-0107). Parity
correction, continuous flow (ADR-0127).

**What must hold.** The equation hands its sizer and region width to the math
layouter, and places every image item of the formula.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

## Descent of a numbered equation (2026-12-25)

**What must hold.** A numbered block equation keeps a descent of at least zero,
so that the number still fits under signs that float above the baseline.
Measurement and classification: see “Signs above the baseline (2026-12-25)” in
`00_nucleo/prompts/core/compiler/math/layout/mod.md`.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

## Room for the number of a multiline equation (2026-12-26)

**Measurement.** Measured 2026-12-26 on `f73c14da38` (clean tree) against the
pinned vanilla (`e36333ee02be2066…`), 10pt text. Numbering makes a multiline
equation taller here: `$ a \ b $` 2.5pt and `$ - \ - $` 8.5pt, with the text
starting lower. The floor meant for the number is applied to the whole block.

**Vanilla source.** `typst-layout/src/math/mod.rs:318-361`: the frame grows above
only for a single line or a number on the first line, below only for a single
line or a number on the last line, and a centred number on several lines adds
nothing when it is shorter than the equation.

**Classification.** Language: where the equation and the following content stand
(ADR-0107). Parity correction, continuous flow (ADR-0127).

**What must hold.** The ascent floor of a numbered block equation applies to a
single line or a number on the first line. The descent floor applies to a single
line or a number on the last line, measured from that line's baseline.

**Limits.** A centred number taller than a multiline equation still does not
enlarge it.

Prepared on 2026-12-26; reviewed and approved by the user on 2026-12-28 (“Sim, aprovo”).

## Lost formula content (2026-12-28)
Measured at `94aa75b165` (clean export) against the pinned vanilla; probes in
`recuperacao-2026-12-27/levantamento-math`. Internal parity correction under
ADR-0127 continuous flow.
The equation passes the Layouter's introspector to `MathLayouter`, so external
content in the formula resolves references against the document.

## Footnotes inside a formula (2026-12-28)

Measurement (base `870679cb9c`, clean tree; pinned vanilla): for
`A $x #footnote[note] y$ B#footnote[two]` and `$ x #footnote[three] $`, vanilla
shows the markers 1, 2, 3 and the three notes at the foot. The product printed
the body `note` inside the line, lost the note and its number, and numbered the
following footnote 1. The math layouter flattened the footnote to its text, and
no layouter took the footnote's occurrence in document order. Vanilla writes
the marker inside math on the baseline, as the product already does for
`#super` there.

Classification: language (content and numbering), vanilla-parity correction;
no pipeline phase change (ADR-0107, ADR-0127 continuous flow).

Before the math layout, each footnote of the body is laid out by the document
Layouter in document order: it takes its location, queues its note and returns
the marker, which replaces the footnote in the body. The equation keeps its own
location. A body that goes through the planned external bridge is left alone,
because the document Layouter already lays it out.

When the body is replayed from a page-running plan (page numbering, header,
footer or outline), each lifted footnote takes the location the plan lists for
the equation, in document order, and records its page position there (see
`compiler/introspect/page_running.md`). The planned cursor is set aside while
the footnote is laid out.

Limit: a footnote that a show rule wraps in something other than a location is
not lifted.

## A breakable display equation splits between its rows (2026-12-31)

**Measured.** At base `4df579828c`, `#set page(width: 150pt, height: 90pt, margin: 8pt)`, `#show math.equation: set block(breakable: true)` and eight rows `a \ … \ h`: the pinned vanilla makes two pages (`a`–`e`, `f`–`h`); the product kept one page and lost `g` and `h` below it.

**Reference.** `typst-layout/src/math/mod.rs`, `layout_equation_block`: with `BlockElem::breakable` the rows of the run are placed region by region; a row that does not fit ends the region when the region may progress; each region gets its own number, and empty regions get none.

**Class.** Vanilla-parity correction; the default stays unbreakable and no contract, mode or phase changes (continuous flow under ADR-0127).

**Decided behavior.** The equation is breakable only when `block.breakable: true` is declared inside the equation's own show scope (`show math.equation: set block(breakable: true)`), so a document `set block` does not reach it. A breakable display equation with more than one row, in paginated flow outside a sub-frame and outside an unbreakable block, is emitted in parts:

- each part takes the rows that fit from its top to the bottom of the region; the first footnote of the region must fit below the last row, and a later footnote that does not fit migrates as it does in prose;
- when no row fits and the part is not at the top of its region, the equation starts in the next region;
- a row at the top of a region is placed even when it does not fit;
- each part keeps the width and column alignment of the whole run, starts at the top of its region, and carries the equation number, aligned inside the part;
- the footnotes of a row are queued, and their positions recorded, with the part that holds the row.

An unbreakable equation is unchanged: when it is taller than the region it overflows, as in the reference.

Limit: inside a sub-frame (table or grid cell, figure, boxed content) and in a planned body that contains located content, the equation is still emitted whole. A footnote of a split equation records the position of its part, not of its marker.

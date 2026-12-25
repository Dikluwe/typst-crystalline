# L0 — word_layout
Hash do Código: b42cb570

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/bibliography-prefix-admission.toml sha256:b556a9f22e29d478ae1afac3e31427aeea3fa58f44a4aa04e46c86b90fb5779c
- 00_nucleo/prompts/_nuclei/layout/coordinates.toml sha256:3921c80230cfcc66a807429fbf8bc07ee090bae4988c351b6524023038bab84b
- 00_nucleo/prompts/_nuclei/layout/optical-overhang.toml sha256:8c4e3b767247e54f966c3a86be1b528b030dc4c8d05ea9b358533351720a3cf2
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/layout/text-tracking.toml sha256:4223de1e6a3e82254979134ff4c35c82f22c052e7231c0b058b8954271329fbe
- 00_nucleo/prompts/_nuclei/paragraph-bidi-origin.toml sha256:a4a76bdb3fa5069232468af724106217bcd1dc85231c9d2cf54b4da69e241425
- 00_nucleo/prompts/_nuclei/paragraph-break-policy.toml sha256:41e38095ab33ab1710ba11f43d6a5ca50def5a703f77a0001a066b72964c4165
- 00_nucleo/prompts/_nuclei/paragraph-composition.toml sha256:ace259e7d5754e74aba13c5ee64698b7d296f51b8905fc17dbe8b62ee1f01564
- 00_nucleo/prompts/_nuclei/paragraph-selection.toml sha256:7cea0505e4f98de6425e650b3617635e6d6baa3646b1cf8572d930c9b282b4dd
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/word_layout.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

Inspection of `01_core/src/compiler/layout/text_measure.rs:85`, `word_layout.rs:89` and `space.rs:162` found, respectively, a textual boundary, baseline admission and an initial-space integration test owned by other responsibilities. Exact state, sources and prior prompts are in `lab/results/construction/diagnostics/separacao-tracking-2026-09-29/initial.json` and `before/`. The previously measured correction is in `lab/results/construction/diagnostics/correcao-tracking-2026-09-29.md`; this separation preserves its results and limits. Positions, text and styles are language observables; function placement is mechanical. Inspection establishes neither historical intent nor new bilateral parity.

`lab/results/construction/diagnostics/correcao-tracking-escopos-2026-09-29/{before-pdf/results.json,summary.json,initial.json,before-pdf/provenance.json}` preserves 30-source/90-PDF state/commands/sources and historical pin `9f2b6e8715237cb086899a42873660fe744622e8`. Repeated/nested equal-looking scopes and Hide/Box expose missing lexical producer identity, not a requirement to copy PartialEq/chain representation. `text_tracking.rs:50`, pinned inline/collect.rs:287-295/shaping.rs:1269-1295 and hide.rs:21-24/boxed.rs:157-208 locate boundaries.

`lab/results/construction/diagnostics/correcao-tracking-rtl-2026-09-29/{before-pdf/results.json,summary.json,provenance.json,initial.json}` preserves 66 inputs/198 PDFs, full source/commands/binaries/HEAD/tree against that historical pin. Explicit Latin/Arabic RTL show signed missing interunit tracking while 0pt controls discriminate independent Hebrew/initial-Literal-space defects. `text_tracking.rs:65`, `word_layout.rs:34,72`, `space.rs:25`, `cursor.rs:150-186` and pinned shaping.rs:1269-1295 locate rejection, signed application and real-right-edge anchoring. Ligatures/mixed direction/global pagination remain unmeasured; these observations do not establish intent/general RTL parity.

`lab/results/construction/diagnostics/bidi-contexto-2026-10-05/{probe.json.gz,initial.json.gz,inventory.json}` refutes isolated 456 789 resolution and preserves source/state/binaries. Human ratification of immutable API/three optional fields is manifest 1ae7513e.

`lab/results/construction/diagnostics/tiling-nativo-2026-10-14/before.json.gz` records HEAD, working tree, diffstat/UTC and sources/owners before migration. `layout_types.rs:510–511` still transports Paint/Stroke; `shape.rs:151–191` materializes only fill in groups; `tiling.rs:85` limits/clones the grid. `prepare_cell` already returns TilingFrame once per occurrence. Probes `tiling-preparacao-2026-10-14/{before,after}-renders/results.json.gz` establish that dense-open and stroke-open still diverge in all three targets. The contract was approved in manifest `d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d`; receipt: `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`. Preparation/object counts are transport mechanics; render, contours, text, geometry and diagnostics are observable language obligations.

`lab/results/construction/diagnostics/transformacoes-2026-10-14/margin-before/results.json.gz` preserves exact state/commands/binaries/inspected bilateral images. plain-box/first-overlong with 70pt margin leave following words outside Tekt local Box; `word_layout.rs:44,81` supplies physical margin while sub_frame.rs:196–217 uses local origin 0, and break_selection.rs:25 suppresses progress until threshold. This refutes old page-margin atomization restriction, not the tests, and supports actual line origin in cursor/edge coordinates.

`lab/results/construction/diagnostics/bibliography-structure-2026-10-18/{pagination-block,block-freeze}.json.gz` preserves state/UTC/HEAD/sources/binaries/argv/boxes for candidate `c1c222ae54ab3b67487471326012a7f6c4ed86c1e6bd61b1830ec6a987c2ccea` against oracle `bd5ebec285505889e8ff1d4f68804ab147a699f3` (binary `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`). It regains two IEEE200×90pt pages but loses continuation inset; corrected 70pt fixture reveals prefix orphaned before body admission. `region_progress.rs:75–76` resets margin and `paragraph_pagination.rs:69,87–105` can legitimately group three lines for widow/orphan. Prefix must accompany actual first line, not an invalid FIRSTWORD-first-page requirement or forced greedy/disabled protection. First prefix paint remains before body paint after admission, never changed eval/show realization order. Orphan prefix/lost inset/double emission/new effect/changed strategy/Block-column-subframe regression refutes correction.

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

mixed-style-metrics-2026-10-18first-after/first-bib-after/first-regions-after/candidate1-sources preserve first candidate changing only line_commit with seven passing tests. audit-candidate1 finds matching SVG heading y in six bibliography cases and italic→roman, but forced still differs 0.156. linebreak.rs:46–58 appends ExplicitLinebreakBoundary with empty exterior-style Text: causal for bidi, not material face. Twenty regional PDF controls preserve same binaries/pin/sources as before-sources: at 39.44pt Tekt sends ITALIC to page 2 versus vanilla page 1;55.14pt forced 2 versus 1 pages;70pt wrap 3+1 versus 2+2 lines. Initial fix corrects wrapped y but not regional decisions. Invalid multipage SVG-without-template attempt stays in regions-before as a failed command, not SVG parity proof; use valid PDF and future regional script requests PDF only.

region_progress.rs:83–88 installs one-face baseline without updating assumed ascent;`:143–152` admits forecast before actual text. paragraph_pagination.rs:43–59 rejects differing edges and disables positive-cost grouping despite known selected ranges. Pinned flow/collect.rs:196–239 protects first/last actual-height frames; distribute.rs:343–364 advances group only if it fits next region. Language geometry/words/pages, not Profile shape/SVG IDs. Premature jump/recount/new callbacks/Group-based metrics/width-selection-leading changes or column/note/float/NoTypography regression refute correction.

## Exclusive ownership and current contract

Own word, chunk, prepared and private push_text with highlight, only in `01_core/src/compiler/layout/word_layout.rs`. Word/Chunk request text_baseline::admit; Word preserves ICU delegation and both measure once through text_measure::word. Resolve hyphenate lexically: explicit Bool wins, auto/absence use par.justify Bool, default false. Do not modify chain or persist policy in style.

Project cursor_x + State::boundary interval from `00_nucleo/prompts/core/compiler/layout/text_tracking.md` into pure break_selection. Keep applies interval once before paint. Wrap clears interval, calls flush_continued_line, admits baseline and emits with previously measured width. Hyphenate applies interval, emits measured prefix with causal replacement, advances prefix width, closes continuation and recurses rest. Chunk uses width selection only, no hyphenation or inserted fragment spaces. Same signed boundary may be nonzero for explicit RTL; do not mirror coordinates/manual-shift glyphs because Cursor owns real-right-edge anchoring. Preserve nominal widths/SHY/SmallCaps/style/highlight/prepared tracking refusal.

Selectors receive numeric real line origin, not page margin. The later hanging-origin refinement supplies effective paragraph initial/final bounds in should_wrap/decision, retaining first-overlong progress even with negative/extreme indent. Preserve strict cursor+width>edge AND cursor>origin, tracking, exact-fit/chunk/unbounded controls, with no new algorithm/API/phase or rederived Layouter state in selector.

push_text preserves style/baseline/offset/paint order/highlight: extent resolves current size, positive radius makes rounded rect else rect; injected metrics supply ascender/height. Existing Color-only highlight emits FramePaint::Solid, changing no text/style/tracking/position protocol. Optional substitution wraps only Text leaf in TextReplacement, never highlight. Ordinary Text/Chunk use None; Word uses selector replacement. Record real producer after push_text, including prepared; real line buffer governs line boundaries.

After Word/Chunk/prepared baseline admission and before highlight/leaf, request pending prefix emission from `00_nucleo/prompts/core/compiler/layout/bibliography.md`. Absent is no-op; context is taken before recursive emission. Do not move call into ensure_initial_baseline/paragraph_pagination, which can prepare geometry before final page admission.

prepared temporarily installs supplied effective TextStyle, calls private ensure_text_baseline with that same face, and emits premeasured width/replacement through push_text; advance and restore outer style. This later facade refines earlier ensure_initial_baseline usage only. No break selection/additional tracking or emitter fitting decision; horizontal admission follows paragraph-indent authority after baseline. Keep restoration/origin/copy/shaping and glyph/carrier widths/policies. Global preparation still rejects tracking; frontier/carrier-alignment formulas remain with their own units.

Ratified logical transport uses private Cursor, Arc input and exact spans prepared for the whole paragraph under certified lexical base before emission. Preserve visit-order offsets, not string matching. Sequence/Par create scope and nested Sequence inherits; checkpoint retains cursor/current span and subframe isolates/restores. Text supplies word/Literal-space subspans; Space consumes its segment even when weak; Linebreak consumes boundary; Word emits span only for exact untransformed text. Initial scope is incremental Simple outside generic cells/columns/subframes, without tracking/hyphenation/justification/smallcaps and Text newline/tab/language segmentation. Refused regions have None; old global preparation remains for no-context paragraphs. Certified RTL-base/RTL-character/opposite-override subset uses incremental without changing permitted breaks; explicitly selected Optimized is untouched. `00_nucleo/prompts/core/compiler/layout/bidi_origin.md` owns preparation/validation; each consumer performs only its own role. Uncertified constructors use None and read patterns `..`, preserving pinned origin transforms without broadening API/phase.

## Acceptance and limits

Preserve existing causal tests and pre-separation text/positions/styles/pages/diagnostics,1:1 ownership/valid pins/build/lint and static descendant movement, with recorded mixed-style/RTL/global-selection/cluster limits refined only by their measured scopes. Internal corrections require L0 before RED→GREEN/restricted resealing under ADR-0109/0127, without new public/default/compatibility/phase.

Require occurrence/UTF8/restoration/parbreak tests and bilateral wraps for logical transport. Tracking corrections require RED→GREEN, bilateral text/position/line controls for both directions/signed values and preserved LTR/uniform/terminal controls, error-free build/lint and restricted resealing; all other recorded limits stay open.

Apply the pinned nucleus.Ratification supersedes older clauses awaiting approval or requiring declarative Paint/Stroke inside Shape only within the approved contract. Preserve all other existing behavior. L0 comes first, followed by RED→GREEN; explicitly migrate fixtures/consumers without a total From<Paint> conversion, PartialEq on carriers or a solid fallback merely to obtain a green build. Do not raise the old limit or move layout into L3. Validate fill/stroke transport, resources, clipping, affine Parent, native targets, Solid/Gradient controls, page semantics and the complete suite/build/doc/fmt/lineage. Prepared transport, native target integration and verification (historical T1c/T2/T3) are complete only together; a broken or partial intermediate state does not certify production. The remaining historical T4 scope and publication remain outside this package.

Prefix controls require RED→GREEN same actual prefix/body page, continuation inset and OUTSIDE, Simple/Optimized and prior controls. Measure PDF90/150/250, RTL, prefix-only/formatted/color/regressions; build/suites/doctests/Clippy/Rustdoc/fmt/strict-reverse lineage/differential Tekt under MemoryMax12GiB/High8GiB/swap0/jobs1, without publication. Generic hanging/overrides and multiple bibliographies retain their own open scopes.

This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin1279707, under 12GiB/High8GiB/swap0/jobs1. No publication.

Mixed-face refinement is private continuous-flow ADR-0127 without public/product-flag/default/phase/callback-order change, preserving earlier refused/scalar paths. Regional certification expands only same-size/leading prepared text, zero baseline_offset, finite nonnegative edges, faces with different tops/descents; variable sizes/leading remain outside it. Require RED→GREEN four added regressions/prior controls,30+20 regional PDFs,132+94+21 corpus, broad suite/Clippy/Rustdoc/lineage under 12GiB/High8GiB/swap0/jobs1, recording failed attempts. No full variable-metrics parity claim.


## R8 horizontal superscript compensation is paint-only

Source evidence precedes this correction: pinned inline/line.rs:458–484 applies
script compensation by Frame::translate without changing advance. The approved
metrics tuple supplies this offset; current text.rs adds it to cursor_x, which
also shifts following text. The existing real font fixtures have zero X offset,
so injected nonzero provider controls are necessary refuters, not font-name cases.
Keep logical advance, wrapping, justification and source identity unchanged;
translate only the text/highlight paint of the actual script run. This is private
formula/state correction, no new public field/API/phase (ADR-0127 continuous).
Add the active private text_horizontal_offset only to emitted Text and highlight x coordinates. Cursor, measured width, tracking, wrap and paragraph widths retain their current formulas.
Require nonzero injected offset and following-text/rollback/subframe RED→GREEN, actual-font controls and complete validation.

## Accepted-line terminal optical policy

optical-red.json/source archive binds dirty HEAD212aed0449, exact frozen source,
UTC and diffstat: both accepted-line emitters end at45pt rather than injected48pt.
Read word_layout.rs:89-147: push_text owns the final lexical text occurrence;
TextStyle has no overhang field. Preserve this lexical decision privately on the
Layouter when emitting text so later outer-style restoration cannot enable a
terminal overhang:false. No public field or source carrier changes. The record
is reset at line commit; unrelated/opaque terminal material cannot certify text.
Prepared emission retains its own fragment policy. Preserve all break/cost rules.

## Attached same-style text runs

Measured at HEAD 76d5778e4: `A#[V]` ends at 36.94pt against the vanilla
34.70pt at 20pt, `f#[i]` loses the `fi` ligature, and an automatic closing
quote after a letter loses its kerning pair. Each word becomes its own
`FrameItem::Text` (`word_layout.rs:92-150`) and shaping runs per item. Vanilla
merges adjacent text segments with the same styles before shaping
(`typst-layout/src/inline/collect.rs:409-415`). This is language geometry.

When `push_text` emits plain text (no replacement, no highlight, no tracking)
attached to the last text item of the current line, with the same style, the
same baseline, a measured end that coincides with the cursor and no
bidirectional span on either side, the cursor moves by the pair adjustment of
the joined text: the width of the previous text and the new text measured
together, minus both widths measured apart. The new text stays its own item, so
checkpoints that truncate the line remain valid and no earlier item changes.
Kerning across the boundary therefore matches one shaped run. Ligatures across
nodes stay out of scope, because they would need one item. Text joins only
within one element boundary: the previous item must be the last text
`push_text` emitted, at the same line index and x, under the same
`text_run_boundary` count, as vanilla compares style chains rather than resolved
styles. Right-to-left lines and styles keep their current placement. Break
decisions, tracking, hyphenation and replacements keep their current rules.

Approved on 2026-11-26 (“Aprovo A–B”): `00_nucleo/diagnostics/text-runs-package-2026-11-26.pt-BR.md`

## Highlight runs and strokes (2026-12-17)

**What must hold.** A word is highlighted when its style has a highlight fill or highlight strokes: the word still receives its rectangle before its text (filled with the fill, if any), and kerning across the previous word stays off as before. The rectangles of one run are joined when the line is committed (`00_nucleo/prompts/core/compiler/layout/line_commit.md`, same date). Transport for the highlight package; behaviour and measurement in `00_nucleo/prompts/core/compiler/layout/line_commit.md` and `00_nucleo/prompts/core/compiler/stdlib/text/deco.md` (sections “Highlight runs and strokes”, 2026-12-17).

Provenance: base commit `0079234a99` (clean tree), crystalline release product binary SHA-256 `20c00c6d8d36b32d91d06bc8afc074bf8459fc8d46c70760fc8b0167059a2adf` (same product code as the base) and the pinned vanilla `lab/typst-original/target/release/typst`, rendered on 2026-12-17 at 22:45 (UTC−3); upstream section `text/deco.typ:highlight-stroke`.

Approved on 2026-12-17 (“Sim, tekt-error”, “Sim, highlight”): vanilla-parity correction of highlight geometry, of highlight strokes and of the default highlight fill, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Line breaks inside links — 2026-12-25

### Measurement

Pinned `typst-layout/src/inline/linebreak.rs` breaks a URL by its own rule,
because UAX 14 does not handle links: between runs of different classes, between
two other characters, never next to an opening bracket, and at every character
of a part of 16 bytes or more. This consumer treated a URL as one word, so it
left the line. Two upstream sections differ only by this in a prototype.

### Decided behavior

A word holding `://` after a scheme, or `www.`, that does not fit the line is
laid out as the parts between those opportunities inside the link that
`link_prefix` delimits, without a hyphen. A word that fits stays one text run.
Other words are unchanged.

Prepared on 2026-12-25 after the request (“Sim, nova rodada”): vanilla-parity
correction of line breaking, without a protected contract or pipeline phase
change; reviewed and approved by
the user on 2026-12-25 (“Sim, aprovo”).

**After.** Base `caa872db6b`, both packages of this round together, binary
`cbbd9f39c93b…` against `7015247d3beb…`, 3829 upstream sections: `linebreak-link` and
`link-bracket-balanced` now match and none changes to a worse class.

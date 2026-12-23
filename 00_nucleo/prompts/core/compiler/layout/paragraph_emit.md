# L0 — paragraph_emit
Hash do Código: 1168ff9b

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/optical-overhang.toml sha256:8c4e3b767247e54f966c3a86be1b528b030dc4c8d05ea9b358533351720a3cf2
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/paragraph-bidi-origin.toml sha256:a4a76bdb3fa5069232468af724106217bcd1dc85231c9d2cf54b4da69e241425
- 00_nucleo/prompts/_nuclei/paragraph-costs.toml sha256:d6c54bdd10c4ee5884a9a46bbdabaad3ffdea3aa0e4ad905411f6b43d1b6286b
- 00_nucleo/prompts/_nuclei/paragraph-line-products.toml sha256:9e606cf207ae72ade678378bb4fe6c0aa4d1daa77b9c8fc2817b7c2afd4c8ea6
- 00_nucleo/prompts/_nuclei/paragraph-selection.toml sha256:7cea0505e4f98de6425e650b3617635e6d6baa3646b1cf8572d930c9b282b4dd




**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/paragraph_emit.rs`
**Architecture:** ADR-0107/0108/0109/0127/0129/0130.

### Evidence before specification

`lab/results/construction/diagnostics/correcao-seletores-paragrafo-2026-09-28/before-pdf/resultados.json` records 32 inputs, state in initial.json/before/, at historical pin `9f2b6e8715237cb086899a42873660fe744622e8`. At 140pt/margin 8, Simple/Optimized choose different eta placement; justified 240pt Optimized shrinks spaces. Tekt discards strategy (`eval/rules.rs:3070-3100`, `stdlib/structural/par.rs:131-150`, `text.rs:41`, `word_layout.rs:29`); pinned inline/mod.rs:194-196 resolves auto from justification and linebreak raw_ratio/raw_cost plus model/par Limits::SPACING_DEFAULT define shrink/costs. Adjacent styles/Literal edges/opaque content are separate probes. This establishes observed syntax/geometry, not intent. Original preparation scope-outs explain deferred implementation but are superseded only within certified preparation below.

`lab/results/construction/diagnostics/correcao-hifenizacao-global-2026-09-28/before-pdf/` measures 67 inputs against historical vanilla `9f2b6e8715237cb086899a42873660fe744622e8`; initial.json/before/proveniencia.json preserve state/binaries/sources/commands. paragraph_prepare.rs:80-94 refuses true policy; paragraph_select.rs:66 only considers word ends; paragraph_plan.rs:18 selects transported strategy; break_selection.rs:41-66 hyphenates only local overflow. Pinned inline/linebreak.rs:170-209 uses same greedy candidates,`:626-684` penalizes 135*(1+0.15*(max(5-left,0)+max(5-right,0))) per hyphen plus 135 on consecutive lines; shaping.rs:583-635 draws '-' while preserving SHY for copy. Behavior/contracts do not establish historical intent.

Initial after-pdf has matching breaks but justified hyphen lines 2.1252pt short: en-140-optimized-True ex- x 115.26..132 versus 117.385197..134.1252. Pinned inline/line.rs:518-526 adds overhang only to emission remainder,`:708-709` uses 0.55 for '-' or SHY and text/mod.rs:391-393 defaults true. This supports emitted right-overhang, never changed cost/selection.

`lab/results/construction/diagnostics/correcao-viuvas-orfas-2026-09-28/{before-pdf,before-extra}/` preserves 78 inputs/24 controls/full state in initial.json/before/ at historical vanilla `9f2b6e8715237cb086899a42873660fe744622e8`. page-65-100%-0%-False gives 3+1 Tekt versus 2+2 vanilla; zero costs match and tiny/large-positive retain protection. Pinned `flow/collect.rs:196-229` enables strictly-positive first-two/last-two and whole-three-line grouping; `flow/distribute.rs:343-364` advances only if required group fits next region. Emit previously progressed line by line. Distribution of words/lines in regions is language, not copied Frame/Child structure or inferred old-scope intent.

`lab/results/construction/diagnostics/identidade-hifen-discricionario-2026-09-28/initial.json` and before/ preserve bilateral U+002D/SHY with coincident geometry across eight controls; approved-before/ records consumer traversal and owner confirmed public layout_types contract.

paragrafo-tracking-global-2026-09-29/focused-before/results.json diverges with explicit tracking while no-tracking-baseline.json matches. paragraph_emit.rs:5-75 emits words/gaps without interunit intervals; incremental space.rs:22-32/word_layout.rs:29-58 already applies them. Extended selection is invalid unless emission uses identical fixed intervals without exporter duplication.

`lab/results/construction/diagnostics/bidi-contexto-2026-10-05/{probe.json.gz,initial.json.gz,inventory.json}` refutes isolated 456 789 resolution and preserves source/state/binaries. Human ratification of immutable API/three optional fields is manifest 1ae7513e.

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

mixed-style-metrics-2026-10-18first-after/first-bib-after/first-regions-after/candidate1-sources preserve first candidate changing only line_commit with seven passing tests. audit-candidate1 finds matching SVG heading y in six bibliography cases and italic→roman, but forced still differs 0.156. linebreak.rs:46–58 appends ExplicitLinebreakBoundary with empty exterior-style Text: causal for bidi, not material face. Twenty regional PDF controls preserve same binaries/pin/sources as before-sources: at 39.44pt Tekt sends ITALIC to page 2 versus vanilla page 1;55.14pt forced 2 versus 1 pages;70pt wrap 3+1 versus 2+2 lines. Initial fix corrects wrapped y but not regional decisions. Invalid multipage SVG-without-template attempt stays in regions-before as a failed command, not SVG parity proof; use valid PDF and future regional script requests PDF only.

region_progress.rs:83–88 installs one-face baseline without updating assumed ascent;`:143–152` admits forecast before actual text. paragraph_pagination.rs:43–59 rejects differing edges and disables positive-cost grouping despite known selected ranges. Pinned flow/collect.rs:196–239 protects first/last actual-height frames; distribute.rs:343–364 advances group only if it fits next region. Language geometry/words/pages, not Profile shape/SVG IDs. Premature jump/recount/new callbacks/Group-based metrics/width-selection-leading changes or column/note/float/NoTypography regression refute correction.

## Exclusive ownership and current contract

Layer L1. Sole consumer: `01_core/src/compiler/layout/paragraph_emit.rs`. Materialize selected ranges without incremental reselection/eval/objects/location/public Content mutation. Initial certificate is whole Latin paragraph Text/Space/SpaceFromNewline/Empty/Sequence/typographic Styled/Strong/Emph, LTR/no math-smallcaps/finite constant width/outside columns-cells-floats. Uniform tracking is included only under its measured extension. Certify entire input before any emission; refusal retains prior path. Later global-hyphenation extension refines initial disabled-hyphenation limit only for Latin words with uniform style/policy and simple terminal punctuation; mixed-word style/internal apostrophes/other UAX14/variable width/objects retain fallback. No complete optimization/UAX14/state-of-art claim.

Emit effective-style words/fragments through private word_layout::prepared with baseline admission. Preserve space origin and adjusted nominal advance once. For overfull line shrink spaces proportionally by at most 1/3; for justified continued lines stretch proportionally up to 1/2 then distribute remainder equally per opportunity. Natural last line is not justified. Keep separation carriers at line/final end without their advance in line cost. Continued lines use flush_line because adjustments are already applied; last line remains open for external causal closure. Restore outer style; document_language takes first real style.

Extract single-prepared-line emission for shared use; hyphenated input provides measured ranges and a separate hyphen fragment, with no inserted Space/TextSeparator within word. Coordinator can emit selected Vec<Prepared> without new local breaks. Pass Fragment replacement directly to prepared adapter without changing break/geometry/style. Transported causal SHY identity does not itself certify every exporter; geometric comparison normalizes only break hyphen while separately reporting copy-text divergence rather than hiding it.

Prepared right_overhang defaults 0; materialized hyphen-final lines receive dash_width*0.55, and emitter uses width+overhang only for space adjustment. Cost/selection stay unchanged. Other-punctuation/configurable textual overhang remains separate pending scope.

Before each emitted gap with predecessor on same line, and before word after gaps included on that line, advance exactly one signed tracking interval. First leading Literal gap has no predecessor; gap before a new-line word belongs to previous line and adds no interval before new word. Justification alters only nominal space widths, never tracking. Preserve origin/text/glyph/carrier and identical measured/emitted extent, public helper/phase/refused-content behavior.

Before admitting/emitting each line, prepare its hanging context and use effective initial/continued width of same shape. Preserve carriers/natural-last-line/regional admission; LineCommit commits paragraph-indent State. No new selection/eval.

Pass already-selected emit ranges or emit_prepared_lines slice into private pagination certifier and reuse borrowed Profile for each line's admission. Do not duplicate geometry/group_size, redo breaks, change styles/carriers/justification or execute future content to predict lines. `00_nucleo/prompts/core/compiler/layout/paragraph_pagination.md` retains its own exclusive regional responsibility.

`00_nucleo/prompts/core/compiler/layout/paragraph_pagination.md` exclusively certifies vertical geometry/groups/regional admission from already-selected ranges, without reselection/glyph emission/duplicate new_page. Initial scope is prepared uniform vertical metrics/zero baseline offset/constant paginated geometry, outside columns/cells/subframes/notes/floats/active regional transaction; refused contexts retain fallback. Full certification precedes emission. Initial size/edges/leading match exterior, bold/italic allowed when metrics equal, finite nonnegative top/descent/leading. Later same-size/leading mixed-face certificate refines only edge uniformity as specified by that owner. Auto bounds need no protection; honor initial baseline/block collapse before real need versus page_bottom_limit. Next-region capacity uses next physical-page resolved margins; advance only with material now and group fitting there. Too-tall groups use ordinary progress/full content, never a new_page loop.

Private text_costs resolves widow/orphan independently of hyphenation/runt via FIELDS, default Ratio 1 and strict>0. Preserve justification/carriers/terminal-open line/boundaries/lexical restore; do not apply incomplete protection to notes/columns.

Ratified bidi references use None in uncertified constructors and `..` in read patterns, preserving language and pinned transforms without extending phase/API.

## Acceptance and incomplete scope

Internal parity follows ADR-0127 continuous flow without new public field/trait/signature/mode/flag/phase/compatibility. L0 precedes RED→GREEN/restricted resealing and valid owner graph.

Strategies must differ on discriminating same-input tests, including auto/lexical overrides; bilateral boxes use 0.0005pt tolerance and physical baseline-grouped lines rather than XML counts. Preserve full text/Strong-Emph styles/Literal leading-trailing/adjacency/overlong/restoration/fallback, build/lint without violations. Hyphenation acceptance uses words/positions/styles/lexical policy, measured geometric normalization only and separately explicit text-identity limits; overhang cannot change selector cost.

RED→GREEN covers identical words 2+2 versus 3+1, whole-three protection, independently disabled orphan, too-large group, restoration and default without flag. Bilateral boxes/words/pages retain prior types/spans/fallback; XML groups do not count physical lines. Restricted owners/reseal/build/lint remain required. This supersedes old widow/orphan exclusion only inside measured certificates, not full algorithm/performance/parity.

This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin1279707, under 12GiB/High8GiB/swap0/jobs1. No publication.

Mixed-face refinement is private continuous-flow ADR-0127 without public/product-flag/default/phase/callback-order change, preserving earlier refused/scalar paths. Regional certification expands only same-size/leading prepared text, zero baseline_offset, finite nonnegative edges, faces with different tops/descents; variable sizes/leading remain outside it. Require RED→GREEN four added regressions/prior controls,30+20 regional PDFs,132+94+21 corpus, broad suite/Clippy/Rustdoc/lineage under 12GiB/High8GiB/swap0/jobs1, recording failed attempts. No full variable-metrics parity claim.

## Approved actual-glyph optical margin ports

Measure first: physical5-candidate/receipt.json and comparison provenance under
readiness-fixes-2026-10-28 bind bed9a095… source/build/UTC/dirty state and exact
article. Accepted justified lines are1.935998pt short at terminal period. Pinned
inline/line.rs:493-526 adds optical remainder only after line selection; :676-716
uses actual GID/face and advance. Do not modify candidate choices or costs.
The direct human approval in optical-overhang-metrics-approval.json binds review
SHA-25629d7f6fcd280ecfe5abd27b54c50b8326822504ea397ab978e62771de9c10ecb.
It supersedes no-new-API clauses ONLY for the two exact methods in that review.
All earlier APIs, phases, source/effect and validation boundaries remain.

At accepted-line emission, derive the terminal actual-fragment compensation
through the new policy helper and current injected metrics. Respect the final
fragment overhang flag, glyph/exterior guard, direction and existing hyphen
right_overhang. Add only to emission remainder. Prepared/Line/cost/selection
algorithms and line choices remain unchanged. Preserve natural text/gaps and
source/replacement identity; no second layout or callback.

Require real RED→GREEN, strict lineage/lint/full suites/build and fresh paired
PDF/SVG, keeping all historical negative and performance/resource obligations.

## Compressed final accepted line

physical10-build.json/source archive binds10d845d19a7b29e158a72073767bf0b04a8ab25fb0d881f7e3090ed75c306dba,
dirty HEAD212aed0449, full diffstat and UTC. All12 gates pass, but the actual
article/route comparisons retain completo. at394.52756pt versus396.463558pt.
The no-family query bug was real but did not suffice to explain this outcome.
paragraph_emit.rs:56-73 gates the optical amount on continued, although its
existing negative-delta compression also runs for a final line. Physical line
words/positions show that final line is compressed. Pinned inline/line.rs:503-526
adds optical remainder before compression/justification, including final lines.
Require a real final compressed-line RED and unchanged line choice/natural word
width before correcting that internal predicate; no new stretch or shrink path.

optical-final-red.json/source.json.gz confirms44pt versus45pt with inputs
unchanged and the false control still44pt. Compute the original remainder first.
Request optical compensation when that remainder is negative OR the existing
continued-justified branch needs it, not only when continued. Add it before the
existing compression/justification branches. Do not query for short ragged final
lines whose output cannot change; keep their natural width and existing branch
conditions. Existing hyphen optical remainder remains authoritative.

## Laboratory line products — 2026-11-13

### Measurement before decision

Frozen shaping-products c2096c812761f5ab5278eb5376142e406990ec4b234615c9fbf6ce3be32feba6,
freeze 2026-11-13T06:06:24.083725Z, eliminates backend112->1/64->1 on edits,
but nominal CPU remains14.997/25.187ms versus vanilla3.683/4.234ms. Its twelve
raw profiles attribute30.45% inclusive layout to100 paragraphs and39.41% physical
coordination tooutline; overlapping groups are not a promised speedup.
paragraph_plan.rs:143-174,222-286 re-emits retained Prepared/Line products;
paragraph_emit.rs:90-125 walks fragments again; word_layout.rs:209-224 clones
styles and invokes baseline/indent for every fragment. cursor.rs:94-191 and
region_progress.rs:156-187 show that, with initial_baseline_pending=false,
block_chain_active=false and already material current_line, repeated admission
cannot advance region. paragraph_indent.rs:348-372 returns immediately once
origin_applied is true. bibliography.rs:30-33 returns when no prefix is pending.
word_layout.rs:89-159 then only appends Text/Replacement (plus Shape for
highlight), sets optical policy and records tracking. These are mechanics,
not language acceptance. No whole-Layouter snapshot is justified by these facts.
User authorizes laboratory work without further approval; no integration.

### Owned responsibility

Add private product-aware wrappers while preserving existing emit facades. Emit first word through the original word/gap loop, then delegate eligible remaining words and trailing gaps as one pure tail to paragraph_paint. Compute proportional/extra optical compensation with current metrics before lookup. Keep pagination/admission/flush outside the cache and preserve exact operation order on cold paths.

Unit GREEN4 and actual parts/direct pipeline RED0pass2fail are preserved before-pipeline-connection. Product owns a fresh paint identity and a once-computed no-highlight certificate across its prepared/hyphenated fragments. Product-aware wrappers retain old emission facades as the refused path; keep the exact first-word/cold-tail/flush order.

## Productive adoption scope — 2026-11-18

The user explicitly authorizes the cumulative packages with measured gain. This
owner adopts only its finalized implementation in the preserved capture candidate
29115606, qualified together with its required dependency owners; earlier
laboratory-only exclusions are superseded only for this specific implementation.
Existing current project ADR scope clarifications and conservative fallbacks
remain in force. No additional public method, default or phase is invented here;
already specified optional capabilities keep their explicit authority/None paths.
Diagnostic census, no-retain ablations and blocking watch markers are not product
features. Current adoption uses disk-backed task targets, one Cargo job,12GiB AS,
8GiB tree RSS and no swap; prior task-specific temporary-target paths are scoped
to their original correction. Require real capture RED→GREEN, complete suites,
lineage/ownership, source/effect/invalidation controls and measured before/after
and pinned vanilla comparison. No commit is authorized by this adoption.

## Width reuse at the source paragraph boundary

Lend only the terminal item range of replayed paint to the source caller
after first-word admission. Intermediate flushes use the ordinary path.

## Natural width of certified lines (2026-12-22)

**Measurement.** Probes compiled on 2026-12-22 between 13:35 and 14:06 (UTC−3) with the pinned vanilla, the product of base `11e2ba4bfc` (clean tree) and the product of `ce8968a67a` before it, page `width: 120pt, height: auto, margin: 10pt`, `text(10pt)`, ink bounding box at 288 dpi: `rect(inset: 4pt)` around `text(8pt)` and “But, soft! what light through yonder window breaks?” with `par(linebreaks: "optimized")` or `text(hyphenate: true)` ends at x = 98.25 in vanilla and at `ce8968a67a`, and at x = 100.25 at `11e2ba4bfc`; with the default strategy all three end at 98.25. The 2pt are the width of the 8pt space that ends the widest line.

Since the certified selection reaches sub-frames for explicit strategies (`00_nucleo/prompts/core/compiler/layout/paragraph_plan.md`, section of the same date), `emit_line` (`01_core/src/compiler/layout/paragraph_emit.rs:197–199`) closes a continued line with `flush_line`, which records the line width with its terminal literal space (`line_commit.rs:662`, `record_line_width(!continued)` with `continued` false), so an auto-sized frame grows by that space. The incremental path closes a soft wrap with `flush_continued_line`, whose `continued` is true for a ragged line (`line_commit.rs:573–584`). Vanilla keeps the trailing whitespace of a broken line shaped but zeroes its advance, so it does not influence layout (`lab/typst-original/crates/typst-layout/src/inline/linebreak.rs:78–98`, `Breakpoint::trim`, applied by `line.rs:154–160`), and a frame of auto width takes the widest trimmed line. This is language (the size of an auto-sized container), not mechanics.

**Decided behavior.** A continued line of a certified product is closed with `Layouter::flush_selected_line(justify)`, which ends it as the incremental soft wrap does: a ragged line does not measure its terminal spaces; a justified line keeps the current measurement, since it fills the width. The last line of a paragraph is closed as before. Plain paragraphs in sub-frames keep the incremental path: with this correction, admitting them changed no upstream-suite section (run ending at 14:03), so there is no measured reason to change their route.

**After.** Product built from the staged index of branch `claude/par-certified-2` on base `11e2ba4bfc` (exported with `git checkout-index`), release binary SHA-256 `fa85c3b0d474213a40e2a98ad687f20c64eb42e7c703ffc7a7d94ff2907b070d`; changed files: `01_core/src/compiler/layout/{paragraph_emit,line_commit}.rs` and their two owners. The three probes above end at x = 98.25, as vanilla. Upstream suite runner `lab/results/grid-headers-package-2026-11-26/up2.py` run on 2026-12-22 between 14:27:02 and 14:29:03 (UTC−3): no section changed class or pixel count against base (1262 match, 891 visual, 123 near); the suite has no auto-sized frame around an explicitly selected strategy. RED→GREEN: `natural_width_tests::a_selected_ragged_line_does_not_measure_its_terminal_space` (extent 105.6 against a content right of 99.0 at base).

Approved on 2026-12-22 (“Pacote 4: etapa 2”): vanilla-parity correction of the natural width of a paragraph broken by the certified selection, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Lines ending at a forced break (2026-12-22)

`emit_prepared_impl` emits a line whose `Prepared.forced_end` is set without justification, like the last line of a paragraph, and still flushes it as a continued line.

Measurement, vanilla source and the full decision are in `00_nucleo/prompts/core/compiler/layout/paragraph_plan.md` (section “Forced line breaks in certified paragraphs (2026-12-22)”).

Approved on 2026-12-22 (“Quebra forçada”): vanilla-parity correction of line selection in certified paragraphs with forced line breaks, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Justified forced line breaks (2026-12-23)

`emit_prepared_impl` justifies a line by `Prepared.forced_end` when it is set, and by the paragraph's `justify` otherwise.

Measurement, vanilla source and the full decision are in `00_nucleo/prompts/core/compiler/layout/paragraph_plan.md` (section “Justified forced line breaks (2026-12-23)”).

Approved on 2026-12-23 (“Siga com a quebra justificada no layout”): vanilla-parity correction of line selection in certified paragraphs with justified forced line breaks, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

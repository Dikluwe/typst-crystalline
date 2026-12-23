# L0 — paragraph_hyphen
Hash do Código: 8eccdec5

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/paragraph-costs.toml sha256:d6c54bdd10c4ee5884a9a46bbdabaad3ffdea3aa0e4ad905411f6b43d1b6286b
- 00_nucleo/prompts/_nuclei/paragraph-selection.toml sha256:7cea0505e4f98de6425e650b3617635e6d6baa3646b1cf8572d930c9b282b4dd



**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/paragraph_hyphen.rs`
**Architecture:** ADR-0107/0108/0109/0127/0129/0130.

## Evidence before specification

`lab/results/construction/diagnostics/correcao-hifenizacao-global-2026-09-28/before-pdf/` measures 67 inputs against historical vanilla `9f2b6e8715237cb086899a42873660fe744622e8`; initial.json/before/proveniencia.json preserve state/binaries/sources/commands. paragraph_prepare.rs:80-94 refuses true policy; paragraph_select.rs:66 only considers word ends; paragraph_plan.rs:18 selects transported strategy; break_selection.rs:41-66 hyphenates only local overflow. Pinned inline/linebreak.rs:170-209 uses same greedy candidates,`:626-684` penalizes 135*(1+0.15*(max(5-left,0)+max(5-right,0))) per hyphen plus 135 on consecutive lines; shaping.rs:583-635 draws '-' while preserving SHY for copy. Behavior/contracts do not establish historical intent.

Initial after-pdf has matching breaks but justified hyphen lines 2.1252pt short: en-140-optimized-True ex- x 115.26..132 versus 117.385197..134.1252. Pinned inline/line.rs:518-526 adds overhang only to emission remainder,`:708-709` uses 0.55 for '-' or SHY and text/mod.rs:391-393 defaults true. This supports emitted right-overhang, never changed cost/selection.

correcao-hardcode-paragrafo-2026-09-28/before-pdf (20 inputs, initial.json/before/, historical pin) shows missing overhang bool capture/validation at eval/rules.rs:3483-3525 and text/constructor.rs:153-190 versus pinned text/mod.rs:391-393/inline/line.rs:518-525. paragraph_hyphen.rs:221-224 unconditionally uses 0.55. Suspicion about select.rs:78-82 was refuted before implementation: pinned linebreak.rs:551-559 uses attempt.justify disabled for mandatory at line.rs:138-139. Preserve natural-last-line formula; algorithm constants 0.55, base 135, distance 5, increment 0.15 are source-derived norms, not ignored configuration implemented by renaming. Initial copy-identity limit requires its own approved carrier, never a glyph/position heuristic.

correcao-custos-paragrafo-2026-09-28/before-pdf records 66 inputs/state in initial.json/before/ against historical pin `9f2b6e8715237cb086899a42873660fe744622e8`; exact errors/spans including accepted negatives are in vanilla stderr. Pinned text/mod.rs:1507-1564 validates Dictionary/Ratio-per-field/partial composition; inline/mod.rs:240 reads shared costs, not each fragment; linebreak.rs:29-30,961-962 applies 135/100 ratio defaults. Tekt discarded costs in eval/constructor and used fixed selectors. after-first-resultados.json/proveniencia.json isolates restore/inline failures among valid inputs: preparation refused newly transported glyph-neutral costs while whole Styled factoring already occurs before Par. This refutes blanket channel refusal without promoting partial fragments to shared scope or changing phase.

`lab/results/construction/diagnostics/correcao-viuvas-orfas-2026-09-28/{before-pdf,before-extra}/` preserves 78 inputs/24 controls/full state in initial.json/before/ at historical vanilla `9f2b6e8715237cb086899a42873660fe744622e8`. page-65-100%-0%-False gives 3+1 Tekt versus 2+2 vanilla; zero costs match and tiny/large-positive retain protection. Pinned `flow/collect.rs:196-229` enables strictly-positive first-two/last-two and whole-three-line grouping; `flow/distribute.rs:343-364` advances only if required group fits next region. Emit previously progressed line by line. Distribution of words/lines in regions is language, not copied Frame/Child structure or inferred old-scope intent.

Approved U+002D/SHY identity probes/exact state in `lab/results/construction/diagnostics/identidade-hifen-discricionario-2026-09-28/{initial.json,before/}` measure eight equal-geometry controls; consumer traversal is in approved-before/, owner confirmed public layout_types contract.

Control-flow sites paragraph_hyphen.rs:283-309 at HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, are in `lab/results/construction/diagnostics/controle-fluxo-ci-2026-10-13/before.json.gz` with source/L0/UTC/status/diffstat/commands. Inventory distinguishes no-effect code, deliberate invalid data and empty checks, not new parity/intent. Numeric lint site is paragraph_hyphen.rs:427.

`lab/results/construction/diagnostics/geometria-numerica-ci-2026-10-13/before.json.gz` preserves source/owner/config/libm/compiler/UTC/status/diffstat on HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree. Host-math compared 4,968 cases before backend choice:69 trigonometry/atan2 differences up to 1 ULP, unchanged numerical class/zero sign; powers/hypot match in sample. This host measurement proves neither universal behavior nor new vanilla parity.

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

## Exclusive ownership and current contract

Layer L1. Sole consumer: `01_core/src/compiler/layout/paragraph_hyphen.rs`. Prepare pure private hyphenation data for uniform Word: query hyphenation helper with effective language, English default measured at pinned text/mod.rs:473-475. Derive byte offsets from Unicode chars, left/right character counts from alphabetic word; trailing.,!? does not change those counts. Measure every offset range through injected FontMetrics and separate '-' glyph width. No-pattern/no-point word retains ordinary candidate. Store only pure data, never FrameItem/Layouter/I/O.

Certified extension covers Latin uniform-style/policy words with simple terminal punctuation. Mixed intra-word style/internal apostrophes/other UAX14/variable width/objects keep fallback and no partial emission. Broader paragraph/metric/RTL certificates remain with their owners.

Ordered graph contains origin, within-word cuts and ordinary word ends, last mandatory. Measure candidates via word/gap prefixes, replacing cut start/end widths with premeasured ranges; never assume syllable additivity. Greedy on overflow commits last fitting candidate, reconstructs from its end and also commits any indivisible overfull candidate; mandatory closes. Thus a word starting at line origin may hyphenate.

Optimized is exact predecessor DP over breakpoints with shared base line cost and edge penalty `costs.hyphenation*(1+0.15*(max(5-left,0)+max(5-right,0)))` and one additional effective hyphenation penalty when prior/current ends both hyphenate. Runtime base comes from LineCosts, not a local 135 default; retain named normative distance/increment/optical constants. Runt applies only at mandatory with predecessor immediately prior breakpoint. Ties prefer later predecessor. Prune only with nonnegative widths and ratio below minimum, preserving current overfull attempt; no approximate bounds/time claim.

Capture initial active bound before current end's loop. Updating active discards prefixes for future ends only, never alters already-started range, current overfull attempt, penalty or materialization.

Retrace/materialize only chosen lines. Uncut words retain complete original fragments. Cut only uniform-fragment Word, producing exact substring plus separate '-' fragment with exact style/width, UTF8-safe rest. No negative candidates/offsets beyond text. Trim normal-line leading gaps; original leading belongs only first line; gap after ordinary end is trailing carrier, never inserted space inside word. Visual hyphen Fragment gets replacement Some(U+00AD), ordinary ranges None; this supersedes prior text limitation only for chosen automatic breaks, without changed selection/cost/width/overhang.

Final Fragment.overhang enables optical margin, false gives 0; Prepared.right_overhang default 0, chosen hyphen-final lines use dash_width*0.55 only in emission width+overhang adjustment. Never change selector cost; configurable other punctuation overhang remains separate. Unicode counts use usize, no arbitrary 255 saturation; saturating_sub at normative distance 5 already bounds cost effect.

Offer private Shape facade beside uniform one: initial width only at graph origin(0,0), continued for other candidates, reevaluated after greedy advances. Preserve penalties/UTF8/SHY/optical margin/chosen materialization. Uniform facade remains compatible.

Only NonAdditive test fixture's Unicode-character square changes to explicit f64 multiplication, preserving same counter/nonadditive behavior/forbidden-metric panics/test expectations.

## Acceptance and limits

Internal parity/maintenance follows ADR-0127 continuous flow without new public field/trait/signature/mode/default/phase/compatibility. L0 before RED→GREEN/restricted resealing/valid graph. Accept language words/positions/styles/lexical policy, geometric comparison normalizing only break hyphen while separately reporting textual differences; approved replacement controls refine chosen automatic breaks only, not every exporter or arbitrary glyph.

RED→GREEN accepts true preparation, intact Portuguese Unicode, line-origin overlong hyphenation, false/auto lexical policy, distinct Simple/Optimized cost choices, consecutive penalties and no mixed-policy partial emission. Test injected nonadditive metrics/Unicode offsets/recomposition/disabled-mixed policy/terminal punctuation/consecutive penalties; preserve no-hyphen selector regression and pinned bilateral corpus. No PDF-byte gate. Build/lint pass.

`00_nucleo/prompts/core/compiler/layout/paragraph_pagination.md` exclusively certifies vertical geometry/groups/regional admission from already-selected ranges, without reselection/glyph emission/duplicate new_page. Initial scope is prepared uniform vertical metrics/zero baseline offset/constant paginated geometry, outside columns/cells/subframes/notes/floats/active regional transaction; refused contexts retain fallback. Full certification precedes emission. Initial size/edges/leading match exterior, bold/italic allowed when metrics equal, finite nonnegative top/descent/leading. Later same-size/leading mixed-face certificate refines only edge uniformity as specified by that owner. Auto bounds need no protection; honor initial baseline/block collapse before real need versus page_bottom_limit. Next-region capacity uses next physical-page resolved margins; advance only with material now and group fitting there. Too-tall groups use ordinary progress/full content, never a new_page loop.

Private text_costs resolves widow/orphan independently of hyphenation/runt via FIELDS, default Ratio 1 and strict>0. Preserve justification/carriers/terminal-open line/boundaries/lexical restore; do not apply incomplete protection to notes/columns.

RED→GREEN covers identical words 2+2 versus 3+1, whole-three protection, independently disabled orphan, too-large group, restoration and default without flag. Bilateral boxes/words/pages retain prior types/spans/fallback; XML groups do not count physical lines. Restricted owners/reseal/build/lint remain required. This supersedes old widow/orphan exclusion only inside measured certificates, not full algorithm/performance/parity.

Costs pass shared LineCosts to base formula while keeping offset/range/strategy/emission. Shared exterior cost whitelist/factoring remains preparation-owned, not per-fragment chosen cost. Keep source-derived defaults and exact optical last-line controls. Control-flow refactor preserves language expectations/APIs/default/phase with suite/Clippy/build/lineage. Numeric maintenance compares previously measured SVGs before/after declaring differences, validates build/all targets/core/Clippy/lineage, and claims no all-platform guarantee, suppression or compiler-byte identity acceptance.

This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin1279707, under 12GiB/High8GiB/swap0/jobs1. No publication.


## R2 — terminal colon with explicit hyphenation (2026-10-23)

### Measurement before classification

`lab/results/hyphenation-continuation-r2-2026-10-23/baseline.json`,
`baseline-source.json.gz` and `before/receipt.json` bind HEAD, the full uncommitted
stat/status, exact source texts and hashes, UTC, fixtures, observer commands and
binaries. Oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, executable SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
The original hyphenation and explicit-zero-tracking cases both lose complete
line/page membership; Tekt emits whole-word incremental lines where vanilla
emits discretionary breaks. Replacing only `Paragraph:` with `Paragraph.`
qualifies complete words and every PDF bound at 0.001 pt. Bold and false/auto
nonjustified controls also qualify. `paragraph_hyphen.rs:40–56` finds the alphabetic
prefix then rejects colon in its suffix; `paragraph_prepare.rs:256` propagates
that refusal to the whole paragraph. Pinned `inline/linebreak.rs:780–786` derives
hyphen candidates from alphabetic word-boundary segments, retaining surrounding
punctuation. This supports a missing terminal punctuation certificate, not a
new source-derived pagination policy or a claim of full UAX14 support.

### Exclusive bounded correction

Admit ASCII colon alongside existing terminal period/comma/exclamation/question
punctuation after a nonempty alphabetic prefix of a uniform hyphenated Word.
Keep the full suffix attached to the final measured range, retain every byte,
and compute hyphen points/character-edge penalties only from the alphabetic
prefix. Measure all existing ranges and dash with injected FontMetrics; do not
assume additive widths. Introduce no cut at colon, no new cost, copied constant,
post-export normalization or page-count compensation. This supersedes the
terminal punctuation list only. Internal/numeric/standalone colons, mixed styles
or policies, nonzero-tracking candidate fallback and other exclusions remain
as documented. The nonhyphenated path remains unchanged.

Inference: accepting this word will let existing Simple/Optimized selection and
regional widow/orphan admission act on the complete paragraph. Changed source
text, altered period controls, lost SHY identity, modified penalties, relaxed
unrelated refusal, or unchanged primary divergence refutes closure.

Gate: ADR-0127 continuous internal parity correction; no public entity, trait,
signature, mode/default path, compatibility or pipeline phase changes. L0 first,
valid V15/V26 graph and resealing precede implementation. Require actual RED
then GREEN for terminal-colon Unicode candidate/range/penalty preservation and
source-to-layout widow protection under true hyphenation with absent/zero
tracking. A passing refusal control retains mixed and unsupported-word refusal.
Revalidate exact primary PDF words/lines/pages and all bounds at unchanged
0.001 pt, strategy/justification/lexical/punctuation controls, existing A–H/R1
controls, full established suite, Clippy/fmt/Rustdoc and full linter before closure.
Do not declare uncertified supplemental contexts or general hyphenation complete.

## Laboratory retained payload accounting

Evidence: Hyphenation owns offsets, lengths and widths vectors plus a scalar
dash_width. Paragraph-session retention needs all three vector payloads to
charge its declared logical memory budget. Add a private checked payload-size
query on Hyphenation; retain existing preparation, ranges and selection unchanged.
This is a memory accounting helper, not a public contract or selection policy.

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

## Quote context of materialized lines

`Prepared` carries the smart quote context its preparation reached (see
`paragraph_prepare`). Materializing hyphenated lines keeps that context
unchanged; hyphenation never resolves quotes.

Approved on 2026-11-26 (“Aprovo A–B”): `00_nucleo/diagnostics/text-runs-package-2026-11-26.pt-BR.md`

## Semicolon and apostrophes (2026-12-22)

**Measurement.** Probes compiled on 2026-12-22 between 14:55 and 15:13 (UTC−3) with the pinned vanilla and the product of base `28a9cd68bc` (clean tree, release binary SHA-256 `fa85c3b0d474213a40e2a98ad687f20c64eb42e7c703ffc7a7d94ff2907b070d`), page `width: 152pt, height: auto, margin: 10pt`, `text(10pt)`, `par(justify: true)`, word coordinates from `pdftotext -bbox` rounded to 0.01pt. A 45-word English paragraph with one `;` and one `king’s`: the last words of its lines are `wishing|a|all|was|itself,|was|in|cas-|forest.` in vanilla and `wishing|a|all|was|itself,|was|shone|king’s|forest.` at base, which does not hyphenate “castle”; the same paragraph with `,` for `;` and without `’` already matched at base; in `rect(width: 100pt)` vanilla is 170.46 tall, base 183.54. A page `width: 80pt` with `hyphenate: true` and “unbelievably; extraordinarily’ misunderstandings; internationalization’s”: vanilla and base differ in the last line. At base `paragraph_prepare::text` (`01_core/src/compiler/layout/paragraph_prepare.rs:145–153`) accepts only Latin letters, digits and `, . : ! ? '`, so `;` or `’` sends the whole paragraph to the incremental path, which neither selects optimized breaks nor hyphenates implicitly; and `prepare` here (`paragraph_hyphen.rs:53–66`) refuses a word whose alphabetic prefix is followed by an apostrophe.

Vanilla hyphenates each UAX #29 word segment of the text between two break opportunities only when the segment is entirely alphabetic (`lab/typst-original/crates/typst-layout/src/inline/linebreak.rs:779–786`, `split_word_bounds`): `beautiful;` yields the segment `beautiful`, hyphenated; `king’s` and `don't` are one segment with an apostrophe between letters, not hyphenated; `kings’` yields `kings` and `’`, so `kings` is hyphenated. `;` and `’` add no break opportunity inside a space-delimited word (UAX #14 classes IS and QU). This is language (line breaking and hyphenation), not mechanics.

**Decided behavior.** In a hyphenated word, the alphabetic prefix may be followed by letters and apostrophes (`'` or `’`) and then by terminal punctuation `. , : ; ! ?` or apostrophes. When letters follow an apostrophe inside the word, the word is prepared without hyphenation candidates; otherwise the prefix is hyphenated as before. This supersedes, for apostrophes only, the earlier rule of this owner that internal apostrophes keep the fallback; mixed intra-word styles and other punctuation still refuse.

**After.** Product built from the staged index of branch `claude/par-punctuation` on base `28a9cd68bc` (exported with `git checkout-index`), release binary SHA-256 `083d6f9112ecaf5f52d6d8874a3603c21221c2c0d95fb421e741fb3331a94cc6`; changed files: `01_core/src/compiler/layout/{paragraph_hyphen,paragraph_prepare}.rs` and their two owners. All six probes (justified, `hyphenate: false`, optimized with hyphenation, inside `rect(width: 100pt)`, apostrophes and semicolons with hyphenation, narrow page) match vanilla to 0.01pt; at base four differed. Upstream suite runner `lab/results/grid-headers-package-2026-11-26/up2.py` run on 2026-12-22 between 15:31:04 and 15:32:30 (UTC−3): no section changed class or pixel count against base (1262 match, 891 visual, 123 near); the suite's justified paragraphs with `;` or `’` sit in grid cells, which the certified selection still refuses. RED→GREEN: `semicolons_and_apostrophes_follow_the_word_segments_of_vanilla` here and `semicolon_and_typographic_apostrophe_join_the_latin_subset` in `paragraph_prepare.rs`; the earlier refusal case `repre'sentação` became `repre-sentação`, since an internal apostrophe no longer refuses.

Approved on 2026-12-22 (“Pontuação ; e ’”): vanilla-parity correction of the certified preparation and hyphenation of words with a semicolon or an apostrophe, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Forced-break fields in prepared literals (2026-12-22)

The `Prepared` literals here also set `breaks: Vec::new()` and `forced_end: false`, the fields added by `00_nucleo/prompts/core/compiler/layout/paragraph_prepare.md` (section “Forced line breaks (2026-12-22)”); selection itself is unchanged.

Approved on 2026-12-22 (“Quebra forçada”): vanilla-parity correction of line selection in certified paragraphs with forced line breaks, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Justified forced line breaks (2026-12-23)

The optimized search prices the last line of a `Some(true)` segment as `paragraph_select` does. Prepared literals set `forced_end: None`.

Measurement, vanilla source and the full decision are in `00_nucleo/prompts/core/compiler/layout/paragraph_plan.md` (section “Justified forced line breaks (2026-12-23)”).

Approved on 2026-12-23 (“Siga com a quebra justificada no layout”): vanilla-parity correction of line selection in certified paragraphs with justified forced line breaks, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

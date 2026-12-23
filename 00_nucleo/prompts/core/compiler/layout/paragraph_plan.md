# L0 — paragraph_plan
Hash do Código: d9b64278

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/paragraph-bidi-origin.toml sha256:a4a76bdb3fa5069232468af724106217bcd1dc85231c9d2cf54b4da69e241425
- 00_nucleo/prompts/_nuclei/paragraph-costs.toml sha256:d6c54bdd10c4ee5884a9a46bbdabaad3ffdea3aa0e4ad905411f6b43d1b6286b
- 00_nucleo/prompts/_nuclei/paragraph-line-products.toml sha256:9e606cf207ae72ade678378bb4fe6c0aa4d1daa77b9c8fc2817b7c2afd4c8ea6
- 00_nucleo/prompts/_nuclei/paragraph-product-reuse.toml sha256:69dd4f797e17336227f56e038f9d833a0c6eff81bfc8e6beef4cf268fec27430
- 00_nucleo/prompts/_nuclei/paragraph-selection.toml sha256:7cea0505e4f98de6425e650b3617635e6d6baa3646b1cf8572d930c9b282b4dd




**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/paragraph_plan.rs`
**Architecture:** ADR-0107/0108/0109/0127/0129/0130.

### Evidence before specification

`lab/results/construction/diagnostics/correcao-seletores-paragrafo-2026-09-28/before-pdf/resultados.json` records 32 inputs, state in initial.json/before/, at historical pin `9f2b6e8715237cb086899a42873660fe744622e8`. At 140pt/margin 8, Simple/Optimized choose different eta placement; justified 240pt Optimized shrinks spaces. Tekt discards strategy (`eval/rules.rs:3070-3100`, `stdlib/structural/par.rs:131-150`, `text.rs:41`, `word_layout.rs:29`); pinned inline/mod.rs:194-196 resolves auto from justification and linebreak raw_ratio/raw_cost plus model/par Limits::SPACING_DEFAULT define shrink/costs. Adjacent styles/Literal edges/opaque content are separate probes. This establishes observed syntax/geometry, not intent. Original preparation scope-outs explain deferred implementation but are superseded only within certified preparation below.

multi-before/resultados.json preserves two-paragraphs source/binary/provenance: both outputs have eight physical lines, but first Tekt segment remains greedy; ten XML groups versus eight vanilla groups are not ten lines.

`lab/results/construction/diagnostics/correcao-hifenizacao-global-2026-09-28/before-pdf/` measures 67 inputs against historical vanilla `9f2b6e8715237cb086899a42873660fe744622e8`; initial.json/before/proveniencia.json preserve state/binaries/sources/commands. paragraph_prepare.rs:80-94 refuses true policy; paragraph_select.rs:66 only considers word ends; paragraph_plan.rs:18 selects transported strategy; break_selection.rs:41-66 hyphenates only local overflow. Pinned inline/linebreak.rs:170-209 uses same greedy candidates,`:626-684` penalizes 135*(1+0.15*(max(5-left,0)+max(5-right,0))) per hyphen plus 135 on consecutive lines; shaping.rs:583-635 draws '-' while preserving SHY for copy. Behavior/contracts do not establish historical intent.

Initial after-pdf has matching breaks but justified hyphen lines 2.1252pt short: en-140-optimized-True ex- x 115.26..132 versus 117.385197..134.1252. Pinned inline/line.rs:518-526 adds overhang only to emission remainder,`:708-709` uses 0.55 for '-' or SHY and text/mod.rs:391-393 defaults true. This supports emitted right-overhang, never changed cost/selection.

correcao-custos-paragrafo-2026-09-28/before-pdf records 66 inputs/state in initial.json/before/ against historical pin `9f2b6e8715237cb086899a42873660fe744622e8`; exact errors/spans including accepted negatives are in vanilla stderr. Pinned text/mod.rs:1507-1564 validates Dictionary/Ratio-per-field/partial composition; inline/mod.rs:240 reads shared costs, not each fragment; linebreak.rs:29-30,961-962 applies 135/100 ratio defaults. Tekt discarded costs in eval/constructor and used fixed selectors. after-first-resultados.json/proveniencia.json isolates restore/inline failures among valid inputs: preparation refused newly transported glyph-neutral costs while whole Styled factoring already occurs before Par. This refutes blanket channel refusal without promoting partial fragments to shared scope or changing phase.

`lab/results/construction/diagnostics/correcao-viuvas-orfas-2026-09-28/{before-pdf,before-extra}/` preserves 78 inputs/24 controls/full state in initial.json/before/ at historical vanilla `9f2b6e8715237cb086899a42873660fe744622e8`. page-65-100%-0%-False gives 3+1 Tekt versus 2+2 vanilla; zero costs match and tiny/large-positive retain protection. Pinned `flow/collect.rs:196-229` enables strictly-positive first-two/last-two and whole-three-line grouping; `flow/distribute.rs:343-364` advances only if required group fits next region. Emit previously progressed line by line. Distribution of words/lines in regions is language, not copied Frame/Child structure or inferred old-scope intent.

core-first.log records three Metadata/State/Func single-line-adjacency invisibility failures after default preparation changed plain_text observation. Existing controls require invisible-content invariance, not promotion of all one-line paragraphs; regional protection needs at least two selected lines.

first-round/acceptance.json records 14 failures among 397 cases: negative/native/empty-fold/restore/plain-disabled and lexical regressions plan before integral Styled entry, reading outer costs/font/leading. paragraph_plan admits default Simple before descent, prepare restores Styled chain, Sequence reopens only final substantive sibling; terminal-break leaves 3+1 because Pagebreak is last. This refutes early admission, not permission to promote partial fragment as shared scope. second-round/acceptance.json has four failures: additional-scopes/positive-first (added after implementation without Tekt baseline) and costs/restore/overhang/restore; positive-middle matches. Integral wrapper before Parbreak stayed suppressed because new guard recognized only Pagebreak.

`lab/results/construction/diagnostics/paragrafo-tracking-global-2026-09-29/focused-before/results.json` measures eight tracking 0/±0.2/1pt Simple/Optimized combinations with state/sources/pinned binaries in initial.json; Tekt chooses 10+2/9+3 words versus vanilla 7+5/6+6 while no-tracking-baseline.json matches. paragraph_prepare.rs:78-95 rejects any Some(tracking), even 0, skipping selectors/regional protection. Same divergence after extension would refute the inference; no intent claimed.

`lab/results/construction/diagnostics/paragrafo-tracking-hifenizacao-2026-09-30/{before,after-third,after-second}/results.json` records explicit 0 hyphenation divergence before and four 100/140pt Simple/Optimized matching text/pages/order/boxes afterwards (<0.001pt). Nonzero still differs by 0.2/1pt/new breaks; adding interval at every cut fixes some and breaks others. Pinned inline/shaping.rs:546-571 retains safe-cut glyphs or reshapes; current FontMetrics lacks that signal. Future safe-cut-aware shaping, not prefix hardcode, can refute the limitation.

`lab/results/construction/diagnostics/bidi-contexto-2026-10-05/{probe.json.gz,initial.json.gz,inventory.json}` refutes isolated 456 789 resolution and preserves source/state/binaries. Human ratification of immutable API/three optional fields is manifest 1ae7513e.

`lab/results/construction/diagnostics/fluxo-numerico-contextual-2026-10-08/` preserves bilateral single-string/for[#i] comparison and exact state. plain300.typ forms one gapless word from hundreds of adjacent Text fragments; prepare.rs:130-157 joins correctly but regional_only&&lines.len()<2 falls back to fragment-wise word_layout.rs:27-47, unlike pinned inline/collect.rs:275-298 aggregation. Single string remains one line both; loop breaks only Tekt. This is behavior, not intent.

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

## Exclusive ownership and current contract

Layer L1. Sole consumer: `01_core/src/compiler/layout/paragraph_plan.rs`. Privately coordinate strategy resolution from lexical chain and delegate prepare/select/emit to canonical descendants (`00_nucleo/prompts/core/compiler/layout/paragraph_prepare.md`, `00_nucleo/prompts/core/compiler/layout/paragraph_select.md`, `00_nucleo/prompts/core/compiler/layout/paragraph_hyphen.md` and `00_nucleo/prompts/core/compiler/layout/paragraph_emit.md`). Expose private strategy/try_layout/try_parts. Prepare only at material-empty line start, finite positive width with certified geometry, no excluded columns/cells/floats/smallcaps. Failure changes no state. Existing set par(justify:true) partial-support warning remains factual; add no speculative warning or promise for refused content.

Isolated Text may try; Sequence tries entire set before sibling descent and suppresses fragment retries after integral refusal; Par tries complete body inside its scope. Restore private guard and checkpoint it for causal rollback. Source/ContextBlock refinements and all Latin/typographic/width/tracking/hyphen/RTL certificates belong to prepare owner; incomplete UAX14/objects/variable-width/custom-limits/incremental contexts stay fallback, never partial emission.

For borrowed parts, split only immediate-level explicit Parbreak. Certify every segment before any emission, with Empty/Space/SpaceFromNewline-only segments neutral. Plan/emit each nonempty segment and invoke parbreak between them. Opaque content anywhere rejects entire global attempt. Strategy/font-size/width remain exterior-scope constants.

If any Word has candidates, select through paragraph_hyphen and emit through paragraph_emit; otherwise retain prior certified word-end selector. The existing Simple route allows hyphenation at line origin for these admitted inputs. Under the shared strategy rule, omission and Auto select Simple when justification is false. All segments remain certified before first emission.

Resolve private LineCosts once from shared entry chain and pass to both selectors; ranges/emission stay unchanged. `00_nucleo/prompts/core/compiler/text_costs.md` exclusively owns cast/component transport/shared resolution. Shared hyphenation/runt are effective; widow/orphan only within independently certified regional subset. Partial-fragment costs do not override shared costs. Only four validated cost channels are glyph-neutral in prepare whitelist, recognized via private is_channel/FIELDS; integral Styles remains realization-factored before Par, never manually promoted from partial fragment. Preserve defaults, no glyph-based inferred cost/word boundary/extra space.

`00_nucleo/prompts/core/compiler/layout/paragraph_pagination.md` exclusively certifies vertical geometry/groups/regional admission from already-selected ranges, without reselection/glyph emission/duplicate new_page. Initial scope is prepared uniform vertical metrics/zero baseline offset/constant paginated geometry, outside columns/cells/subframes/notes/floats/active regional transaction; refused contexts retain fallback. Full certification precedes emission. Initial size/edges/leading match exterior, bold/italic allowed when metrics equal, finite nonnegative top/descent/leading. Later same-size/leading mixed-face certificate refines only edge uniformity as specified by that owner. Auto bounds need no protection; honor initial baseline/block collapse before real need versus page_bottom_limit. Next-region capacity uses next physical-page resolved margins; advance only with material now and group fitting there. Too-tall groups use ordinary progress/full content, never a new_page loop.

Private text_costs resolves widow/orphan independently of hyphenation/runt via FIELDS, default Ratio 1 and strict>0. Resolve strategy under the paragraph-selection nucleus. The implicit regional guard below is an admission decision after strategy resolution. Preserve justification/carriers/terminal-open line/boundaries/lexical restore; do not apply incomplete protection to notes/columns.

The [2026-11-24 comparison](../../../../diagnostics/prompt-review-after-adr-consolidation-2026-11-24.pt-BR.md)
at clean HEAD `3548bf20f95f27ad467dd1a592851bfcd0af9232` compares the four
linebreak settings through paged output. With justification enabled, omission,
`auto` and `optimized` agree and `simple` changes the first break in the
discriminating fixture. `paragraph_plan.rs:13–32` resolves strategy and
`:44–47` checks implicit regional admission.

For implicit strategy without justify/hyphenate true, certify/select but retain incremental path if every segment selects only one line. Explicit flags/previously admitted cases remain. Narrow exception: a fully certified single gapless word with no leading/internal gap, width exceeding budget and one selected line still emits prepared under regional_only; a terminal separator adds no internal break. Other single-line inputs keep fallback. Never introduce fragment-boundary breaks/change hyphenation or affect refused scopes.

When whole body/complete Parbreak segment has exactly one substantive Styled sibling, others Empty/Space/SpaceFromNewline, refuse exterior attempt and let style_scope enter normally; retry through existing dispatch inside correct scope. No anticipatory chain/style mutation, glyph-derived settings or half-emitted refused set; preserve inline partial override semantics.

Sequence boundary criterion (`00_nucleo/prompts/core/compiler/layout/sequence.md`): reopen attempt when next substantive sibling is Pagebreak or Parbreak and current line has no material, allowing current sibling to contain whole paragraph before explicit boundary. Existing material prefixes remain suppressed. Never reopen before inline/opaque generic sibling or alter block/note/column preflight/pagebreak dispatch. Integral certificate still covers whole paragraph; preserve restoration/disabled-ratio/lexical-corpus inputs and expected outputs, including four measured second-round cases.

Uniform tracking preserves static Simple/Optimized and reaches it only after integral prepare certification. Mixed/nonzero-tracking hyphenation retains full incremental fallback. Explicit tracking resolved exactly 0 may use certified static hyphen selector after the later measured exception, with no new default/phase; vertical regional certification remains independent.

Prepare hanging Shape after valid lexical entry and pass initial/continued form to candidate and no-candidate selectors. Keep uniform facades when shape is uniform, never swap strategy for hanging or emit partially refused input.

Ratified logical transport uses private Cursor, Arc input and exact spans prepared for the whole paragraph under certified lexical base before emission. Preserve visit-order offsets, not string matching. Sequence/Par create scope and nested Sequence inherits; checkpoint retains cursor/current span and subframe isolates/restores. Text supplies word/Literal-space subspans; Space consumes its segment even when weak; Linebreak consumes boundary; Word emits span only for exact untransformed text. Initial scope is incremental Simple outside generic cells/columns/subframes, without tracking/hyphenation/justification/smallcaps and Text newline/tab/language segmentation. Refused regions have None; old global preparation remains for no-context paragraphs. Certified RTL-base/RTL-character/opposite-override subset uses incremental without changing permitted breaks; explicitly selected Optimized is untouched. `00_nucleo/prompts/core/compiler/layout/bidi_origin.md` owns preparation/validation; each consumer performs only its own role. Uncertified constructors use None and read patterns `..`, preserving pinned origin transforms without broadening API/phase.

## Acceptance and limits

Internal parity follows continuous-flow ADR-0127 without new public contract/flag/phase. L0 before RED→GREEN/restricted reseal/valid owner graph. Strategies must differ under identical discriminating input with auto/lexical overrides; bilateral boxes 0.0005pt/physical baseline-grouped lines, intact text/strong-emph/Literal edges/adjacency/overlong/restoration/fallback, build/lint without violations. Multiple segments require all-before-emission tests and no XML-group physical-line inference.

RED→GREEN covers identical words 2+2 versus 3+1, whole-three protection, independently disabled orphan, too-large group, restoration and default without flag. Bilateral boxes/words/pages retain prior types/spans/fallback; XML groups do not count physical lines. Restricted owners/reseal/build/lint remain required. This supersedes old widow/orphan exclusion only inside measured certificates, not full algorithm/performance/parity.

Preserve Metadata/State/Func invisibility single-line fallback; gapless overlong for-loop must match vanilla line/text with short-word/space controls. Whole-wrapper deferral/reentry controls retain same restore/negative/native/empty/ratio inputs and expectations, without rewriting postimplementation-added-control provenance as baseline evidence. Uniform tracking/nonzero refusal and explicit 0-hyphen tests require whole-certificate bilateral text/pages/boxes with recorded state; future safe-cut shaping, never prefix hardcode, is needed to expand.

Require occurrence/UTF8/restoration/parbreak tests and bilateral wraps for logical transport. Tracking corrections require RED→GREEN, bilateral text/position/line controls for both directions/signed values and preserved LTR/uniform/terminal controls, error-free build/lint and restricted resealing; all other recorded limits stay open.

This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin1279707, under 12GiB/High8GiB/swap0/jobs1. No publication.


## Laboratory reusable single-line plans — 2026-11-12

Evidence first: subtree-layout-admission/receipt.json records exact frozen ELF,
UTC and source freeze-subtree. The 100-paragraph document prepares102 segments,
rejects both complete plans on every edit, and repeats incremental emission.
All outline plans likewise decline. subtree-native-phases records current layout
8.882ms versus vanilla layout-document1.341ms (instrumented elapsed, distinct
scopes), while CPU remains18.871ms versus3.641ms. This is mechanics; no inference
that single-line routing is a language requirement. Current plan.rs:209-217
explicitly rejects complete implicit one-line products after all preparation.

For this laboratory experiment, permit the already fully certified complete
single-line plans to use the same selected emission as explicit Simple. This
supersedes the implicit single-line fallback requirement only after all existing
preparation, whole-scope, width, style and effect gates succeed. Opaque content,
metadata, unknown calls/context effects, integral Styled deferral, bidi and region
refusals retain their routes. No partial speculative emission or phase move.

This is the reachability prerequisite for cross-compilation paragraph products,
not the result cache itself. RED must show the complete ordinary single-line
plan is rejected; GREEN must also compare its text/pages/word positions to the
original incremental path, including changed width, size, prefix and pagination.
Never redefine acceptance as plan hits. If geometry diverges, preserve evidence,
refine the certificate or discard the experiment. User waived laboratory gates;
no integration. Existing language regressions and lineage/build gates remain.


## Laboratory paragraph products — 2026-11-12

Evidence: subtree-layout-admission/receipt.json binds actual repeated preparation
and refusal counts; paragraph_prepare.rs:234–337 constructs the product using
current metrics; paragraph_emit.rs:30–57 places it using fresh region state.
subtree-validation/layout-boundary-audit.json binds source identities and limits.
This is a mechanics experiment; user waived lab approvals, no integration.


Use the paragraph_session owner for an optional exact request/lookup/store around the existing complete prepare/select operation in try_parts. Product holds Prepared, selected Line ranges and optional prepared hyphen lines in Arc; keep selection under this owner and fresh emission. Reuse pure products for all admitted segments only after full-set admission. Request failure remains cold preparation. Ordinary single-line route follows the new reachability experiment above, subject to geometry refutation.

Route-test correction: Layouter::new's legacy size argument is ignored
(mod.rs:974); set StyleDelta.size explicitly so10/18pt cases really differ.
Earlier geometry GREEN certified default size only; preserve its receipt.


## Full-suite refutation and adjacency certificate

Evidence: paragraph-validation/invisibility-core-all-before-connection.log
records8435 passes and three unchanged metadata/state/function invisibility
failures. With adjacent Text atoms, the new implicit single-line plan joins
"X"+"Y" into "XY", while the opaque route still yields plain_text "X Y".
This is an observable regression, not permission to weaken those tests.

Refine only the experimental expansion: when the old implicit regional-only
rule would reject all-single-line/nonoverlong plans, accept only if every
nonempty segment's original typed atom boundaries are certified preserved.
Otherwise keep the original full incremental fallback before emission. Existing
explicit strategies, multiline cases and overlong exceptions remain unchanged.
Record the pure certificate on each product from the original segment; cache
hits reuse it only under the exact typed input key. This is a general adjacency
condition, without fixture names/phrases/counts or source-value special cases.


## Laboratory direct-body and context product reuse — 2026-11-13

Evidence before decision: paragraph-layout-boundaries/receipt.json, bound to
freeze-paragraph, records60 refused try_parts calls but78 try_layout calls
(72 accepted) on each outline compilation. The older statement that all outline
plans refuse applied only to try_parts and is superseded by this wider census.
paragraph-native-phases/summary.json records29.509ms elapsed inside context
preparation, not exclusive CPU or a promised saving. paragraph_plan.rs:89-136
prepares/selects the direct body without using the product session;
context_stabilization.rs:923 constructs compilation-local metrics without it.
This is execution mechanics, not a new language rule. No gain is claimed until
paired release measurement. User permits laboratory work; no integration.

Use the same exact bounded request and product in try_layout as in try_parts,
without broadening admission or changing its implicit single-line rejection.
Factor unchanged pure selection/product construction into a private helper
owned here, used by both routes. Request uses body as a one-element slice;
prepare(body) and prepare_parts([body]) have identical collect/finish semantics.
To obtain the existing post-start shape before a hit, temporarily clone only
paragraph_indent, call its existing start, create request, and restore that
state before actual preparation. start_chain mutates only spec (indent.rs:242–265);
no whole Layouter checkpoint or speculative emission. Failed prepare preserves
its old state. After successful preparation or hit, call existing start normally,
use current regional-only rule and fresh emit. Keep all Styled/region/bidi/refusal
rules, implicit single-line fallback and current margin/position/pagination.


## Laboratory independent paragraph fallback — 2026-11-13

Evidence before decision: paragraph-boundary-audit/receipt.json/finding.json binds
freeze-snapshot-share, exact nominal source and libraries. The original observer
has99hits; appended suffix has100hits, but the nominal census refuses both
try_parts routes. paragraph_prepare.rs:142-150 refuses underscore; this owner's
try_parts:222-225 abandons the whole vector at any failed preparation. An extra
parbreak before the suffix does not help. The hits therefore coexist with full
incremental re-emission. Deep-stack sampling attributes38.6% inclusive presence
to legacy layout, not exclusive CPU or a promised saving. Keep the benchmark
unchanged. The user permits lab experiments without approval; no integration.

Allow a complete mixed plan only for ordinary unplanned paginated text. Classify
every real top-level Parbreak-delimited segment before first emission as empty,
prepared product, or existing incremental text fallback. Failed prepare may use
fallback only when the existing bounded preserves_atom_boundaries certificate
proves closed Source/Sequence/text/space/newline atoms and intact adjacency.
Unknown/opaque elements, nested breaks, effects, Styled/operational carriers and
failed certificates still refuse the entire plan before emission. Do not widen
the Latin alphabet or special-case markers/strings/fixtures/counts. Require at
least one prepared product; all-fallback input keeps the original outer route.

Keep width/style/strategy/region/bidi checks. Mixed plans are forbidden under an
active physical page-running pass or HTML marker capture; no source route may be
skipped. Keep the old implicit single-line gate and require atom preservation on
every prepared segment of a mixed plan. Full-set admission precedes emission:
the unchanged paragraph-product-reuse nucleus still requires whole-plan proof.
There is no speculative prefix paint or arbitrary partial-inline preparation.

Emit prepared products through existing paragraph_emit. For a fallback segment,
call the existing sequence layout with paragraph planning suppressed and restore
the flag afterward. It owns one complete real paragraph. Use existing parbreak
exactly once between segments. Preserve current geometry, spacing, indent,
styles, origins, diagnostics and region transitions. Products remain only cached
preparation/selection; placement and unsupported paragraph work stay current.
No World/frame/callback retention, new public contract, mode or phase move.

Tests first: a prepared prefix followed by unpreparable scalar text must be
usable on a second layout, while text/pages/word coordinates match the forced
old incremental route at changed widths/sizes and pagination. The route assertion
must fail at runtime before implementation. Opaque-symbol and unsafe-adjacent
fallbacks must refuse before paint. Keep old invisibility/adjacency/scope/bidi/
indent/physical tests unchanged. Run full core/infra, strict gates, exact nominal
marker/census/paired CPU and PDF/watch/font controls. Geometry differences refute
the admission; refine or reject rather than weaken expectations. No claim of
complete retained-layout reuse, broad language parity or speed before measurement.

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

Initialize a fresh owned paint identity for each newly selected immutable Product. Route accepted products through the emission owner with that identity. Existing whole-plan/fallback/semantic gates remain; never manufacture stable identity from text alone.

Unit GREEN4 and actual parts/direct pipeline RED0pass2fail are preserved before-pipeline-connection. Product owns a fresh paint identity and a once-computed no-highlight certificate across its prepared/hyphenated fragments. Product-aware wrappers retain old emission facades as the refused path; keep the exact first-word/cold-tail/flush order.

Real pipeline GREEN6 is recorded in wired-green. Before full validation add tests for every representable admission guard, current lexical tracking/language/anchors, horizontal offset, oversized products, eviction budgets and retained identity lifetime. The once-computed certificate must require nonempty words/fragments, so every admitted tail executes at least one text emission. Refuse empty retained outputs and post-emission cursor-y changes; no extra behavior is authorized for future emitter side effects.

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

Return the optional witness only to source sequence planning when eligible.
Incremental paths, failed planning and later segments cannot inherit it.

## Quote context across planning

Preparation may advance the layouter's smart quote context (see
`paragraph_prepare`). `try_layout` and the multi-part planner save the context
before preparing and restore it whenever they return `false`, so the
incremental fallback resolves the same quotes again from the same state. Every
segment after the first starts from a reset context, as its emission follows a
paragraph break. A planned segment that resolved quotes records the context it
reached, and its emission installs that context; incremental segments observe
their content live. The product cache keeps rejecting smart quotes.

Approved on 2026-11-26 (“Aprovo A–B”): `00_nucleo/diagnostics/text-runs-package-2026-11-26.pt-BR.md`

## Per-segment first-line shape (2026-12-12)

A planned scope selects every parbreak-separated segment ahead of dispatch.
The first material segment keeps the shape from its scope start. Every later
material segment follows a paragraph inside the same scope. Without the
bibliography escape, it is now selected with
`paragraph_indent::following_shape`: the consecutive first-line indent of
`00_nucleo/prompts/core/compiler/layout/paragraph_indent.md` on its first
line and the scope's hanging indent on its continuations. With one shape for
all segments, a later paragraph's first line was chosen at the full width and
then shrunk at emission. The bibliography branch, selection strategies and
products are unchanged.

## Certified paragraphs in columns and sub-frames (2026-12-22)

**Measurement.** On 2026-12-22 between 12:20 and 12:57 (UTC−3), a diagnostic build of base `ce8968a67a` (clean tree) that printed each refusal of `options`, `prepare` and `defer_integral_styled` for paragraphs with `par.justify: true`, `text.hyphenate: true` or `par.linebreaks: "optimized"` was run on the 1021 upstream-suite sections classified `visual` or `near`: 52 sections showed a refusal; 22 of them only through `column_mode`, `page_columns`, `is_sub_frame` or `regions.cell` (`columns-balanced*`, `columns-separator*`, `issue-1825-rect-overflow`, `hyphenate`, `justify-knuth-story`, `text-lang-hyphenate`). Probes with page `width: 140pt, height: auto, margin: 10pt`, `text(10pt)`, `par(justify: true)` and a 19-word Latin paragraph, word coordinates from `pdftotext -bbox`, pinned vanilla against the base product: in `#columns(2)` vanilla 144.3 tall with 21 words, base 175.96 with 19 (other line breaks); in `rect(width: 90pt)` vanilla 115.06, base 128.14; in `box(width: 60pt)` vanilla 144.3, base 157.38; in `set page(columns: 2)` vanilla 144.3, base 175.96; in `block(width: 80pt)` both 105.06.

At base, `options` (`01_core/src/compiler/layout/paragraph_plan.rs:59–71`) refuses the certified selection in page columns, column mode, sub-frames and grid cells, so a justified or hyphenated paragraph there falls back to the incremental greedy path. Vanilla lays out every paragraph through the same `linebreak` (`lab/typst-original/crates/typst-layout/src/inline/linebreak.rs:152–160`, called from `inline/mod.rs:156`), whatever its container; the region width alone differs. This is language (where a paragraph breaks its lines), not mechanics.

**Decided behavior.** `options` no longer refuses column mode or page columns: a column is a region whose width is already the column width. In a sub-frame, the certified selection applies when the paragraph explicitly selects justification, hyphenation or a line-break strategy (`implicit_regional_only` is false); a plain paragraph in a sub-frame keeps the incremental path, because the certified emission does not yet report the natural width an auto-sized frame measures (with plain paragraphs in sub-frames, `circle-auto-sizing` and `grid-gutter-fr` regress). Grid cells keep the refusal: the cell transfer in `00_nucleo/prompts/core/compiler/layout/grid/cell_body.md` adds the text top edge only to `Text`, `TextShaped` and `TextSeparator`, so the hyphen the certified path emits as a `TextReplacement` would be raised by that edge (measured 6.58pt in `table(columns: (70pt, 50pt))`); that owner is outside this change. Floats, smallcaps, material on the line and a moved cursor keep their refusals.

**After.** Product built from the staged index of branch `claude/par-certified` on base `ce8968a67a` (exported with `git checkout-index`), release binary SHA-256 `1ff93ff2aeaf4d99b617c1f3d5099f5fc4e39551e74e5efd8b065976cf6c277b`; changed file: `01_core/src/compiler/layout/paragraph_plan.rs` and this owner. The probes in columns, `rect`, `box` and page columns now break lines at the same words as vanilla; in `#columns(2)` and `set page(columns: 2)` the auto page is 162.88 against vanilla 144.3 (base 175.96), a column-height difference outside paragraph selection. Upstream suite runner `lab/results/grid-headers-package-2026-11-26/up2.py` run on 2026-12-22 between 13:16:18 and 13:17:44 (UTC−3), against the base measured at 12:37 with the diagnostic build (stderr only): 1259 match (1255), 896 visual (900), 121 near (121), no section changed to a worse class; `columns-balanced`, `columns-balanced-leftover-4`, `columns-balanced-leftover-7` and `issue-1825-rect-overflow` became match, and six further column sections lost pixels (`columns-separator` from 1106 to 72). RED→GREEN: `certified_region_tests::columns_and_explicit_sub_frames_select_certified_breaks`.

Approved on 2026-12-22 (“Pacote 4: parágrafo”): vanilla-parity correction of line breaking of justified, hyphenated or optimized paragraphs in columns and sub-frames, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Certified paragraphs in grid cells (2026-12-22)

**Measurement.** Probes compiled on 2026-12-22 between 15:45 and 16:10 (UTC−3) with the pinned vanilla and the product of base `1b3d28fe12` (clean tree), word coordinates from `pdftotext -bbox` compared at 0.001pt, the criterion of `00_nucleo/prompts/_nuclei/layout/grid-cell-observables.toml` (`geometry-vector`): a 19-word Latin paragraph in `table(columns: (70pt, 50pt))` with `par(justify: true)`, and the same with `text(hyphenate: true)` and no justification: vanilla 23 and 22 words (hyphenated “eius-”, “do-”, “ali-”), base 17 and 17, unhyphenated and broken at other words; `grid(columns: (50pt, 50pt))` with English and Greek on an auto-width page matched already. With the cell refusal removed alone, the text broke as vanilla but each hyphen was drawn 6.58pt above its line.

At base `options` refuses the certified selection whenever `regions.cell` is set (`01_core/src/compiler/layout/paragraph_plan.rs:63`), a limit recorded in the section “Certified paragraphs in columns and sub-frames (2026-12-22)” of this owner because of the hyphen placement. The hyphen of a certified product is a `TextReplacement` (`paragraph_hyphen.rs:226`), and the cell transfer added the text top edge only to `Text`, `TextShaped` and `TextSeparator` (`grid/cell_body.rs:474–486`). Vanilla lays out a paragraph in a cell through the same `linebreak` as elsewhere (`lab/typst-original/crates/typst-layout/src/inline/linebreak.rs:152–160`), and a hyphen sits on its line's baseline. This is language (line breaks, hyphenation and glyph position), not mechanics.

**Decided behavior.** `options` no longer refuses grid cells; a cell is a sub-frame, so the sub-frame rule of this owner still applies (explicit justification, hyphenation or strategy). The cell transfer treats a `TextReplacement` whose items are all text carriers as text (`00_nucleo/prompts/core/compiler/layout/grid/cell_body.md`, section of the same date). This supersedes the cell limit of the earlier section of the same date.

**After.** Product built from the staged index of branch `claude/par-cells` on base `1b3d28fe12` (exported with `git checkout-index`), release binary SHA-256 `be998ebcc8eea25c06f363477543bd1cd098ca278ab456fe93a9b5dc17e4c991` (base `a52327c4032665d1f37db06b6f0b5de58d345cf7d5b7df40ba43ed76645ad1ea`); changed files: `01_core/src/compiler/layout/{paragraph_plan,grid/cell_body}.rs` and their two owners. The four cell probes (justified table cell, hyphenated table cell, and two English/Greek grid cells) match vanilla word for word at 0.001pt, and the six probes of the section “Semicolon and apostrophes (2026-12-22)” of `paragraph_hyphen.md` still match. Upstream suite runner run on 2026-12-22 between 16:30:36 and 16:31:46 (UTC−3): no section changed class or pixel count against base (1264 match, 885 visual, 127 near); the suite's hyphenated cells also hold non-Latin text or forced breaks, which the certified preparation still refuses (for `hyphenate`, the Greek `διαμερίσματα. \ λατρευτός` cell). RED→GREEN: `a_hyphen_in_a_cell_sits_on_its_line_baseline` in `grid/cell_body.rs` fails at base (no hyphen) and with only the cell refusal removed (hyphen 7.70pt above the first baseline).

Approved on 2026-12-22 (“Hífen nas células”): vanilla-parity correction of line breaking and hyphen placement of paragraphs in grid cells, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Forced line breaks in certified paragraphs (2026-12-22)

**Measurement.** Probes compiled on 2026-12-22 between 17:20 and 17:45 (UTC−3) with the pinned vanilla and the product of base `216e07986f` (release binary SHA-256 `c8a79de386b1af77970519d7e870a576809758a258eac31770ee735bec370ae6`, built from the same source), `text(10pt)`, word coordinates from `pdftotext -bbox` compared at 0.001pt. A 54-word English paragraph with one `\` after its 26th word, on pages `width:` 90, 110 and 130pt: with `par(justify: true)`, vanilla and base differ from the first lines on (at 130pt vanilla 67 words with hyphens “wish-”, base 64 with “daugh-”, “beau-”); with `linebreaks: "optimized"` they differ at 110 and 130pt; inside `rect(width: 100%)` with justification they differ at 90 and 130pt. The same paragraph without `\` matched in every case, and a 50pt block with `hyphenate: true` holding `representation. \ beautiful` (vanilla hyphenates “representa-”) did not. At base a `linebreak` is outside the certified preparation (`01_core/src/compiler/layout/paragraph_prepare.rs:257–291`, refused by the final arm), so the whole paragraph takes the incremental path, which breaks greedily and does not hyphenate an overlong word.

Vanilla treats a forced break as a mandatory breakpoint (`lab/typst-original/crates/typst-layout/src/inline/linebreak.rs:744–752`). The optimized search deactivates every earlier candidate at it, so no line spans it and each stretch between forced breaks is chosen on its own (`linebreak.rs:342–346`); the simple search ends the line there (`linebreak.rs:194`). The line it ends is not justified unless the break is `linebreak(justify: true)` (`line.rs:140–141`) and is priced like the last line of a paragraph: no badness when it needs no shrinking, plus the runt cost (`linebreak.rs:639–656`). First-line indent applies only to the paragraph's first line, and widow and orphan control count the lines of the whole paragraph. This is language (line breaks and hyphenation), not mechanics.

**Decided behavior.** The certified preparation accepts a non-justifying `linebreak` between two words, whether `justify` comes from the call or from `set linebreak`. Each stretch between forced breaks is selected by the existing selectors as a paragraph of its own; later stretches use the width of a non-first line. The selected lines join one product in order, so emission, pagination grouping and first-line indent see one paragraph, and the line ending at a forced break is emitted unjustified. A forced break at the start or end of the paragraph, two consecutive forced breaks, and `linebreak(justify: true)` keep the incremental path. The paragraph session does not cache these paragraphs.

**After.** Product built from the staged index of branch `claude/par-linebreak` on base `216e07986f` (exported with `git checkout-index`), release binary SHA-256 `9c9fff69832e67b50d4d1ff9d7930c3cd3443b0145fea860ec1c138ec5c62a6f`; changed files: `01_core/src/compiler/layout/{paragraph_plan,paragraph_prepare,paragraph_emit,paragraph_hyphen,paragraph_select,paragraph_select_bounded,paragraph_select_forward}.rs` and their seven owners. Every forced-break probe (justified, optimized and inside `rect` at three widths, ragged, hyphenated, with first-line and hanging indent, a hyphenated 50pt block, two consecutive breaks) matches vanilla word for word at 0.001pt, except `linebreak(justify: true)`, which keeps the incremental path and its difference; the Greek, Russian, grid-cell and punctuation probes of the earlier packages still match. Upstream suite runner run on 2026-12-22 between 18:23:01 and 18:24:21 (UTC−3): only `hyphenate` changed, from visual to match (1265 match, 884 visual, 127 near). RED→GREEN: `a_forced_break_splits_selection_and_marks_the_line_it_ends` here does not build at base (no `breaks` or `forced_end`) and passes after; `layout_elements_take_declarations` in `04_wiring/tests/language_and_export_contract.rs` caught a first version that ignored `set linebreak(justify: true)`.

Approved on 2026-12-22 (“Quebra forçada”): vanilla-parity correction of line selection in certified paragraphs with forced line breaks, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Justified forced line breaks (2026-12-23)

**Measurement.** Probes compiled on 2026-12-23 between 11:35 and 11:40 (UTC−3) with the pinned vanilla and the product of base `68a9be3c27` (release binary SHA-256 `8b154a17f7c0956344bd8b13199726f1748e3c77011eb930ffc8178bbf18b85a`, built from a clean worktree at that commit), `text(10pt, lang: "en")`, word coordinates from `pdftotext -bbox` compared at 0.001pt. Two English sentences joined by `linebreak(justify: true)`, on pages `width:` 110, 125, 140, 160, 185 and 210pt: with `par(justify: true)` the base differs from vanilla at every width but 210pt; with `linebreaks: "optimized"` it differs at 110, 125, 140 and 185pt; with the default greedy search, with or without `hyphenate: true`, all widths match. At base the certified preparation refuses a justifying break (`01_core/src/compiler/layout/paragraph_prepare.rs`, `collect`), so the whole paragraph takes the incremental path, which justifies the line but breaks greedily.

Vanilla puts U+2028 in the text for a justifying break (`lab/typst-original/crates/typst-layout/src/inline/collect.rs:235`). It is a mandatory breakpoint like the ordinary forced break. The line it ends is justified whether or not the paragraph is (`line.rs:140–141`). The optimized search therefore prices that line with the full cubic badness when it is underfull, keeps the runt cost of a single unbreakable word, and keeps the paragraph's own minimum ratio, so without `par(justify: true)` an overfull line is still refused (`linebreak.rs:630–656`, `:955–957`). This is language (line breaks), not mechanics.

**Decided behavior.** This replaces the exclusion of `linebreak(justify: true)` stated in “Forced line breaks in certified paragraphs (2026-12-22)”. The certified preparation accepts both kinds of forced break between two words. `Prepared.breaks` records whether each break justifies, and `Prepared.forced_end` is `None` for an ordinary line and `Some(justify)` for a segment or selected line that ends at a forced break. The optimized selectors price the last line of a segment with `Some(true)` as a justified line: cubic badness when underfull, plus the runt cost when it holds one unbreakable unit. Emission justifies that line and leaves a `Some(false)` line unjustified. The greedy search is unchanged. A forced break at the start or end of the paragraph and two consecutive forced breaks keep the incremental path.

**After.** Product built from the staged index on base `68a9be3c27` (exported with `git checkout-index`), release binary SHA-256 `63ad98696c0a5ab66afabe7a826a0e2b30298eed285cc0d383151b9ac9964bdd`; changed files: `01_core/src/compiler/layout/{paragraph_plan,paragraph_prepare,paragraph_emit,paragraph_hyphen,paragraph_select,paragraph_select_bounded,paragraph_select_forward}.rs` and their seven owners. The 47 justified-break probes (the two sentences at six widths in four modes, `set linebreak(justify: true)`, mixed and consecutive justified lines, a single-word line, and variants inside `rect`, `columns`, with first-line and hanging indent) match vanilla word for word at 0.001pt. Upstream suite runner on 2026-12-23 between 12:05:21 and 12:07:25 (UTC−3), base then product: only `linebreak-manual-justified` changed, from visual to match (1294 → 1295 match, 857 → 856 visual, 125 near). RED→GREEN: `a_justifying_break_prices_the_line_it_ends_as_justified` here fails at base (lines of 4, 1 and 1 words where 3, 2 and 1 are expected; the non-justifying control passes) and passes after.

Approved on 2026-12-23 (“Siga com a quebra justificada no layout”): vanilla-parity correction of line selection in certified paragraphs with justified forced line breaks, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

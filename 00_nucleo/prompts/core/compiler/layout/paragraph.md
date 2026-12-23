# L0 — paragraph
Hash do Código: 62ed9d9c




**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/paragraph.rs`


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/layout/prepared-text-carriers.toml sha256:447289c8c45df27081c71b98e7aa32b1fbaab3883018f585540285e658122090
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/layout/text-segment-scope.toml sha256:68203377765579bc29327c7d8fded6f4f831d11682b6b7c9abbf2dbf65b28bad
- 00_nucleo/prompts/_nuclei/layout/text-separators.toml sha256:88391e330334a2221170109c82b5dbf1fb60c4d2f6e2660e732df24b67554d9f
- 00_nucleo/prompts/_nuclei/paragraph-bidi-origin.toml sha256:a4a76bdb3fa5069232468af724106217bcd1dc85231c9d2cf54b4da69e241425
- 00_nucleo/prompts/_nuclei/paragraph-composition.toml sha256:ace259e7d5754e74aba13c5ee64698b7d296f51b8905fc17dbe8b62ee1f01564
- 00_nucleo/prompts/_nuclei/paragraph-selection.toml sha256:7cea0505e4f98de6425e650b3617635e6d6baa3646b1cf8572d930c9b282b4dd


## Evidence before specification

`lab/results/construction/diagnostics/correcao-composicao-paragrafos-2026-09-28/` before-pdf 34, initial/before and empty-details/results.json distinguish physical line closure/justification, Par versus inline flow, empty body versus Text("") virtual edges and style restoration. Historical oracle 9f2b6e871 measurements are snapshot-specific, not current `bd5ebec285505889e8ff1d4f68804ab147a699f3` certification. Mechanics may diverge; text/geometry/morphology/diagnostics govern. Full former clauses/measurements remain in `lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/compiler/layout/paragraph.md`.

Selector before/after evidence and strategy-red/strategy-green show that an initial FixedMetrics fixture had the same optimum as greedy. The discriminating replacement uses lengths [1,5,2,7,5,2,1,7,9,9,6,6,1,3,3] at 124pt; bilateral Noto Sans evidence is independent. core-first.log refutes an open-prefix rollback fixture: FlowSuffixCheckpoint restores by length, not drained current_line items. Hyphenation-at-origin probes compare break_selection.rs:18 and pinned linebreak.rs:170-209. correcao-auto-proximas-2026-09-29 core-tests/green-paragraph distinguish standalone Text-empty from Par's virtual branch and explicit empty-Par terminal spacing after confirmed material.

Direction tree-state/first-candidate probes distinguish initial newline Space from a substantive producer. Ratified logical transport and Source approvals precede their bounded changes. `lab/results/construction/diagnostics/bidi-contexto-2026-10-05/{probe.json.gz,initial.json.gz,inventory.json}` refutes isolated 456 789 resolution and preserves source/state/binaries. Human ratification of immutable API/three optional fields is manifest 1ae7513e.

`lab/results/construction/diagnostics/transformacoes-2026-10-14/scope-tail-before/results.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, dirty tree/UTC/status/diffstat/source/binary hashes against historical pin 9f2b6e871; block-par-spacing-after/block-par-extra-after refute run-size consensus (one 18pt wrapper differs from two adjacent 18pt wrappers). sequence.rs:196-245 closes in exterior chain while paragraph.rs:12-90 already finds lexical common ancestor; pinned flow/collect.rs:129-145 resolves shared style before spacing. Tail after 1fr spills despite fitting, Styled18 height is wrong, explicit Linebreak overflows; cursor.rs:127-135 rejects exact bound, fractional_preflight.rs:170-211 separately measures nodes/direct Text correction. Source/L0 before-edit.json.gz and wrap/font 8-18/Strong/sibling/Align/column probes support whole-segment measurement, not copied Rust/bytes or universal too-tall-tail parity.

`lab/results/construction/diagnostics/transformacoes-2026-10-14/prefix-nesting-before/results.json.gz` preserves same HEAD/uncommitted state/status/stat/UTC/source/binary/historical pin. Multiword21 gains page/line leading, par40/8-fill gains page, OUTER18/INNER8 shifts BODY/upshrinks auto page. fractional_preflight.rs:151-171 refuses multiline; word_layout.rs:49 closes in local style; line_commit.rs:398-480 uses it for floor/leading/predicted top; sequence.rs:239 refuses partial closure and missing prior chain uses spacing 8. Pinned flow/collect.rs:129-145,179-214 resolves shared trunk/spacing/leading, each frame contributing geometry. These are language text/geometry/pages without buffer/algorithm/byte or historical-intent obligation.

scope-tail-after-first/scope-tail-refutators and scope-tail-layout-final-candidate.log distinguish admitted first fragment, single-line versus multiline, already closed lines and separators falsely counted as baselines. followup-architecture.log exposes text_frame_bottom wildcard refusal.

`lab/results/construction/diagnostics/tekt-v16-paragraph-2026-10-17/` before.json.gz, before-measurement.json.gz/reference.json record exact dirty HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC/status/diffstat, sources/L0/config/binaries/font and 18 bilateral cases/36 runs. Source-wrapped Empty Par loses spacing while Text-empty already matches. first-candidate proves Source projection insufficient: styled-empty margins still lose 7.2pt. supplement/refuters/edges add size 8/18, terminal/consecutive/only-empty/explicit-zero-negative-spacing and Box/Block cases; pinned par.rs:212-225 and distribute.rs:244-260 separate above/below strength. empty-fonts/descents/fallback-before receipts refute exterior metrics and maximum-sibling fallback: the last empty Text supplies local style, as pinned line.rs:311-315,224-228,559-568 measures. All retain state/time/hash provenance; no historical intent or byte equivalence is inferred.

Current prepared-text-carrier evidence precedes transparent certification only; its identity projection does not admit opaque nodes. TS1 full-size manifest `771f5fd3d36545eb4b4fb7f0c0f2c91061470d1f010fc9a887b001a636d8feba` is approved for bounded implementation/tests under 12GiB/zero swap, no release/merge/push; separate equality/RG1 is not closed.

Bilateral probes/exact state in `lab/results/construction/diagnostics/identidade-hifen-discricionario-2026-09-28/initial.json` and before/ measure U+002D versus SHY with coincident geometry in eight controls. This consumer's FrameItem traversal is archived in approved-before/. The owner confirmed `00_nucleo/prompts/core/entities/layout_types.md`.

AST spans, patterns/guards/bodies and complements were checked before code. `lab/results/construction/diagnostics/tekt-frame-items-2026-10-16/before.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC, sources/L0/configuration, hashes, status and git diff HEAD --stat. classification.json records 70 cases/complements across 26 owners using pinned CI-parser tree. Relevant L0 clauses were read with source; this proposes neither new architecture nor inferred upstream intent. Rust patterns/exhaustiveness are mechanics; product semantics/morphology/geometry/effects/diagnostics remain unchanged.

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

## Exclusive ownership and current contract

Own paginated Content::Par realization, pure shared text-scope/direction certification, lexical segment closure and certified isolated geometry measurement. Hub storage is `00_nucleo/prompts/core/compiler/layout/mod.md`; prepare/select/emit algorithms retain their own owners. Close prior flow with parbreak, try paragraph_plan on whole nonempty body before fallback, and close final material line under active chain with parbreak, arming terminal_paragraph_line only afterward. Repeated nonmaterial Parbreak does not invent a line. Empty classified body is handled virtually and not emitted again; Text-empty outside Par retains its own contract. Test Par true/simple hyphenation from origin preserves every character/distinct baselines, without moving cut algorithms here.

Source-transparent private ParagraphBody projection has Empty, Space, Text(&str), Sequence(&[Content]), Styled(&StyledContent), Par and Opaque. One exhaustive Content match owns admission: Source recurses only body, Space/SpaceFromNewline share Space, all other unsupported variants enumerate Opaque without executing callbacks. is_paragraph accepts only Par through existing Styled/Source, never promotes Sequence/Strong/Emph/Located/Realized/ShowRecipe. is_empty_body preserves existing all quantifier/Styled recursion. empty_text_style replaces the former boolean: return Option<StyleChain> of the last empty Text occurrence in ordered Sequence, pushing Styled's actual Styles; Source is transparent. Empty/Space/Par/Opaque/material Text supply no strut. Every projection/predicate is exhaustive, with intentional V19 shared-policy notes; no if-let/matches/suppression to hide V16. Future Content requires projection decision, future ParagraphBody requires all three predicates. Do not alter other owner formulas/certificates through this projection.

The final empty-Par protocol supersedes earlier initial weak-spacing accumulation/removal only for this branch. Treat Empty Par as zero-height causal unit, or a virtual Text-empty frame. Drop above only at empty initial flow; after a causal unit collapse weak above with pending weak margin by max; strong Block margin wins, including zero. New end is prior anchor+admitted gap+virtual height once. Install cursor_y/prev_line_baseline, zero preceding descent, publish last_block_descent_y and flow witness, reserve only own spacing in prev_block_below_pending, preserving block_chain_active/prev_margin_is_parbreak. initial_baseline_pending=false because height is known even without ink. Clear empty_paragraph_weak_spacing: no terminal margin is preapplied. Cursor's existing block-chain admission resolves following above/top once. Do not modify Cursor/Finish/checkpoint/hub or add state for this correction. Material-body formulas, Text-empty outside Par, callbacks/font/bidi/regions/strong margins/hidden content remain unchanged.

For virtual Text-empty resolve the last occurrence's TextStyle and text_edges once, including baseline_offset; top and descent are nonnegative and sum once. No empty Text means zero virtual height/no font lookup. No ink/effects/Location/new callbacks. Do not use max across siblings or resolve discarded styles. Preserve end/margins protocol. `spacing_for_size(chain,size)` resolves Length or canonical PAR_SPACING; spacing(chain) delegates with lexical TextStyle. Absent/wrong-type fallback remains visible in inventory without suppression.

Resolve shared paragraph direction before emission. A single substantive Styled/Strong/Emph/Sequence may provide integral style; independent siblings use exterior direction, never consensus of equal values. Empty/weak Space/SpaceFromNewline are non-substantive for this resolution while literal whitespace Text remains substantive and emitted unchanged. Explicit Par uses exterior chain, not first child. Unknown returns None. Active direction spans wraps; preserve accepted pending-tail direction at scope exit and restore parent; alignment queries active, pending, then historical first-Text fallback. Preserve each run's TextStyle direction. Source does not change anchor/direction or invent fragments. Ratified logical transport uses private Cursor, Arc input and exact spans prepared for the whole paragraph under certified lexical base before emission. Preserve visit-order offsets, not string matching. Sequence/Par create scope and nested Sequence inherits; checkpoint retains cursor/current span and subframe isolates/restores. Text supplies word/Literal-space subspans; Space consumes its segment even when weak; Linebreak consumes boundary; Word emits span only for exact untransformed text. Initial scope is incremental Simple outside generic cells/columns/subframes, without tracking/hyphenation/justification/smallcaps and Text newline/tab/language segmentation. Refused regions have None; old global preparation remains for no-context paragraphs. Certified RTL-base/RTL-character/opposite-override subset uses incremental without changing permitted breaks; explicitly selected Optimized is untouched. `00_nucleo/prompts/core/compiler/layout/bidi_origin.md` owns preparation/validation; each consumer performs only its own role. Uncertified constructors use None and read patterns `..`, preserving pinned origin transforms without broadening API/phase.

Extract shared text certificate/common lexical chain: Source/Located transparent; Styled changes chain only if it covers all substantive segment; Strong/Emph do not invent par.spacing scope. Private prepared_text_body projects exactly prepared identity envelopes to first distinct node, returning original borrowed complement via exhaustive nominal identity-policy match; shared_chain uses this for certification/material filter/lexical descent without changing ParagraphBody or admitting complement as text. TextReplacement is transparent in frame traversals with text/order/coordinates intact and no extra advance.

Provide segment closure before Block/Align under temporarily installed common chain/TextStyle, restore afterward; no close for empty/opaque/no causal line. Separate explicit-chain closure from integral-segment closure for partial nesting. Measure certified text in isolated Layouter, borrowed metrics/chain, empty Introspector, no callbacks/Location/external query/emitter mutation. Include actual wraps/Linebreak/style, return causal height and common margin, never sum leaf heights/ink bbox. Initial-fragment measurement uses finite first region/zero margins and logical baseline+bottom through certified carriers/envelopes; unknown frame refuses, not zero. Exclude TextSeparator from material baseline count/first-fragment bottom while retaining its bytes/positions. Enumerate Glyph/Image/Shape/Group/Link/Line refusal in text_frame_bottom, without widening admission. Closed causal lines retain their boundary rather than inventing a second close.

New multiline-prefix measurement additionally requires positive paragraph_prepare::prepare_parts certification, finite width/zero margins/unconstrained height/geometric mode/common chain; close last line under common chain, require >1 material baseline and finite positive logical height. Explicit Linebreak/unsupported overrides/opaque nodes remain refused by this extension. Measurement never reuses prepared output or changes global selection/effect execution. Single-line legacy and previously certified scalar routes remain separately bounded.

F008 texts at 686 replaces only wildcard by TextSeparator/Text/TextShaped/Line/Glyph/Image/Shape, retaining prior guarded cases in complement when guards fail, all bodies/arms/calls/returns/order and in-scope FrameItem prefix. Preserve callbacks/effects/metadata/clipping/fonts/positions/paint/width under their current owners. This work does not expand traversals, turn wrappers into leaves or substitute text/ActualText for geometry. Test helpers preserve fixtures/expected outputs/tolerances/counts/Unknown failure; cleanup cannot accept missing observation. Nominal alternatives retain the prior shared body and visible informative V19 notes; one arm's execution does not prove every alternative.

After prior closure install Paragraph hanging context and full shared scope for Par body, close/restore including empty bodies, without changing spacing/height or executing empty body again. TS1 changes only type fixtures/adapters to absolute Length/Option<Length>, preserving language observables.

## Acceptance and remaining scope

Require functional geometry/spacing/style-restoration RED before code (compile failure/AST reading is not functional RED), GREEN and all earlier controls. Repeat 18 main,12 supplement,12 refuters,6 constructible edge and additional empty-font/fallback cases, including size 8/18, initial/intermediate/terminal, consecutive no-ink, Text virtual, top 0/negative/20/descent 10/order, constructor spacing transport/error and strong zero margins. Pages/words/yMin/yMax and vertical/xMin tolerance 0.002pt are fixed; keep xMin/xMax unchanged within each binary. Existing xMax residual up to≈0.0051pt is recorded for separate glyph-versus-PDF-metadata classification, not widened tolerance or fixed credit. Preserve Text-empty/material/object controls and nine prior tests.

Compile real four-match isolated probe with all current Content payloads, then demand E0004 for future Content at projection and future ParagraphBody at is_paragraph/is_empty_body/empty_text_style; this measures structural coverage only. Keep six prescribed V19 groups and None refusal for final predicate. Differential SARIF removes exactly three covered V16, replaces only specified old-space/constructor-spacing V19 notes, no new V16; no V19 count reduction claim. Reseal only declared owner/consumer pairs once graph valid. Run build/fmt/strict Clippy/all-targets/Rustdoc -D warnings/four indexes/full workspace/strict-reverse V1/V5/V15/V26/diff; freeze sources/config, heavy gates sequential each cgroup 12GiB/High 10GiB/swap0/jobs1.

Par nested admission/diagnostic remains open (upstream warns/rejects although existing path keeps B), as do unsupported envelopes/HTML, preexisting positional text-constructor failures and two negative-Block edge cases. They are inventoried, never hidden by named-size fixtures or new expected values. Whole selector/global pagination/costs stay under their owners' certified limits, not universal from this coordinator.

Preserve observable text/geometry, adjacency controls and pinned invariants. TextReplacement acceptance covers text/boxes, causal tests, recursive transport and literal-hyphen controls, never PDF bytes or new selection.

Require occurrence/UTF8/restoration/parbreak tests and bilateral wraps for logical transport. Tracking corrections require RED→GREEN, bilateral text/position/line controls for both directions/signed values and preserved LTR/uniform/terminal controls, error-free build/lint and restricted resealing; all other recorded limits stay open.

This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin1279707, under 12GiB/High8GiB/swap0/jobs1. No publication.

Internal continuous-flow ADR-0127 maintenance introduces no enum/field, trait method/public signature, default, dependency, compatibility or phase. Do not materialize historical pending proposals. L0 precedes restricted bilateral resealing. Add no suppression, threshold change or match→if-let rewrite to hide V16.

Before code, run new FrameVisitor control and workspace suite with unchanged expected outputs, and establish structural RED for 70 family warnings through AST reading. Afterwards require zero covered-family V16 and no new warning, retaining external V16 as pending. For productive core matches reached by cargo check -p typst-core, use a disposable copy with a sentinel FrameItem variant to measure absent E0004 barriers before/present after. The probe covers only compiled sites, not cfg(test) helpers or L3 blocked by dependency. Across the whole package replay patterns/guards/bodies, verify unchanged enum/signatures, real build/tests and no stub bodies.

Revalidate full workspace suite, cargo build, Clippy workspace/all-targets -D warnings and -D unfulfilled_lint_expectations, fmt, Rustdoc -D warnings with four HTML indexes, strict/reverse V1/V5/V15/V26 lineage, SARIF and diff --check. Freeze sources/L0/configuration during commands. Heavy commands run sequentially with MemoryMax 12GiB/MemorySwapMax 0/CARGO_BUILD_JOBS1. Structural cleanup does not establish new global parity, memory gain or measured AI benefit.


## Approved physical page occurrence protocol

### Evidence before decision

At baseline HEAD `63b7b96b99109b61655b373dc0d248beb7838f86`, the complete source/owner snapshot and applicable ADRs are retained in `lab/results/set-page-header-2026-10-21/agents/core/source-evidence.json.gz` and its supplement. `baseline-parity/receipt.json` there binds current-pin physical query/state/counter/page observations and inert overwritten templates. `ambient-baseline/receipt.json` refutes freezing creation10pt styles: insertion uses actual page20/30pt ambient style. These are language observations; the source plan, packet transcript and rollback representation are mechanics. The exact five facades, opaque types and Paged discovery/realization/source-construction phase were explicitly approved in `lab/results/set-page-header-2026-10-21/review.md` (SHA-256 `cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039`), recorded in `lab/results/set-page-header-implementation-2026-10-21/approval.json`. Only conflicting no-new-phase clauses for this exact protocol are superseded; legacy signatures/defaults and unrelated limits remain.

### Exclusive protocol responsibility

Retain the complete existing paragraph closure/preparation/strategy/empty-body and restoration algorithm. Add a private planned entrypoint taking the exact owning child edge; ordinary Par uses ParagraphBody and generated Realized block-equation text uses RealizedVisual. Only the eventual fallback emission descends that typed edge; speculative text planning remains nonadmitting. Text-only fast paths may omit only packets whose complete source-plan semantic-effect classifier proves nonrequired; no Metadata/update/label/derived work can disappear. The existing private layout wrapper remains the native Par entrypoint and delegates ParagraphBody; when no plan is installed the existing unplanned path is retained.


## Complete singleton bidi entry after statement whitespace correction

### Measurement before decision

`lab/results/remaining-parity-2026-10-22/baseline-source.json.gz` binds the
uncommitted source at HEAD `cf21f47a3b63f0e9fc5308925e1d0b67925e7227`,
UTC `2026-10-22T11:48:34.231064+00:00`; the companion `baseline.json.gz`
retains the exact changed-file list, diffstat and product identity. Candidate-7's
`validation/tests-domain-infra.log:7934-7938,9512-9515` records the unchanged
source-context tests failing after the statement-whitespace correction. These
records establish a lost certified context, not general bidi parity.

The exact baseline comparison leaves paragraph/sequence/bidi-origin/style-scope
and their failing tests unchanged. `compiler/lexer/markup.rs:346-384` keeps a
space before an alphanumeric character inside Text. The new statement filter in
`compiler/eval/markup_stream.rs:85-91` correctly removes the post-statement
newline; its normalization/lexical-style fold now permits direct Styled(Text)
instead of relying on an incidental leading Empty to retain Sequence. Only
Sequence and explicit Par currently install complete logical context; Text
consumes an existing cursor, and Styled dispatches its actual body. Restoring
forbidden whitespace, inserting a virtual Sequence/Par, or independently
certifying a descendant of an opaque enclosing object would be incorrect.

### Exclusive regression tests

Add direct singleton Styled(Text) tests with mixed UTF-8 words under RTL and
LTR lexical bases, exact original subranges after wrapping, and restored parent
scope/direction/cursor. Add a root opaque Link whose body contains the same
textual Sequence; inspect its nested text and require None throughout rather
than allowing descendant recertification. Keep the existing source-to-layout and
pipeline expectations unchanged. Bidi preparation/body dispatch remain owned by
bidi_origin/mod; this owner supplies regression tests, not a competing algorithm.


## Fallible Source and file-registration integration

Human approval on 2026-10-22 is retained in
`lab/results/panic-elimination-2026-10-22/source-contract-approval.json`;
its review SHA-256 is `2c879e8afa66721a8952dc8b9e7cf3c92dce58bf91aae5e28da5d603f5aa4d42`.
Source::{new,new_with_parser,detached,detached_with_parser} now return the existing
SourceResult<Source>; SystemWorld::register_file returns FileResult<FileId>.
Preserve this unit's successful content/id/span/order/diagnostic behavior while
propagating construction/registration failures through its existing error channel.
A tuple-returning entry returns its error in the existing result component and
retains already accumulated warnings. A synthetic source slot stores a failed
construction as FileResult rather than inventing a Source. Test-only fixture
helpers must explicitly require their valid construction/registration result;
all previous substantive assertions remain. No productive unwrap/expect, panic
catch, default Source, identity reuse or silent error is permitted for this migration.
This clause supersedes only the old infallible return/panic expectations for the
five approved APIs; it does not authorize unrelated signatures, fields, phases
or broadening/loss of existing diagnostics or negative controls.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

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

Own the single internal lexical direction resolver chain_direction. For explicit Value::Dir return the existing direction; for absence or Auto derive from effective chain.lang(), with ar/dv/fa/he/ks/pa/ps/sd/ug/ur/yi RTL and other/absent language LTR as pinned Lang::dir. Preserve invalid internal non-Dir/non-Auto transport fallback LTR. Make this existing helper sibling-visible only; add no public Lang method or trait. Explicit directions survive inner language changes; Auto resets direction and follows the effective language after cascading. Keep existing integral/scope/wrap selection and all other paragraph behavior.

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

## Width reuse at the source paragraph boundary

Forward the optional width witness to paragraph closure under the existing
style chain. Restore the chain at the same boundary.

## Diagnostic catalog migration (ADR-0133)

The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Paragraph situation across an explicit Par (2026-12-12)

The explicit Par still owns a private indent state for its body. It now
enters that state with `paragraph_indent::enter_par` and restores the outer
one with `leave_par`, in place of a bare take and assignment. Both carry the
paragraph situation that `00_nucleo/prompts/core/compiler/layout/paragraph_indent.md`
uses for vanilla's first-line indent. A `par[...]` after a paragraph is
Consecutive, and the paragraph after it follows a paragraph. Nothing else in
this owner changes.

## Line heights around explicit breaks and boxes (2026-12-23)

**What must hold.** A `par` whose body ends at an explicit break is closed as a paragraph with a pending line. The measurement and the vanilla source are in `00_nucleo/prompts/core/compiler/layout/linebreak.md` (section “Line heights around explicit breaks and boxes (2026-12-23)”).

Approved on 2026-12-23 (“Sim, fazer o pacote”): vanilla-parity correction of line heights around explicit breaks and inline boxes, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

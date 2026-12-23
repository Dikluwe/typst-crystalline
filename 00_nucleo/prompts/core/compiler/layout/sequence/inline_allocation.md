# L0 — certified inline fractional allocation
Hash do Código: 2314b540

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/outline-inline-budget.toml sha256:7995dc5e028bf26ac3bd89a9dd751f8522530af98c627211825f9b55e551a9c1
- 00_nucleo/prompts/_nuclei/set/declared-properties.toml sha256:f6c29c882bcf71b8a9c01b5821c5de90850ae02f92c81cc18162cdfd6299a5db


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/sequence/inline_allocation.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130, ADR-0131.



## Measurement before specification

`lab/results/nested-fractions-repeat-2026-10-21/original-before/` and
`box-before/measurement.json.gz` retain exact source, injected font, binary,
HEAD, dirty stat, UTC, commands and diagnostics. Baseline product
`94208ba4526d7bda97d4519aa8eb12212bd13dc1f8932552f235940e73238485`
is bound to `baseline-source.json.gz` and its copied successful build receipt.
Oracle commit is `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, executable SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.

The original three nested allocation/repeat sources are RED while four
existing supported controls pass. In child-one-fraction, Tekt paints joined AB
at x8 versus oracle A at8 and B at185.98584; AFTER remains197.02881.
In parent-child-budget, Tekt AB starts83.13318 and SUFFIX171.80383 versus
oracle A95.39974, B136.91960 and SUFFIX193.53223. Child and exterior
fractions have incorrectly shared a budget. These are language positions and
content, not vector identity. The previously rejected full-body provisional
frame cannot be reused: it placed B beyond the page after settling the wrong
width. It remains archived in the prior task, not an accepted design.

Current `boxed.rs:196–305` appends child pending fractions/repeats to the
exterior flat queues; `line_commit.rs:163–281` allocates that exterior
queue. `word_layout.rs:31–44` already chooses wrapping before line close.
Pinned `inline/collect.rs:94–101,228–233` and
`inline/line.rs:577–591` establish the width dependency. Repeat is separately
a Block (`rules.rs:743–745`), with default collapsed paragraph spacing
(`flow/collect.rs:240–288`) and whole supplied region consumption
(`repeat.rs:18–68`). A horizontal-only prepared paint tree cannot promise
correct multiline height. Existing vertical Block preflight and whole-text
paragraph-planner certificates remain owned by their original components.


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

Admit only positively reconstructed lexical deltas: existing paragraph
preparation's typed bold/italic/size/fill/weight/lang/font fields and its exact
inert text/custom channel class, including eval.flow.scope. Compare the full
delta with the permitted reconstruction so unknown or newly added fields
remain opaque. A marked complete tail participates in its original exterior
certificate; its marker never authorizes a partial restart or omits siblings.
Resolve hypothetical lexical scopes through text's actual pure chain/style
policy, preserving its custom font/style precedence and folds rather than
substituting TextStyle::from alone. Do not dispatch content or mutate effects.

Retain the current normalized ratio/clamp formula and strict ordered
cursor<=right proof unchanged. No binary search, representable-budget rewrite,
epsilon, relaxed tolerance, suffix snapping or preferred-fraction offset is
authorized by this refinement. Zero total budgets yield Some(0), while
zero/negative/nonfinite weights and uncertified scopes retain legacy handling.
Missing B, shifted suffix, repeated body, changed diagnostics or lexical
render/refusal regressions refute the refinement. Existing eight Box tests,
three initial nested tests and exact language tolerances remain unchanged.

## Exclusive responsibility

Privately construct an immutable assignment tree for a positively certified
complete no-wrap inline segment before actual dispatch. Inspect real Content
nominally and exhaustively; no Content/effect emission, callbacks, page or
locator/request mutation, identity allocation, source replay, output cache,
unknown-as-zero approximation or glyph-string/pointer identity key is allowed.
Use actual injected FontMetrics and the existing word/space measurement
policy under resolved lexical styles. A fractional Box body is opaque to
exterior natural-width calculation and must not be measured or dispatched.

Admit explicit fixed Box total widths without measuring their bodies; admit
single-word Text, known finite nonnegative absolute HSpace, ordinary weak
space and transparent Source/Located/Realized visual/Styled/Strong/Emph
transports only within their proved measurement/style conditions. A complete
segment must contain a fractional Box and have a positive finite no-wrap
proof from all its fixed occupancy and assigned widths. H-fr-only segments
retain the existing path. Unknown visual/contextual fixed width, ambiguous
lexical changes, internal text whitespace or break, unsupported direction/
tracking/justification, invalid dimensions or unproved wrapping refuse the
whole segment without mutation or changed diagnostics. Pure nonvisual source
markers may be zero only when their existing dispatcher proves no extent.
Opaque refusal is not semantic zero or a suppressed warning.

Explicit Parbreak/Linebreak and real flow objects (including Repeat/Par/Block)
delimit independent scopes; no plan spans them. Preserve the paragraph
planner's whole-scope rule. A rejected or fixed inline child receives a
private Blocked capability so a nested transparent Sequence cannot plan a
partial paragraph without its exterior suffix. Independent flow/subframe
scopes start with no exterior assignment. Transparent wrappers preserve the
assignment route; recursive Sequence nodes describe its actual original
children. The tree is geometry routing only, never source-event authority.

A private Node has Fraction assigned width, Sequence child assignments and
Blocked alternatives. Some(0) is a genuine assigned zero, distinct from no
assignment. For each admitted line compute nonnegative free width after
fixed occupancy, using the existing finite fraction ratio/clamp semantics;
prove the resulting total also fits. Preserve zero/negative/nonfinite legacy
handling by refusing uncertified cases, never changing its formula or flags.
Actual Box/H consumers take their own assignment once and do not enqueue
that same share for another allocation. A nested Box body starts an
independent region plan at its actual known width; fixed children retain
their own explicit region. Unknown/legacy paths remain unchanged.

Expose only the private Node, construction and assigned-width consumption
needed by existing layout descendants. Keep eligibility and arithmetic here;
Sequence owns scoped installation/original dispatch, Box owns composition,
HSpace owns its advance, hub owns storage, subframe owns isolation, checkpoint
owns restoration and Repeat owns its Block flow/copy semantics. No public
field/type/trait/function signature or new pipeline phase is authorized.

## Acceptance and limits

L0 first, meaningful RED→GREEN and exact bilateral measurement are mandatory.
Derive expected child/sentinel coordinates from declared glyph widths and
regional shares; include exterior spacers, unequal siblings, nested/fixed
children, inset and zero budgets. Require original source piece/Context
admission once, visible B and every sentinel, no duplicated parent/child
share, unchanged true body baseline/height/clip/positions and normal opaque
refusal without state mutation. Preserve all previous eight Box tests and
full prior original/twenty-plus-seven controls and their exact tolerances.

Assignments are immutable and scoped. Test restoration across nested
subframes, styled/source transports and real checkpoint rejection/replay,
including Some(0) versus absent. No global ledger or feature-name heuristic.
General wrapping, bidi/typographic scope and opaque fixed measurement not
positively certified remain explicit limits; do not claim their parity or
borrow a vertical allocator for them. Repeat and source callbacks must use
their actual owners, not a width formula guessed from fixture output.

This is ADR-0127 continuous-flow parity correction inside existing layout,
with source order/phases unchanged. A discovered need to move evaluation/
realization or add a public contract must receive its own review first.
Validate tests, source-bound parities, Hash, Clippy/rustdoc/fmt, unsuppressed
Tekt and direct/reverse ownership/Nucleus/hash lineage before completion.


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

The combined actual-page RED receipt records both exact tree witnesses failing
with B at21.2 instead of192.4 before implementation. Terminal weak occupancy
is distinct from fixed content or an explicit H-space slot. At closure trim
only trailing weak occupancy; a later fixed or fractional H slot preserves the
earlier weak gap. Keep adjacent weak-token collapse state separate from this
occupancy order. Literal Text spaces are never trimmed by this certificate.
This follows pinned inline/line.rs233–249 and current separator provenance; it
does not change weak-space dispatch or any unknown-prefix eligibility rule.

## Owner-local verification

The source-bound full lint retained in
`lab/results/nested-fractions-repeat-2026-10-21/prototype-4/lint-candidate/after.sarif.gz`
reports V2 for this consumer: it lacks a local test module even though the
existing Box/source tests exercise its integration. Exact source/owner,
dirty HEAD/stat, UTC and lint SHA are archived in
`agents/box/inline-allocation-local-tests/` in that lab record. This is a
verification gap, not evidence for changing productive allocation behavior.

Keep three meaningful local tests using an injected declared-width font and
actual Content inputs. Unknown natural Box width must refuse the complete
certificate instead of receiving zero; an exactly exhausted known budget
must still produce Some(0), distinct from absent/Blocked assignment. Zero,
negative zero and negative fraction weights retain refusal. A weak terminal
newline is excluded from the fixed budget, while a weak gap preceding a real
absolute H slot remains included. Unequal exterior siblings and an independently
prepared child use their respective actual local widths; inspecting an opaque
fractional body must never be required for the exterior certificate. Derive
expected widths from the declared characters and region, preserve immutable
exterior assignments after child preparation, and leave all productive
functions, thresholds, source integration tests and prior criteria unchanged.
These tests supplement the existing full-path tests and cannot certify
source-language parity or replace final lint/lineage/build qualification.

The declared-width test adapter must implement the complete existing FontMetrics
contract, including text_edges with its declared 7pt top and -3pt bottom. This
test-only setup corrects the preserved E0046 attempt; it does not change
productive metrics or allocation acceptance.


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

### Actual block boundary and signed finite shares

The explicit Shape prefix has matching shape/page geometry but the following
fractional Box still joins A/B, with B displaced193.637207031pt. The current
certificate groups Shape among unknown inline occupancy; Shape's actual owner
closes the line and installs a flow boundary (`layout/shape.rs:196–279`).
Classify this known flow delimiter independently: close the preceding complete
inline segment and prepare the following complete segment from actual bounds.
Do not measure Shape as zero inline width or make an unknown natural inline
Box transparent. Source/Located/Styled transports preserve original routes.
Shape after a prefix and inside a subframe must retain actual dispatch and
current region ownership; no partial Sequence restart is permitted.

Finite zero and negative fractions are valid language values. The pinned
`typst-library/src/layout/fr.rs:54–61` returns nonnegative ratio×remaining when
the ratio/remaining are finite, else0. Therefore0/0 and finite cancelling
fractions yield assigned0; a standalone-1/-1 share receives full free width.
The current weight<=0/total<=0 refusal is superseded only for positively proved
complete finite no-wrap budgets. Use the existing ratio/clamp policy, including
its nonfinite-ratio0, and retain the strict final cursor<=right proof. Do not
change H-fr-only legacy semantics, arithmetic rounding, total budget, source
phases or unknown-width refusal. Assigned Some(0) still differs from absent
certification. Compose the actual fractional Box body once at its real share.

### Bounded Latin RTL allocation

The RTL witness has visible A/B in SVG at incorrect positions and missing A/B
in clipped PDF extraction. The current certificate refuses RTL explicitly;
its fallback composes the Box body with the exterior provisional width0.
Positively admit the measured horizontal Latin/ASCII no-wrap case under uniform
actual horizontal direction and no tracking/bidi override/unsupported text
features. Reuse the existing local-region Box composition and actual glyph
width policy. Keep Arabic/Hebrew/control characters, mixed direction scopes,
vertical directions and every unproved bidi surface opaque; do not synthesize
BidiSpan, reorder text or claim general RTL parity. Preserve the prior LTR
certificate and complete source/assignment routing.

### Acceptance

Add meaningful rendered RED tests before implementation for Shape followed by
P/fraction[A,hfr,B]/Q, a standalone negative-weight fractional Box with that
body, and the actual Latin RTL frame. Derive expected regional bounds from the
injected glyph widths, require A/B and all sentinels once, exact suffix and
independent child shares. Keep unknown-width/overflow/nonfinite refusals and
all existing source, effect, rollback, page-style and rounding controls. Add
owner-local signed/zero/cancelling share tests; replace only the superseded
mechanical conservative-refusal assertions with stronger language-share
assertions, retaining their inputs and separate nonfinite refusal controls.

This is internal ADR-0127 continuous-flow parity work, with no public field,
trait signature, new default or phase. Link/Underline geometry and font metrics
remain under their separately reviewed owner contracts; this clause does not
authorize their new public method. Full frozen corpus, prior controls, tests,
Hash, Clippy/rustdoc/fmt, unsuppressed lint and direct/reverse seals remain
mandatory without changed thresholds or ignored tests.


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

### Approved transparent wrapper routing

Link and Underline may transport the complete immutable assignment route to
their actual body, without measuring body effects or invoking callbacks.
This positive geometry traversal does not change typed source plan edges,
Context execution, source authority, annotation semantics or the no-partial-
restart rule. Unsupported decorators remain conservative until measured.
Require the actual nested decorated-link Box A/hfr/B and outside prefix/tail
coordinates, plus source effects once and no missing link region. Font-backed
Underline paint belongs to the separately approved decoration/metric owners,
not this width certificate.


## Known weak-boundary selection before fractional allocation

### Actual source evidence and classification

The fresh source and final prepared-content receipts above, supplemented by
`lab/results/remaining-parity-2026-10-22/red3-infra-local-repeat/`, record the
actual whole-flow fixed occupancy226.95556640625pt in a224pt region. Native
places LABELS1 on a second line; its first-line fixed occupancy is
174.947265625pt and the actual Box share49.052734375pt. Source-bound native
SVG/PDF has five X glyphs, not the initially miscounted six. The old strict
no-wrap proof correctly refused the overfull whole flow; rounding is refuted.
Pinned `inline/collect.rs:98–99,229–233` gives fractional slots their explicit
known zero natural width, deferring their actual Box body until line shares.
This is language word/line/region geometry; no vanilla buffer representation
is required.

### Bounded internal selection contract

Keep the existing no-wrap route unchanged. After a completely known valid
walk, an ordinary Simple/LTR/nonjustified/nonhyphenated/untracked scope may
select known weak word boundaries with the existing private
paragraph_select(Simple) owner. Create a width-only selection skeleton:
consecutive fixed/fractional items between actual weak separators belong to
one indivisible word; gaps retain actual known weak widths. Fractional slots
have known natural zero; arbitrary opaque content never does. Keep original
source child routes and the immutable assignment tree; do not emit prepared
text, replay source, dispatch callbacks, rebuild Content or restart a partial
suffix. The selector is only a shared pure width decision and receives no
fragment text that could be materialized.

Map complete selected word ranges back to their original occupancy slices;
allocate each fractional line only after its fixed occupancy and total share
fit the same actual regional bounds under unchanged strict arithmetic. No
epsilon, representable-budget rewrite, cursor snapping or threshold change.
A newly selected wrap must have a proved positive fractional Box on its
preceding line and an actual positive weak gap, so normal existing dispatch
closes the filled line at that boundary. Require the complete continuation
to fit its own known scope; reject unproved wrapping, opaque words, optimized
strategy, mixed/RTL direction, explicit hyphenation, absolute-H ambiguity,
regional transactions, columns/cells/subframes and source callbacks. Preserve
all earlier no-wrap/signed-zero/refusal controls and public contracts.

Require a declared-width source-shaped RED with P/fraction[A,hfr,B]/Q then
STATE+1, COUNTER+1, LABELS+1 separated by actual weak spaces. The indivisible
first word and Context text fragments stay intact; LABELS1 must start on the
next line, B must end at Q, first line must occupy its actual regional edge,
and every source piece/numeral appears once. The exact five-copy source RED
must become GREEN with its effects once. This supersedes only the bounded
no-wrap exclusion; it introduces no public API, default strategy or phase.


## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Readiness: one-step conservative certification after an actual rounded overflow

### Measurement before decision

`lab/results/construction/diagnostics/readiness-fixes-2026-10-28/fraction-inset-red3.json`
and its frozen source archive record a genuine functional RED: the original
plain-Box control passes, while the actual Repeat/combined-U+2060+1 body fails
only at inset13.2, placing the suffix at58.588 instead of274.885pt. The earlier
red2 plain body passed; that does not prove that the Repeat's exterior share
was certified, since simple text can survive the legacy fractional fallback.
The first red attempt had a wrong absolute region width and is not a RED.

The same directory's `outline-allocation-debugger/receipt.json` and
`outline-zero-debugger/receipt.json` bind the actual source, list-body release
binary, successful build/source receipt, HEAD/dirty stat, UTC, commands and
complete traces. The own-process debugger observes left33.200000000000003,
right280 and five occupancy entries, followed by layout_fractional; the zero
control observes left20/right280 and layout_sized. Both compiles finish.
The archived disassembly confirms left/right in xmm0/xmm1, slice in rsi/rdx,
24-byte occupancy stride, tag at byte0, fixed width at8 and fraction weight
at16. The observed fixed payload bits are4033e353f7ced917,4006000000000000,
4006000000000000,401475c28f5c28f6; the fraction is1. These match the catalog-
backed explicit-Libertinus metric probe. The exact ordered Rust model records
cursor280.00000000000005684, exactly right.next_up(), and one smaller free
budget producing cursor280. This time the source-shaped RED and actual runtime
route corroborate the arithmetic; the withdrawn historical compensated-sum
model remains refuted and is not reused as evidence.

The language oracle for these fresh sources is commit
64c5e8c02fe0394d913ead36e42ef8c1334d2107, tree
483bd6f1d8ac8810db47b65336d402647955fd17, executable SHA-256
22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34.
The register/rounding observations diagnose a cause; acceptance remains language
positions/text and independently painted outputs, not machine-step parity.
`fraction-inset-red4.json` confirms the local certificate RED and actual Repeat
RED together, with the plain control passing, before productive implementation.
`outline-runtime-budget-analysis.json` decodes only actual enum tags/payloads,
ignores padding, binds both raw traces/disassemblies and preserves the separate
zero-inset result. No old or first-attempt model is promoted to closure.

### Bounded decision and refuters

Keep the current calculation and assignments exactly whenever their ordered
cursor already fits. Only when the complete known budget has strictly positive
finite fraction weights, positive finite free width, and a finite final cursor
exactly equal to right.next_up(), try free.next_down() once. Use the SAME finite
normalized ratio/clamp formula with that smaller budget and recompute the SAME
ordered cursor. Publish assignments only if this new cursor is finite and
strictly <=right. Otherwise refuse exactly as before. This conservative retry
supersedes the earlier prohibition on representable-budget changes only for
this measured one-successor positive-weight case. It grants no tolerance in
the proof, epsilon, suffix/cursor snapping, repeated search, changed occupancy,
unknown-width admission, or use of the rounded final cursor as actual geometry.

Zero, signed/negative, cancelling and nonfinite weights keep their existing
formula/refusal paths without this retry. Fixed overfull scopes and unproved
wrapping still refuse; exact zero remains distinct from absent assignment.
The full original source tree, complete-segment planning and one body dispatch
remain unchanged. No source replay, new public field/signature/trait, phase,
default, cache or entity representation is authorized (ADR-0127 continuous
internal formula/parity correction).

Add a local RED with the observed occupancy/bounds, retain the existing signed,
zero, cancellation, opaque, terminal-space and nested-region controls, and
check strict final containment and an unchanged already-fitting zero-inset
budget. Genuine fixed overflow and nonfinite inputs remain refusals. Require
the existing Repeat inset functional RED to turn GREEN, all original zero/inset
and outline source words/pages/0.001pt geometry plus independent PDF/SVG paint,
and retain the separate ActualText extraction debt until actually fixed.
Full technical gates, unfiltered lint, forward/reverse seals and final historic/
JPEG resource revalidation remain mandatory; no changed threshold or old
negative is waived by this bounded certificate correction.

## Readiness: bounded numbered Outline inline budget

### Measurement before decision

readiness-fixes-2026-10-28/outline-prefix-source-evidence.json binds exact
source/owner hashes, HEAD212aed0449150dd296ceea13fc2be665cc5db01a dirty stat/UTC,
number2 build/source archive and actual paired numbered-outline cases. The
executable is92c6346f8562438618e2cd7ba57166423316ee26fc08aa597ac357c482859fd7;
oracle64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17,
executable22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34.
The non-Ref numbered controls retain different fill/word positions. Source
stdlib structural outline.rs:319-391 emits Empty prefix-info, a nonweak negative
hanging compensation, the original marked textual prefix and gap inside an inset
Block. style_scope.rs:133-167 preserves Label semantics through the parent-line
inline subframe; sub_frame.rs:724-748 retains its actual horizontal advance.
inline_allocation.rs:283-294,488-530 rejects the two known custom markers;
:61-64,341-346 refuses every negative absolute H. These explicit refusals are
source evidence, not proof of every causal/rendering obligation. Actual local
certificate and composed-line REDs must fail before productive implementation.
Source counts/styles/positions and preserved semantic envelopes are language
obligations; the certificate's representation and fallback route are mechanics.
No upstream intent is inferred or old floating-point hypothesis resurrected.

### Exclusive correction and acceptance

Extend only the positive style classifier with existing pdf.marker.tag=Str(label) when the actual body is one Text leaf, and outline.prefix-info when the actual body is Empty and its value is exactly [Int parent, Int level>0, Length with em=0 and finite nonnegative absolute pt]. Reconstruct/compare the entire admitted delta as before; unknown fields, other tags/types/bodies stay opaque. Keep existing style resolution and every original marker/child. A marked prefix cannot smuggle in fractional or opaque body work.

For exactly the first absolute negative nonweak H in a current LTR line with no material/fixed occupancy, use the same finite ordered addition to its current budget left edge; retain the original continuation left edge. Mark that leading shift as consumed, disable wrapping for that line, and clear it only at the existing independent-line close. Keep the H in the original tree for its ordinary once-only dispatch. Repeated/later/weak negative H, RTL/mixed direction and nonfinite additions remain refusals. Do not generally admit negative fixed occupancy, adjust actual cursors, infer widths from paint, or use final containment to justify intermediate wrapping. Preserve all existing assignment formulas/rounding retry, true overfull/unknown refusals and signed/zero controls. No new public field/signature, phase or feature-specific geometry constant.

ADR-0127 continuous internal parity/certificate correction, separate from the
pending physical-phase approval. L0/pins first, meaningful RED→GREEN, V15/V26
before resealing, full source-language/PDF/SVG and technical gates. Keep all
historical/JPEG controls and remaining readiness negatives; do not relax any
metric, suppress diagnostics or claim general rich-prefix/RTL/wrapping parity.

The first productive candidate's exact archived inputs and executed receipt
outline-candidate-source.json.gz / outline-candidate-execution.json show the
three positive certificate REDs and composed-line RED now pass; the explicit
later-RTL guard instead receives Some(90) rather than None. These are separate
observed results, not closure. At the accepted leading compensation, register
its already-proved LTR direction through the existing observe_direction protocol;
later RTL material must then invalidate the same complete scope. No second
direction flag, altered metrics or relaxed existing refusal is allowed. Retain
the actual mixed-direction RED and direct RTL/weak/later/repeated/nonfinite
controls; source/binary publication still requires the remaining gates.

## Bounded literal ASCII separators inside one Text

Measurement before decision: physical4-article-route/receipt.json and
comparison provenance bind source/build/UTC/dirty state. Original first Entry
Relatório experimental has filler starting at38.035pt, overlapping body, and
page text immediately after the body instead of at the right edge. Single-word
minimal-label/ref controls match. Actual consumer text.rs:185-228 splits U+0020
and advances each Literal separator via text_measure::space; this certificate
unconditionally refuses any whitespace. Its prior single-word-only clause is
superseded only by the following bounded positive grammar.

Permit LTR Text made of nonempty supported words separated by SINGLE U+0020,
with no leading/trailing/repeated space, other whitespace or segmentation-script
word. All existing safe_style requirements remain, including no tracking,
justification, script shift, math, smallcaps or hanging scope. Disable wrapping
for this positive case; require the existing full finite no-wrap budget proof.
Measure each actual word through text_measure::word and each literal separator
through text_measure::space as fixed occupancy in original order. Do not alter
the authored tree, emit/normalize whitespace or treat literal gaps as weak.
Preserve the original single-word and all refused cases, formula/one-successor
rule/strict containment and callbacks/lineage. Require a nested actual-shaped
numbered prefix with Beta Beta and Repeat to place suffix at regional right edge
while emitting both words once; actual original Portuguese PDF/SVG remains an
independent mandatory gate. No public API/phase/default change.

Functional RED receipt: entry-text-weight-red.json/log and source archive retain
exact inputs/HEAD/dirty list/UTC and --no-fail-fast execution. Core records one
actual suffix at81.391pt instead of the regional right edge; four actual Entry
query tests and one real static-font emitter fail in infra. The hidden Entry
control and all prior readiness tests remain green. Preserve those logs rather
than treating later tests as historical RED.

Positive multiword grammar is further closed to ASCII printable nonspace
characters, Latin script and inherited combining marks within each word. Use
the already authorized unicode_script classification, not a new dependency.
Non-Latin directional text, controls and other whitespace stay refused;
bidi_origin.rs:142 documents why style.dir=None alone does not certify such
text as LTR. This limits the new positive class and leaves old single words
unchanged. No generic Unicode or wrapping claim follows from the Latin probe.


## Laboratory demand-driven fractional measurement — 2026-11-13

### Evidence before decision

metric-epoch/metric-epoch-deep-stacks/structural-summary.json and its source/ELF
freeze record 273 of1839 inclusive samples in inline_allocation::prepare for
100 paragraphs (about14.8%). These overlap layout and metric work; they are not
self time or a promise of speedup. sequence.rs:174-181 invokes this preparatory
walk before ordinary dispatch. This owner at:664-714 unconditionally measures a
certificate; close at:225-250 only publishes widths when valid and boxes>0.
walk at:278-554 determines a private routing tree independently of measured
widths whenever no reachable fractional Box exists. H-fr alone never gets an
assignment from this certificate. Box bodies are opaque and independent; an
unsupported Styled transport is Blocked, including when its body is a flow
boundary. Therefore removing the entire plan or substituting None is invalid.
These are execution mechanics; acceptance still requires unchanged language
geometry, content, effects and diagnostics. The user authorizes lab work without
approval stops, and forbids integration. No public/default/phase change is needed.

The runtime demand-red.log bound by red-source.json/red-checks.json confirms
900 width queries in the100-paragraph fraction-free unit witness; fixed-Box/H-fr
and opaque-style controls issue1 and2 respectively. The nested reachable Box
control already passes. These are observed query counts, not nominal CPU times.

### Exclusive experiment and refutation

Before constructing a metric certificate, attempt a private nominal exhaustive
routing projection. It may succeed only if no fractional Box can be reached
through the existing admitted transport grammar. Preserve the exact Sequence
child correspondence, Blocked leaves and Independent flow boundaries. Transparent
Source/Located/Realized visual/Link/Underline/Strong/Emph wrappers keep their actual
body route; Styled descends only under the existing styles_supported predicate.
An opaque Styled returns Blocked, never its body's Independent route. Every Box
with width_fraction Some, including zero, negative or nonfinite values, declines
the shortcut and invokes the unchanged complete measured path. A nonfractional
Box remains Blocked without entering its independent body. HSpace, including
fractional H without Box, remains Blocked in the shortcut. Unknown content stays
exactly as conservative as the current exhaustive walk; no unknown-as-zero rule.

On projection success, use the original finishing representation with no metric
queries, style resolution, occupancy arithmetic, callbacks, source replay or
state mutation. On failure, run the complete existing certificate from original
inputs; never continue with a partial tree or inferred widths. Preserve every
formula, rounding guard, scope transition, independent boundary and fractional
geometry. Keep public signatures, enums, callers, diagnostics and cache lifetimes.
This owner alone implements the private scheduling change; no shared nucleus or
other productive consumer needs modification.

Tests first must observe actual width queries on a large fraction-free scope and
preserve its assignment capabilities; nested fractional boxes must still demand
measurements and receive their original exterior budget. Refute mistaking H-fr
for an assigned zero, entering a fixed Box body, or turning opaque styles into
independent scopes. Retain existing signed/zero/nonfinite, wrapped, nested,
page-style and source/effect geometry tests. External counts in the real release
fixtures must establish whether preparatory queries disappear where expected.
Require one paired release campaign versus metric-epoch and pinned vanilla,
full core/infra suites, strict lint/Clippy/docs/fmt/build and all existing PDF/SVG,
watch and font controls. No timing gain or vanilla parity is assumed.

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

## Get rules package

The delta certificate admits the `declared` channel as it is: set-rule declarations are read only by get rules and are inert for layout.

Approved on 2026-12-01 (“Aprovo A–D”): `00_nucleo/diagnostics/get-rules-package-2026-12-01.pt-BR.md`.

## Flow boundaries behind opaque styles, hanging paragraphs and headings — 2026-12-12

### Measurement before decision

Product HEAD 9cf25bc83 (Tekt, clean tree) built with `cargo build --locked -p
typst-wiring`. Vanilla pin lab/parity/vanilla.json: commit a6dcd82927b2a44bb089bc9151e29566e84e7d5a,
tree 20464de0800655e5b1b4f796f4d5aa912c683517, executable SHA-256
e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b (matched).
Word boxes from `pdftotext -bbox`, default page, body `A #box(width: 1fr,
repeat[.]) 1`:

| source | vanilla A / dots / 1 (x pt) | product A / dots / 1 |
|---|---|---|
| `#par(hanging-indent: 1em)[…]` | 71 / 81–517 / 519 | 71 / 71–524 / 84 |
| `#strong(par(hanging-indent: 1em)[…])` | 71 / 82–516 / 519 | 71 / 71–524 / 85 |
| `#strong(block(par(hanging-indent: 1em)[…]))` | 71 / 82–516 / 519 | 71 / 71–524 / 85 |
| `= A <a>` then `#link(<a>)[…]` | 71 / 81–517 / 519 | 71 / 71–524 / 84 |
| `= A <a>` then `#strong(link(<a>)[…])` | 71 / 82–516 / 519 | 71 / 71–524 / 85 |

Controls that already match: `#par[…]`, `#strong(par[…])`, `#strong[…]`,
`#text(red, par[…])`, `#link("url")[…]`, `= A <a>` plus a blank line, and
`#link(<a>, par[…])`. In every RED case the uncertified Box takes the legacy
provisional path. There its Repeat fills the whole region and overlaps the line.
This owner refuses the segment for three causes:

1. `walk`/`unassigned_draft` return Blocked for a Styled whose delta is not
   positively classified (here `par.hanging-indent`) even when its actual body
   is a flow boundary. The Blocked capability then reaches the Par's own
   sequence directly. Under a Blocked parent, `independent()` would already give
   the same Par a fresh scope when it sits behind a Sequence.
2. `safe_style` refuses any `par.hanging-indent` in the chain, including the
   inner paragraph's own fresh scope.
3. A Heading in the same sequence, here reached as `Label(name, Heading)`
   because of `<a>`, is refused as opaque inline content. That invalidates the
   line that follows it up to the next close.

### Decision

ADR-0127 continuous flow: vanilla-parity correction with no protected
contract, default, phase or public signature change.

- An opaque Styled (styles_supported false) whose actual body satisfies
  `independent()` is a flow boundary. `walk` closes the current line and returns
  Independent, and `unassigned_draft` returns Independent. This gives the route
  `independent()` already assigns to that body under a Blocked parent. Opaque
  Styled over inline or Sequence bodies stays Blocked and refuses. This
  supersedes the laboratory clause "An opaque Styled returns Blocked, never its
  body's Independent route" and its refuter only for bodies that are themselves
  independent flow boundaries. The shortcut and the full walk stay equivalent.
- `par.hanging-indent` no longer invalidates the no-wrap proof. The first line's
  budget starts at `cursor_start`, which already applies the current line's
  paragraph offset. Continuation lines use `line_left`, which does not include
  the hanging amount, so a set hanging indent disables wrapping only
  (`wrap_style`). The multiword-Text clause keeps every other safe_style
  requirement; its "hanging scope" item now means no wrapped proof under hanging
  scope.
- A Heading, alone or as the body of a Label (through Source/Located/Label
  transports only), is a block-level boundary of the exterior line. A Label
  over any other body keeps its refusal. `walk` closes the
  current line at it, so it no longer invalidates its siblings.
  It is never walked inline, so one close before it suffices. It keeps
  Draft::Blocked for its own body, which is unchanged.

### Acceptance

RED→GREEN in `03_infra/src/pipeline/tests.rs`
`fractional_box_repeat_keeps_its_line_through_hanging_paragraph_and_heading`
(each case equals its plain/strong control: dot count, prefix, first dot and
suffix x). The core refuter
`fraction_demand_opaque_style_cannot_restart_an_independent_scope` becomes
`fraction_demand_opaque_style_routes_only_a_flow_boundary_body_independently`.
An opaque Styled Parbreak is None, an opaque Styled Text stays Blocked, and an
opaque Styled fractional Box still refuses as Blocked. There are no width
queries in the fraction-free scope. The five rows above must match vanilla, and the controls must stay
unchanged. Full core/infra suites, fmt, clippy -D warnings and crystalline-lint
must pass.

## First-line indent stays outside the certificate — 2026-12-12

`paragraph_indent.md` now applies `par.first-line-indent`. It comes from
set-rule declarations, which `styles_supported` admitted as inert, or from the
constructor's custom. The first line's budget would then depend on a paragraph
situation that this preflight does not see. `prepare` therefore refuses the
scope when the chain declares `par.first-line-indent`, `styles_supported`
refuses a delta that declares it, and the existing custom check in
`safe_style` stays. Those lines use the uncertified route; a
`box(width: Nfr, repeat(...))` leader is handled there by boxed.md.

## Quotes by language and region (2026-12-23)

**Decided behavior.** `text.region` is admitted among the typographic keys, as
`text.lang` is.

Prepared on 2026-12-23 after the request relayed by the coordinating session (“Peça para eles continuarem”): vanilla-parity correction of automatic quotes by language and region, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

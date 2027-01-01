# L0 — deferred footnote fragments
Hash do Código: 7dfb7aef

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/footnote_fragments.rs`


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/column-note-regions.toml sha256:ce40781bf12cee5ae49390769448b1ca10968af4eaa5a109399374beab99e619
- 00_nucleo/prompts/_nuclei/layout/footnote-entry-settings.toml sha256:69e358bd5dd06f821f96981bef9ab5c6b6d35b3bc592d2ee41d9f7ecf767698a
- 00_nucleo/prompts/_nuclei/layout/footnote-source-lines.toml sha256:4827d11d78a5a4d37232d59073cdb5ac5c82e329431f1efeae307bc94c8e0578
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42


## Terminal explicit linebreak correction — 2026-10-26

### Measurement before decision

`lab/results/construction/diagnostics/terminal-footnote-break-2026-10-26/baseline.json`
and its received-source archive bind HEAD212aed0449150dd296ceea13fc2be665cc5db01a,
the exact uncommitted R11–R13 state, UTC, diffstat and2165 source/config/L0 hashes.
`lab/results/construction/diagnostics/trailing-footnote-investigation-2026-10-25/receipt.json`
retains eight source-bound paired probes against oracle commit
bd5ebec285505889e8ff1d4f68804ab147a699f3/tree
cac836c07e4dec2a89219370428292393a3216b5, executable SHA-256
9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9.
With terminal explicit break, received product emits4 pages versus vanilla3;
without that final break, page words agree for default/orphan0/widow0/cost0.
The product with terminal break ignores these cost changes in its page grouping.
The paired source/binary identities and full oracle sources are in analysis.json.

`footnote_fragments.rs:235-236,177-178,357-372` resets logical ink on a mandatory
break, appends a pending final false line, then rejects the entire certificate
on any false line. This also skips protected groups, origin reconciliation and
source_lines; the latter gates continuation capacity in footnote_flush.rs:334-339.
Pinned flow/collect.rs:196-228 applies local first/last-line prevention, so a
terminal boundary must not erase protection for previously witnessed lines.
These are language geometry/pagination observations; upstream frame mechanics
and Rust representation are not required parity.

### Exclusive internal obligation and gates

Reconcile only the pending logical line after a terminal mandatory boundary
when it has no matching committed line witness. Preserve every actual empty
line, mandatory boundary, item/decor/position carrier and source body exactly
once. Never trim all trailing false lines, fabricate a witness or delete public
Content. Keep the certificate's exact correspondence with actual capture cuts;
leading/internal blanks, unpaired CR and opaque unsupported bodies retain their
current refusal unless separately measured and specified. Preserve singleton
origin behavior: a terminal boundary may follow a real committed singleton,
so measure and account for that distinction before reconciling its origin.
No source re-execution or callbacks, no exporter or eval change is authorized.

RED measurement refinement: `red.log` and `red-source.json.gz` in the terminal
correction directory preserve three assertional failures and two passing controls.
FixedMetrics singleton without terminal has height6.545, while its committed
terminal form has10.285: the latter includes a post-line advance. Reconciliation
must use the final actual committed boundary with item_count equal to the whole
capture, not subtract a guessed line height/leading or inspect rendered glyphs.
Retain that end witness privately before filtering it out of splittable interior
cuts. Only a tracked pending mandatory break plus exact source/interior witness
count may consume it to replace the frame's terminal extent. Validate all source
and geometric guards before mutation. A terminally committed singleton requires
the measured origin correction even though an undrained singleton does not.

The correction remains in the existing private layout ownership and uses
ADR-0127 continuous flow: no public field, trait, signature, default mode,
phase/order or compatibility change. Pin the existing source-lines Nucleus;
this refines this consumer's finite reconciliation, not a shared public contract.

Before implementation, require assertional RED for terminal-line certification,
protected first group and effective geometry relative to the identical body
without the unmatched pending line. Cover singleton, transparent/style wrappers,
repeated terminal/internal/leading blanks and opaque refusal as bounded controls;
broader blank-line parity is not inferred. Require source-bound RED→GREEN, the
original terminal-note source and cost controls against fixed vanilla, font/size/
page-height variations and complete PDF words/page sizes plus independent SVG
origins/rules at0.001pt in debug/release. Keep painting observations separate.
Revalidate R8–R13, previous A–H/R1–R7 language/render controls, resources/stress,
full workspace tests/build/all-targets/Clippy/fmt/rustdoc, strict/reverse lineage
and zero full-lint violations. Preserve received changes and immutable historical
evidence. Any newly exposed boundary must remain recorded rather than silently
removed or declared universally fixed.

## Measurement before decision

`lab/results/set-page-deferred-corrections-2026-10-21/fit-3/receipt.json` and
`fit-3/tests.log` preserve source state and the measured fresh-note area gap.
The unchanged current-pin oracle sources and actual page text under
`lab/results/set-page-header-implementation-2026-10-21/oracle-crosspage/` show
first-page START or NOTE TEXT, with the later NOTE Figure and SECOND Figure on
page2. Whole-body deferral changes observable note morphology and ordering.
The source-only audit and exact before identities are retained under
`lab/results/set-page-deferred-corrections-2026-10-21/agents/layout/`.

## Exclusive private protocol

Own only private fragment-boundary certification, geometry partition and note-area
reservation from already captured source-owned frames. No public API, entity field,
eval/layout phase, callback solver or source re-evaluation is added.

Actual source traversal captures note paint once, retaining all authenticated
position markers and deferred semantic source anchors. Cuts are item-index and
height witnesses supplied by committed text lines or completed source-owned
Figure/Block scopes. Begin a block scope before its outer source/style/location
carrier is admitted, closing a real preceding line first. Suppress internal cuts
through the entire scope and across nested subframes; preserve each atomic block,
caption, Group, paint_root and destination envelope. Classify every Content
variant explicitly: known textual/transparent and zero-paint source carriers
participate, Figure/Block supply atomic scopes, all other variants disable cuts
for that frame and preserve the prior whole-body path. New variants must force
classification by an exhaustive compile barrier, not a wildcard.

Never infer new semantic facts from painted frames or invent Locations. Partition
only at a certified boundary whose alignment entry ranges do not cross the cut.
Retain all items and markers once; rebase tail geometry, decorations and orphan
alignment origins by the same certified height. Never use arbitrary Y slicing.
A fitting frame retains its complete geometry. A nonfitting certified prefix
reserves the remaining current note area; the unchanged continuation reserves its
actual later area before subsequent main flow. Uncertified oversized content keeps
the prior warning and termination escape. Explicit spacing and literal blank
lines remain causal occupancy.

## Acceptance and limits

The unchanged four original sources require typed query/counter/page values and
actual per-page paint, including first-page note prefix and second-page NOTE/SECOND.
Require causal cuts, no repeated paint/IDs, wrong-edge rejection, source coverage,
rollback, columns, subframe isolation, styles, links, clip/paint-root transport,
unsplittable oversized warning and termination, and current lint/lineage gates.
The finite textual/Figure/Block envelope does not certify all Typst note splitting.


## Accepted block frontier after a full note-area reservation

`lab/results/set-page-deferred-corrections-2026-10-21/green-4/receipt.json` and
`green-4/tests.log` bind the actual source state: NOTE and SECOND physical pages
are correct, but SECOND's Root remains on page1 before its own painter admits
page2. Consequently Header2 counter5 follows SECOND counter4, contradicting the
unchanged oracle Header2 counter4 / SECOND counter5. A Source-wrapped Figure Root
is currently recorded into the preceding carrier line before the feature flush.

When the actual current note reservation consumes all remaining main-flow area,
close the preceding actual carrier line and request ordinary region progress at
the next certified source-owned Figure/Block boundary, before installing/admitting
that block's Root or Location. Use the existing exhaustive boundary classifier
and actual region geometry. Do not retag an event after the fact, change semantic
source anchors, sort by paint, reserve guessed page numbers, or broaden this
bounded block-frontier rule to uncertified source classes.


## Source-consumed spacing and single frontier transition

The actual `break-5/receipt.json` and `break-5/tests.log` under
`lab/results/set-page-deferred-corrections-2026-10-21/` show that capture is enabled
and START has a certified6.6pt break; the remaining frame222.9pt still contains
the full180pt source VSpace. Pinned `flow/distribute.rs:219–227,391–394,650`
consumes absolute spacing in the current region, stops before the following block
and clamps the emitted frame size. Record a typed VSpace end witness only after
its actual source traversal. It retains the preceding occupied prefix height and
actual consumed gap end; transparent source/style carriers inherit that witness.
A cut inside that trailing zero-paint gap clamps emitted prefix height to actual
available area but rebases the tail by the full source-consumed gap end, without
reapplying or manufacturing spacing. Ordinary cuts and uncertified gaps retain
the previous rule. Source/VSpace facts and authenticated markers remain once.

The same measured run shows an extra third page after the block-frontier helper
flushes its carrier. The flush may itself perform the required ordinary region
transition. Capture its actual page/column/rollback generation before flush and
request a further transition only if all remain unchanged. Do not guess the page
number or skip actual source admission; the block Root is still admitted after
the accepted frontier.

Only an explicitly positive, finite absolute VSpace (em component zero and weak
false) certifies a consumed spacing gap in this bounded envelope. Zero/negative,
weak, nonfinite and font-relative/mixed forms disable cuts and keep the prior
whole-body behavior. VSpace's Length has no fractional variant; no fractional
spacing or new spacing mode is introduced here.


## Decoration partition witness

After the four unchanged original controls pass in
`lab/results/set-page-deferred-corrections-2026-10-21/green-6/receipt.json`,
source inspection identifies a separate possible coordinate mismatch: certified
cut heights are normalized to the captured content top, while DecoSegment
baseline_y remains in the actual legacy subframe coordinate system. This is an
inference requiring a causal guard, not a measured failure or permission to alter
text geometry. Capture actual two-line note content with an ambient decoration
collector, split at its real committed first-line boundary, and require each
original decoration segment to accompany its own painted line exactly once.
No chosen empirical font offset or manufactured baseline may be used as expected
behavior. Run the guard RED before any implementation correction.

If confirmed, partition decorations using a source-owned exact capture witness
(such as collector length at the certified boundary), retaining the same tail
translation. Do not compare unrelated coordinate systems, infer from arbitrary
paint Y, add a public field, broaden certified content or suppress the guard.


The first guard run in `decoration-red/receipt.json` and `decoration-red/tests.log`
under the same correction evidence root fails before split: actual original
decoration baseline8.8 differs from text baseline7.7. That refutes the guard's
zero-offset precondition, not the valid decoration transport contract. It does
not demonstrate a split failure. Preserve the producer's original measured
decoration/text relationship: head decoration retains its exact original
baseline; tail decoration receives exactly the same certified translation as
its corresponding painted line. Each fragment still requires one original
decoration and its own line only. Do not repair or normalize this independently
observed pre-split offset through the split correction.


## Exact decoration ownership at a certified cut

`lab/results/set-page-deferred-corrections-2026-10-21/decoration-red-2/receipt.json`
and its test log establish the real split defect: the valid actual first-line
cut returns no head decoration where the original capture owns one. The earlier
`decoration-red` failed an invalid precondition equating preexisting decoration
and text baselines; that refuted premise and original test remain archived.
Preserve the original decoration baseline offset exactly.

Private FootnoteBreak.deco_count records the actual ambient collector length at
each source-owned committed line/atomic/spacing boundary. Partition the original
DecoSegment vector at that exact count, preserving order and segment identity;
shift only the tail's baseline by the same actual cut height as its painted line.
Tail cut witnesses subtract the consumed decoration count just as they subtract
the consumed item count. Never compare absolute decoration baselines to normalized
cut heights or change the decoration producer to conceal the mismatch. Preserve
the unchanged V2 causal guard and all original source/painter controls.


## Direct capacity comparison at the actual-font frontier

### Measurement before correction

`lab/results/set-page-deferred-corrections-2026-10-21/frontier-probe/receipt.json`
binds the actual-font probe executable/source state and both successful original
compile/query operations without input drift. The actual occupied end is
102.06400000000001pt; the assigned reserve is157.93599999999998pt against physical
bottom260pt. Reconstructing the limit as bottom minus reserve yields
102.06400000000002pt. The inverse-subtraction comparison therefore reports false
with delta-1.4210854715202004e-14pt although the same capacity was fully reserved.
This explains why mock-world controls pass while actual CLI SECOND Root stays
in the preceding region. These measured values diagnose the cause; they are not
new product constants or tolerances.

### Exclusive correction

Compare the positive actual reserve directly against current remaining capacity:
`reserve >= max(bottom - (cursor + descent), 0)`, using the same forward
operations as refresh_footnote_reservation. Do not reconstruct occupied space
by subtracting the reserve from bottom. Preserve the same nominal block/source
frontier, preceding-line flush and actual transition-generation guard. No epsilon,
rounding, guessed page, new state carrier, public contract or pipeline phase is
introduced. The real-font original CLI replay, typed values, page paint and
warning inventory are mandatory acceptance evidence; mock metrics alone are
insufficient.


## Private failure transport and spacing predicate

The Clippy RED in
`lab/results/set-page-deferred-corrections-2026-10-21/candidate-2/validation-remainder/clippy.log:125–132`
identifies the128-byte unsplit-frame error carrier. The retained lint report and
`README.md:105` identify the compound VSpace classification guard as V17. Exact
source/owner bytes, hashes, UTC and working-tree state before this correction are
archived in `lab/results/set-page-report-blockers-2026-10-21/agents/layout/before.json.gz`.

Retain the exact exhaustive Content classification and certification envelope.
Factor the unchanged spacing eligibility decision into one private named
predicate. Separately reject weak space, a nonzero em component and a nonfinite
absolute amount, then require the finite absolute amount to be positive. Each
rejection remains explicit; do not hide a compound decision or broaden accepted
values. Return the
unchanged unsplit frame behind an owning Box on the private split helper's error
path. The caller takes ownership back without copying, discarding or altering
items, decorations, source markers, cuts, alignment entries or geometry. Public
contracts, successful split transport and all existing causal guards remain
unchanged. No lint suppression or threshold change is authorized.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.


## R1 — retain the formatted entry marker (2026-10-23)

Measurement before decision: `lab/results/footnote-markers-r1-2026-10-23/baseline.json` and `before/receipt.json` bind exact HEAD, uncommitted changed-file list, source archive, UTC, executable and fixed oracle identities. Successful note and note-successor probes expose generated `[1]` instead of `1`; custom exposes decimal bracket footers despite correctly formatted inline `a` and `(ii)`. Source `footnote.rs:45–48` formats the call; `footnote_fragments.rs:286` and `footnote_flush.rs:156` independently synthesize brackets. Oracle `typst-library/src/model/footnote.rs:305–338` realizes the original note numbering as superscript in its entry. This is visible language morphology; internal queue representation is mechanics.

Classification: ADR-0127 continuous parity correction, private layout metadata only, no public contract, default mode, pipeline phase or compatibility change.

Exclusive obligation: Consume the generated entry prefix supplied by the call owner in the private capture interface. Never synthesize a decimal/bracket marker here. Preserve source cursor routing, certified cuts, decorations and restoration.

Acceptance: tests first must demonstrate actual marker failure before implementation and pass afterward. Cover default, custom and intentionally bracketed numbering, literal body brackets, captured and uncaptured emission, and checkpoint preservation. Reuse generated Content rather than export text replacement. Preserve the existing body styles and note-area model, source admissions, diagnostic behavior and unrelated tests. Full build, tests, lineage and linter gates are required. This does not certify broader entry typography, column placement, nested-note body completeness, call/body migration or oversized-note continuation; measured prior limits remain open.


## R8 — note entry composition and continuation

Measurement before decision: `lab/results/construction/diagnostics/footnote-layout-r8-2026-10-24/before/receipt.json`
records the exact dirty source state and ten current-pin controls. Entry text is
11pt instead of9.35pt, marker x20 instead of29.35; nested loses INNER, split loses
END, and container notes are placed directly under columns. The fixed oracle's
model/footnote.rs and layout/rules.rs resolve entry text at85%, leading0.5em,
indent1em and marker gap0.05em. Queue representation is mechanics; complete text,
source effects, geometry and physical page membership are language observables.
The approved metrics API is bound by the adjacent approval.json; all changes here
are private parity corrections under ADR-0127 continuous flow. This supersedes
only the corresponding older unresolved behavior clauses, not acceptance bounds.
Capture note entries in the effective lexical font/style at85% of outer text,
with0.5em leading (nested entries retain root entry size). Normalize captured item,
decoration and orphan-alignment geometry to the same physical frame top as certified
break heights. Restore parent style/capture in all normal exits. Generated finite
horizontal spacing is transparent to vertical cut certification; do not certify
an arbitrary vertical slice or opaque body. Include clearance/separator and gaps
in the note-area reservation. Keep the original stored source cursor authoritative.

Require module RED→GREEN, original ten paired controls at0.001pt, nested/split/refused/source-once/rollback tests and full workspace/lineage validation.

R8 reference refinement: use the private captured outer_size for clearance1em,
per-entry gap0.5em and separator thickness0.05em; entry size is85% of that
reference. Nested entries retain the root reference. Frame head and tail keep
that exact outer reference. This is private geometry metadata, not a source ID.

R8 capture refinements: push entry size/leading into a temporary typed lexical
chain as well as cached style, so generated superscript Styled merges inherit
entry9.35pt rather than reverting to outer11pt. Restore the chain afterward.
Legacy explicit VSpace can consume positive certified height without appending
source-position items; permit a spacing boundary with unchanged item_count when
its source height progressed, retaining gap_start_height and complete tail. This
is not arbitrary Y cutting; explicit positive source VSpace is the certificate.


R8 continuation line-top certificate: svg-candidate3/receipt.json measures END
at the correct page/baseline but its separator4.675pt too high, exactly0.5em of
entry9.35pt. split_frame currently rebases tail items by the preceding source-gap
end, retaining the interline leading before the continuation. Store a private
FootnoteBreak.tail_start: Option<f64> certified by the actual next ordinary text
line's top after baseline admission, in the same normalized coordinate system.
The feature sets this once per actual boundary, only with enabled capture and
outside atomic depth; no arbitrary Y slicing or source identity inference. Use
that certified tail origin for item/deco/orphan/break rebasing and tail height;
head height/positive-source-gap capacity remain unchanged. Preserve None for
uncertified or script/math first-line geometry. The hub owns storage only.

## R8 workspace regression: explicit line breaks
Measurement before decision: validation-complete3/tests-domain-infra.log records the actual decoration split test without any certified boundary. The newly active legacy dispatch classifies Content::Linebreak as Uncertified and clears cuts, although flush_line already supplies causal committed-line witnesses. Treat Linebreak as transparent to this certificate, preserving real line commit and all atomic/opaque refusal rules. RED is the existing physical_page_note_split_keeps_each_decoration_with_its_actual_line. Verify head/tail text and decoration together; equal-font continuation starts at the same local first-line baseline, with inter-region leading removed. R1 marker test must assert smaller downward y than body, per actual PDF/SVG and coordinate invariant, preserving semantic superscript identity.

### R8 correction to the test's geometric premise
Measurement: validation-complete4/tests-domain-infra.log observes a certified cut, head text baseline5.61pt and tail6.545pt with FixedMetrics. The first line includes a reduced superscript marker and its complete line envelope is not equivalent to the plain continuation. The new tail must start at its actual TextStyle top-edge returned by the injected provider, not an assumed equality with the first marker-bearing line. Keep original head coordinates; require the tail text baseline at its provider top-edge and preserve the exact decoration-to-text relative offset under the same translation. This does not authorize a runtime offset change or a weaker word/page gate. Additional linebreak-current/receipt.json exposes a remaining larger-note pagination limitation (five explicit lines at80pt), separately from the original ten qualified cases; retain it as unqualified rather than declaring universal note parity.


## R9 — long notes with explicit line breaks (2026-10-24)

Measurement precedes this correction: long-footnotes-r9-2026-10-24/baseline.json and before/receipt.json under lab/results/construction/diagnostics/ bind HEAD, exact dirty stat, UTC,2162 inputs and current R8/pinned oracle binaries. h80-n5 places1/2/2 body lines versus0/2/3; both-zero instead requires1/3/1; orphan-zero requires1/2/2. h80-n6 through n9 lose late words because finish.rs:75 bounds drain by queued note count. following-flow incorrectly reserves a non-admitted first fragment and sends TAIL to another page. Original bytes and failed controls remain immutable.
Pinned flow/collect.rs:196–239 resolves strictly positive widow/orphan costs, protects first two/last two and whole-three, ignoring empty neighboring lines. flow/compose.rs:650–730 budgets the first entry against current flow+separator+gap, while757–777 inserts already laid out future-region spill. These source structures are not mandated; physical words/pages, source effects and geometry are language observables.
Classification: private vanilla-parity/correctness correction, ADR-0127 continuous flow. No public field, trait, signature, mode/default, eval/layout phase or compatibility break. Preserve prior gates, callbacks once, static exhaustive dispatch, source anchors and pure injected metrics; no arbitrary painted-frame semantic inference or hard-coded font/page fixtures.

### Exclusive owning obligation

Own source-line certification, legal cut selection, partition and note reservation. Purely scan borrowed source carriers, sequences, textual leaves, explicit Linebreak/Parbreak, zero-paint metadata/update carriers and lexical Styled/Strong/Emph scopes without dispatch/evaluation/callbacks. Resolve existing text_costs strictly-positive widow/orphan from lexical StyleChain. Reject embedded literal newlines, opaque/dynamic/mathematical/block/VSpace source, inconsistent costs within a paragraph, or any mismatch of predicted line count with actual committed cut witnesses. Automatic wraps beyond this exact certificate keep previous behavior. Empty authored lines retain geometry and suppress only grouping across the corresponding empty neighbor.
For the certified complete paragraph, annotate actual cuts inside a protected first-two/last-two/whole-three group with that group's measured height; do not infer rows/paragraphs from painted glyphs or empirical Y constants. A region may cut there only if the group cannot fit the full future region, retaining finite progress for oversized groups. Existing source-consumed spacing and atomic rules stay unchanged outside this certificate. A cut query shared by reservation and emission uses the same available and full future capacities. Partition original item/deco/orphan vectors once; rebase existing tail witnesses and preserve remaining group guards and source ordering. Add private future_capacity to split helper. Adapt the existing decoration-only two-line fixture to explicit zero orphan cost so a physical cut is legal, preserving all transport assertions.
Reserve only an actually admissible first prefix; a wholly deferred initial certified note reserves no current main-flow area, including separator. Certified continuation consumes the future body-region capacity (without subtracting the initial overhead again), and reserves the occupied current area before later main flow. Keep outer-size separator/gap in physical placement. Other certificates/refused cases keep prior policy. Expose a private pure pending-work rank based on unmeasured frames, queued bodies, remaining items/cuts and initial/continuation phase for terminal progress; never count fonts, guessed pages or source IDs.

Acceptance: source-backed module RED→GREEN before implementation, independent positive/zero/negative cost refuters, complete long-note words/markers, no-progress warning escape, actual PDF/SVG physical geometry at unchanged0.001pt, R8 and A–H/R1–R7 preservation, resource recipe, complete workspace/Clippy/fmt/Rustdoc/lint and both lineage gates. Preserve failed attempts and all received unrelated changes.


## R9 — source page-column admission and drain

Evidence before decision: candidate2 and candidate3 receipts under lab/results/construction/diagnostics/long-footnotes-r9-2026-10-24 preserve exact inputs, dirty stat, UTC and binaries. The first passes40/41; the wider68-case matrix refutes retaining context only at segmented exit: page-columns follows columns/flow.rs:119–126, which closes active columns before terminal draining. cols2-h80-n2 also measures Alpha atx20 versus155.2pt; cols2-h100-n3 unnecessarily defers a fitting whole-three entry. Pinned flow/compose.rs:650–777 measures admission at the source carrier and retains future column regions. These physical positions/pages are language, private state/dispatch is mechanics. This supersedes the refuted column follow-up saved in l0-column-followup.json, whose source changes were withdrawn without changing received code.

Classification: private parity/correctness, ADR-0127 continuous flow; no public field/signature/default/phase/compatibility change.

Exclusive owning obligation: Expose the private first certified group-height query for source-before-dispatch admission; do not infer it from paint. Refuse source-line grouping if any authored line has no ink because item-count cuts cannot independently certify an empty line and an additional automatic wrap. Preserve that existing causal geometry path. Apply all protection annotations transactionally after validation.

Require actual carrier-column RED→GREEN before implementation, the wider68-case PDF/SVG contract at unchanged0.001pt, original R8 and A–H/R1–R7 controls, unchanged effects, resources, full workspace validation, both lineage gates and preservation audits.


## R9 — measured following-prose occupancy and frame origin

Evidence before decision: candidate4-flow/receipt.json under lab/results/construction/diagnostics/long-footnotes-r9-2026-10-24 records four real-output failures with full inputs/UTC/binaries: h80-n5-following-lines interleaves TAIL1–8 before the deferred entry, and h100-n8/h120-n20 lose note capacity to a prepared following baseline. All words survive, but physical page membership differs. svg-candidate4/receipt.json passes66/68; Nimbus and Liberation separators differ by0.10285/0.360668945pt while every PDF word coordinate passes. native-overhang-evidence.json refutes glyph-overhang inference: those exact shifts equal (sTypoAscender−sCapHeight)*9.35/upem for the actual faces. sub_frame.rs:327–340 installs an ascender, line_commit.rs:547–590 reconciles the actual text edge, sub_frame.rs:490–515 already normalizes height, and footnote_fragments subtracts the same origin from line witnesses again. parbreak.rs:55–110 records real flow end independently of weak spacing. This is geometry/source admission, not a new language mode or eval/layout phase. ADR-0127 private continuous-flow correction applies.

Exclusive owning obligation: For a validated explicit source-line frame, remove the double ascender-to-cap origin subtraction from its geometry: counter-translate all captured items, decorations and orphan y carriers by the same finite original origin; add it to full height and every break/tail/gap witness. First protected group height includes this corrected source origin; subsequent group heights are translation invariant. Validate all corrections before mutation. Whole-frame body positions remain unchanged under bottom anchoring; split-head separator is corrected, tails retain their certified actual top. Opaque/uncertified paths retain prior geometry. In reservation use explicit queue position to distinguish a wholly deferred first entry from prior admitted entries; never compare floating heights as identity. A certified continuation which occupies the future region retains its occupied area reservation before following main flow.

Require new module RED→GREEN for following prose and one-origin capture, all72 actual PDF/SVG controls at unchanged0.001pt, original R8/refusal/effect-once and A–H/R1–R7 preservation, both build profiles, resources and full workspace/lineage validation.


## R9 refinement — manual singleton drain and zero-paint carriers

Evidence before decision: candidate5 source/commands and receipts under lab/results/construction/diagnostics/long-footnotes-r9-2026-10-24 preserve six GREEN domain tests,68/68 SVG, two of four following-prose controls and a failed original R8 numbering SVG gate. The broad origin adjustment is refuted for one-line entries: sub_frame.rs:409–515 manually drains its final line without the earlier line_commit reconciliation. candidate5-flow confirms remaining prepared-marker occupancy at100/120pt. These are internal corrections under ADR-0127 continuous flow, with no API/default/phase changes.

Exclusive owning obligation: Refine the origin correction to source frames with at least one actual committed break (two or more certified lines). A singleton is drained by sub_frame.rs manual final-line path, which does not apply line_commit negative-ascent reconciliation; its received normalized geometry must remain unchanged. Validate every corrected break height/tail top before mutation. Preserve the newly RED singleton native-numbering controls and a direct singleton geometry test.

R9 V16 gate: full-lint-v16-red.log identifies the new finite certificate wildcard false branch in this owner. Enumerate every currently refused Content variant explicitly, preserving the exact finite acceptance set and normal dispatch fallback. Do not suppress V16 or hide rejection behind a helper. Future enum additions must require a deliberate certificate classification. This is internal information-preservation hygiene under ADR-0127, with identical behavior for existing variants; full lint must become GREEN.


## R9 — preserve deferred stacking after an intermediate paragraph

Evidence before decision: candidate8-queued/receipt.json and candidate8-queued-output.log under lab/results/construction/diagnostics/long-footnotes-r9-2026-10-24 retain three RED font controls: Alpha#footnote[FIRST], then MIDDLE, then Beta#footnote[SECOND]. The eager branch paints FIRST before MIDDLE, then a new queue/reservation forgets that prior placement and puts SECOND at the same footer baseline. This is a regression against the received deferred collector, not an allowed rendering change. The earlier72-case cohort passing does not certify this boundary. The correction stays private within layout under ADR-0127 continuous flow; no public/default-mode/phase changes. It supersedes the early-placement obligation above.

Exclusive owning obligation: A fresh causally empty region with a certified initial entry which cannot admit its first protected group reserves the logical whole region for the one empty initial fragment. A current main-flow region which wholly defers its first entry still reserves zero. Existing line continuations and admissible prefixes retain full occupied-region reservation; a fitting whole final entry reserves its actual clearance/gap/height and remains queued, allowing later main flow and notes to share the ordinary collector. Preserve literal/explicit-space causality.

Require the new stacked-entry module RED→GREEN and all75 PDF/SVG controls at unchanged0.001pt, all original R8 and A–H/R1–R7 controls, full workspace/lint/lineage/resource gates. Keep failed eager-placement receipts immutable.


## R11 — literal and nested long-note source preservation

Measurement before decision: `lab/results/construction/diagnostics/long-footnotes-r11-2026-10-24/baseline.json`, `received-source.json.gz` and `before/receipt.json` bind clean HEAD212aed0449150dd296ceea13fc2be665cc5db01a, current inputs, UTC and the source-equivalent received binaries against fixed oracle bd5ebec285505889e8ff1d4f68804ab147a699f3. The literal5-line note emits only L1/L2 on one page versus all five on three; the6-line nested note omits L6. text.rs:161 limits mandatory literal splitting to superscripts, while paragraph_plan.rs:62 rejects subframes. footnote_fragments.rs:197 rejects literal CR/LF, and its boundary_role marks Footnote uncertified, clearing original cut witnesses. Pinned inline/collect.rs:156-196 carries actual text and mandatory boundaries, flow/collect.rs:196-239 protects source line groups, and model/footnote.rs:305-339 retains each original note body. These are complete text/geometry/physical membership observations, not serializer bytes or a required upstream algorithm.

Classification: private parity correction under ADR-0127 continuous flow. No public field, trait method, signature, mode/default, phase or compatibility change. The shared source-line obligations are pinned by the owning L0s through the new nucleus; productive ownership remains1:1.

### Exclusive owning obligation

Extend only the inert source-line certificate to LF/CRLF in captured Text, refusing unmatched CR. Count those authored boundaries with the same lexical costs as existing Linebreak nodes and require exact agreement with committed cuts. Keep the existing empty-line/automatic-wrap/opaque-source refusal rules. Treat an original nested Footnote as an inline marker leaf in both the boundary classifier and source scan; its deferred body owns its separate capture and must not be scanned or laid out again by the certificate. Preserve the original generated marker dispatch and nested queue/plan/frame registration exactly once. Do not certify FootnoteEntry or arbitrary opaque children by association. Retain transactional protection/origin validation, authenticated item/deco/alignment partition and bounded progress. This supersedes only R9's literal-newline rejection and Footnote-leaf refusal, not other finite limits. Require source-backed RED tests for literal terminal-line coverage, nested terminal-line coverage, CRLF and source-once guards, original R8/R9/R10 actual PDF/SVG at0.001pt, expanded note matrices, full workspace/lint/lineage/resources and preservation gates.


## R11 refinement — actual column capture origin

Measurement before decision: candidate1-evaluation.json, candidate1/source receipts,
68 GREEN PDF controls and candidate1-svg/receipt.json under the R11 evidence root
bind exact inputs/UTC/binary. Eight column cases retain separator-only SVG offsets
0.10285pt (Nimbus) /0.360668945pt (Liberation), while every glyph origin and word
box qualifies. The first-column split head is too tall by ascender minus cap-height;
its co-translated paint cancels the error under bottom anchoring, hiding it from
PDF word bounds. The continuation separator already qualifies. line_commit.rs:563-576
clamps the negative ascent correction in column mode; sub_frame.rs:232-233 installs
legacy geometric_text_lines=false during footnote capture. The previous R9 origin
counter-translation is therefore applicable in an ordinary capture, but not in that
legacy column capture. This is an internal source-derived geometry correction,
not a font coefficient, arbitrary Y slicing or new public/default/phase change.

Require an injected nonzero ascender/cap-height provider RED comparing committed
two-line split-head height in ordinary and column capture, retaining its already
equal bottom-anchored glyph positions. Apply only the actual negative-reconciliation
origin correction for the capture's context, keeping base normalization and all
item/deco/orphan/cut transport unchanged. No line_commit or subframe policy changes,
no new state/API and no threshold relaxation. All68 PDF+SVG, original R8-R10,
full workspace/lineage/resource and source-once gates remain mandatory.

Retain validation of the original ascender-to-cap origin before applying a context-zero correction; a nonfinite provider value cannot become a valid certificate by being replaced with zero.


## R12 — shared-flow footnote entry settings

Measurement before decision: `lab/results/construction/diagnostics/footnote-entries-r12-2026-10-24/{baseline.json,received-source.json.gz,before/receipt.json,before-expanded/receipt.json,type-probes.json}` binds the received R11 dirty tree at HEAD212aed044, fixed oracle bd5ebec285505889e8ff1d4f68804ab147a699f3/tree cac836c07e4dec2a89219370428292393a3216b5/SHA9b237315..., sources, binaries, UTC and exact changed-file list. Original indent/gap are ignored; explicit separator:none retains a rule. The short clearance control alone is not an admission witness. Expanded54 sources include actual three-font settings, affine units, aliases, text/string/line separators, shared versus local and late scopes, and literal continuation. Clearance30pt at80pt page height yields three vanilla pages (carrier, empty region, complete entry); received yields one. Local block overrides and late settings do not change the shared entry configuration; a global2em indent also applies to an entry called under a local0pt override. Pinned rules.rs:400–410 resolves indent inside the85% entry; flow/mod.rs:275–282 resolves separator/clearance/gap from shared outer styles, and flow/compose.rs:645–677,794–833,977–994 uses actual separator height and gap for admission/placement. Integer lengths including0 are rejected, string separator accepted, positional and unknown settings rejected. These observed geometry/syntax/diagnostics are language; storage and dispatch mechanics need not mirror upstream.

Classification: internal parity correction under ADR-0127 continuous flow. Keep all public entity fields, traits, signatures, modes and pipeline phases unchanged. New state is private layout state only, not a new language setting. Preserve the exact received R11 source and historical evidence outside this declared scope.

Exclusive owning obligation: Capture resolved private entry settings before reducing the entry style and retain them through every split head/tail and region defer. Reservation and future cut capacity use actual clearance, separator footprint and gap rather than hard-coded outer multipliers. Preserve R11 LF/CRLF/nested line certification, actual column origin correction, all paint/deco/orphan transport, once-only body capture and unpaired-CR/opaque refusal. Add no public fields and do not lose the private settings when reusing captured frames.

Require source-bound assertional module RED→GREEN before runtime changes; actual PDF complete per-page words/page sizes and SVG glyph/rule geometry at unchanged0.001pt in debug/release; preserve original R8–R11 corpora and all A–H/R1–R7 language/render controls, full workspace/tests/Clippy/fmt/rustdoc, full lint and both lineage gates, resource/stress gates and received evidence. Configuration warnings and old unrelated limits remain explicit.


## Issue 8935 residual — physical entry scope and original note marker

### Measurement before decision

`lab/results/construction/diagnostics/issue-8935-residual-2026-10-31/{before.json.gz,baseline-build.json.gz,baseline-tekt.json.gz,baseline-vanilla.json.gz,reference-geometry-before.json.gz}` preserves HEAD3c6b0ce7, the exact concurrent uncommitted changed-file list, UTC, source/L0 bytes, argv and executable SHA-256. Current oracle commit64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17, binary22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34. Compact repeated headers retain one logical member from approved #8954, but entries distribute 0/1/2 while the oracle's unreferenced control has one per page. Narrow Box reproduces deferred/narrow entry outside Table, unlike ordinary prose. Alphabetic call/entry a has decimal ref:1 outside Table; vanilla ref:a. Footnote marker styling is language morphology, not a demand to copy upstream mechanics.

`footnote_fragments.rs:690-695` subtracts page margins from the local cell region. `sub_frame.rs:373-374,813` zeros/restores reserve while new captured notes remain queued, and refresh refuses is_sub_frame. `references.rs:376-382` formats other counters as decimal without consulting Footnote; pinned model/reference.rs:281-282 clones the original note into a reference and model/footnote.rs:117-121,148-154 uses its pattern/superscript display. These observations support a shared physical-scope loss for Table/Box and a distinct generic-projection loss for references; one arithmetic cause for both is not inferred. Correct text but wrong page/entry line or marker styling, repeated effects, changed counters or measurements refute closure.

### Exclusive internal obligation

Use the footnote owner's private physical entry-region width when capturing the original deferred entry. Preserve prefix, original body, deferred source cursor, cuts, settings, origin reconciliation, styles, markers, causal ordering and continuation. Do not infer source facts from paint or rerun the body. Local cell/Box width remains the call's width, independently of its page-owned note entry. Require a direct narrow-subframe versus page-frame height/line control and existing column/continuation tests.

ADR-0127 continuous flow: this restores measured note semantics/pagination/morphology within existing layout, without public entity/trait/signature, new mode/default, pipeline phase or compatibility change. Preserve all approved #8935 identity/measurement/header replay work and concurrent Figure/math changes. L0 first, scoped reseal after V15/V26, minimal module/integrated RED before implementation, then GREEN. Revalidate all seven original #8935 tests, ordinary/Table/Box, repeat:false, later real note/query/counter/duplicate/hidden controls, general note/column/continuation pagination and complete PDF text plus PDF/SVG painting. Existing one-logical-member semantics intentionally differ from vanilla's repeated-header counter defect. Use exclusively the residual task's RAM target, one compilation job, 12GiB ceiling; leave combined workspace qualification to the coordinator.


## Footnote column and lexical-numbering correction — 2026-11-01

### Measurement before decision

`lab/results/construction/diagnostics/footnote-columns-numbering-2026-11-01/{before.json.gz,baseline-build.json.gz,baseline-tekt.json.gz,baseline-vanilla.json.gz,general-before.json.gz}` binds HEAD3c6b0ce7, uncommitted tree/exact diffstat and source/L0 bytes, UTC, argv and executable SHA. Oracle commit64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17, binary22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34. Global/alias/local set is ignored at the call (H1/ref1 instead of Ha/refa); query numbering field is missing. Short standalone columns already match; long explicit columns use three product pages versus two oracle pages, and Box notes occupy the wrong column while main rows ignore note area. Existing pending queues and page_column_notes distinguish ownership, but refresh refuses columns, flow selects fixed segments on any colbreak and final flow guesses page bottom. Native physical text/coordinates and lexical values govern acceptance; buffer/match shape is mechanics. No intent is inferred from source inspection alone.

### Exclusive obligation

Refresh reservations in active physical continuous columns as well as ordinary pages, preserving refusal inside local subframes and isolated legacy segmented regions. Keep captured frames, cuts, queues, styles, source cursor and all existing text/terminal/continuation safeguards. Do not infer identity or rerun note bodies.

This is internal convergence/restoration of existing language behavior under ADR-0127 continuous flow: no public entity/trait/signature, user mode/default, compatibility break or eval/layout phase change. Preserve the constructor's raw morphology and all #8935 identity, measurement and header replay corrections. Nucleus obligations are shared only through these full pins; each source retains its canonical sole owner. Require minimal real RED before production code, GREEN, prior14 #8935, footnote/subframe/column suites, bilingual source controls, full PDF extraction and SVG paint checks. Use only the task's exclusive /dev/shm target, one compilation job, 12GiB process limit, preserve concurrent work and do not commit/push. Global combined qualification remains separate. Any new public carrier or phase need stops at a concrete proposal for human approval.

## Balanced columns parity (2026-12-07)

Measured from base `fc94ba378` (clean tree) against the pinned oracle `lab/typst-original/target/release/typst`, with the uncommitted working tree of this package (changed files listed in the package report) on 2026-12-07. `ColumnsElem` gained `balanced: bool` and `separator: Option<Content>` (`01_core/src/entities/elements/columns.rs:27-28`). This owner constructs or matches `ColumnsElem`; its test fixtures spell the two new fields with their defaults (`false`, `None`); behavior is unchanged.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity feature — balanced columns.

## Footnote reference and numbering parity (2026-12-07)

**Measurement.** Vanilla's footnote body is `FootnoteBody` = `Content | Label` and its numbering is `Numbering` = pattern | function (`lab/typst-original/crates/typst-library/src/model/footnote.rs:81`, `:86`, `:185–197`). A label body references another footnote: its marker displays the counter of the declaring footnote with the referencing note's own numbering, it steps no counter (`:175–179`) and the flow lays out no entry for it (`crates/typst-layout/src/flow/compose.rs:636`); `declaration_location` reports `referenced element should be a footnote` and `footnote cannot reference itself`, and a missing or repeated label reports the label query error (`footnote.rs:157–170`). A numbering function is applied through `counter.display_at` with the declaring location as context, for the marker and for the entry (`:150`, `:323`). At base `72ca50f2c`, `native_footnote` accepted only a content or string body and a string numbering (`01_core/src/compiler/stdlib/structural/footnote.rs:36–41`, `:48–57` at base), so `layout/flow/footnote.typ` `footnote-ref-call` and `footnote-self-ref` and `pdftags/footnote.typ` `footnote-tags-ref-to-other-footnote` failed only in Tekt with `expected content or label, found label`, and `pdftags/link.typ` `issue-7301-link-tags-empty-link-body-footnote` failed with `expected string or function, found function`; `set footnote(numbering: f)` warned that it had no effect (`01_core/src/compiler/eval/rules/set.rs:207–210` at base). Classification: the accepted body and numbering, the counter, the marker text, the entries and the errors are language semantics. Applying the numbering function in the existing runtime introspection post-pass, as equation numbering functions already are, is mechanics and changes no pipeline phase.

**Decided behavior.** Test-only: the `FootnoteElem` literals in this unit's tests gain `reference: None`; no production behavior changes.

Provenance: base commit `72ca50f2c` (clean tree), release product binary SHA-256 `e1b7c5a3778d3b727e22c1e326871392cb37bc89330700e4b2be4b6d02915474`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `layout/flow/*.typ`, `model/*.typ`, `pdftags/*.typ` and `introspection/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of footnote references and numbering functions without a pipeline phase change.

## Holding and queuing notes again (2026-12-31)

The notes queued by a row trial can be taken out with their plans and frames and queued again one by one, refreshing the reservation, so that each joins the page of its fragment (see `grid/cell_emission.md`).

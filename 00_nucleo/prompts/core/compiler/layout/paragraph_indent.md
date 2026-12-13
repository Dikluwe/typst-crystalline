# L0 — paragraph_indent
Hash do Código: 79c19b65


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/paragraph_indent.rs`
**Architecture:** ADR-0107/0108/0109/0127/0129/0130.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12


## Evidence before specification

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

First functional RED→implementation leaves RTL Spec.dir LTR: cursor receives right100 while paragraph.rs:427–436 transports text.dir in custom chain rather than isolated TextStyle::from. Full lexical-trunk Value::Dir must supply direction, with typed/LTR fallback. Checkpoint controls must capture a committed drained-line boundary as suffix protocol does, not demand recovery of a prefix already moved between buffers by an artificial transaction; retain prefix-text proof/discarded-attempt exclusion/restored continuation indent.

The 12 SVG decoration pairs in bibliography-hanging-2026-10-18/deco-before.json.gz with corrected deco-inspection.json line/path read use the initial 9026-suite freeze/pinnedbd5ebec oracle. Overline h10 has second-line text x18/stroke x8 versus vanilla stroke x18; h0 already differs vertically/thickness/tail. decorations.rs:43–45,76–78, line_commit.rs:615–619 and sub_frame.rs:350–354 use global line starts. This measures horizontal language geometry, not required vanilla buffers. Negative preview can precede actual cursor before material; end>preview alone proves no segment. Double origin/early compensation consumption/baseline-end-thickness-text-region changes outside horizontal delta refute correction.

## Exclusive ownership and current contract

Layer L1. Sole consumer: `01_core/src/compiler/layout/paragraph_indent.rs`. Own private Copy Spec(initial/continued offset, Dir), local Paragraph/Inline context State with scope/line application/commit, and pure Shape(initial/continued widths). Shared nucleus supplies invariants. No I/O/eval/callback/location/public Content mutation.

Scope is complete lexical trunk: factor only a wrapper covering the entire substantive set, traversing Source/Located/Realized via already-ready view. Multiple siblings do not form value consensus. Resolve em through trunk TextStyle and Dir through trunk custom text.dir Value::Dir with typed/LTR fallback, never partial-run direction. Partial par.* declaration interrupts through `00_nucleo/prompts/core/compiler/layout/style_scope.md`; it is not a typographic fragment within a larger global preparation.

Classify container fragment through closed Content: Par/Parbreak/flow objects require Paragraph, simple inline does not. Recurse Sequence/Styled/transparent envelopes; Box/inline math/raw are exterior inline units with own body, Raw/Equation/Quote use block flag. Do not execute Dynamic/ContextBlock/ShowRecipe to predict form. Opaque input does not certify paragraph and uses explicit admission when materialized. Exhaustive nominal matches retain every variant distinction, no silent catchall; groups are deliberate layout classes, not all-alternative test proof.

Generic Paragraph uses Spec(0,h), Fragment uses Spec(0,0). CSL hanging may provide pending Spec(-h,0) compensation inside already-installed h inset. Read without consuming during prepare/select; consume when material unit receives origin. Retain initial shape until first logical line commits even after regional admission. No HSpace/text/Par/tags/Location. After first line, normal inset bounds retain all continuations/body substructures. Auxiliary subframes suspend exterior queue; checkpoint preserves it.

Apply cursor once per line from directional initial edge, moving initial Literal carriers by same horizontal delta as needed. Query effective bounds without rewriting global line_start_x/width. Pass initial/continued widths to both selectors. Physical break commits line, paragraph boundary clears scope, new region only reopens application. Nonmaterial presence creates no height. Negative/extreme offsets remain real, without clamping away semantics or first-overlong progress.

Dispatcher hooks remain thin: origin only for inline layout units; finalize scope after confirmed flow boundary or explicit pagebreak/colbreak. Classification/formula/policy stay here. No paint-based repositioning of semantic/Location origins.

Private read-only cursor_start previews only still-unapplied Spec/compensation delta, without scope creation/queue consumption/material admission. RTL gets no physical cursor delta and retains existing alignment; no-Spec geometric fallback is zero. Provide private read-only applied query for decorations. Decoration owner requires actual applied origin for final preview-shifted segment when none flushed; do not create scope/admission/paint/height to satisfy empty body.

## Acceptance and explicit limits

This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin 1279707, under 12GiB/High 8GiB/swap 0/jobs 1. No publication.

Before implementation add real functional RED through current APIs, not a missing future helper. Cover set/constructor, zero/negative/absolute+em/partial fonts, first/continued lines, repeated/empty boundaries, Simple/Optimized/hyphenation, RTL, inline/Par containers, pages/checkpoint/subframe and bibliography/default/override. Then discriminate shape/cost inputs rather than mirror helper arms. Preserve logical text in extreme frames; cropped PDF proves no deletion/copy. Repeat prior corpus/bilateral matrix and declare prior metrics/realization debt open, without relaxed controls. V15/V26 precede reseal/implementation, full gates/12GiB/no publication; whole objective/R3-T1 remain open.

Decoration tests cover all three origins/signs, entry after break/subframe and empty body/metadata/empty Par with negative h. Preserve previous vertical differences; horizontal refinement certifies LTR only and full decoration/RTL geometry remains unmeasured. Keep original checkpoint boundary semantics while proving prefix text/discard/restored continuation.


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

Use the paragraph-owned chain_direction for Spec.dir; keep indent amounts, geometry, eligibility and restoration unchanged.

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

## Diagnostic catalog migration (ADR-0133)

The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Cited entries and unnumbered title (2026-12-11)

Test-only: the bibliography controls install their plan through `BibliographyPlans::cited` and state `full: None` in the element literal (`00_nucleo/prompts/core/compiler/layout/bibliography.md` (same section, with the measurement)).

Approval: granted by the owner on 2026-12-11, including the new `full` field of `BibliographyElem`.

## First-line indent and paragraph situation — 2026-12-12

### Measurement before decision

Product HEAD 1e587c11b (Tekt line) plus the uncommitted fractional-leader
correction (boxed.md 2026-12-12), built with `cargo build --locked -p
typst-wiring`. Vanilla pin lab/parity/vanilla.json: commit
a6dcd82927b2a44bb089bc9151e29566e84e7d5a, executable SHA-256
e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b (matched).
`pdftotext -bbox` word x on the default page (margin 70.87pt, 11pt text):

| source | vanilla | product |
|---|---|---|
| `#set par(first-line-indent: 1em)` then `P`, blank line, `A` | P 71, A 82 | P 71, A 71 |
| `P`, blank line, `#set par(first-line-indent: 1em)`, `A`, blank line, `B` | A 82, B 82 | A 71, B 71 |
| `#set par(first-line-indent: (amount: 1em, all: true))` then `P`, blank line, `A` | P 82, A 82 | P 71, A 71 |
| `#par(first-line-indent: (amount: 1em, all: true))[A B]` | A 82 | A 71 |
| `P`, blank line, `#par(first-line-indent: 1em)[A B]` | A 82 | A 71 |

The value is accepted, validated and readable through context. However,
`Spec.first` is always 0 and the constructor only validates the argument, so
layout ignores it.

Pinned source: `typst-layout/src/inline/mod.rs:198–215` gives the condition,
`collect.rs:178–181` a leading indent item and `flow/collect.rs:48,111,186,286`
the situation. The flow starts First, a column break resets it to First, a
paragraph makes it Consecutive and a block makes it Other. `v`, `place`,
`flush` and tags leave it unchanged. The indent applies when the amount is
nonzero and the situation allows it:
- Consecutive: always;
- First: only with `all`, and not in a list (`in_list`: list depth, enum
  parents or terms within);
- Other: only with `all`.

The horizontal alignment must also be the direction's start. Inline layout
without a paragraph situation gets neither first-line nor hanging indent.

### Decision

ADR-0127 continuous flow: vanilla-parity correction of an accepted property
that layout ignored. No public field, signature, default or phase changes.

State owns a private situation (First/Consecutive/Other). Every new state,
including a container fragment, starts First. Ending a paragraph that admitted
material (`started`) makes it Consecutive. After a direct block-level leaf,
`after_content` sets Other. The leaves are:
- Block, Heading, Title, Figure, Table, Grid, Columns, Stack, Pad;
- List/Enum/Term items, Terms, Outline, Outline entry, Bibliography;
- block Raw, block Equation and block Quote.

Transparent wrappers (Sequence/Styled/Source/Located/Realized/Align/
Strong/Emph/Link…), VSpace, Place and Flush never change it. Colbreak,
Pagebreak and SetPage end the paragraph scope and reset it to First. SetPage
ends the scope so that the next paragraph's Spec is resolved under its own
chain, not under the page run's outer trunk. An explicit Par keeps its private
state but enters it through `enter_par` and leaves through `leave_par`. Those
carry the situation in and back out, so the paragraph sees what precedes it,
and what follows it sees a paragraph.

In Paragraph context, `start_chain` sets `Spec.first` to the resolved amount
(em at the trunk TextStyle) when the vanilla condition and the start-alignment
condition hold (`explicit_line_alignment` None/Start, Left in LTR, Right in
RTL). `in_list` reads the chain's `list.depth`/`enum.parents`. The value folds
the set-rule declarations `par.first-line-indent`, outermost first: a length
sets the amount, and a dictionary sets the keys it names. The `par(...)`
constructor's custom `par.first-line-indent`, a field, folds last. Inline
context keeps Spec(0,0), and the CSL escape keeps its precedence. This
supersedes "Generic Paragraph uses Spec(0,h)" with Spec(first,h).

### Acceptance

RED→GREEN in `03_infra/src/pipeline/tests.rs`
`first_line_indent_follows_the_paragraph_situation` covers the five rows
above, a heading or block before the paragraph (Other), a list item's first
and second paragraph, center alignment and a column break. Upstream sections
`par-first-line-indent`, `par-first-line-indent-all`,
`par-first-line-indent-columns`, `justify`, `issue-1050-terms-indent` and
`outline-first-line-indent` are compared against the pin. Their text positions
must match, or each remaining difference must be shown to exist without
first-line indent. Hanging-indent, bibliography escape and decoration controls
must stay unchanged.

Planned scopes: `following_shape` gives `paragraph_plan.md` the Shape of a
later paragraph in the same scope (Consecutive first-line indent, scope
hanging indent). Without it, the planner would select those first lines at
full width; an unindented first line widens by the indent and is then shrunk.
Measured on `#set par(first-line-indent: 10pt)`, then `P`, a blank line and a
wrapping paragraph: vanilla breaks the first line before "enough" with the
normal 2.75pt gap after `A`, and the product had 2.39pt gaps and fitted
"enough".

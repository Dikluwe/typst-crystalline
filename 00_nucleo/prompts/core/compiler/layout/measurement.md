# L0 — measurement
Hash do Código: 64bbcdbc



**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/measurement.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/coordinates.toml sha256:3921c80230cfcc66a807429fbf8bc07ee090bae4988c351b6524023038bab84b
- 00_nucleo/prompts/_nuclei/layout/intrinsic-literal-width.toml sha256:49b2cc837799c63414a2f68dfd25375d2238543b9bd1d502adadfc78a8df6ab1
- 00_nucleo/prompts/_nuclei/layout/relative-line.toml sha256:4d97941169e8f16d10287bb1cb938752181434dab2c76b72cf90f355073c59b9
- 00_nucleo/prompts/_nuclei/layout/subframe-inline-extents.toml sha256:ec315f38498aa37ead497fdcb72cdd7e401cd00752baf5a535c2b5fae69374ed


## Evidence before specification

The current consumer implements the operations specified below at `01_core/src/compiler/layout/measurement.rs:27`, `01_core/src/compiler/layout/measurement.rs:64`, `01_core/src/compiler/layout/measurement.rs:354`.

Source inspection establishes current behavior and mechanical ownership; it is not a new bilateral parity measurement or evidence of upstream intent. Observable text, morphology, geometry and errors remain language-level obligations; buffer layout and traversal structure are implementation mechanics. Historical probes and their snapshot-specific qualifications are recorded in `lab/results/construction/diagnostics/sanitization-layout-history.md`. The former reference `9f2b6e8715237cb086899a42873660fe744622e8` and older vanilla pins are historical snapshots. They do not certify later snapshots. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for a new comparison.

Pinned bilateral `lab/results/construction/diagnostics/grid-vanilla-phase-2026-10-03.md` measured four Auto-column starts with accumulated 0/2.5/5.0/7.5pt drift. With fixed columns, all 320 starts matched x within 0.001pt. Language probe measured 2.5pt space at Libertinus Serif 10pt in both engines. `measurement.rs:70-96` adds a space after every word, including last; `grid/tracks.rs:79` uses it for Auto. Pinned vanilla `lab/typst-original/crates/typst-layout/src/grid/layouter.rs:967-1100` measures cell frame. Causality still requires ablation/RED→GREEN; complex-cell equivalence is not established.

Paired sources/binaries are in `lab/results/construction/diagnostics/dupla-avaliacao-auditoria-2026-10-05/bench-paired-measurement-red.json.gz`. show_grid320 has width/raster divergence in geometry-measurement-red.json.gz: emission keeps text but constrained dispatcher at `measurement.rs:69` falls back to no extent for realization transports; no-show control matches. This is an internal trial regression, not vanilla intent.

`lab/results/construction/diagnostics/block-tabela-fluxo-2026-10-06/before.json` preserves state/HEAD/stat/status/L0/source/binaries. Predecessor espaco-terminal-2026-10-06/verification.json.gz measures six tables: ABC/123/Arabic take two Tekt lines versus one at historical pin 9f2b6e871. `measurement.rs:104-113` takes max child widths/summed heights for inline Styled/Text/Space Sequence; pinned grid/layouter.rs:967-1100 measures full frame. RTL Block with terminal LTR Literal shifts ABC3.49658pt per space: `block.rs:315` uses line_content_right excluding every separator; `page_geometry.rs:143-154` already separates Literal-auto extent from line ink. `tracks.rs:108-113` anchors every column at left margin, even Auto RTL; oracle single column ends at right margin. These are geometry/text observables, not algorithm/byte requirements. Remaining wrong breaks/anchors or weak-space/fixed-column/style/line/paragraph regressions refute full-frame/anchor hypothesis. Do not infer historical intent from P80; intrinsic-extent nucleus distinguishes container dimensions from ink/line alignment.

`lab/results/construction/diagnostics/table-origens-d08b3c2-2026-10-07/baseline.json.gz` records HEAD/working tree/UTC/sources/argv/binaries against historical pin `9f2b6e8715237cb086899a42873660fe744622e8`. Existing ShowRecipe/Located/Realized branches contain the corresponding transparent operation; Source must not leak as observable content. Human approval `confirmo` was received 2026-10-07; contract: `lab/history/construction/records/00_nucleo/materialization/table-origens-d08b3c2-2026-10-07/contract.md`.

box-composicao-2026-10-13/core-first.log records measure_preserva_baseline_causal_de_texto_box_vazio_e_composto failure: `measurement.rs:509-512` reads line_inline_ascent/descent leaked by subframe; correct parent restoration removed that implicit channel.20pt Box shifted 3pt still requires 17pt and expectation must not relax. Source/owner/prior state are in before.json.gz. Inspection of `measurement.rs:272-294` finds explicit width only constrains body then returns bw+inset, and explicit height only minima body, contrary to nonfractional box-dimensoes-2026-10-13 measurements. Direct prechange tests use empty/larger bodies with inset/outset and require 20×14pt for explicit 20×14pt even when max_width is smaller; initial owner snapshot is in before.json.gz.

## Ownership and contract

This prompt owns only the named consumer. State storage and general coordination remain in `00_nucleo/prompts/core/compiler/layout/mod.md`; the contract below defines this unit's operations, not ownership of that hub.

Own constrained Content/Stack measurement and isolated intrinsic measurement with causal width, height and baseline. Constrained dispatch handles the current text, sequences, shapes/curves, spaces, containers, columns, alignments and lexical-style cases using injected metrics; unsupported cases retain their current fallback. Relative Block dimensions reuse `00_nucleo/prompts/core/compiler/layout/block.md` resolution against the outer available region. Do not perform an emission walk merely to allocate fractional siblings.

Preserve the public `measure_content_real` pair and internal baseline-bearing companion: build an isolated zero-margin Layouter/subframe with the supplied chain, metrics and sizer, lay out once, and derive dimensions from the produced items/cursor/inline extents. Baseline is causal composition, including boxes/equations and inset, not a plain-text-classification shortcut or unconditional height baseline. A private extent marker, where the source uses one, preserves that measured extent without a new public Content variant. Restore lexical measurement style. Do not mutate the emitting Layouter's locator, commit its pages, iterate document fixpoint or execute callbacks.

For constrained Text, count spaces between consecutive words, never an artificial trailing space per line. Break selection compares next-word width plus separator when a word already exists. Preserve width constraint, line-count height and other dispatcher arms.

Constrained measurement projects Realized to visual and Located/ShowRecipe to body using existing branches. Consumed original adds no width/height. No recipes/callbacks/identity allocation. Existing transparent ShowRecipe.body delegation also accepts Source.body without independent origin execution/public carrier/Location; preserve this unit's classification/preparation/serialization.

For structurally inline Sequence (Empty/Text/Space/Newline/Sequence, Styled, Strong, Emph and certified transparent Realized/Located), measure whole flow once in isolated ephemeral Layouter with injected metrics, current chain/style, supplied finite positive width and Left measurement alignment. This removes exterior translation, never linguistic direction. No callback, constrained-measure recursion from helper, emitter locator/page effects or content reexpansion. Derive pinned intrinsic extent from emitted items and produced height, clamping width to supplied budget. Noninline/Linebreak/Parbreak/containers/unknown retain prior dispatcher; simple Text retains its current path. Inline Sequence is not vertical Stack; preserve lexical segmentation/styles/wrap.

Read returned last_sub_frame_inline_extents rather than restored parent-line state. Preserve width/height/baseline formulas and causal P1491 expectations.

For nonfractional Boxed, resolve explicit total dimensions and measure body within width minus inset. Return explicit size if present, otherwise natural+inset; outset occupies no space. Do not emit/replay callbacks/mutate emitting instance. Fractional arm retains prior behavior until its separate composition stage.

## Acceptance and limits

Preserve the unit's current rendered content, morphology, causal positions/pages, styles and diagnostics, including the explicitly documented limits. Follow the existing static descendant interface without altering public signatures, defaults, compatibility or pipeline phase. This documentation does not authorize implementation of unresolved proposals.

Require RED→GREEN for one/multiple-word/wrap cases, bilateral Auto geometry before/after and fixed-column control. Transport width/height tests and paired textual-show-table geometry rerun are required. These are internal ADR-0127 corrections with no new public contract/default/phase/flag/dependency/unsafe.

Preserve exclusive ownership/static dispatch without I/O or a new signature/trait/flag or eval↔layout phase. Source-origin tests/C2/C/macro collections/builds/lineage are required before certification.

Inline-result nucleus fixes result versus restored-state distinction. P1491 must pass unchanged with checkpoint/layout suite. Nonfractional Box dimension correction requires RED→GREEN and unchanged grid/preflight expected outputs; fractional composition remains excluded.


## Batch D V16 measurement (2026-10-19)

Evidence precedes the decisions below. The exact HEAD, uncommitted file list,
UTC, source bytes, argv, source/output/binary SHA-256 and pinned oracle recipe
are recorded in `lab/results/v16-corrections-2026-10-19/batch-d/agents/measurement/probes/png-before.json`.
The oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, binary SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
SVG geometry is evidence of occupied layout space, not a byte-equality contract.
These observations establish behavior; they do not infer upstream intent.
`measurement.rs:138-426` omits Image, Equation and Figure. Caller
`grid/tracks.rs:94-125` already uses real subframes for nested Table/Raw and
composed visuals; single Image/Equation/Figure reach this dispatcher. The pinned
Auto-grid probes measure next-column x = 0 versus 40pt for Image and captionless
Figure, and 0 versus 23.124444444pt for `$x + y$`. Shape and nested Table are
40pt in both products; Empty/Metadata are zero. Fixed 40pt controls preserve
40pt in both. Align/Styled image wrappers repeat the zero-width loss. Therefore
these three demonstrated omissions cannot be ratified as neutral fallbacks.
`equation.rs:105-138` derives layout through the math engine and carries callbacks;
`figure.rs:31-94` updates figure progress/prefix before drawing caption.

### Decision, bounded correction and refuters

Add Image measurement using the existing image dimension calculator and injected
sizer, returning the requested target rectangle when present (cover ink is not
the occupied width), otherwise calculated dimensions. Do not clamp a declared
fixed image size merely because its grid budget is smaller.

Measure inline Equation through the existing isolated subframe measurement path only
when its body has a positive certificate for callback-free math content. The
certificate explicitly accepts Empty, Text, MathIdent, MathText, Space,
SpaceFromNewline, Sequence/MathSequence, MathFrac, MathRoot, MathStyled, Styled,
Strong, Emph and transparent Source/Located/Realized transport, recursively audits
children, and rejects MathCancel (its angle may contain a function), Metadata
(including Content payload), Ref, all delayed/context/state/counter/dynamic
families, and every other unapproved family. It must not execute a callback or
attach the emitter runtime/locator/request stores. Preserve current width budget,
chain, TextStyle and injected metrics; keep the existing math style/provenance
route, without an independent math formula or shared mutable cache.

For Figure with no caption, delegate to constrained measurement of its body.
Captioned and numbered-caption measurement remains open: body-plus-caption
arithmetic would omit the existing prefix/index/spacing semantics. No arbitrary
emission or figure-progress replay is authorized. Reject unsupported contextual
Equation measurement before emission; retain the prior approximation and report
it as debt, not semantic zero. A callback-bearing descendant admitted by the
certificate, a changed emitter locator/state/request store, or source next-column
geometry still collapsed to zero refutes the repair.

Replace the fallback with exhaustive nominal current Content coverage, separating
true nonvisual absence from unsupported visual approximations. Future variants
must require a decision at both dispatcher and certificate. Existing Text,
Sequence, Box/Block, styles, relative and fractional paths remain unchanged.
ADR-0127 continuous parity correction applies with tests before implementation.


The certificate uses direct recursive matching at each node, not a traversal
visitor with implicit wrapper-skipping rules. Its one exhaustive Content match
must expose ShowRecipe before projecting anything. Source and Located recurse
into body; Realized recurses into visual only, never its consumed original;
Sequence/MathSequence inspect every child; MathFrac inspects num and den;
MathRoot inspects optional index and radicand; lexical/math styles inspect body.
Every other current variant, including other mathematical composites, is outside
this deliberately narrow certificate. None is thereby declared semantically zero.
The source `$x + y$` motivates this accepted subset; expanding it requires a new
callback/geometry audit rather than generic full-layout permission.

Block Equation remains an unsupported approximation in this dispatcher: its
numbering/prefix and region alignment depend on the ambient introspector and
cannot be reconstructed with an empty isolated runtime. This restriction is
explicit debt, not a promise of zero language extent. Nested callback transport,
Ref supplements, ShowRecipe, and block Equation are negative acceptance controls.


## Ratified Circle constructor origin

### Evidence and approval before implementation

At HEAD `954d13185e26a1ed90f6d7c60f6ba27760ca9889`, the source/owner audit in
`lab/results/v16-corrections-2026-10-19/circle-origin/l0-before.json` freezes
UTC, exact diffstat and hashes. The approved proposal
`lab/results/v16-corrections-2026-10-19/batch-f/agents/geometry/circle-deferred/proposal/review.md`
(SHA-256 `5b7136bc18f419004113d8d83c9c54adb816e3b70389039aeeed35e1c6f772e8`)
binds the baseline equality and rejected full-Length candidate receipts.
`stdlib/shapes/ellipse.rs:92-104` erased the em component;
`entities/elements/shape.rs:21-29` used one geometry carrier for both constructors.
Those observations concern language identity and geometry, not mandatory upstream
Rust structure. The explicit user approval is recorded in
`lab/results/v16-corrections-2026-10-19/circle-origin/approval-receipt.json`;
it satisfies ADR-0127 section 2 for exactly this public type/field and migration.

### Exclusive approved responsibility

Migrate this consumer's existing generic ShapeElem literals to explicit
`ShapeOrigin::Geometry`, preserving every other field, fixture, expectation,
argument, algorithm and output. Equal axes or Ellipse kind do not infer Circle.
This is only the required migration for the approved field, not a new geometry
behavior or permission to materialize any unrelated pending proposal. Full-target
compilation and existing tests must retain all current observations/tolerances.


## Approved Figure/Grid occurrence counter correction

### Evidence before decision

Baseline HEAD `731f0ffdf4c7c152f590551e72ff63f7bd85ef85`; the reviewed current-pin measurements and exact source anchors are retained in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, `agents/counter/design.md` and `agents/counter/counter-probes.json`. In that evidence, captionless/numbered Figures count; manual Set/Func actions make caption ordinal indexing incorrect; typed element kinds and custom names require distinct keys. These are language values/errors, not Rust or rendering-byte equality. The human explicitly approved the complete Figure/Grid contracts, phases and compatibility changes in the current implementation session. This approval satisfies ADR-0127 for this exact scope. Historical conflicting caption-only or productive string-projection clauses are superseded only as described here; unrelated contracts remain.

### Exclusive responsibility

Preserve existing measurement rollback/effect boundaries; prepared Figure never consumes synthetic figure_progress. Add regression at actual location/snapshot boundary, without changing public API or layout phase.

### Acceptance and limits

L0 precedes functional RED and implementation. Require independent fixed expectations for complete demanded histories, captionless/hidden/None demand controls, manual actions before/after requested Locations, empty Set state, typed aliases/homonyms/custom names, actual Paged caption/reference text, both-target explicit reads, bundle metadata rejection before effects and candidate diagnostic retention. No callback count as parity oracle. Preserve the independent filtered-read/replay/Sink algorithms and HTML implicit-rendering debt. Require exhaustive real-enum extension probes at new owned decisions, all twelve established gates, full differential lint, canonical owner paths, V1/V5/V15/V26 and reverse lineage with scoped resealing. No lint suppression, contract weakening, new defaults, memoization or public changes beyond the reviewed approval. Record HEAD/dirty file list, UTC, argv and executable identity for measurements.

## Explicit optional absence and closed-domain preservation — 2026-10-23

### Evidence before decision

The exact source and owner bytes, HEAD, dirty-tree stat and initial nine V16
findings are preserved in
`lab/results/v16-option-exhaustiveness-2026-10-23/before-state.json`,
`before/` and `before-v16.sarif`. The parser source
`tekt-linter/03_infra/rs_parser.rs:1605–1621` classifies every bare identifier
pattern as a catch-all, including the Option unit variant `None`. The Rust
compiler resolves that name to the unit variant; qualification makes that
existing nominal meaning explicit to both tools. These are mechanical
coverage observations, not a newly discovered runtime failure or new vanilla
parity claim.

### Exclusive correction and acceptance

`measurement.rs:532–545` already enumerates Relative/Fractional BlockHeight and absence. Qualify its absence pattern as `Option::None`, preserving explicit/fractional resolution, body-plus-inset natural height, minima and measurement effects. Future BlockHeight variants must still require a decision.

Use ADR-0127 continuous internal flow: no public contract, default, phase or
compatibility changes. Add no lint exception, allow/expect attribute, severity
change, suppression or match-to-if rewrite. Preserve all existing assertions
and pending limitations. The initial V16 gate is structural RED; preservation
tests may already pass before implementation and must not be misreported as
behavioral RED. Require the final unfiltered linter, tests, strict Clippy,
rustdoc, formatting, canonical paths and both lineage directions.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.


## R13 — approved ShapeElem literal migration

The source inventory in lab/results/construction/diagnostics/relative-lines-r13-2026-10-25/migration-owners.json identifies this consumer. Owner approved the public ShapeElem.relative_line addition (proposal SHA-256 d8c9a01413232bac7113d1148af3c1b3bcd671bb37eeca68a94d5749d671db00). Initialize that field to None in existing constructors and fixture literals, preserving all geometry, paint and behavior. No other implementation change is authorized here. Full existing tests, build and lineage must pass.


## R13 — relative-line constrained measurement

Measured direct/Box SVG cases in lab/results/construction/diagnostics/relative-lines-r13-2026-10-25/candidate-svg/receipt.json establish finite local geometry. Source measurement.rs:366 ignores the approved carrier and treats its empty Path/absent width as full available width and zero height. This is an inferred sizing defect, refuted or confirmed by local assertional RED tests against the measured finite-region geometry before correction. Apply the pinned nucleus. Constrained measurement must resolve this carrier through the same feature-owned pure geometry helper used by shape layout, with current font and actual local width/height. Preserve existing None routes, width clipping policy and effect isolation; no new public signature or phase. Cover mixed/em and both axes before implementation, then full validation/replays.


## Issue 8780 — constrained relative shape measurement (2026-10-31)

### Measurement before decision

`lab/results/construction/diagnostics/issue-8780-fix-2026-10-31/before.json`
freezes UTC, HEAD, exact uncommitted diffstat/status and original source/L0 hashes.
The original report and receipt are in
`lab/results/construction/diagnostics/typst-open-bugs-2026-10-30/`:
its literal 8780 SVG emits a red 0×50pt rectangle in a 100×100pt page.
`01_core/src/compiler/layout/measurement.rs:366-395` uses absolute-only
resolve_pt for Shape dimensions; its unsupported complement at :671 includes
GridCell. `01_core/src/compiler/layout/grid/tracks.rs:218-254` passes that cell
through constrained measurement. `01_core/src/compiler/layout/sub_frame.rs:403-415`
already retains the parent's relative height independently of unconstrained
layout height, both for row measurement and cell emission. Therefore zero width
is independently explained without attributing vanilla's infinite-height row
algorithm to Tekt. Geometry is language behavior; dispatcher strategy is mechanics.
Upstream issue 8780 describes a separate zero-height mechanism and warns about
applying a height percentage twice. Its report is observed behavior, not proof of intent.
The separate `vanilla-width-controls/receipt.json` and
`historical-width-controls/receipt.json` in the same 8780 diagnostic directory
measure width50% in an Auto column: pinned vanilla emits25pt, historical Tekt
bare emits50pt and wrapped emits0pt. Width measurement and final column-relative
width are separate stages; that control does not define a new vertical base.

### Exclusive correction and refuters

Constrained GridCell measurement delegates to its body, retaining the caller's
width budget; track owners continue accounting for external cell insets.
For ordinary Shape, reuse the feature-owned dimension resolver with the supplied
width budget, effective font and existing local relative height precedence
(finite block region, relative-region base, available height). Keep width clamping,
line handling, defaults and side-effect isolation. Do not change track allocation,
row-height base, emission, cache eligibility, callbacks or phase. Test GridCell
and bare Shape independently, mixed/em/zero percentages, finite/unbounded bases,
then actual Auto grid geometry with both breakability values. The literal requires
100×50pt; 80% must give 80pt, never 64pt. Preserve fixed/auto/fraction controls.
This is continuous-flow internal formula/parity repair under ADR-0127. L0 and
restricted seals precede RED tests and code. Require RED→GREEN, core layout and
workspace validation, build, full crystalline-lint and source PDF/SVG controls.
Any second application of the height ratio to the Auto row result, changed
parent state, missing body, zero finite geometry
or unrelated control regression refutes the correction. Unbounded percentages
retain the existing zero-relative-term policy; broader cyclic sizing, fractional
shape sizes and vanilla row semantics are not certified by this repair.


## Bodyless rectangle intrinsic geometry — issue 8976 (2026-10-31)

### Measurement before decision

The historical independent report/fixtures under
lab/results/construction/diagnostics/typst-open-bugs-2026-10-30/agent-text-svg/
separate Tekt's zero-height literal rectangle from vanilla's Edge mask defect.
Current source shape.rs:233-248 and measurement.rs:385-407 substitute available
width and zero height for omitted dimensions. native_rect at
stdlib/shapes/rect.rs:33-34 correctly retains omitted fields for layout; baking
resolved dimensions there would change source semantics. Source inspection is
not a claim about upstream intent.

The pinned upstream shapes.rs:542-558 explicitly defines a 45x30pt default,
capped by region size and replaced independently on forced axes.
issue-8976-geometry-2026-10-31/oracle-receipt.json under
lab/results/construction/diagnostics/ binds actual oracle SHA-256, source,
UTC, dirty HEAD/stat and 45x30 omitted/Auto/24pt-font observations, 20x30 narrow
and 45x15 short controls, plus explicit/zero/relative cases. before.json.gz
freezes the combined productive/L0 inputs. The reflection probe is rejected
by the oracle and is a separate unsupported observation, not a sizing criterion.
These are physical geometry/language obligations, not mandatory PDF bytes,
soft-mask implementation or copied Rust layout. Changed explicit geometry,
paint-dependent size, lost text/flow, font scaling of the default or duplicated
height ratios refute this correction.

### Classification and exclusive correction

Internal geometry/parity repair, continuous flow ADR-0127. No public contract,
constructor field, mode/flag/default path, compatibility or phase change.
This supersedes the earlier blanket automatic-dimension debt only for bodyless
Rect/RoundedRect intrinsic defaults; all other unresolved scopes and approvals
remain intact. L0 and restricted seal precede functional RED and code.

For the ordinary Shape branch, request the feature-owned pure intrinsic
fallback pair with the same ShapeKind, supplied max_width and already selected
local relative-height reference, and use it only as the fallbacks of existing
dimension resolution. Preserve the existing width clamp, absolute/relative/em
arithmetic, relative-line branch, height-base precedence, GridCell delegation,
caller state and all side-effect boundaries. Measurement and emission must agree
on the bodyless rectangle's intrinsic 45x30pt bounded frame, including Box/Grid
consumers. Do not change track allocation, relative percentage application,
cache/source/callback behavior, public API or pipeline phase. Tests must fail
on received default-zero-height geometry before implementation.

### Acceptance

Require fresh combined-state source reproduction, assertional module RED then
GREEN, original literal plus explicit-size and solid-paint controls in PDF,
SVG and independent raster. Preserve finite/infinite regional constraints,
one/zero/relative/em axes, reuse at different fonts, Box/Block, following text
and existing 8780/8525/8894 behavior. Gate on geometry and visible content;
compare alpha differences separately. Do not introduce, copy or use /SMask or
Edge-specific behavior as a target. Revalidate core tests, cargo build, full
crystalline-lint, ownership and both seals with artifacts exclusively in
/dev/shm/typst-crystalline-8976-target. Retain exact HEAD, dirty stat, UTC,
source/binary hashes and failed attempts. No commit or branch/worktree change.


Only an absent axis or explicit Value::Auto receives the intrinsic fallback.
The private helper may inspect each optional axis value to retain the old
available-width/zero-height fallback for other unsupported Value classes;
this repair does not widen dimension casts or change their diagnostic debt.
All valid explicit values continue through the same existing resolver.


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


## Approved issue8890 Figure placement — 2026-10-31

### Measurement before decision

`lab/results/construction/diagnostics/issue-8890-2026-10-31/{analysis.json,svg-geometry.json,report.md}` preserves the exact HEAD3c6b0ce7, UTC, clean/dirty state, pinned vanilla64c5e8c0 executable/source/inputs and PDF/SVG measurements. Original Figure placement is rejected in Tekt at stdlib/figure_image.rs:342-360; vanilla loses D after deferring the float. The supported Place control preserves A–E but puts its float on page3 after continuation text, so it does not certify the original trigger. Current source/owner bytes and concurrent dirty state before this amendment are preserved under `lab/results/construction/diagnostics/issue-8890-placement-2026-10-31/before/` and before.json. Geometry/presence/positions are language; queue/carrier mechanics need not copy vanilla.

The user explicitly approved the concrete public-contract proposal with “Aprovo” in this chat; approval.json binds its exact scope. This satisfies ADR-0127 for FigurePlacement and the two public fields only, with existing layout phase/default in-flow behavior retained. The prior placement scope-out is superseded only for this approved subset.

### Exclusive responsibility

Migrate only existing Figure fixture literals/destructures for the approved two-field addition: absent placement/resolved_placement for all legacy in-flow inputs. Preserve every prior expected language result and all unrelated implementation. No behavior redesign is authorized in this owner.

### Gates and limits

L0 and scoped reseal precede real RED, code and GREEN; valid V15/V26 precede repairs. Preserve all other ownership, previous clauses/ratifications and concurrent changes. Use only /dev/shm/typst-crystalline-8890-materialization-target for this amendment's compilation/test temporaries, one job, 12GiB virtual ceiling and zero swap. This target supersedes older task-specific target paths only for the present amendment. Record state/hash/UTC around every measurement. Revalidate original and link PDF/SVG, controls and finite progress with all A–E once; page count itself is not an oracle for a known vanilla defect. No new phase/default/compatibility change beyond the approved fields. Do not suppress lint, weaken tests, copy upstream defects, commit or claim global qualification from scoped checks.

## Approved shapes package

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/shapes-package-2026-11-24.pt-BR.md`.
A block with an outline and a leaf shape are measured by the shape owner's sizes. Box
sizes use the projected box; baseline does not change measured height.

## Grid and table package

Grid literals carry the declared surface unchanged.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Layout family package

A stack is measured with its declared properties.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Grid lines package

Cell literals carry the new `side_strokes` field: absent where nothing is given per side, and copied from the source cell where a cell is rebuilt from another.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.

## Layout feature parity (2026-12-06)

**Measurement.** Vanilla `measure` takes named `width` and `height`; `auto` means unbounded (`lab/typst-original/crates/typst-library/src/layout/measure.rs:49-75`). Crystalline measured only in an unbounded area, and the text height of multi-line content counted one line (`measure-given-area`, `box-inset-ratio`).

**Decided behavior.** `measure_content_in_area` (`01_core/src/compiler/layout/measurement.rs:844`) lays the content out in a sub-region of the given width and height; an absent axis is unbounded. The unbounded measure delegates to it. The text height adds `baseline_span` (`measurement.rs:922`), the distance between the first and last text baseline, between ascent and descent.

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

## Measure and position parity (2026-12-07)

**Measured.** Vanilla measures the frame size, so horizontal spacing counts toward the width: `measure(h(42pt)).width` is `42pt` and `measure[a#h(42pt)]` is the text plus `42pt` (pinned binary). Tekt returned only the ink extent, `0pt` for spacing.

**Decided behavior.** For content that is not an outlined shape, `measure_content_in_area` returns the larger of the ink extent and the finite flow width of the measured sub-frame (`01_core/src/compiler/layout/measurement.rs:877-889`). Text-edge overrides inside the measured content (`text(top-edge: "bounds")` in `measure-baseline-math` and `issue-5180-measure-inline-math-bounds`) are still read from the outer style and remain open.

Provenance: base commit `4d59d1f26` (detached) plus this package's uncommitted changes to `01_core/src/compiler/eval/call_dispatch/contextual_calls.rs`, `01_core/src/compiler/eval/context_reads.rs`, `01_core/src/compiler/eval/rules.rs`, `01_core/src/compiler/layout/measurement.rs` and `01_core/src/compiler/stdlib/layout/page.rs` (working tree of 2026-12-07). Upstream sections compiled with the standard test preamble against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (binary SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`) and the crystalline release product binary built from the base commit and from that working tree.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of measure and position introspection without a pipeline phase change.

## Measure, columns and text parity (2026-12-08)

**Measured.** In vanilla a line's height is the maximum of its items; an inline equation brings its own frame, already resized to its text edges (`lab/typst-original/crates/typst-layout/src/math/mod.rs:83-99`). `measure(text(top-edge: "bounds", $x$))` is `4.42pt` in vanilla. `measure_content_in_area` added the outer chain's text edges whenever the plain text of the content was not empty (`01_core/src/compiler/layout/measurement.rs:892-913`), so the equation's own `bounds` edge was overridden by the outer cap height (`6.58pt`).

**Decided behavior.** When the measured line carries inline extents, the outer text edges count only if the measured items contain text outside an inline formula (`has_direct_text`, `measurement.rs:931`); a formula alone takes its extent from its own frame. Together with the forwarding of ink and MATH metrics through the borrowed provider (`00_nucleo/prompts/core/compiler/layout/metrics.md`), `measure-baseline-math` and `issue-5180-measure-inline-math-bounds` now compile. This closes the open item named in “Measure and position parity (2026-12-07)”. `text(top-edge: "bounds")` on plain text is still resolved as cap height and remains open.

Test: `inline_math_alone_takes_its_line_extent_from_the_equation_frame` (RED before, GREEN after).

Provenance: base commit `a2449c152` (detached) plus this package's uncommitted changes (working tree of 2026-12-08); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from the base commit and from that working tree.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of layout without a pipeline phase change.

## Spacing, smallcaps and bibliography parity (2026-12-08)

This owner only follows the new `all: Option<bool>` field of `Content::SmallCaps`: read-only matches bind the body and ignore the field; any reconstruction keeps the same `all`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Relative polygon vertices (2026-12-09)

**Measurement.** Vanilla `lab/typst-original/crates/typst-library/src/visualize/polygon.rs:48` stores `vertices: Vec<Axes<Rel<Length>>>`; `lab/typst-original/crates/typst-layout/src/shapes.rs:308-323` (`layout_polygon`) resolves each vertex at layout with `resolve(styles)` and `relative_to(region.size)` and sizes the frame by the largest vertex from the origin, failing with `cannot create polygon with infinite size`. At the base, `01_core/src/compiler/stdlib/shapes/coordinates.rs:57-82` rejected `Ratio` and `Relative` components with `RelativeCoordinateUnsupported` and `01_core/src/compiler/stdlib/shapes/polygon.rs:27` converted every vertex to points during evaluation, dropping `em`. Four upstream sections failed only in crystalline with “a relative coordinate cannot be resolved at evaluation time”: `visualize/polygon.typ` `polygon`, `layout/hide.typ` `hide-polygon`, `visualize/tiling.typ` `tiling-relative-polygon` and `layout/grid/grid.typ` `issue-grid-skip`. Vanilla probes: `repr(polygon((0pt, 0pt), (100%, 5pt), (50%, 1em + 10%)).vertices)` is `((0% + 0pt, 0% + 0pt), (100% + 0pt, 0% + 5pt), (50% + 0pt, 10% + 1em))` and two such calls are equal; with 10pt text `measure(polygon((0pt, 0pt), (1em, 1em)))` is 10pt by 10pt (base: 0pt by 0pt); `polygon((0pt, 0pt), (100%, 0pt), (50%, 100%))` in a 30pt by 20pt box fills the box; in an auto-height page a vertical ratio resolves to zero.

Provenance: base commit `f2e71ac7e` (clean tree; release product binary SHA-256 `12b27e90708f428b88514cdf7948058d7f87f120586c5e18e260ce7657b1a4b7`); after: the uncommitted working tree of this package (2026-12-09, files listed by `git diff HEAD --stat`); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`). Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard test preamble and `--root lab/typst-original/tests` from a scratch directory under that tree, removed afterwards.

**What must hold.** Constrained measurement of a shape with `ShapeExtra::vertices` resolves the vertices as layout does and returns their size, the width capped by the measured width. Test: `r13_measurement_tests::constrained_measurement_resolves_relative_polygon_vertices`.

Approved on 2026-12-09 (“Polígonos relativos”): relative polygon vertices resolve at layout as in vanilla; reviewed and approved by the user on 2026-12-09 (“Aprovar e commitar”).

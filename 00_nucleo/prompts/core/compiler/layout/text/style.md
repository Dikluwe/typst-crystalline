# L0 — Effective inline text style
Hash do Código: a248534c

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/fonts/immutable-family-list.toml sha256:f33ff33fa820aa3914d7de26e3abe47e4c453971161347e6c71ab028ebbac468
- 00_nucleo/prompts/_nuclei/layout/raw-defaults.toml sha256:24f0b69fa1db115ff13a786121c80cb7be3abfa2028a9a473075374a6815cfd4
- 00_nucleo/prompts/_nuclei/layout/text-separators.toml sha256:88391e330334a2221170109c82b5dbf1fb60c4d2f6e2660e732df24b67554d9f
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d



Layer: L1. Exclusive consumer: `01_core/src/compiler/layout/text/style.rs`.

## Evidence before specification

`01_core/src/compiler/layout/text.rs:29-222` resolves TextStyle through typed/custom chain precedence, including script scaling. Space previously used only cached style at `01_core/src/compiler/layout/space.rs:14`, which does not prove effective font at a lexical boundary. The approved carrier requires actual font identity. No new parity measurement is claimed.

`lab/results/construction/diagnostics/text-argumentos-2026-10-17/before.json.gz`, before-measurement.json.gz, morph-before-measurement.json.gz and audit.json preserve HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC, status/diffstat, sources/L0/binaries/argv and historical pin `9f2b6e8715237cb086899a42873660fe744622e8`. named-em A measures 0pt versus 24pt; affine 3pt versus 27pt; nested over 18pt measures 0pt versus 36pt. Pin accepts all six Size/Color/body permutations but Tekt rejects them. Positional set 18pt is ignored (12 versus 18pt). Pinned `text/mod.rs:290,303,924–930,1136–1142` and `args.rs:178–247` establish typed search, named preference, remaining body and composition. `style_chain.rs:513–517` and `constructor.rs:123` discard em; collapse at `style_chain.rs:394–395,419–422` uses top-wins where size needs folding. Size/scope are language observables; Rust representation is internal. Infer no historical intent. Restoration, Raw, heading, math, capture/show, duplicates/spans, zero/negative or metrics divergence can refute the correction. Equality probe refuted comparing declared values: in pin, text(size:2em)[A] == text(size:24pt)[A] is true; pinned StyledElem::eq at `content/mod.rs:779–782` compares child. That equality defect needs a separate correction; full type alone does not close it.

## Ownership and contract

Own pure effective-style resolution extracted unchanged from Text. Preserve field-specific precedence, typed size, custom font override, folded variations, semantic strong/emph provenance, math fields, script scaling 0.65, explicit script size and baseline offsets. Do not mutate Layouter, perform I/O, choose installed fonts or emit text. Text invokes once before its temporary style scope. Markup/Newline separators invoke once at current chain; Literal separators already within the resolved scope reuse that style to avoid double scaling. This internal descendant function introduces no public data/trait contract.

Use the already-resolved Pt size from active style; remove dead abs-only custom text.size projection without replacing deliberate heading/math/script sizes with exterior style. Preserve all other folds, metrics and emission.

## Approval, acceptance and remaining scope

The human ratified full text size (TS1) and both public contracts in proposal manifest `771f5fd3d36545eb4b4fb7f0c0f2c91061470d1f010fc9a887b001a636d8feba` on 2026-10-17. Implementation/tests S1–S16 operate under 12GiB/zero swap; no release/merge/push. Reseal only after implementation and valid graph. RG1 remains independent. The approved cross-owner public changes are boundary criteria, not extra ownership of those consumers; language equality remains separately unresolved.


## Batch D V16 measurement (2026-10-19)

Evidence precedes the decisions below. The exact HEAD, uncommitted file list,
UTC, source bytes, argv, source/output/binary SHA-256 and pinned oracle recipe
are recorded in `lab/results/v16-corrections-2026-10-19/batch-d/agents/measurement/probes/png-before.json`.
The oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, binary SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
SVG geometry is evidence of occupied layout space, not a byte-equality contract.
These observations establish behavior; they do not infer upstream intent.
`text/style.rs:71-137` decodes literal family entries and dictionaries with
name Str/Regex plus required variants array; malformed entries are skipped.
`eval/rules/set/text.rs:220-315,423` and `eval/font_dict.rs:30-240` normalize valid
source schemas to that transport. `FontList::new` returns None for an empty
result and effective style then retains the ambient font. Direct custom chains
can contain invalid Values; source validation is not a proof they are impossible.

### Decision and refuters

At the two selected matches, explicitly distinguish Str/Regex dictionary names
from all invalid name variants, and Str/Dict family entries from all invalid
entries. Keep order, required variants and optional variant/weight/style fields,
custom-font precedence, and every unrelated TextStyle field. Do not select fonts,
reparse source or diagnose malformed raw transport here. Missing/invalid entries
retain existing filtering; an empty decoded list retains ambient font. The
misleading comments describing these schemas as nontext Content projections must
be removed. A valid writer emitting another name/entry kind refutes this schema;
the writer's validation remains outside this owner. Each new Value variant must
force a decision at both exact matches. ADR-0127 continuous internal flow applies.

## Source-scope refinement measurement (2026-10-21)

`lab/results/nested-fractions-repeat-2026-10-21/prototype-1/scope-refuters/measurement.json.gz`
records exact source/font bytes, UTC, HEAD, dirty state, commands, diagnostics,
PDF/SVG and source-bound prototype binary
`380224b96e7d12e15f7d8ee02ad2200d96664eb14f0bbe879fbd3eb265bd96d7`
against oracle commit bd5ebec285505889e8ff1d4f68804ab147a699f3, tree
cac836c07e4dec2a89219370428292393a3216b5, executable SHA-256
9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9. All six sources compile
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

Expose a private from_parts(&StyleChain, &TextStyle) for the exact existing
pure effective-style policy. The existing Layouter wrapper delegates to it.
Extract the current expression unchanged: field-specific typed/custom winners,
custom-font override/filtering, folded variations, semantic provenance, math
fields, script scaling and offsets, and every exhaustive Value alternative
remain identical. Do not add another policy or consult Layouter state beyond
those two explicit immutable inputs. Existing style tests remain unchanged.
This descendant-only helper adds no public API, default or pipeline phase.

## Candidate HTML and Raw replacement refuters

### Measurement before correction

`lab/results/remaining-parity-2026-10-22/candidate-2/qualification/html-length-18/receipt.json.gz`
SHA-256 `8c7f679fd7633958fa7402be97c67b3f7b0c2ef846357b023076309601175c05`
retains UTC `2026-10-22T13:43:20.929159+00:00`–`2026-10-22T13:43:43.693372+00:00`,
exact uncommitted HEAD/dirty stat, full source archive, fonts, argv/artifacts,
and source-bound candidate SHA-256
`feb025296531c92350e29bff032f655cc2fa47542cf8ab4aca0e239108bc4e8f`.
The build receipt is `candidate-2/candidate-build/receipt.json` in that result root,
SHA-256 `df1ee28f39d889a05e9aba69b306736c7a500abfc8264781d8f2a9e7853ff5b2`.
Oracle remains commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, binary
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
All provenance guards pass. The ignored Page-only source has correct exact
warning/source but produces `<body><p></p></body>` instead of empty `<body>`.
Raw show replacement preserves actual text/paint/root extents, but glyph origins
differ by up to `5.005859375pt`: replacement glyph advances use exterior Sans
rather than the scoped Mono font; direct Raw passes. These are separate real
language failures, not a reason to relax diagnostics or geometry criteria.

### Exclusive correction

The current from_parts selects any decoded custom text.font before the active
typed font, ignoring their relative lexical positions. This contradicts Raw's
inner typed Mono scope and the existing typed/custom nearest-declaration policy.
Use the existing pure raw_deltas traversal to distinguish the nearest explicit
typed font from the nearest custom text.font declaration. A nearer typed font
retains the already-active font; a nearer custom declaration uses the unchanged
rich family decoder and existing invalid/empty ambient fallback. Within one
delta, typed declaration keeps its existing precedence. Do not change family
schema, font selection, geometry, engine capture, evaluator style, other fields,
public contracts or pipeline phase. Require RED with outer custom Sans / inner
typed Mono; inverse precedence, rich inner families and invalid entries remain
preservation controls. The full original bilateral show-raw glyph criterion
must pass before closing this debt.


## R8 — approved font-backed superscript integration

Evidence before decision: the source-bound `footnote-layout-r8-2026-10-24/before/receipt.json`,
`font-tables.json` and `red-geometry.json` under `lab/results/construction/diagnostics/`
record wrong 0.65 scaling/positive baseline and font-dependent pinned geometry at
bd5ebec285505889e8ff1d4f68804ab147a699f3. `approval.json` binds the human-approved
FontMetrics::text_superscript_metrics addition. OS/2/whole-run GSUB are text metrics;
MATH constants and fixture/font-name coefficients are not substitutes. This private
integration follows ADR-0127 continuous parity flow, superseding only superscript
scaling/feature assumptions below. Keep subscript behavior and unrelated folds.
Own a private actual-text style resolver. Reuse the current field merge without
pre-applying the legacy superscript scale. For superscript (and not subscript), ask
the approved injected method at outer size, resolve explicit size when synthetic,
store downward shift as absolute Pt and return horizontal compensation separately.
Keep the existing inert from_parts policy for callers without actual text. No new
public field or trait change. Preserve synthetic/native marker identity.

Require actual RED→GREEN tests, fixed-pin PDF/SVG controls, unchanged geometry tolerance and complete workspace/lineage validation.


## R8 approved resolved native-script choice

Measurement before decision: R8 numbering-candidate5/receipt.json records
Nimbus11 numbering1 Z with1.4718pt error; the full marker chose synthesis but its
shortened digit was shaped with sups again. The root is
lab/results/construction/diagnostics/footnote-layout-r8-2026-10-24/.
The exact public TextStyle::superscript_native: Option<bool>, default None, was
approved from owner draft SHA4b14829d1eb38475d1985a9707a6e6ce40166196dfe524afe512d99b9cabf4d0
and is recorded in native-carrier-approval.json. Its data/default contract belongs
only to core/entities/layout_types.md; this owner retains its existing consumer.
No MATH flag, baseline sign, font-name constant, private string or source identity
may substitute for the explicit choice. No extra public field/signature/phase.
Populate Some(native) from the approved injected metric result only when actual
superscript text is resolved; preserve semantic superscript=true, actual chosen
size/offset and explicit synthetic-size override. Inert merges preserve the
already-resolved choice; source styles/normal text remain unresolved None.

Require new field/default/forced-false RED→GREEN, all twelve numbering refuters at0.001pt PDF/SVG, original ten notes, six font controls, warm/cold cache and full preservation/workspace/lineage gates.


## R10 — source superscript runs and mandatory breaks

Measurement before decision: `lab/results/construction/diagnostics/superscript-r10-2026-10-24/{baseline.json,before/receipt.json,baseline-audit.json,approved-metrics.md,approval.json}` binds received R9 source/UTC/dirty stat and pinned bd5ebec2 binaries. Six of fifteen controls fail the unchanged complete physical words/pages and0.001pt gate: three literal-newline cases, Nimbus hard break, and Nimbus/Liberation mixed fallback. Pinned inline/collect.rs:191-196 includes mandatory breaks in source script text; inline/shaping.rs:970-1004,1090-1107,1167-1217 retains outer size, actual face/run and full causal coverage. This is language geometry and source preservation, not a byte/algorithm obligation. Font-specific synthetic metrics cannot be guessed from the primary face after fallback. The exact additive FontMetrics::text_superscript_runs contract was approved at SHA65d01600110f9bffea1eaff0ca349f737ab426e384fb891e88d8f6504cf911b9; every other public method/field/default/phase stays unchanged.

Classification: approved public method plus private parity integration under ADR-0127. No font I/O, callbacks, dynamic evaluation or font-name coefficients in L1. Require real module RED→GREEN before runtime code, default/override/borrowed contract tests, source partition and restoration, native/synthetic/mixed-face/warm-cold/explicit-size refuters; all original controls, R8/R9 and A–H/R1–R7 replays, PDF/SVG0.001pt and full workspace/lineage/resources validation. Preserve all historical observations and unrelated received input bytes.

### Exclusive owning obligation

Expose a private unscaled actual-script request resolver using current field/chain precedence and no legacy script scaling. Keep existing actual-run resolver as fallback. A positively authenticated mandatory-break script scope supplies Some(false) to the new run method, so covered prefixes cannot regain native sups. Ordinary/subscript/empty effective-style paths remain unchanged.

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

For ordinary text obtain dir from the paragraph-owned lexical resolver, not a stale cached TextStyle.dir. Keep style.lang absence and all other fields unchanged (do not fabricate English language/hyphenation). In mathematical external text, a locally supplied Dir or Auto wins over the already-resolved incoming style.dir; absent local direction preserves that incoming math base. Auto uses the same paragraph resolver. No font selection or layout is added here.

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


## Ambient font fallback allocation policy

### Evidence before policy

`01_core/src/compiler/layout/text/style.rs:262–273` chooses the nearest typed
or custom font declaration, with typed precedence within one delta. The custom
branch at lines296–300 evaluates `style.font.clone()` as an eager argument to
`Option::or`, including when the already-decoded `ns_font` is present. The
completed comparison (`/home/dikluwe/.codex/visualizations/2026/11/06/01a1b22c-8a18-7c32-af10-ecc4c2846e4d/c12-lazy-font-fallback-comparison-lab/relatorio.md`)
records the exact received HEAD, uncommitted changes and UTC provenance. It
observed fewer allocations when a valid custom font wins, and no saving in the
no-custom control where the ambient clone is returned. It found no reduction
in pipeline live peak or retention and established no general CPU acceleration.
Allocation scheduling is mechanics under ADR-0107; font precedence and complete
font identity remain semantic obligations.

### Exclusive responsibility and refuters

In the existing custom branch, use `ns_font.or_else(|| style.font.clone())`:
clone the entire ambient `Option<FontList>` only when the decoded result is
absent. Keep the typed branch, nearest-declaration traversal and same-node typed
priority unchanged. Keep custom decoding eager, including when typed wins, and
preserve every existing filter and normalization. Preserve ordered literal/regex
families, variants, optional variant/weight/style/covers, and ambient fallback
for missing, invalid, empty or nonarray custom values, including ambient None.
Return an owned result without mutating either input. Immutable family payload
sharing is allowed under the pinned immutable-family-list nucleus; ownership is
proved by input replacement/drop survival, not distinct addresses. Keep every
other field, query, clone and script resolution unchanged; introduce no helper,
cache, instrumentation, dependency, public contract, default or pipeline change.

Require regressions for precedence, complete identity, invalid/empty/absent
fallback, input preservation, owned independence and unrelated style fields.
Loss of any of these refutes correctness; no promised CPU or memory-peak gain
is part of this policy. ADR-0127 continuous internal flow applies. The existing
StyleChain collapse discrepancy that drops explicit highlight clear presence
is outside this owner and remains open; do not ratify that loss or correct it
here. The known outline semantic divergence against vanilla pin
`64c5e8c02fe0394d913ead36e42ef8c1334d2107` also remains open. Baseline/candidate
preservation does not certify new vanilla parity.


### Laboratory shared ownership — 2026-11-13

shared-font-list full-core found old tests at font_fallback_tests.rs:165,180
requiring nonalias storage. The owning FontList representation is now shared and
immutable, so this owner clarifies owned-result lifetime while preserving every
resolution call and branch. See before-owned-fallback-contract/qualification.json
for source hashes, UTC and the two runtime failures before this L0 revision.
Only this consumer's lineage header changes; its resolver body does not.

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

## Approved text gradient package

On 2026-11-24 the owner approved (“Aprovo o pacote”) the scope in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`, including
the measured RED cases and the limits. Resolve paint through `StyleChain::fill` across both declaration channels. Keep the active TextStyle fill as fallback when the chain has no declaration. A bilateral SVG probe on the gradient-package candidate over HEAD `88672ddc7d4e50019564ba14b7a6476e4cd35209` assigns the inner set paint to BB in the oracle but applies the entire outer constructor paint in the candidate. The inverse solid/gradient control distinguishes the two channels. Require painted inner glyphs and restoration on both sides.
Apply the pinned text-gradient-paint nucleus. Verify a gradient case that asserts
paint, a solid control and the absence of tiling on this route.

## Layout feature parity (2026-12-06)

**Measurement.** With `typographic: false` vanilla synthesizes a superscript (`lab/typst-original/crates/typst-library/src/text/shift.rs:92`) at 0.6 of the size, raised by half the size (`shift.rs` defaults for `size` and `baseline`).

**Decided behavior.** `synthesized_scripts` (`01_core/src/compiler/layout/text/style.rs:37`) is true when the chain has `super.typographic = false`. The script request then disables the native feature, and `for_text` replaces native metrics with the synthesized size and rise.

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Vanilla `typst-library/src/text/mod.rs:347-349` declares `text.spacing: Rel<Length> = 100%`; `typst-layout/src/inline/shaping.rs:1274-1288` replaces each space advance by `spacing` relative to it, with the length converted at the glyph's own size (so `em` follows a synthesized script size). Base crystalline accepted `spacing` without effect (`stdlib/text/constructor.rs:306`, warning at `eval/rules/set/text.rs:608`) and measured `measure(super(text(spacing: 100% + 1pt + 1em)[A B])).width` as 7.66pt against vanilla 13.67pt; the candidate measures 13.67pt.

The effective text style takes the nearest chain `text.spacing`, falling back to the incoming style's.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Equation font (2026-12-17)

**What must hold.** Resolving the text style carries `TextStyle::no_fallback` over unchanged. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/equation.md` (section of the same date).

Approved on 2026-12-17 (“C2 completo”): vanilla-parity correction of the equation font, its fallback and its diagnostics; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Highlight runs and strokes (2026-12-17)

**What must hold.** The text style built for layout copies `highlight_stroke` with the other highlight fields. Transport for the highlight package; behaviour and measurement in `00_nucleo/prompts/core/compiler/layout/line_commit.md` and `00_nucleo/prompts/core/compiler/stdlib/text/deco.md` (sections “Highlight runs and strokes”, 2026-12-17).

Provenance: base commit `0079234a99` (clean tree), crystalline release product binary SHA-256 `20c00c6d8d36b32d91d06bc8afc074bf8459fc8d46c70760fc8b0167059a2adf` (same product code as the base) and the pinned vanilla `lab/typst-original/target/release/typst`, rendered on 2026-12-17 at 22:45 (UTC−3); upstream section `text/deco.typ:highlight-stroke`.

Approved on 2026-12-17 (“Sim, tekt-error”, “Sim, highlight”): vanilla-parity correction of highlight geometry, of highlight strokes and of the default highlight fill, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Text stroke (2026-12-25)

What must hold: the effective text style takes the chain's stroke, or keeps the one already in the base style.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

## Synthesized subscript geometry — 2026-12-26

### Measurement

Base commit `72564108b1` (clean tree), product binary SHA-256 `101103431fc0` and the pinned vanilla, 2026-12-26. `#sub` was drawn above the baseline: this module stored `-0.2em` as the subscript offset, and a positive `baseline_offset` is what moves text down (`compiler/layout/cursor.rs`, `baseline_y`). For `x#sub(typographic: false)[2]` at 100pt the top of the digit was at 94.7pt in the product and 119.7pt in vanilla with Libertinus Serif (102.9pt against 127.4pt with New Computer Modern), and the digit used 65% of the outer size against 60% in vanilla. Source sections: `lab/typst-original/tests/suite/text/shift.typ`.

### Decided behavior

What must hold: a subscript is moved down by 0.075 of the outer text size and, without an explicit size, uses 0.6 of it. An explicit size changes only the glyph size, not the shift. These are the Libertinus Serif and New Computer Modern values; fonts whose metrics declare other values (DejaVu Sans Mono) keep a known difference, because reading them needs a new font metrics method.

Prepared on 2026-12-26 after the request (“Sim, subscrito”): vanilla-parity correction of subscript position and size, without a protected contract or pipeline phase change; reviewed and approved by
the user on 2026-12-27 (“Sim, aprovo”).

**After.** Base `72564108b1` with the staged changes of this section and of “Note area below a shifted line” in `footnote_flush.md`, 2026-12-27: release binary SHA-256 `f82e4bb459e9` (first 12 characters). Upstream suite against a binary of the clean base: no section changes to a worse class; five `text/shift` sections and `long-scripts` differ less. The layout test `p448_subscript_desloca_baseline_para_baixo` asserted the upward position and now asserts the downward one.

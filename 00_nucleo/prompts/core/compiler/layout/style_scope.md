# L0 — style scope
Hash do Código: 684ad98a

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/element-form-b.toml sha256:7510f3bba27256221d4447db608839af562ac71b4eacc0c042f693b531a95184
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/layout/raw-block-boundary.toml sha256:a3772778f9e542de87823509c8eac57904fc73fea9526cebe6052833a69ef806
- 00_nucleo/prompts/_nuclei/layout/raw-defaults.toml sha256:24f0b69fa1db115ff13a786121c80cb7be3abfa2028a9a473075374a6815cfd4
- 00_nucleo/prompts/_nuclei/paragraph-composition.toml sha256:ace259e7d5754e74aba13c5ee64698b7d296f51b8905fc17dbe8b62ee1f01564
- 00_nucleo/prompts/_nuclei/text-size-affine.toml sha256:c8570ec5f4f32c0805587230cafc796f35e5ee7c9f8e634e13d807db2afb6e00

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/style_scope.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

`01_core/src/compiler/layout/style_scope.rs:18,79,93` was inspected. Current ownership is established by consumer inspection, not upstream intent or new bilateral certification. Language text/geometry/morphology/errors govern acceptance; state/algorithm shape is mechanics. Historical 9f2b6e871 measurements do not certify current `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Complete chronological evidence and superseded wording remain in the corresponding archived owner under `lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/compiler/layout/`.

`lab/results/construction/diagnostics/correcao-composicao-paragrafos-2026-09-28/` before-pdf 34 inputs, initial.json/before, empty-details/results.json and styled-empty-red.log distinguish physical lines, closure under style, empty body versus Text("") virtual edge and causal material history. XML grouping is not line count. The early incomplete global-selector clause is historical: current planner's separate owner governs its measured certified scopes, not blanket completeness. Tracking scope receipts separate lexical producer identity from equal-looking style. Raw defaults/block-spacing before/additional/after/refuters/edges/suites receipts distinguish Mono 80%/inherited fill, weak/strong zero margins, transformed products and non-text font acquisition.

TS1 `lab/results/construction/diagnostics/text-argumentos-2026-10-17/` before measurements/audit precedes manifest `771f5fd3d36545eb4b4fb7f0c0f2c91061470d1f010fc9a887b001a636d8feba` approval, bounded implementation/tests under 12GiB/zero swap with no release/merge/push. after-extended.json.gz/analysis.json and heading-green-final.log refute Heading affine absolute scaling; pinned heading.rs:289-308 and productive apply::realize_occurrence distinguish actual Located occurrence from old morphology loop. Equality/RG1 remains independent.

`lab/results/construction/diagnostics/correcao-tracking-escopos-2026-09-29/{before-pdf/results.json,summary.json,initial.json,before-pdf/provenance.json}` preserves 30-source/90-PDF state/commands/sources and historical pin `9f2b6e8715237cb086899a42873660fe744622e8`. Repeated/nested equal-looking scopes and Hide/Box expose missing lexical producer identity, not a requirement to copy PartialEq/chain representation. `text_tracking.rs:50`, pinned inline/collect.rs:287-295/shaping.rs:1269-1295 and hide.rs:21-24/boxed.rs:157-208 locate boundaries.

`lab/results/construction/diagnostics/correcao-tracking-rtl-2026-09-29/{before-pdf/results.json,summary.json,provenance.json,initial.json}` preserves 66 inputs/198 PDFs, full source/commands/binaries/HEAD/tree against that historical pin. Explicit Latin/Arabic RTL show signed missing interunit tracking while 0pt controls discriminate independent Hebrew/initial-Literal-space defects. `text_tracking.rs:65`, `word_layout.rs:34,72`, `space.rs:25`, `cursor.rs:150-186` and pinned shaping.rs:1269-1295 locate rejection, signed application and real-right-edge anchoring. Ligatures/mixed direction/global pagination remain unmeasured; these observations do not establish intent/general RTL parity.

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

## Exclusive ownership and current contract

Styled saves chain/cached TextStyle, pushes lexical Styles, rebuilds TextStyle, dispatches once and restores both. Capture first effective document language if absent. Private outline.link.destination delegates to `00_nucleo/prompts/core/compiler/layout/outline.md`; pdf.marker.tag=label uses existing inline subframe and Label semantic envelope. Scope introducing par.line.* closes material tail before pop. Strong/Emph install canonical deltas with same discipline; SmallCaps saves/enables/restores only existing flag. Do not duplicate hub causal locator or execute paragraph layout in eval.

If wrapped body is Par through Styled only, close preceding paragraph via parbreak before pushing new styles; Paragraph closes its final line while active chain remains. Preserve terminal_paragraph_line when prior material existed. Empty body keeps spacing between flows; Text("") through Styled/Sequence also reserves its top-edge without ink. Accumulate initial weak spacing in empty_paragraph_weak_spacing while initial_baseline_pending; at entirely empty terminal with no material Block remove only that weak spacing, preserving virtual top. Checkpoint/rollback includes it. Never reduce spacing after material or consecutive empties between flows. Later paragraph selector owners govern their certified subset without authorizing partial preparation here.

Enter tracking State for nonempty Styled delta; after body restore active identity LIFO without reclassifying last producer. Strong/Emph enter/exit too; empty-emission scopes preserve previous last producer. Never store producer provenance in TextStyle/FrameItem; SmallCaps retains its contract.

Raw default/body responsibilities belong to `00_nucleo/prompts/core/compiler/layout/raw.md`: orchestrate its private physical begin/end around transformed block product using apply markers in Styles, retaining raw.defaults.active Mono 80% inherited-fill defaults and lexical overrides. Preserve block flag and unresolved Length sizes/margins transported by Apply, resolve render margins against effective Raw size once (previous paragraph uses separate exterior size); Styles does not measure glyphs. Explicit edge overrides beat Auto/default in both directions, equal strength collapses max; Auto edge breaks shorthand spacing and resumes weak par.spacing/default. Explicit below<=0 uses real end+below with geometric baseline pending; weak below including zero uses Cursor's weak branch/top-edge. Do not normalize Raw whitespace/tabs/inline or certify fresh reconstruction/rich styles/HTML by this orchestration.

TS1 adapters enter already-resolved bases into delta.size as Length::pt(...); contextual Raw overrides resolve once with LIFO restoration. In a local delta marked heading.show-set-size whose original/effective body is Heading, inspect through Source/Located without removing wrappers, divide only abs by helpers::heading_scale(level), leave em unchanged, and let existing Heading scale produce a+e*(scale*base), with equivalent default spacing at final_size/scale. Typed beats custom in same node. Consume marker only in local copy so descendants are unaffected; retain original Styles/declared Length, no parallel size channel. Without marker global/constructor style remains before Heading default. Both productive Located and legacy morphology paths share private occurrence marking; no extra realization/location/cache advance/evaluation. Original and visual-effective Heading are required; arbitrary replacements are uncertified. Other Raw/math adapters retain resolved absolute points.

Presence of par.hanging-indent or private occurrence marker closes before push and after body, including 0/repeated/empty. Use causal closure, clear context and add no fictitious paint/height or body reexecution. Preserve Raw begin/end and capture/restore State returned by begin_block. Such a new complete paragraph boundary saves planning suppression, permits own preparation during body, then restores after closure; partial typography scopes keep inherited suppression. This does not override preparer refusal or force greedy when Optimized requested.

## Acceptance and limits

Require meaningful RED→GREEN for empty versus Text-empty, leading/line style closure, material terminal spacing, consecutive empties/checkpoint, lexical identity/same-looking scopes and restoration; preserve outline/label/par.line/Strong/Emph/SmallCaps controls. Raw requires 14 controls+5 refutators, Cell/morphology/math/query, effective size/margins including zero/negative/Auto, transformed product and nontext no-font controls, with no after-the-fact tolerance changes. Raw whitespace/tabs/internal empties/custom syntax/fresh/rich/HTML and preexisting paragraph-size negatives retain separate gaps. Heading affine tests cover absolute/relative/affine/two show-sets/restoration and known plain-text transform negatives without relabeling them parity. Hanging strategy requires discriminating Simple/Optimized corpus and unchanged partial text. Build/suites/Clippy/Rustdoc/fmt and strict/reverse lineage remain required.

This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin1279707, under 12GiB/High8GiB/swap0/jobs1. No publication.


## Approved physical page occurrence protocol

### Evidence before decision

At baseline HEAD `63b7b96b99109b61655b373dc0d248beb7838f86`, the complete source/owner snapshot and applicable ADRs are retained in `lab/results/set-page-header-2026-10-21/agents/core/source-evidence.json.gz` and its supplement. `baseline-parity/receipt.json` there binds current-pin physical query/state/counter/page observations and inert overwritten templates. `ambient-baseline/receipt.json` refutes freezing creation10pt styles: insertion uses actual page20/30pt ambient style. These are language observations; the source plan, packet transcript and rollback representation are mechanics. The exact five facades, opaque types and Paged discovery/realization/source-construction phase were explicitly approved in `lab/results/set-page-header-2026-10-21/review.md` (SHA-256 `cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039`), recorded in `lab/results/set-page-header-implementation-2026-10-21/approval.json`. Only conflicting no-new-phase clauses for this exact protocol are superseded; legacy signatures/defaults and unrelated limits remain.

### Exclusive protocol responsibility

Route StyledBody, StrongBody, EmphBody and SmallCapsBody through exact typed planned edges while retaining all lexical style/tracking/raw/paragraph behavior and restoration. A generated link/label wrapper preserves its actual source-body route; unplanned measurement stays nonadmitting. Page-effective ambient authority uses declared page-wide plan frontiers, never a temporary style pointer or innermost last child.


The outline-destination and PDF-label specialized Styled branches transport the same actual StyledBody source cursor as the ordinary branch. The destination uses the existing link-capture scope with explicit planned body; the PDF-label uses the existing planned inline subframe and retains its Semantic Label wrapper/geometry. Generated markers add no source packet. Preserve all raw/heading/hanging/style restoration and legacy unplanned behavior.


## R10 — source superscript runs and mandatory breaks

Measurement before decision: `lab/results/construction/diagnostics/superscript-r10-2026-10-24/{baseline.json,before/receipt.json,baseline-audit.json,approved-metrics.md,approval.json}` binds received R9 source/UTC/dirty stat and pinned bd5ebec2 binaries. Six of fifteen controls fail the unchanged complete physical words/pages and0.001pt gate: three literal-newline cases, Nimbus hard break, and Nimbus/Liberation mixed fallback. Pinned inline/collect.rs:191-196 includes mandatory breaks in source script text; inline/shaping.rs:970-1004,1090-1107,1167-1217 retains outer size, actual face/run and full causal coverage. This is language geometry and source preservation, not a byte/algorithm obligation. Font-specific synthetic metrics cannot be guessed from the primary face after fallback. The exact additive FontMetrics::text_superscript_runs contract was approved at SHA65d01600110f9bffea1eaff0ca349f737ab426e384fb891e88d8f6504cf911b9; every other public method/field/default/phase stays unchanged.

Classification: approved public method plus private parity integration under ADR-0127. No font I/O, callbacks, dynamic evaluation or font-name coefficients in L1. Require real module RED→GREEN before runtime code, default/override/borrowed contract tests, source partition and restoration, native/synthetic/mixed-face/warm-cold/explicit-size refuters; all original controls, R8/R9 and A–H/R1–R7 replays, PDF/SVG0.001pt and full workspace/lineage/resources validation. Preserve all historical observations and unrelated received input bytes.

### Exclusive owning obligation

Before dispatching a superscript-owning Styled body, inspect only inert inline Text/Linebreak/Sequence/Styled/Strong/Emph carriers, pruning every other constructor and dynamic body. Retain a private mandatory-break flag for that lexical script scope; restore it after the original planned child dispatch. Do not execute/replace its children or infer scope from painted data. Nested independent script scopes determine their own flag; other styles inherit. Preserve tracking/source/planned edges/raw/heading behavior.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Vanilla `typst-library/src/text/smallcaps.rs:44-55` declares `SmallcapsElem { all: bool = false, body }`; `typst-layout/src/rules.rs:659-661` turns it into `TextElem::smallcaps` `All`/`Minuscules`, and `typst-library/src/text/mod.rs:1431-1435` enables `smcp` and, for `All`, `c2sc`. `repr(smallcaps(all: true)[x].all)` is `true`, `smallcaps[x].has("all")` is `false`, and `#set smallcaps(all: true)` reaches every later smallcaps.

`layout_smallcaps` scopes an explicit `all` as `smallcaps.all` in the chain for its body only (restoring the previous chain afterwards); without the field, the nearest set rule applies.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Outline destination by Location (2026-12-12)

Measurement (HEAD `e330e9760770554aa7959ac10ee82b26eafb4a02`, clean tree, debug binary SHA-256 `a257bc3ab2ac4e396ba8ae759a8c551b1b2f346f4bf04ce90ef6cc35f0db5dee`; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`; cases and output in `lab/results/construction/diagnostics/figure-outline-parity-2026-12-12/`, 2026-12-12T20:59Z); contract in `00_nucleo/prompts/core/compiler/eval/rules/outline.md` (section “Figure outlines realized like heading outlines”). What must hold: the private `outline.link.destination` style accepts a Location as well as a label string; a Location links to that element's position (`LinkTarget::Location`), a string to the named destination as before.

Approved on 2026-12-12 (“Approve phase change”): figure outlines move from layout to the post-introspection eval realization (ADR-0127 pipeline phase change), as a vanilla-parity correction.

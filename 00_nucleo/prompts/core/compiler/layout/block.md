# L0 — block
Hash do Código: a2377dc9

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/block-place-region.toml sha256:ad1c3b199f21c8a84384ff679c5c79a9b9e7cbbcc8d49e2d3f30a288fa210c47
- 00_nucleo/prompts/_nuclei/layout/block-auto-alignment.toml sha256:4a93d5c55bf975b506b6f02ae484a91fdf7449716f9248dea2fcaa6b7b0738b6
- 00_nucleo/prompts/_nuclei/layout/block-inline-region.toml sha256:029c2929c9e294efceb796a5358a6f425f02ae91c519314080f413374f4f4403
- 00_nucleo/prompts/_nuclei/layout/block-margin-priority.toml sha256:67e2de824eb08850828b20d39da52b8d33c59ced2138ddb4e8a2a9113aaa3cf1
- 00_nucleo/prompts/_nuclei/layout/block-spacing-resolution.toml sha256:0177da7d5af56bbce26198ac775e603cec4529be91fb3567373c243543fa85e3
- 00_nucleo/prompts/_nuclei/layout/element-form-b.toml sha256:7510f3bba27256221d4447db608839af562ac71b4eacc0c042f693b531a95184
- 00_nucleo/prompts/_nuclei/layout/finite-block-text-region.toml sha256:a3eded1b7fa5a4981a4797650774f976cc7f56fc9d1073e642feac63765583a1
- 00_nucleo/prompts/_nuclei/layout/flow-frame-width.toml sha256:0684f5fcab7844d2ac81dd302d9afc7c12595cf5651a9f4c7c91daea8166b3f7
- 00_nucleo/prompts/_nuclei/layout/intrinsic-literal-width.toml sha256:49b2cc837799c63414a2f68dfd25375d2238543b9bd1d502adadfc78a8df6ab1
- 00_nucleo/prompts/_nuclei/layout/intrinsic-piece-alignment.toml sha256:8af39497a64b3dba29c94647c57301b023766aaa012268687421cf1fe6e4ecfb
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/layout/single-region-stack.toml sha256:cf78ebaac0d5f3c4adbdc6ca2e6853ccd6b9ca565ec814e9f81b75a546089024
- 00_nucleo/prompts/_nuclei/place-flow-boundary.toml sha256:2e0595153eaf379004fd35fe6a3887a7d62532bec78700833e8b8569e672137e
- 00_nucleo/prompts/_nuclei/set/declared-properties.toml sha256:f6c29c882bcf71b8a9c01b5821c5de90850ae02f92c81cc18162cdfd6299a5db
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/block.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

`01_core/src/compiler/layout/block.rs:21,32,43` was inspected for ownership and behavior, not upstream intent or fresh parity. Language geometry/text/morphology/diagnostics determine acceptance; buffers and state shape are mechanics. Historical `9f2b6e8715237cb086899a42873660fe744622e8` measurements do not certify current `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Full original measurements and partial supersessions remain in `lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/compiler/layout/block.md`.

The bounded Block/Align 14-control matrix in `lab/results/construction/diagnostics/block-align-2026-10-06/baseline-verification.json.gz` separates exterior RTL anchoring from body direction; the intrinsic-literal controls distinguish Literal advance from markup/Newline. `lab/results/construction/diagnostics/correcoes-producao-2026-10-13/math-bilateral.json` refutes restoring a float-reduced height after a body changed page. `lab/results/construction/diagnostics/place-fluxo-2026-10-14/before/results.json.gz` and block-regions-before/results.json.gz isolate causal committed-flow boundaries from Block inset/clip; extra-first/results.json.gz in block-regiao-2026-10-14 refutes resolving nested percentages against mutated global dimensions. Receipts retain sources, exact HEAD/uncommitted tree, UTC/diffstat, commands and binaries.

`block-auto-width-2026-10-14/before/results.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC/diffstat/status/sources/binaries/argv and historical pin 9f2b6e871. The initial extractor sought blue as #0000ff; blue-geometries-corrected.json reads actual #0074d9 from the same SVGs without rerun. For Shape, Empty, Place-only, Grid and Stack, Tekt backing width is 160 versus pin54,14,14,68,68 respectively. `block.rs:222,416,453` uses available width; `line_commit.rs:753` loses cursor on closure; `sub_frame.rs:354` saves terminal cursor only. Pinned `flow/block.rs:145–166,281–290,339–363` distinguishes Auto from expansion. Geometry is language; witness structure is internal mechanics. Place contaminating width, leaking scopes, lost literal advances or changed explicit-container dimensions refute the hypothesis.

The human approved manifest`d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d` for historical T1–T3; receipt: `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`. Bilateral Parent evidence and Solid controls remain in the approved contract; structural inspection does not replace them. `lab/results/construction/diagnostics/paint-root-2026-10-14/before/results.json.gz` preserves sources, dirty state, HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, UTC, diffstat and binary hashes; it covers containers, Place and Rotate with Solid and Gradient Parent. The before-source/syntax-nodes inventory records this consumer's Group constructions/destructurings before editing: [332]. `layout_types.rs:531–539` does not distinguish roots from technical groups; `helpers.rs:253–269` rebuilds Group and must preserve the field. Box groups background/body; Block leaves body flat except for clipping. Preserving coordinates is a language requirement; envelope form is mechanics. Approval does not close previously measured general Rotate/Box geometry divergences.

paint-root-2026-10-14/block-pages-before/results.json.gz uses the same pre-migration binary as before/results.json.gz and refutes subtracting page margin twice from the local body limit. layout-first.log isolates flat test observers. first-render-delta.json and after-first/results.json.gz preserve a PDF Parent-gradient regression: the legacy collector's per-Group bbox override is not an affine parent reference. This is an open failure, not an accepted baseline; preserve its refutator, the other 35 unchanged renders, and the vanilla quarter-PDF divergence. Prepared Shape transport evidence is in the approved tiling-native/transport package; carrier approval does not close resource integration.

`lab/results/construction/diagnostics/block-auto-alignment-2026-10-14/before/results.json.gz` distinguishes available from final causal inner width and geometric right/center clipping with wider siblings. `lab/results/construction/diagnostics/transformacoes-2026-10-14/` block-height-before/results.json.gz separates explicit/Auto allocation, body end, inset and visual outset; block-boundaries-before/results.json.gz distinguishes physical origin from prepared baseline under prefix/column/page transitions and refutes old P248 outset pagination; block-boundaries-after/results.json.gz and implementation/block-boundary-layout-v2.log refute removing top-edge in caller-established local subframes (P1292 lost markers/float reservation). Fractional-boundary, automatic-spacing and prefix-nesting-controls receipts separate prepared fractional prefixes, lexical par.spacing, and weak/explicit margin strength. All preserve dirty HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, sources/binaries, UTC/status/diffstat and historical pin. Align positive-frame height has its own later correction in `00_nucleo/prompts/core/compiler/layout/placement.md`; this block correction alone did not certify it or larger-font prefixes.

`lab/results/construction/diagnostics/bibliography-structure-2026-10-18/{pagination-block,block-freeze}.json.gz` preserves state/UTC/HEAD/sources/binaries/argv/boxes for candidate `c1c222ae54ab3b67487471326012a7f6c4ed86c1e6bd61b1830ec6a987c2ccea` against oracle `bd5ebec285505889e8ff1d4f68804ab147a699f3` (binary `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`). It regains two IEEE200×90pt pages but loses continuation inset; corrected 70pt fixture reveals prefix orphaned before body admission. `region_progress.rs:75–76` resets margin and `paragraph_pagination.rs:69,87–105` can legitimately group three lines for widow/orphan. Prefix must accompany actual first line, not an invalid FIRSTWORD-first-page requirement or forced greedy/disabled protection. First prefix paint remains before body paint after admission, never changed eval/show realization order. Orphan prefix/lost inset/double emission/new effect/changed strategy/Block-column-subframe regression refutes correction.

`lab/results/construction/diagnostics/bibliography-structure-2026-10-18/complete-audit.log`, attempt1-artifacts.tar.gz and admission-sources.json.gz preserve HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, dirty state, sources/L0, UTC/argv/binaries and current oracle. IEEE18 places an adjacent punctuation token alone after 2020; the public cache shows no causal space. The whole Block body is Latin-preparation eligible, but the exterior Bibliography refusal leaked suppression into it. Margin-priority measurements compare causal absence/explicit zero and actual positions, rather than coincident numeric values.

`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18/before-sources.json.gz` preserves HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree, status/diffstat/UTC and 2,099 sources/L0s. before.json.gz contains 92 pairs; extra-before.json.gz 26; boundary-before.json.gz 10; repeat-before.json.gz 4. Oracle commit: `bd5ebec285505889e8ff1d4f68804ab147a699f3`; binary SHA-256: `9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`; initial Tekt: `2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`. At width 160pt/margin 8/font12, hanging10 leaves first-line x8 and moves continuations x8→18; negative-5 requires x3. RTL leaves first right edge 152 and moves continuations to 142. Tekt ignores the length. MLA defaults to 18pt (1.5em); ambient set 3em does not replace it, while show-set3em requires 36pt; IEEE/Plain do not acquire hanging indent through that show-set. bibliography.where(style:"mla") does not match in the vanilla probe: preserve selector choice rather than forcing override.

Inline-only Block/Box bodies ignore hanging10; explicit Par inside them and Block with Parbreak apply it. Simple Heading/Raw/List/Quote do not. Partial, zero, repeated and empty-scope declarations close boundaries: FIRST/MIDDLE/LAST at 5.168/27.464/49.76 versus all 5.168 in Tekt. The first lexical probe used literal brackets; it was refuted, corrected to #[...] and retained as extra-before-initial, not evidence of Styled scope. Extreme values produce extractor-clipped paint; missing pdftotext output does not mean Content deletion. A partial 24pt font does not change the shared length's 12pt em, as partial-font records.

Pinned source: `typst-realize/src/lib.rs:1061–1085,1190–1219` distinguishes fragment/Par and interruption; `typst-layout/src/flow/collect.rs:72–134` selects flow; `inline/mod.rs:174,216–221` and `collect.rs:141–147` resolve shape; `inline/line.rs:496–503` positions; `rules.rs:510–523` provides CSL inset/compensation. `typst-library/src/model/bibliography.rs:112–127,367` determines default/precedence. This measures language/geometry, requiring neither vanilla Rust structure nor inferred historical intent. Lost boundaries, run-relative em, double indent, page reset, imposed greedy fallback, lost copies, reexecuted callbacks or control regressions refute closure.

## Exclusive ownership and current contract

Own only this consumer; hub storage/coordination remains in `00_nucleo/prompts/core/compiler/layout/mod.md`, fractional distribution in `00_nucleo/prompts/core/compiler/layout/sequence.md` and `00_nucleo/prompts/core/compiler/layout/sequence/fractional_preflight.md`. Resolve relative dimensions once against the original outer available dimensions/current font, finite nonnegative only. Use private parent inner width/finite height when present; height percentages refer to the real outer region, not remaining cursor space. Fractional height requires the sequence's private allocation: absence is not zero or permission to substitute intrinsic fallback.

Close pending text and resolve above/spacing/below via the pinned block-spacing-resolution nucleus, capturing lexical par.spacing from the exterior chain before body entry. Explicit fields take precedence; vanilla_defaults is only final fallback. Offer pure descendant `collapse_margin(previous, previous_is_auto, incoming, incoming_is_auto)`: equal classes use max, different classes choose explicit. Active-chain entry passes previous strength and causal absence of above/spacing; Heading reuses this helper. Keep had_line/initial-origin branches, fractional reservation, causal end/restoration and outgoing publication. At exit prev_margin_is_parbreak is true only if both below and spacing are absent; explicit zero remains strong. Terminal margins are pending until later content, never extra physical height. Preserve external-chain collapse, while body begins its own baseline/chain at inner origin without inheriting parent's margins/bottom.

Install constrained dimensions/origin/parent bbox temporarily, retaining direction, inset/outset/radius/clip/fill/stroke/overhang. Declared width is total including inset; subtract both inset edges for inner region. Set relative_region_size to resolved or real inherited/physical dimensions minus insets, in LIFO; finite Block then inherited relative then physical region is the reference priority, with genuine infinity preserved. This percentage base is separate from Auto Place's infinite-height marker.

Dispatch/close the body once. Snapshot and isolate prior flow boundary, width and private inline/hanging/planning scopes. Restore width/bbox/line start and parent contexts; restore temporary outer height/region only when the original physical page and column still survive. A transition's new height must not inherit an old float-reduced limit. Local constraints remain active during body emission. On the temporary body height limit, add margin.bottom before capping by saved exterior height so downstream subtraction exposes the exact local allocated end, without exceeding physical bounds.

Single-region vertical allocation is shared by paint_root, backing, cursor/causal end and terminal bottom. Explicit height wins; Auto uses causal body end plus inset, without prepared leading/below. Publish own end in prev_line_baseline/last_block_descent_y, clear equation descent, keep below separate and register the same Place boundary. The next external text installs its own top-edge once. This supersedes cursor-based minimum and below-minus-leading only here. Do not infer size from ink or rerun effects. Outset expands paint/clip only: it neither pads body nor moves root/region nor adds flow advance. Expand backing/mask by edges with origin -left/-top; compensate body rebase to preserve global position. Unbreakable preflight uses declared or measured-plus-inset size without outset, measured under inner width without duplicate effects; request ordinary progress only if whole size fits a region but not the remaining one.

After closed prior text use causal end+above; without line/chain distinguish physical initial origin from prepared baseline. A still-valid witness uses causal end including strong space. An invalid prefix/region witness removes prepared top once only in exterior region or certified fractional boundary; initial physical origin and local subframe without witness retain caller base. A private fractional allocation after its prepared prefix removes prepared top even if zero block_boundary coincides numerically with flush witness. Never combine prior-page start_y with a new-region bottom. Cursor does not compensate this Block end with a generic tail translation.

Explicit-width exterior position uses explicit_line_alignment or chain direction, without forcing an RTL body run. The bounded Auto text certificate requires finite region, no clip/paint/outset and no page transition: if no explicit override, shift the emitted frame and its new decorations together to the exterior RTL edge, preserving Y/body direction/order/margins and avoiding rerender. Intrinsic extent is max(existing visual extent, Literal carrier pos.x+advance); exclude Markup/Newline. Unknown/paginated/geometric bodies remain uncertified.

Auto causal width is emitted flow plus inset; explicit width wins. Isolate width origin/extent around body, restore exterior extent and publish Block allocation through existing record_flow_width_at accumulation. Use that same final width for clip/root/backing, no Place ink or second measurement. Install/restore block_auto_width from resolved_width; in the same region resolve only registered X-fixup paths against final inner bound before clipping/root, without changing causal width. The certified RTL shift moves root origin with content.

Resolve auto-Y Place fixups against causal body height before grouping, including matching decoration-range deltas. Clip at external origin with allocated/causal height and rebase children/paths once. In the same physical region wrap already-composed body in a total-allocation paint root at external origin after RTL adjustment; clip remains technical inside, backing remains earlier sibling outside. Rebase each envelope's children/pending X paths once. Prepare backing stroke in restored external paint context before borrowing insertion buffer; Color fill becomes FramePaint::Solid without widening declarative Block.fill. Preserve overhang/order/positions and existing decoration/metadata translations.

Install private Copy InlineRegion containing horizontal offset relative to exterior page/column start and inner width. Descendant helper reapplies it to current-region geometry, or natural outer geometry if absent. Same region retains saved_line_start/saved_width. After transitions restore parent context and its current-region horizontal geometry, never old origin/limits/height. This context carries no vertical inset/paint/other-phase dimensions.

Save paragraph_planning_suppressed and set false only during this independent Block body, restoring after emission/closure in LIFO. An exterior refusal does not reject the inner paragraph. Preserve direction/style/tracking/backend/configuration/CSL chars and no partial child/Styled preparation within the same refused flow, forced greedy/optimized choice or API/phase/flag. After closing exterior text, end previous hanging context and install local fragment classification (pure inline versus Par/Parbreak/structure), restore after internal closure. Existing inset/continuation/margins remain; ambient hanging does not enter an inline body; private CSL compensation may supply initial shape.

Test observers use recursive affine coordinates with unchanged content/geometry/tolerances, internal-only helper visibility; local tiling cells are paint roots, external technical masks remain soft. No expected-image rewrite may hide a regression.

## Acceptance and explicit incompleteness

Require meaningful RED→GREEN plus full bilateral SVG/PNG/PDF controls for declared/Auto sizes, body types, no/explicit-zero/weak margins, consecutive/nested/fractional cases, prefix/suffix and larger fonts, inset/outset/clipping, local percentages, origins, known/invalid witnesses, page/column changes, floats/P1292 markers and no duplicate emissions. Margin tests use real bodies/causal positions in addition to arithmetic. Independent body preparation tests include adjacent tokens under refused exterior sequence, styles/multiline/restoration, PDF18 and bibliography corpus. Revalidate workspace/core tests, all targets/build, Clippy/Rustdoc/fmt/check, strict/reverse lineage and differential warning inventories under 12GiB/zero swap.

Fragmented Blocks retain their legacy route pending dedicated measurement; per-fragment roots/height/paint/backing/outset, complete metadata/decor integration, fractional sizing, textual/mathematical Auto alignment, Place horizontal and PDF Parent resources retain separate criteria. Do not restore ended-region geometry or mix old start with new bottom; do not certify fragmentation from same-region success. Paint-root metadata alone leaves prepared paint/resources/integrated render gates open; preserve Parent-gradient refutation without tolerance changes. Universal Place requires remaining late inline Box/Transform settlement and Heading/List/Stack/Equation/Columns audits. Public Block dimension-shape proposals require their own approval provenance; internal corrections do not ratify them.

Prefix controls require RED→GREEN same actual prefix/body page, continuation inset and OUTSIDE, Simple/Optimized and prior controls. Measure PDF90/150/250, RTL, prefix-only/formatted/color/regressions; build/suites/doctests/Clippy/Rustdoc/fmt/strict-reverse lineage/differential Tekt under MemoryMax12GiB/High8GiB/swap0/jobs1, without publication. Generic hanging/overrides and multiple bibliographies retain their own open scopes.

This internal parity correction follows ADR-0127 continuous flow: no new public field/signature, external flag/default, phase or realization order. Initial/continuation shape supersedes only the corresponding constant-width limitation. Certified Latin RTL remains subject to the nucleus conditions, without active BidiCursor/tracking or invented BidiSpan; every other prior limit remains. Off-page values/copies require frame/SVG inspection rather than equality of clipped extraction. Do not anticipate the separate R3-T1 scope.

Require RED→GREEN before implementation and source→layout/bilateral controls for relevant signs, boundaries, variants and restoration. Executing a grouped arm does not prove every alternative: closed nominal inline/flow-context classifications are intentional and need class/variant tests. Reseal only after V15/V26 are valid; run tests, build, Clippy/Rustdoc/fmt, reverse lineage and differential Tekt against pin1279707, under 12GiB/High8GiB/swap0/jobs1. No publication.

This internal parity correction under ADR-0127 adds no public contract/default/phase. L0 precedes RED→GREEN/restricted resealing. Causal width is only part of the ongoing block-region/width/transport correction: Auto height/backing, late alignment, fractions, fragmentation, outset and PDF Parent retain their own criteria. Testing a carrier alone does not approve render. Preserve full bilateral controls/refuters, suite/build/doc/fmt/lineage/inventories.


## Approved physical page occurrence protocol

### Evidence before decision

At baseline HEAD `63b7b96b99109b61655b373dc0d248beb7838f86`, the complete source/owner snapshot and applicable ADRs are retained in `lab/results/set-page-header-2026-10-21/agents/core/source-evidence.json.gz` and its supplement. `baseline-parity/receipt.json` there binds current-pin physical query/state/counter/page observations and inert overwritten templates. `ambient-baseline/receipt.json` refutes freezing creation10pt styles: insertion uses actual page20/30pt ambient style. These are language observations; the source plan, packet transcript and rollback representation are mechanics. The exact five facades, opaque types and Paged discovery/realization/source-construction phase were explicitly approved in `lab/results/set-page-header-2026-10-21/review.md` (SHA-256 `cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039`), recorded in `lab/results/set-page-header-implementation-2026-10-21/approval.json`. Only conflicting no-new-phase clauses for this exact protocol are superseded; legacy signatures/defaults and unrelated limits remain.

### Exclusive protocol responsibility

Route the actual body through `BlockBody` under its source plan, preserving canonical root and derived post-child facts on their accepted physical pages. Generated numbering/decorations and all preflight measurement remain unplanned. Keep every existing style/geometry/margin/strategy/restore formula and static delegation; do not use source equality or a wrapper Location to recover a missing route.


## Private prepared full-region flow frames (2026-10-21)

### Measurement before specification

`lab/results/nested-fractions-repeat-2026-10-21/measurement-before-decision.json`
pins exact baseline source/stat/HEAD/UTC and current oracle receipts. The original
repeat-with-parent/child source produces duplicate INNER in Tekt; vanilla emits
INNER once on its own following flow line. `repeat-before` independently confirms
root Repeat interrupts both prefix and suffix paragraphs. Pinned
`typst-layout/src/rules.rs:743–745` lowers Repeat to a Block single layouter;
`flow/collect.rs:240–288` supplies normal collapsed paragraph margins. Existing
`block.rs:148–201,642–691` owns those admission/exit rules. Copying inline glyphs
or forcing an ordinary soft wrap fails the observable flow/height contract.

### Exclusive helper obligations

Provide private descendant helpers `admit_prepared_frame` and
`commit_prepared_frame` for an already once-composed actual local frame. Admission
closes the causal pending text and resolves default Block above/below spacing
using the existing strength-aware collapse rule and geometric-origin distinction.
Return actual flow origin and full usable local width; no body dispatch or
measurement occurs in this helper. Preserve initial/subframe origins, local
Block region and previous causal end. Commit performs ordinary finite-region
admission for the atomic frame, without reexecuting its source, places the local
items through one neutral Group, publishes actual allocated flow width/end,
clears stale inline baseline/extent state and records the pending default weak
below margin. Return its final actual origin so the feature translates its own
local decorations by the same offset. Zero height is real; terminal pending
margin is not part of physical frame height. Nonfinite Repeat bounds are diagnosed
by the Repeat owner before requesting commit; no invented zero or fallback size.

These are private layout helpers, not a new public Block/Repeat entity, synthetic
source wrapper, source phase or default mode. Typed RepeatBody admission remains
owned by Repeat, never BlockBody. Require causal first/prefix/suffix/nested/empty/
finite-overflow/actual-height tests and source/counter/location controls, unchanged
Block margin/region corpus, full tests/build/Clippy/rustdoc/fmt/hash/lineage gates.
This continuous ADR-0127 correction supersedes no unrelated Block debt.


## Private first-flow baseline witness

### Measurement before correction

`lab/results/nested-fractions-repeat-2026-10-21/prototype-1/zero-source-after/measurement.json.gz`
binds actual source, candidate/oracle SHA-256, fonts, HEAD, uncommitted diffstat
and UTC. Zero-copy Repeat loses its prepared baseline, moving adjacent BEFORE/TAIL
while its body height remains real. Source inspection at pinned
`lab/typst-original/crates/typst-layout/src/repeat.rs:19–29`,
`inline/box.rs:32–47,79–89`, and `flow/distribute.rs:689–699` shows that
a prepared frame retains baseline even without copies, and the FIRST actual
in-flow frame decides baseline presence. The local Box paint scan cannot see it.
Exact preamendment owners/sources and state are archived in
`lab/results/nested-fractions-repeat-2026-10-21/baseline-witness-before.json`.
These are language geometry obligations; private carrier representation is mechanics.

### Exclusive private obligation

Own private record_flow_baseline(Option<f64>): first certified decision wins, preserving authoritative absence and real zero. Isolate the Block body witness, then propagate its actual baseline at the existing frame commit without letting nested children choose the exterior first frame. The private prepared-frame adapter accepts an optional real baseline and translates it by the final atomic origin before publication, even when the frame paints nothing. Preserve heights, margins, finite admission and source-body count.

Require genuine RED→GREEN for empty Repeat baseline, positive copies, earlier Text,
earlier empty frame, nested insets/shift, Shape/empty controls, LIFO and checkpoint
restoration, then the same pinned bilateral SVG/PDF observations without relaxing
1e-8 geometry or semantic membership. Unknown legacy producers retain their
previous fallback unless a measured owning frame explicitly supplies a decision.
This is an ADR-0127 continuous private layout correction, with no public contract,
new product mode/default, compatibility break or eval/layout phase change.
L0 precedes implementation and scoped resealing; full tests/Clippy/rustdoc/fmt,
zero Tekt errors/warnings, paths and forward/reverse lineage remain mandatory.

### Preserve uncertified versus absent baseline

The read-only audit at `lab/results/nested-fractions-repeat-2026-10-21/agents/acceptance/baseline-barrier-audit.json`
and Repeat audit identifies uninstrumented Align/Stack/Transform frame producers.
Their unknown result is not proof that a first frame has no baseline. Preserve
the full Option<Option<f64>> through the private prepared-frame baseline argument,
recording a decision only for outer Some and translating only its actual inner y.
Generic Block likewise propagates only a supplied body decision; outer None remains
uncertified. Never flatten unknown into authoritative absence. The Box owner's
whole-body certificate retains its existing affine-paint fallback on uncertified
producer paths; this is no universal first-frame/flow-baseline claim.

## Independent Block inside a captured intrinsic piece — 2026-10-29

figure-optical-second1 source archive/receipt binds dirty HEAD212aed, exact
UTC/inputs and functional RED for painted80×35 Block inside Figure. Its backing
starts285.637795pt instead of257.637795pt, BODY351.023622pt instead of285.637795pt;
the earlier no-backing BODY control passes. The retained current-pin native
figure controls and explicit geometry define acceptance, not Rust buffers.
block.rs:215–241 positions before final parent width; :318–330 uses the outer
piece scope for child text; :480–510 subsequently groups/inserts backing,
invalidating child item indices. These are measured causal-domain conflicts.

When a real Block enters an active private piece-alignment scope, defer its
exterior horizontal placement and use the causal saved line start. Isolate
its body: explicit inner width uses ordinary child alignment; Auto inner width
creates a fresh private piece scope, settled against actual allocated inner
width before clip/root/backing changes. Resolve child decoration associations
in that same domain, restore the parent scope in LIFO, then publish exactly
one completed typed frame operation for the actual root/backing item range
in a surviving region. Use existing resolved exterior alignment/direction and
original available free width; final parent settlement moves body/backing and
new decoration segments together. Preserve causal width, source plans, margins,
height and all ordinary callers without capture. Fragmentation remains open.


## Issue 8894 — approved Stroke migration

Measurement: the source inventory and previous owner bytes in
`lab/results/construction/diagnostics/issue-8894-2026-10-31/` bind exact
HEAD/dirty diffstat/UTC and each affected source/owner before migration.
`stdlib/layout/stroke.rs:430–434` erases em; geometry.rs:81 carries only f64.
The explicit user approval in approval.json ratifies the public Length field
and occurrence-layout resolution, as specified by
`00_nucleo/prompts/core/entities/geometry.md`. This consumer retains its
exclusive responsibility and all other ratified clauses and controls.

Preserve full Length thickness through eval construction, field access and repr.
Resolve thickness with the effective occurrence font at existing layout consumers
and prepared FrameStroke boundary before scalar geometry/overhang is calculated.
Keep all other values, field-presence, validation/error priority, behavior and
previous approvals. Point-only fixtures retain exactly their numeric values.
The approved public/phase contract is bound in approval.json. RED→GREEN and
full proportional validation plus forward/reverse lineage remain required.


## Resolve region-owned dividers before Block composition — issue 8525

Measurement before decision: candidate1-outputs.json under
lab/results/construction/diagnostics/auto-page-width-8525-2026-10-31 binds the
actual compiled binary, source hashes, dirty stat, UTC and source-level Block
refuter. The root case is finite, but block[FIRST divider LONGER SECOND] panics
at divider.rs:68 because block.rs:510 drains the body into a paint root while
its exact divider index remains in the parent queue. block-before.json freezes
this source/L0 and provenance before amendment. This is a rejected candidate,
not permission to clamp stale indices or infer source identity from paint.

For a surviving single-region Block, after allocated_w is causally known and
before any alignment/clip/root/backing changes item indices, delegate resolution
of only certified pending divider indices at or after items_before. Supply the
same completed inner right boundary plus the existing right margin convention.
Leave earlier parent requests untouched for their final region width; nested
Blocks settle their own requests before enclosing composition. Preserve body
execution count, geometry, source routing, existing fragment behavior, spacing,
styles, allocation and all previous approvals. No public API/phase/default.

The divider owner provides a private index-range resolver; this owner only calls
it at its own composition boundary. Require this actual PDF/SVG RED→GREEN,
parent/child/nested/clip/fixed controls and proportional tests/build/full lint.
Internal ADR-0127 continuous flow with L0/reseal before code.


## Issue 8790 — single-region Block/Stack composition (2026-10-31)

### Measurement before decision

`lab/results/construction/diagnostics/issue-8790-fix-2026-10-31/before.json`
freezes dirty HEAD, UTC, exact diffstat/status and source hashes. The freshly
built combined-tree binary and each PDF/SVG source/result/argv/hash/UTC are bound
in `before/receipt.json`; the independent pinned64c5e8c0 oracle is in
`vanilla/receipt.json`. Literal, unclipped and TTB each produce two Tekt pages;
adding TAIL produces three. Underfill remains one page. Vanilla literal is one
page but overlaps children after exhausting the region; do not reproduce that bug.
`01_core/src/compiler/layout/block.rs:171-191` performs only an initial
unbreakable admission. Its existing private InlineRegion is saved/restored through
Block, checkpoint and subframe as an opaque Copy context. `stack.rs:173-201`
checks only is_sub_frame to select fragmentation; :220-226 anchors reverse
placement to total logical main extent. A Block body retains main-flow semantics,
so classifying it as a generic subframe would also change Shape margin policy.
These are source-measured mechanisms; geometry/page/content/effect preservation
are language obligations, not a requirement to copy vanilla mechanics or defects.
The issue's proposed algorithm and expected positions are hypotheses. Refute them
through co-located tests: five logical22pt frames must remain present, with local
BTT y48,26,4,-18,-40 under fixed70pt; unclipped/TTB must keep22pt separation.

### Exclusive internal correction

Extend only the existing private Copy InlineRegion with inherited unbreakable
intent. Provide a private layout-descendant allows_fragmentation query combining
that context with the existing isolated-subframe constraint. Block preflight
requests a new region only when that outer context permits it. Install own
unbreakable intent OR inherited intent while the body runs, then restore the
previous opaque context through existing LIFO routes. Keep BlockBody source
routing, outer admission, style/margin policy, dimensions, clip/backing/decorations,
flow publication and checkpoint/subframe representation unchanged. No new Layouter
field, public field/signature/trait, recipe replay, phase or product mode.
The Stack owner consumes the query for its actual fragment decision. This bounded
repair does not redesign all other feature-specific pagination or explicit
pagebreak/colbreak/SetPage semantics; those owners retain their existing policy.

### Gates and boundaries

ADR-0127 continuous internal layout/parity correction: L0 and seals before code,
genuine RED→GREEN, all-item/page/clip/TTB/BTT/underfill/prefix/nested/state
controls, actual source PDF/SVG/raster, full build/tests and crystalline-lint.
Preserve previous approvals and every unrelated working-tree change. Add no
ignored test, tolerance relaxation, normalization, hidden callback or wholesale
fallback. Exact provenance and effects-once controls must distinguish this Tekt
fragmentation defect from vanilla overlap. This does not certify arbitrary
multipage Stack children, general table/footnote pagination or explicit breaks
inside unbreakable containers. No universal parity/performance claim follows.


### Auto-nested finite-anchor refuter (before refinement)

`lab/results/construction/diagnostics/issue-8790-fix-2026-10-31/candidate1-rejection.json`
and `candidate1/receipt.json` retain the rejected candidate, exact source/owner
bytes, binary/inputs/hash/UTC/dirty state. The source nested control uses an Auto
inner Block under fixed70 outer Block. It keeps one page/five22pt children but
positions them at global98,76,54,32,10 instead of58,36,14,-8,-30. The inner
Auto block_place_region has infinite height; relying only on that immediate
region loses the nearest actual declared ancestor. This refutes full closure.
Keep an optional Stack placement bottom in the same opaque private Copy
InlineRegion: own declared inner bottom wins, otherwise inherit the outer
context through Auto Blocks. A feature-owned query exposes only that optional
bottom to Stack. Checkpoints copy and subframes suspend/restore the existing
opaque value unchanged. Do not change Block Auto allocation, actual Place
region, percentages, clipping or child logical height to carry this reference.
A nearer explicit120pt inner Block must override outer70; an outer Auto with
no declared ancestor retains natural placement. Add actual Auto-nested RED and
explicit-inner precedence control before refinement; no new public/phase gate.

The optional placement bottom is qualified by the producing physical page and
column. The feature-owned query refuses it after either changes; never transport
a finished region's vertical origin into its successor. Checkpoints still copy
and subframes still suspend/restore the opaque existing InlineRegion. This
qualification adds no page dispatcher or change to explicit-break semantics.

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

Use the paragraph-owned lexical resolver for the existing default RTL/LTR container alignment. Preserve all block sizes, margins, insets, callbacks and physical anchoring.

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

## Finite Block text admission

Evidence before decision: current text guards in cursor.rs:162,
line_commit.rs:600-646 and region_progress.rs:133-178 distinguish generic
subframes but not a declared finite Block region. Pinned vanilla
`typst-layout/src/flow/block.rs:310-338` gives a fitting fixed height no
repeatable continuation; Auto inherits outer continuation. The existing nested
flush test is correct against the current ratified oracle. Neutral top-float
controls refute removing clearance, and height-exceeding-entry controls refute
using declared height alone as a universal terminal witness. This is a scoped
internal text-admission correction, not certification of multi-region fixed
height or nested no-flush scheduling.

Own the private terminal text-region witness in the existing Copy InlineRegion.
Install it when the declared finite bottom fits the effective outer entry limit
before the local cap, or inherit a still-valid ancestor witness. Auto inherits;
page/column identity validates it and existing LIFO/checkpoint/subframe context
restores it. Expose a private query for text owners. Do not change StackBoundary,
allows_fragmentation, PlaceRegion, dimensions or body/publication formulae.

## Declared set properties

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/set-contract-package-2026-11-24.pt-BR.md`.
Before layout, project the block through the declared-property owner with the current
chain. A chain without block declarations is the unchanged path. Internal readers of
sticky, fractional height, measure and text alignment use the same projection.
Limit: a block reached only through a style wrapper in those preflights is projected
when laid out, not in the preflight.

## Approved shapes package

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/shapes-package-2026-11-24.pt-BR.md`.
A block with an outline delegates its whole layout to the shape owner.

## List containers (2026-11-24)

The body may follow a plan edge other than `BlockBody`, given by the caller that
borrows this geometry.

Approved on 2026-11-24: `00_nucleo/diagnostics/lists-package-2026-11-24.pt-BR.md`.

## Layout family package

A gap fixed by weak spacing is taken as is, without collapsing with the block's own spacing. A placement break still pending when the block's body ends is dropped: nothing in the block follows it.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Upstream suite panics

When the body ends in another region, the backing covers the part in the final region from the top of its content and is inserted at that region's start; a fixed height does not move the cursor back to the earlier region.

Requested on 2026-11-26 (“Corrigir os panics”): `00_nucleo/diagnostics/upstream-suite-panics-2026-11-26.pt-BR.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/layout/block.rs:740` emitted the backing fill as a solid color. With `fill: Option<Paint>` the fill must go through the paint boundary like shapes (`01_core/src/compiler/layout/tiling.rs:57`).

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** The fill is prepared with `tiling::resolve_paint` before the shape is inserted.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla lays out a block of negative height as a frame of that height, so the content after it is pushed upwards (`lab/typst-original/crates/typst-library/src/layout/container.rs:284`; `layout/container.typ:issue-5262-block-negative-height-in-flow`, one page). Crystalline `resolve_height_pt` (`01_core/src/compiler/layout/block.rs:81-89` at the base) returned `None` for a negative height, so the block fell back to its content height and `c` moved to a second page.

**Decided behavior.** A finite negative height resolves to itself; the cursor advances by it. The section now produces the same single page and image as vanilla. RED-first test: `negative_height_resolves_to_a_negative_extent`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.


## Shape field and block stroke parity (2026-12-08)

Measurement: at HEAD `4d4a2d50d` (clean tree) the base release binary and the vanilla oracle `lab/typst-original/target/release/typst` (pin in `lab/parity/vanilla.json`) ran every section of visualize/*.typ, layout/container.typ, styling/*.typ, layout/flow/*.typ and layout/table.typ with the shared test preamble. Only `visualize/stroke.typ` `stroke-fields-complex` (`shape does not have field "stroke"`) and `styling/show.typ` `show-selector-where` (`unexpected key "left"`) differed among the sections this package concerns. Base `layout/block.rs:699-747` drew one uniform stroke; vanilla `layout/container.rs:307` takes `Sides<Option<Option<Stroke>>>`. Vanilla and the new binary place the left stroke of `show-selector-where` at the same rows and columns (sub-pixel antialiasing only).

What must hold: a block whose four sides carry the same stroke keeps the existing uniform path (overhang included). Otherwise the sides are drawn with the shape side emission used by boxes, at the block's painted bounds and inserted before the body. No phase change.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of shape fields and block strokes without a pipeline phase change.

## Introspection locate/query/tags parity (2026-12-08)

Provenance: base binary from clean HEAD `a2449c152` (SHA-256 prefix `d701621ae4ddfc3d`), candidate from the uncommitted working tree (`01_core/src/compiler/introspect/{parent_index,walk}.rs`, `01_core/src/compiler/layout/{block,cursor,finish,mod,pagebreak,position_marker,realized,references}.rs`), pinned vanilla `lab/typst-original/target/release/typst` (prefix `e36333ee02be2066`), measured 2026-12-08 with the suite preamble (120pt page, 10pt margin, 10pt text). Vanilla positions an element by its start tag, which the flow places with the element's first frame (`lab/typst-original/crates/typst-layout/src/flow/distribute.rs:663-667`). Measured: `A`, `#block[B]<b>` gives (1, 10pt, 28.58pt) in vanilla and (1, 19.45pt, 16.58pt) in the base, because the occurrence is captured before `block.rs:301` admits the frame; with a 40pt page (`locate-migrated-breakable`) vanilla gives (2, 10pt, 10pt) and the base (1, 19.45pt, 16.58pt).

What must hold: when a block frame is admitted and the layouter holds a pending frame-start Location (set by `mod.rs` for an occurrence whose own output is that block), the Location is recorded again at the admitted origin (line start x, frame start y, current page); the latest-write rule makes this the observed position. The pending value is taken, so nested blocks never consume it.

RED→GREEN: `frame_start_tests::a_labelled_block_that_migrates_whole_is_located_at_its_frame`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of introspection without a pipeline phase change.

## Fractional flow spacing parity (2026-12-08)

Measurement: `BlockElem` gained the field `fractions: FlowFractions` (fractional `above`/`below` and the `v(fr)` weakness marker), owned by `00_nucleo/prompts/core/entities/elements/block.md`; vanilla `layout/container.rs` keeps `above`/`below` as `Smart<Spacing>`. Every struct literal of `BlockElem` in this consumer must state the field.

What must hold: literals use `fractions: Default::default()` (no fractional spacing) unless they construct flow spacing; behaviour of this consumer is unchanged.

Provenance: base commit `e91b0cc2b` (clean tree). Every section of layout/*.typ, layout/flow/*.typ, model/*.typ and visualize/*.typ (and, as a wider control, every other suite file) was compiled with the shared test preamble by the pinned vanilla `lab/typst-original/target/release/typst`, the base release binary and the release binary of the uncommitted working tree of this package (`git diff HEAD --stat`: entities/elements/block.rs, stdlib/layout/block.rs, stdlib/layout/spacing.rs, layout/sequence.rs, layout/sequence/fractional_preflight.rs, eval/observation/elements.rs, content/construction/layout.rs and BlockElem test literals); renders were compared with pdftoppm and word positions with pdftotext.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of flow spacing without a pipeline phase change.

## Prepared top of a source grid or table (2026-12-12)

`admit_frame_start` reports whether it left the cursor at the geometric top of the new frame. It does not when the frame opens a legacy sub-frame (a cell) with nothing before it: there the cursor stays on the first baseline. `admit_prepared_top` admits a prepared block with the block `above` (else `spacing`) declared in the style chain as an explicit margin, else the paragraph spacing as an automatic one, and returns that report; `declared_margin` reads that declaration for either edge (`00_nucleo/prompts/core/compiler/layout/grid.md`, section "Block spacing around a source grid"), so a source grid or table leaves the baseline pending only on a geometric top. The rule and its measurement are in `00_nucleo/prompts/core/compiler/layout/grid.md`, section "A source grid is a block".

## Page rules and page breaks inside containers (2026-12-14)

**What must hold.** A block is a container: a page break inside it is refused with `PagebreakInContainer` and breaks nothing. The tests that used a page break inside a block as a page event now assert that refusal: the float reservation is kept because no page opens, and the text before the break stays on the first page. The column-break variant still covers the block's transition across regions. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/mod.md` (section “Page rules and page breaks inside containers”).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of page rules and page breaks inside containers; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Spacing without a frame — 2026-12-25

### Measurement

`pad` takes block spacing in pinned `typst` and keeps its own geometry here
(see `pad.md`), so it needs this owner's spacing rule without the frame.

### Decided behavior

`open_spaced` admits the block start with `above`, `spacing` or the paragraph
spacing, and reports whether the flow admits it. `close_spaced` ends the flow at
the given content end and leaves `below` to collapse with the follower. Frames
are unchanged.

Prepared on 2026-12-25 after the request (“Sim, nova rodada”): vanilla-parity
correction of block spacing, without a protected contract or pipeline phase
change; reviewed and approved by
the user on 2026-12-25 (“Sim, aprovo”).

**After.** Base `80d87a7811`, all packages of this round together, binary
`0c8f10a5ea17…` against `f85df26d611e…`, 3829 upstream sections: the change serves `pad` only; `pad-basic` and
`pad-expanding-contents` now match. No section
changes to a worse class.

## Grids read the unbreakable state of the block region (2026-12-29)

The unbreakable flag of the inline block region is visible inside the layout module, so that a grid inside an unbreakable block can start on a new page (see `grid/tracks.md`). No behavior of the block changes.

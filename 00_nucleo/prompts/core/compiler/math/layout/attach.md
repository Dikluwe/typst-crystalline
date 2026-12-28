# L0 — math/layout/attach
Hash do Código: aea7f2df


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/math/layout/attach.rs`

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/math-attach-slot-presence.toml sha256:cf64af6ef56faaa1ba19fa32ec6c134dc3f4f16a4a74fde21eca40259cf3b6ba


## Consumer evidence

`01_core/src/compiler/math/layout/attach.rs:21` locates `struct PrimesRecipe`.
This audit locates the existing consumer; it does not establish language parity.
Historical evidence and unresolved discrepancies are archived in
`lab/results/construction/diagnostics/sanitization-remaining-compiler-history.md`.

## Slots, limits and scripts

Consume the six closed MathAttachSlot states under the pinned slot-presence
nucleus. Only Present(Content) creates a script box and contributes
SpaceAfterScript, including Present(Empty). Omitted and ExplicitNone are
geometrically omitted but remain distinct in the public carrier. Never infer
presence from width, ink, character, text, span or font.

Natural large non-integral operators and limit functions stack attachments
in display; integrals default to side scripts. MathOp's limits flag applies
in display. Explicit MathLimitsOverride uses
`limits && (inline || block)`: limits with inline true stacks even inline,
inline false stacks only display, and scripts never stacks. The wrapper's
inline_explicit bit is morphological, not geometric.

Layout the base once. Postfixed sup/sub share their base-side x origin,
modified by their respective quadrant kerns; their widths are maximized,
not added. Include all top/bottom/left/right slots and pre-script extent in
the final width without counting left extension twice. Preserve existing
script spacing and italics-correction conventions.

Consume signed MathGlyphKern for all four quadrants with the active style;
negative kern is valid. Compute script shifts from font constants, script
ink limits and base-drop limits for non-text-like fragments. Superscript
uses the cramped shift when appropriate; subscript style is cramped.
When both scripts are present, enforce sub_superscript_gap_min and the
superscript-bottom-with-subscript constraint, redistributing shifts as
required rather than fixing them from a fixture.

Limits use:
`top_shift=base.ascent+max(upper_limit_baseline_rise_min,
upper_limit_gap_min+top.descent)`;
`bottom_shift=base.descent+max(lower_limit_baseline_drop_min,
lower_limit_gap_min+bottom.ascent)`.
Emit top at negative shift, bottom at positive shift and derive full extents.

Text-like is a property of the resulting fragment, not merely a Content tag.
Large extensible operators are not text-like even inline. Composite
attach/fraction frames are not text-like; sequences and delimiters aggregate
material children, ignoring immaterial collapsed weak space. Textual MathOp
does not inherit the last shaped glyph's italics correction. For a Large
assembly carried by TextReplacement, consult its visual child glyphs for the
same existing italics-correction path; the occurrence text is not a substitute
for visual glyph metrics. Direct TextItem
has semantic correction zero; mathematical glyph leaves retain metric
correction. Postfixed subscript kern includes minus the base italics
correction; superscript does not receive that compensating term.

## Grouped primes

This owner also lays out MathPrimes, without lowering its public identity.
Counts 1–4 use U+2032/U+2033/U+2034/U+2057. Other counts, including zero,
compose U+2032 with successive offsets `i*prime_width/2` and logical width
`prime_width*(count+1)/2`. Zero is not omission or a fabricated empty slot.
Metric-derived geometry and inherited Normal class remain separate from
attachment merging in evaluation.

Acceptance covers all slots, omitted/none/empty-present differences, limits
and scripts overrides, cramped shifts, signed kerns, common postscript origin,
width/extents and grouped-prime morphology. No dynamic dispatch or code in
the entity owner is authorized.


## Unused internal value boundary

Before decision, attach.rs:688 is the compiler-flagged unused/visibility item.
Before-edit usage/active-dispatch research is preserved in
`lab/results/construction/diagnostics/caminhos-residuais-ci-2026-10-13/before.json.gz`,
with sources/L0, HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree,
UTC/status/diffstat. This is not new bilateral parity evidence. Remove only
uncalled sub_top and its contradictory comment; preserve simultaneous gap
sup_b.descent+sub_b.ascent, shift_up/shift_down adjustments and every slot.
ADR-0127 internal continuous flow introduces no public signature/default/phase;
preserve language/test expectations and validate all targets/core/build/Clippy/
lineage without warning suppression as a substitute.

## Nominal visual-item projection

### Evidence before decision

F039 is compiler/math/layout/attach.rs:485 (layout_attach). AST spans/patterns/guards/
bodies/complements were checked before code.
`lab/results/construction/diagnostics/tekt-frame-items-2026-10-16/before.json.gz`
retains HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree,
UTC/sources/L0/config/hashes/status/git diff HEAD --stat. classification.json
records 70 cases/complements in 26 owners using the pinned CI parser. Pertinent
L0/source were read together, without new architecture or inferred upstream
intent. Rust exhaustiveness is mechanics; preserve product semantics/morphology/
geometry/effects/diagnostics.

### Exclusive prescription

For F039 layout_attach, replace only `_` with nominal TextSeparator/Semantic/Line/
Image/Shape/Group/Link alternatives using the in-scope FrameItem
prefix. Preserve the complete fallback body, prior arms, guards, transformations,
calls, returns and order.

Preserve callbacks/effects/metadata/clipping/fonts/positions/ink/width under their
current owners. Do not expand traversals, turn wrappers into leaves or substitute
text/ActualText for geometry. Test helpers retain fixtures/expected results/
tolerances/counts/Unknown failures; missing observation is not acceptance.
Nominal groups share the previous body; keep V19 notes without equating arm
coverage with every alternative.

### Acceptance and limits

ADR-0127 internal flow adds no enum/field/public trait method/signature/default/
dependency/compatibility/phase. Do not materialize unrelated pending proposals.
L0 first and restricted bilateral resealing. No suppressions, threshold changes
or match-to-if-let rewrites to hide V16.

Before code run the new FrameVisitor control and workspace suite on unchanged
expectations and confirm 70-family-warning RED by AST inspection. Afterwards
require zero selected-family V16 and no new warning; external V16 stays open.
For productive-core matches reached by cargo check -p typst-core, a disposable
copy with sentinel FrameItem measures absent E0004 before/present after. Claim
coverage only for compiled sites, not inaccessible cfg(test)/L3. Replay checks
all patterns/guards/bodies, unchanged enum/signatures and real builds/tests;
no stubbed bodies.

Validate full workspace/build, workspace/all-targets Clippy -D warnings
-D unfulfilled_lint_expectations, fmt, Rustdoc -D warnings with four HTML indexes,
strict/reverse V1/V5/V15/V26 lineage, SARIF and diff --check. Freeze sources/L0/
configuration during heavy sequential commands under MemoryMax 12 GiB,
MemorySwapMax0/CARGO_BUILD_JOBS1. Structural sanitation proves neither global
parity nor RAM/AI-reading benefit.

## Source-transparent attachment projections

### Evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree;
`lab/results/construction/diagnostics/tekt-v16-math-layout-2026-10-17/before.json.gz`
retains UTC, sources/L0/hashes/configuration, status and exact git diff HEAD --stat;
initial-ten-owners.json.gz preserves the first snapshot. contexts.json,
all-contexts.json and wildcard-inventory.json retain AST/spans from the pinned
CI parser. The previous suite passed on the same input code, reconfirmed by hash.

source-probe-before.json measures inline limits at width 7.2pt versus 12.912pt
with Source. source-family-before.json preserves the first 12 pairs (11
differences). source-family-supplement.json and analysis preserve 23 attributable
pairs (19 differences, 4 equal controls): limits, kerns, Op.text, accents/dotless,
supports, matrix alignment, spacing, sequences, stretch and class.
source-lines-before.json measures the same equation at two lines versus one and
last baseline 16.2 versus 0 under Source despite equal extents. Geometry,
extractable identity and equation metadata are observables; bytes/pointers/Rust
equality are not. The content-source-origin nucleus already requires transparency;
inspection finds helpers classifying wrappers instead of their bodies. Infer no
historical intent or global parity. The supplemental analyzer's 24-versus-23
count error was corrected from valid original stdout without rerunning or
counting the analyzer error as functional RED.

### Exclusive prescription

At layout_attach entry borrow base.source_body() locally and lay out the base
once. In unwrapped_base normalize b before each match, preserving wrapper
precedence and limits/inline/block conditions. Normalize both MathOp.text match
scrutinees and content_is_text_like recursion. Rewrite only extract_char's
projection as `let c = c?; match c.source_body()` with its two existing cases and
nominal None complement. Do not admit Text as newly eligible script, infer
presence from width/ink or erase Source from stored carriers. Add no field/limit
algorithm or formula/kern/shift changes.

Replace only the selected fallback with the current nominal complement of
unconditional arms, preserving bodies/guards/order. Guarded variants remain in
the complement when the guard fails. The attach owner's Option projection is
the sole structural exception: None returns through ?, Some enters a nominal
normalized-Content match without a deep pattern; that remains its own boundary.

| Site | Function | Scrutinee | Exclude unconditionally | Guarded variants kept in complement |
| --- | --- | --- | --- | --- |
| L04 attach.rs:181 | layout_attach | Content | MathLimitsOverride, MathClassOverride, MathStyled, Styled | none |
| L05 attach.rs:189 | layout_attach | Content | MathLimitsOverride | none |
| L06 attach.rs:199 | layout_attach | Content | MathIdent, MathText, MathOp | none |
| L07 attach.rs:253 | layout_attach | Content | Text, MathText, MathIdent | none |
| L08 attach.rs:255 | layout_attach | Content | MathIdent, MathText, MathOp | none |
| L09 attach.rs:262 | layout_attach | Content | MathIdent, MathText | none |
| L10 attach.rs:281 | layout_attach | Content | MathOp, MathIdent, MathText | none |
| L11 attach.rs:302 | content_is_text_like | Content | MathIdent, MathText, MathOp, MathDelimited, MathSequence, Sequence, MathClassOverride, MathLimitsOverride, MathStyled, Styled | HSpace |
| L12 attach.rs:312 | layout_attach | FrameItem | Glyph | none |
| L13 attach.rs:321 | layout_attach | Content | none | MathIdent, MathText |
| L14 attach.rs:335 | layout_attach | Content | Text, MathText, MathIdent | none |
| L15 attach.rs:337 | layout_attach | Content | MathIdent, MathText, MathOp | none |

All Content complements retain their previous bodies outside the requested
property, with only prescribed Source transparency. Guarded alternatives remain
for rejected conditions. L09 returns None for Option None via ?, then inspects
normalized Content for Some; use no deep Some(Content-alternative) pattern.
L12 seeks only Glyph, preserving presence/count assertions; None is not layout
success. The complete individual alternatives above are evolution obligations,
not a claim of execution coverage.

### Acceptance and limits

L0 before code. This ADR-0127 internal parity correction adds no public field/
signature/trait, dependency, product flag/default, compatibility break or phase.
V19 groups share their previous body with per-case justification; notes remain
visible and do not prove execution coverage per alternative. No allow/expect,
threshold increase, @ capture or hidden match in if-let/matches!. Only named
transparency/shallow restructuring changes functional code; do not change
formulas/constants or relax expectations. Require functional Source RED and
structural warning/probe RED before repair; afterwards regression GREEN, zero
emitted-site V16 and future sentinel review of all 36 sites (including new
Content-under-Option projection) using copied Content/Value/MathStyleKind/FrameItem
in a disposable real workspace compiling cfg(test). Current scrutinees/functions/
composition change only as specified; revalidate AST/replay, signatures and other
owners.

Gates: full workspace suite, build, fmt, workspace/all-targets Clippy -D warnings
-D unfulfilled_lint_expectations, Rustdoc -D warnings with four indexes,
strict/reverse V1/V5/V15/V26, full differential SARIF and diff-check. Expected V16
170→152; new V19 only from prescribed groups/new observer; no V20 growth.
Other violations remain pending. Freeze sources during gates; MemoryMax 12 GiB,
zero swap, one Cargo job, heavy commands sequentially. No commit/push/release or
CI pin change. Lint closure does not prove RAM gain, AI-reading benefit or
complete parity.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.


## Limits follow the math size (2026-12-18)

Measurement (page size, vanilla versus base): `$display(sum_a^b)$` 17.88×21.69pt versus 19.01×9.54pt; `$ inline(sum_a^b) $` 19.01×17.87pt versus 17.88×31.70pt; `$ (sum_a^b)/2 $` 21.21×29.75pt versus 20.08×43.58pt; `$ x^(sum_a^b) $` 21.73×14.51pt versus 20.03×24.19pt; `$a =_x^y b$` 27.36×11.19pt versus 32.97×9.51pt; `$ a =_x^y b $` 27.36×19.88pt versus 32.97×12.43pt; `$ a arrow.r_x b $` 29.80×16.31pt versus 35.41×12.43pt. Equal in both: `$ sum_a^b $`, `$sum_a^b$`, `$ ∫_a^b $`, `$ ⨁_a^b $`, `$ lim_(x) $`, `$ op("f", limits: #true)_x $`, `$limits(x)_a^b$`, `$limits(x, inline: #false)_a^b$`.

Source (pinned vanilla): a glyph's default limits are `Display` for a Large class that is not an integral, `Always` for a Relation class and `Never` otherwise (`lab/typst-original/crates/typst-library/src/math/attach.rs:165–177`); `Display` is active only while the current math size is Display (`lab/typst-original/crates/typst-library/src/math/attach.rs:189–195`), and `resolve_attach` asks the base's limits at that point (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:535–556`). The math size is Display at the top of a block equation and changes with `display`, `inline`, fractions and scripts; it is not the block flag of the equation.

Classification: language parity (ADR-0107); “in display” in this prompt meant the block equation and now means the current math size Display. No protected contract or pipeline phase changes; the change follows ADR-0127 continuous flow.

What must hold: an attachment base stacks its attachments as limits when (a) it is a single glyph of Relation class, in every size; (b) the current math size is Display and the base is a natural large non-integral operator or a limit function; (c) the current math size is Display and the base is a MathOp with its limits flag; or (d) it is `limits(..)` with inline true, or with inline false while the math size is Display. `scripts(..)` never stacks. The large-operator display construction of `00_nucleo/prompts/core/compiler/math/layout/large_operator.md` follows the same math size.

Limits, with evidence: `$display(limits(x)_a^b)$` stacks in both but is 7.98pt wide in Tekt and 8.29pt in vanilla, as at base; `$ a arrow.r_x b $` is 16.42pt high in Tekt and 16.31pt in vanilla, a stretch difference of the arrow, not of the limits rule.

Provenance: base commit `e11b4153e3` (clean tree); crystalline release product binary SHA-256 `fe397c9e906566601a1c714bda94f50ae83992893dd86e52a5774930ead3d805`, built from the index later committed as `4ab2a52eca`, whose math code is identical to `e11b4153e3` (the rebase onto `e7f8a4407b` brought no math file); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); rendered on 2026-12-18 between 23:00 and 23:30 (UTC−3) at 11pt on pages of automatic size with a 1pt margin, sizes read with `pdfinfo`.

After: uncommitted working tree on base `e11b4153e3` changing only `01_core/src/compiler/math/layout/{attach,large_operator,tests,math_limits_layout_tests}.rs` and their L0s; crystalline release product binary SHA-256 `6a07c1e6cae750eea72bf657c1495884fdacbbf053a66f86e46ea88a87e71ba4`, built from the exported index, against a base binary built from a clean export of `e11b4153e3` in its own build directory (SHA-256 `a4522127c9c7e6669e4f374cfde99af69be5a02907fc904a00aabfc17ddc01a2`); rendered on 2026-12-18 between 23:28 and 23:35 (UTC−3). Every measurement above gives the vanilla page size except the limits named. Full upstream suite: `math-attach-default-placement`, `math-mat-baseline`, `math-primes-limits`, `list-baseline-text-with-math` and `list-baseline-math-fraction` move from `visual` to `match`; `math-stretch-horizontal-attach-constants` loses its page-size difference (151 differing pixels); no section leaves `match` or gains differing pixels.

Approved on 2026-12-18 (“Pacote E”): vanilla-parity correction of when attachments become limits and when a large operator takes its display size, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Accented bases are text-like (2026-12-22)

Measurement (base commit `a12eeca9bfec5cc8802b80651eabbf71313ec0cb`, clean tree; release binary SHA-256 prefix `621137b66eaee7f8`, built from the same code; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-22 13:50 UTC−3), page height of the inline equation alone: `$hat(hat(A))^x$` is 8.24 pt in vanilla and 8.88 pt at base; `$A^x$` and `$hat(A)^x$` are 7.51 pt in both, and in the upstream section `math-accent-superscript` the superscript of `hat(A)` and `hat(hat(A))` sits higher at base than in vanilla.

Source: vanilla marks an accent's frame as text-like when its base is text-like (`lab/typst-original/crates/typst-layout/src/math/accent.rs:74,85-90`), and a text-like base adds no ascent- or descent-driven shift to its scripts. At base `content_is_text_like` returns false for every `MathAccent`.

Classification: language (placement of scripts), vanilla-parity correction; no protected contract, default or pipeline phase changes (ADR-0107, ADR-0127 continuous flow).

What must hold: an accent is text-like for its attachments exactly when its base is.

Approved on 2026-12-22 (“Continue”): vanilla-parity correction of math name resolution and accented script bases, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Nested attachments merge inward (2026-12-22)

Measurement (base commit `48edc44357fb56b8a99ca2f1604d3ba6f5eeb643`; release binary SHA-256 prefix `58f222a1f2b3bdca`; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-22 16:20 UTC−3): both executables give the same content tree for `$attach(a^b, b: c)$`, `attach(base: attach(base: [a], t: [b]), b: [c])`, and for `a1_2` with `#let a1 = $alpha^1$`, `attach(base: equation(body: attach(base: [α], t: [1])), b: [2])`. In the upstream section `math-attach-nested-base`, vanilla draws `a_c^b`, `α_2^1` and a sum with all six scripts around one glyph; the base stacks the outer script beside or below the inner attachment and leaves `a1_2` and `a2_2` scattered.

Source: before laying out an attachment, vanilla unwraps an equation base to its body and, when the base is itself an attachment, resolves both levels together (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:425-525`). For each of the six positions an outer script fills the nearest inner level where that position is empty, keeping the order of the scripts across levels; a level left without scripts is dropped.

Classification: language (layout of nested attachments), vanilla-parity correction; no protected contract, default or pipeline phase changes (ADR-0107, ADR-0127 continuous flow).

What must hold: `attach` unwraps equation bases and merges nested attachments inward position by position, as above, before applying its limits and placement rules to each level that keeps scripts. `attach(attach(a, t: b), b: c)` lays out as `attach(a, t: b, b: c)`, and an inline equation `$alpha^1$` used as a base lays out as its body.

Limits: vanilla moves a merged prime in the top-right position back outward when the inner level has a top script and no limits (`resolve.rs:537-545`); this section does not add that rule.

After (uncommitted working tree on `48edc44357`, files `00_nucleo/prompts/core/compiler/math/layout/{attach,mod,tests}.md` and `01_core/src/compiler/math/layout/{attach,mod,tests}.rs`; release binary SHA-256 prefix `1c129e38f6bc6627`, against the base binary `72a90af53e66c23c` built from `48edc44357` with fresh file times; full upstream suite, 2026-12-22 16:37 and 17:01 UTC−3), for this section and the section of the same date in `mod.md`: `math-class-nested`, `math-lr-unparen`, `math-mat-align-complex` and `math-op-symbol-baseline` now match vanilla; `math-attach-nested-deep-base` goes from 25 to 4 px; `math-call-pass-to-box`, `issue-math-realize-scripting`, `math-size-math-content-2` and `math-stretch-vertical-scripts` lose their page-size differences. In `content-fields-complex` and `math-mat-align-explicit-mixed` the base drew nested equations as empty space and now draws their content, which still differs from vanilla (upright identifiers, the missing result, cell alignment), so their pixel counts rise. No test changes class for the worse.

Approved on 2026-12-22 (“Continue”): vanilla-parity correction of nested math attachments, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Scripts follow primes, stretched bases and equation bases (2026-12-23)

Measurement (base commit `e95ebe6a9fd1f8c2fdfc1b97baf731df5bb875c7`, clean tree; release binary SHA-256 prefix `fe82b181774d70d3`; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-23): in the upstream sections `math-primes-with-superscript` and `math-attach-double-chain` the base stacks the `2` of `f'^2` over the prime; in `math-stretch-basic`, `math-stretch-vertical-attach` and `math-stretch-horizontal-attach-constants` it places the label of a stretched arrow as a script or leaves the arrow unstretched under it; in `math-primes-after-code-expr` and `math-attach-nested-deep-base` a letter taken from an equation used as a base is drawn upright.

Source: vanilla joins top-right primes and the top script, primes first, when the base has no limits (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:535-556`); a stretched element keeps the limit placement of its glyph, and its glyph is sized relative to the wider of the top and bottom attachments (`lab/typst-original/crates/typst-layout/src/math/scripts.rs:40-50`); an equation used as a base is resolved as its body (`resolve.rs:425-525`).

Classification: language (placement and size of math attachments), vanilla-parity correction; no protected contract, default or pipeline phase changes (ADR-0107, ADR-0127 continuous flow).

What must hold:

- when the base takes no limits and both a top and a top-right script are present and the latter is primes, the two are laid out as one top-right sequence, primes first;
- a stretched base takes the limit placement of the body it stretches, through nested stretches and limit or class wrappers;
- with limits and a non-empty attachment width, a horizontally stretched base takes that width as the reference of its size;
- an equation used as a base is its body with the math letter defaults applied to the whole body, including its own scripts, at every nesting level.

The last rule supersedes the upright expectation the merge test had for letters inside an equation base: the same letters drawn by the equation alone are italic.

Limits: a merged prime is not moved back outward (see the previous section). Without any top or bottom attachment a stretched base keeps its natural width as the reference. `stretch` applied to a variable that holds an equation is not covered.

After (uncommitted working tree on `e95ebe6a9f`, files `00_nucleo/prompts/core/compiler/math/layout/{attach,stretch}.md` and `01_core/src/compiler/math/layout/{attach,stretch}.rs`; release binary SHA-256 prefix `1ce679e7353bb184`; full upstream suite, 2026-12-23): the seven sections named above now match vanilla and no section changes class for the worse.

Approved on 2026-12-23 (“Sim, pacote dos anexos”): vanilla-parity correction of math attachments, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Equation unwrapping shared with matrix cells (2026-12-24)

`unwrap_equation_base` is visible to the sibling layout modules: a matrix cell written as an equation is split at the alignment points of its body. See `matrix.md`, section of 2026-12-24.

## Stretch package (2026-12-24)

A relation with a variation selector takes its scripts as limits. See `stretch.md`, section of 2026-12-24.

Prepared on 2026-12-24; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## Primes beside limits and above scripts (2026-12-24)

Measurement (base commit `5abf355b4a`, clean tree; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-24), the prime sections of the suite side by side: a prime after `<` or `∑` is set above the base; in `attach(attach(e, b: 1, t: 2), tr: ')` the prime comes before the superscript; a prime over a superscript sits as low as on a bare letter.

Source: `lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:533-552`: limits leave `tr` and `br` where they are; a primed `tr` merged inward beside a `t` goes back to the outer attachment.

Classification: language (where the prime reads).

What must hold: primes stay right scripts beside a base that takes limits; a prime merged into a level that only has a top script returns outward; a prime over an attachment is raised by the height of that attachment.

Limits: a `tr` or `br` that is not a prime is still pulled into the limit, where vanilla keeps it.

Prepared on 2026-12-24; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

## Limits of a lone glyph inside `lr` (2026-12-26)

**Measurement.** Measured 2026-12-26 on `7e0e7f99a7` (clean tree) against the
pinned vanilla (`e36333ee02be2066…`), 10pt text. In `lr(arrow.t)^A` the script
goes to the side of the arrow; vanilla puts it above, as for the bare arrow.

**Vanilla source.** `typst-library/src/math/ir/resolve.rs:896-927`: `lr` around
a single item leaves that glyph as the item itself, with its class.

**Classification.** Language: where the script stands (ADR-0107). Parity
correction, continuous flow (ADR-0127).

**What must hold.** `lr` around a lone glyph, stretched or not, takes the limit
placement of the glyph.

Prepared on 2026-12-26; reviewed and approved by the user on 2026-12-26 (“Sim, aprovo”).

## Corner scripts of a limits base (2026-12-26)

**Measurement.** Measured 2026-12-26 on `7e0e7f99a7` plus the two sections of
this date above, against the pinned vanilla (`e36333ee02be2066…`), 10pt text.
In display, `attach(product, tr: x)` draws `x` above the operator and
`attach(product, b: 1, tr: x)` does the same; vanilla keeps `x` at the top
right. The suite sections `math-attach-limit-long` and `math-attach-mixed`
differ in size for this reason.

**Vanilla source.** `typst-library/src/math/ir/resolve.rs:533-556`: the limit
placement moves no script between slots; without limits, `t` goes to `tr` and
`b` to `br` when that corner is free.

**Classification.** Language: where the script stands (ADR-0107). Parity
correction, continuous flow (ADR-0127).

**What must hold.** A `tr` or `br` script of a base that takes limits stays at
its corner. This replaces the limit recorded on 2026-12-24 about corner scripts
pulled into the limit.

The test constructor `math_attach_scripts` stores a script in `t` and `b`, as
the evaluator does, so that tests of limit placement keep their assertions.

Prepared on 2026-12-26; reviewed and approved by the user on 2026-12-26 (“Sim, aprovo”).

## Symbol rules over primes (2026-12-26)

**What must hold.** One to four primes use the result of a rule over `′`, `″`,
`‴` or `⁗`, in the colour and size of the rule; without a rule they are drawn as
before. See `realize/recipes.md`.

Prepared on 2026-12-26; reviewed and approved by the user on 2026-12-28 (“Sim, aprovo”).

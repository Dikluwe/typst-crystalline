# L0 — math/layout/spacing
Hash do Código: c17605ec


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/math/layout/spacing.rs`

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9


## Consumer evidence

`01_core/src/compiler/math/layout/spacing.rs:29` locates `fn base_math_class(content: &Content) -> MathClass`.
This audit locates the existing consumer; it does not establish language parity.
Historical evidence and unresolved discrepancies are archived in
`lab/results/construction/diagnostics/sanitization-remaining-compiler-history.md`.

## Mathematical classes and automatic gaps

Own node_math_class, promote_vary, spacing_between and compute_gaps.
Classify named MathIdent from its resolved Unicode symbol, not the first letter
of the name; unresolved identifiers and MathText retain their existing
first-scalar classification. TextItem is Alphabetic; MathOp is Large regardless
of its limits flag. MathStyled and MathLimitsOverride preserve the body's math
class; MathAttach inherits the base's math class. Mathematical underline,
overline and public spreaders preserve their body's boundary classes.
MathClassOverride explicitly supplies its class. MathMid is Relation;
MathPrimes is Normal. Optional matrix/vector delimiters expose Opening/Closing
only on present sides, otherwise Normal. Preserve existing fenced/fence
boundary handling and sequence edge classes.

Space and SpaceFromNewline remain neutral Normal; newline origin does not
trigger textual fallback, CJK normalization or show/regex processing.
First-scalar classification and composite accent/cancel/underover inheritance
limitations are audit items, not a language-wide definition.

Promote Vary to Binary after Normal, Alphabetic, Closing or Fence; otherwise
it stays unary-like without fabricating a Binary gap. Apply ordered spacing
rules (size in em):
1. Before Punctuation: zero; after Punctuation: 1/6.
2. After Opening or before Closing: zero.
3. Relation–Relation: zero; other Relation boundaries: 5/18.
4. Binary boundaries: 2/9.
5. Large boundaries: 1/6 except the established Opening/Fence exclusions.
6. No explicit rule: zero, subject to spaced-item fallback.

Unary has no dedicated override that would defeat a later Binary rule.
Keep an explicit zero rule distinct from absence of a rule. Only absence
allows fallback to the active font's measured text-space advance for spaced
TextItem/atomic textual markup or Fence. Do not hardcode a point width or
trigger fallback from SpaceFromNewline.
Compute n-1 gaps sequentially with Vary promotion; in script size, class
spacing is suppressed, not merely reduced. The caller supplies script state
when math_script or Script/ScriptScript applies. Preserve alignment-boundary
spacing delegation and explicit-zero priority there too.

Acceptance observes class overrides, boundary asymmetry, Large operators,
integrals, symbol names, textual/fence fallback, punctuation and script
suppression using attributable geometry. Generic spaced frames, normal-class
spaced wrappers, per-item mixed sizes and composite inheritance remain
limitations requiring separate evidence; do not encode their defects as defaults.


## Transparent internal-carrier classes

Internal carriers' math class delegates to visual projection, preserving native
spacing rules. Prior evidence:
`lab/results/construction/diagnostics/table-origens-d08b3c2-2026-10-07/baseline.json.gz`,
with HEAD/working tree/UTC/sources/argv/binaries at historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`. Existing ShowRecipe/Located/Realized
branches have the corresponding transparent operation; Source must not leak as
an observable element. Human approval `confirmo`, 2026-10-07, is preserved in the
final `lab/history/construction/records/00_nucleo/materialization/table-origens-d08b3c2-2026-10-07.md`;
the nested contract.md is the pre-approval candidate.

Transparent ShowRecipe.body delegation also accepts Source.body, without
separately executing origin, publishing the carrier or assigning Location.
Preserve classification/preparation/serialization appropriate to this operation,
exclusive ownership and static dispatch. No I/O/new signature/trait/flag or
eval↔layout phase. C2/C/macro tests/collections, builds and lineage remain required.

## Meaningful spacing test and test-wrapper boundary

### Evidence before decision

At HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree,
spacing.rs:807–811,368–390 is the measured control-flow fragment. Clippy inventory/
owner reading distinguishes effectless code, intentional invalid data and empty
checks. `lab/results/construction/diagnostics/controle-fluxo-ci-2026-10-13/before.json.gz`
and companion evidence retain sources/L0/UTC/status/diffstat/commands, without new
parity or upstream-intent inference. spacing.rs:396 is the helper inventory item
in `lab/results/construction/diagnostics/helpers-testes-ci-2026-10-13/before.json.gz`,
with sources/owners/references/UTC/status/diffstat and the same HEAD/uncommitted
state. Call-site/productive research precedes classification; no new parity or
performance evidence.

### Exclusive responsibility and acceptance

The hierarchy test calls spacing_between and verifies Relation=5/18em,
Binary=2/9em, Large=1/6em at different sizes, rather than merely comparing
constants. Remove only duplicate Equation/Styled fallback patterns and the
Opening/Fence–Fence/Closing rule already covered by the preceding general rule;
preserve priority arms and explicit zero.

Compile internal spacing_between only under `#[cfg(test)]`, retaining signature/
body. Production uses spacing_between_class through compute_gaps. The zero
catchall wrapper stays in class tests; productive Option semantics remain.
Preserve public APIs/productive paths/test names/bodies/defaults/phase/language
expectations. ADR-0127 internal flow requires appropriate suites, all-target
build/check, core/test inventory, Clippy and lineage; remove no expectations.

## Nominal source-transparent spacing projections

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

Normalize content.source_body() in is_textual_spaced_item/is_bare_pipe and each
child.source_body() for textual Sequence eligibility. Preserve classes/gap rules/
explicit-zero priority/Vary promotion/factors/font size. Restore only
classification Source cannot alter.

Replace only the selected fallback with the current nominal complement of
unconditional arms, preserving bodies/guards/order. Guarded variants remain in
the complement when the guard fails. The attach owner's Option projection is
the sole structural exception: None returns through ?, Some enters a nominal
normalized-Content match without a deep pattern; that remains its own boundary.

- L28: spacing.rs:532, is_textual_spaced_item, Content. Exclude only Text/Sequence,
  no guards.
- L29: spacing.rs:541, is_bare_pipe, Content. Exclude only
  MathText/MathIdent/MathStyled/Styled, no guards.

Both retain the previous fallback body outside the property, with classification
expanded only by the specified Source transparency.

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

Classify native Symbol from selected Unicode glyphs directly, sharing MathText glyph-class projection, never resolving its text through the symbol namespace as legacy MathIdent does. Preserve existing spacing matrix and classes for all other carriers.


## Source spaces beside spaced items (2026-12-18)

Measurement (inline equations, page width with zero margin, vanilla versus base): `$a|x|b$` 23.10pt versus 30.40pt, and `$a |x| b$` 30.40pt in both; `$a"xy"b$` sets `𝑎xy𝑏` as one tight run in vanilla, while base puts `xy` at 11.47pt as in `$a "xy" b$`; `$lr(a|) b$` 13.75pt versus 21.05pt; `$abs(x) y$` 18.11pt versus 21.76pt; `$norm(x) y$` 20.75pt versus 24.40pt; `$lr(zws|) x$` 13.00pt versus 16.65pt, and `$lr(zws|)x$` 9.35pt versus 16.65pt. In `$ |x + |y| + z/a| $` vanilla puts `+` at 13.79pt, `|𝑦|` as one tight run at 24.80pt and the next `+` at 39.06pt; base glues `+|` and `|+` and puts `𝑦` at 29.06pt. A context value between source spaces, `$ a length a $` with `length` a `context` result, keeps a 9.47pt advance from `𝑎` to the value in vanilla and base.

Source (pinned vanilla): a math space is kept only as a candidate (`lab/typst-original/crates/typst-library/src/math/ir/process.rs:156–160`) and turned into a gap only when no class rule applies and one of the two items is spaced (`lab/typst-original/crates/typst-library/src/math/ir/process.rs:312–313`). An item is spaced when its class is Fence or when it is a spaced component of Normal or Alphabetic class (`lab/typst-original/crates/typst-library/src/math/ir/item.rs:156–166`); text, boxes and other non-math content are spaced components (`lab/typst-original/crates/typst-library/src/math/ir/item.rs:893–902`, `:988–995`, `:1036–1046`), and a text made only of digits with at most one dot is a number item, not text (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:288–304`). A bare `|` is a glyph of class Fence; nothing pairs it with another `|`. An `lr` group of two or more items becomes a fenced item whose first and last items, when they are delimiters, become its Opening and Closing (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:930–937`, `:980–983`); that item has no class of its own, so it is Normal and not spaced, with Opening on its left and Closing on its right only where those delimiters exist (`lab/typst-original/crates/typst-library/src/math/ir/item.rs:106–146`, `:589–603`); an `lr` of a single item leaves that item as it is (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:900–928`). A symbol made only of default-ignorable characters, such as `zws`, gives no item at all (`lab/typst-original/crates/typst-library/src/math/ir/resolve.rs:341–344`).

Classification: language parity (ADR-0107). The spacing of inline and block equations is observable morphology; the vanilla source fixes it, and the base behaviour (a text space next to every spaced item, count-based pairing of bare pipes) was a Tekt approximation, not a decision. No protected contract or pipeline phase changes; the change follows ADR-0127 continuous flow.

What must hold: `compute_gaps` reads a space element in its input as a source space before the next item and gives no gap of its own to it. The text-space fallback applies only where a source space separates two items, no class rule applies, and one of the two is spaced. Spaced means of class Fence, or non-math content: text that is not a number, content blocks and other markup, boxes, context and dynamic results, through show-rule, location and realized wrappers; a markup sequence is spaced when any of its children is. Each bare `|` keeps its own class. An `lr` group counts its items without default-ignorable symbols: with two or more, its left class is Opening when the first item is a delimiter and Normal otherwise, its right class Closing or Normal in the same way, its base class (for attachments) Normal, and it is not spaced; with one, it has that item's classes. Reading `Content::Symbol` default-ignorable characters uses the Unicode data already declared for `icu_properties`; `crystalline.toml` adds `props::DefaultIgnorableCodePoint` to that crate's allowed types.

Limits, with evidence: vanilla counts a source space as an item of an `lr` group, so `$lr(zws |) x$` is 9.35pt there and 13.00pt in Tekt; values printed inside scripts by `context` keep their own difference (`math-text-size`); the remaining offsets of stretched `lr` groups with attachments (`math-lr-scripts`) are not about spacing.

Provenance: base commit `7b6f13ad6c` (clean tree); crystalline release product binary SHA-256 `d63ebea42fb98b754b6349c4aaadcc6c5003f7717fc89bf3d2e6bd65d43fd031`, built from the working tree later committed as `7b6f13ad6c` with identical code (only the L0 text and the lineage hash header differ); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); rendered on 2026-12-18 between 20:45 and 22:30 (UTC−3) at 11pt on pages of automatic size, positions read with `pdftotext -bbox` and widths with `pdfinfo`.

After: uncommitted working tree on base `7b6f13ad6c` changing only `crystalline.toml`, the four owners of this package (`01_core/src/compiler/math/layout/{spacing,sequence_composition,mod,tests}.rs`) and their L0s; crystalline release product binary SHA-256 `fe397c9e906566601a1c714bda94f50ae83992893dd86e52a5774930ead3d805`, built from the exported index and rendered on 2026-12-18 at 22:45 (UTC−3). Every measurement above gives the vanilla width or position except the limits named. Full upstream suite against base `7b6f13ad6c`: `math-lr-fences`, `math-box-without-baseline` and `math-spacing-kept-spaces` move from `visual` to `match`, `mozilla-mathml-test-18` from `near` to `match`, `mozilla-mathml-test-14` from `visual` (page-size difference) to `near`; `math-lr-scripts`, `math-size-math-content-3` and `math-text-styled-num` lose differing pixels; `math-text-size` gains differing pixels (77 to 85) while its positions now equal vanilla's up to the script values named in the limits; no section leaves `match`.

Approved on 2026-12-18 (“Pacote C”): vanilla-parity correction of the spacing beside spaced math items, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Default-ignorable symbols shared with delimited groups (2026-12-22)

The default-ignorable symbol test of this unit is visible to the math layout module, so that `00_nucleo/prompts/core/compiler/math/layout/delimited.md` (“Mid and ignorable items in delimited groups (2026-12-22)”) applies the same rule when finding the delimiters of `lr`. Its behaviour is unchanged.

Approved on 2026-12-22 (“Continue”): vanilla-parity correction of mid and lr sizing, without a pipeline phase change; reviewed and approved by the user on 2026-12-22 (“Sim, aprovo”).

## Effective classes of a row (2026-12-22)

Under `00_nucleo/prompts/core/compiler/math/layout/mod.md` (“Inline fragments (2026-12-22)”): `effective_classes` gives, for the nodes `compute_gaps` spaces, the left and right class of each non-space node after the same variable-operator promotion; a horizontal space has the space class and resets the previous class, as in `compute_gaps`.

Approved on 2026-12-22 (“P completo”): vanilla-parity correction of line breaks inside inline equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Text with line breaks is not a spaced word (2026-12-24)

A string with line breaks is a block of rows and takes no text space from its neighbours, as vanilla's multiline item does. See `grid_composition.md`, section of 2026-12-24.

Approved on 2026-12-24 (“Sim, pacote das quebras”): text with line breaks in math follows vanilla; reviewed and approved by the user on 2026-12-24 (“Sim, aprovo”).

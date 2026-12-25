# L0 — compiler/eval/rules/set/text — Set text and lexical transport
Hash do Código: f4fff5b7

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/paragraph-break-policy.toml sha256:41e38095ab33ab1710ba11f43d6a5ca50def5a703f77a0001a066b72964c4165
- 00_nucleo/prompts/_nuclei/paragraph-costs.toml sha256:d6c54bdd10c4ee5884a9a46bbdabaad3ffdea3aa0e4ad905411f6b43d1b6286b
- 00_nucleo/prompts/_nuclei/paragraph-selection.toml sha256:7cea0505e4f98de6425e650b3617635e6d6baa3646b1cf8572d930c9b282b4dd
- 00_nucleo/prompts/_nuclei/svg-preparation.toml sha256:fe0ab743c1021c51893406cde3ae40925535e1739888ef9b8287f66edfdaf896
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d
- 00_nucleo/prompts/_nuclei/text-size-affine.toml sha256:c8570ec5f4f32c0805587230cafc796f35e5ee7c9f8e634e13d807db2afb6e00



Layer: L1
Exclusive consumer: `01_core/src/compiler/eval/rules/set/text.rs`

## Extraction evidence and contract

set.rs dispatcher after historical P1499 extraction keeps text arm contiguous.
L1 baseline in
`lab/results/construction/diagnostics/atomizacao-eval-rules-2026-09-30-before.json.gz`
and suite after that extraction passed6401 tests/two ignored. Structural evidence,
not benchmark/fresh vanilla comparison.

Preserve property schemas/type validation/defaults/precedence/scope-out warnings
and custom text.* transport transparent to morphology. text.hyphenate accepts
bool/auto; costs/lexical policy follow pinned nuclei. Dispatcher calls statically
without arm reorder. Keep errors/spans/argument evaluation/value identity/style
absence-presence/execution phase. Historical decisions/measurements remain in
`00_nucleo/prompts/core/compiler/eval/rules.md`. L1/crystalline-lint without
regression; language ADR-0107/0108,1:1 ownership/pins ADR-0129/0130.

## Ratified complete text size

### Evidence before decision

`lab/results/construction/diagnostics/text-argumentos-2026-10-17/before.json.gz`,
before-measurement.json.gz, morph-before-measurement.json.gz and audit.json
preserve HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree,
UTC, status/diffstat, sources/L0/binaries/argv and historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`. named-em measures A at 0pt versus
24pt; affine 3pt versus 27pt; nested over 18pt measures 0pt versus 36pt. All six
Size/Color/body permutations are accepted by the pin and rejected by Tekt.
Positional set 18pt is ignored (12 versus 18pt). Pinned text/mod.rs:290,303,
924–930,1136–1142 and args.rs:178–247 establish typed search, named preference,
remaining body and composition. style_chain.rs:513–517 and constructor.rs:123
discard em; collapse at style_chain.rs:394–395,419–422 uses top-wins where size
needs a fold. Size/scope is observable language; Rust representation is an
internal choice. Infer no historical intent. Restoration, Raw, heading, math,
capture/show, duplicates/spans, zero/negative or metric failures can refute it.
The equality probe refuted comparing declared values: the pin returns true for
text(size:2em)[A] == text(size:24pt)[A]. Pinned StyledElem::eq at
content/mod.rs:779–782 compares child. That equality defect requires independent
correction; a complete size type does not close that axis.

### Ratification and limits

The human approved the complete-size package and its two public contracts in
manifest `771f5fd3d36545eb4b4fb7f0c0f2c91061470d1f010fc9a887b001a636d8feba`.
Require implementation and S1–S16 tests under 12 GiB/zero swap; no release/merge/
push. Reseal only after implementation and a valid graph. RG1 remains independent.

### Exclusive property selection and unresolved Paint boundary

Set text no longer ignores positional Size Length/Color: typed selection/named
preference, validate leftovers with once-only evaluation/order/causal occurrences.
Transport text.size as Length without resolving em. StyleChain owns fold, not
this dispatcher. Keep capture/lexicality/other properties.

Explicitly classify all three Arg variants when selecting font property's AST.
Uniform V19 arguments lacking matching named font expression use evaluated
occurrence without reevaluating unrelated positional/spread/named args. Validate
named solid fill; None/other nonpaints use Paint cast error. Gradient/Tiling and
legacy font validators are independent work. Preserve earlier partial Gradient/
Tiling transport as explicit uniform V19 no-effect group here until Paint work;
this scope-out is no invalid cast. None/nonpaints now fail. Solid color or
contradictory message does not close Paint.

Initial complete-size SARIF has two new V17 here (AST lookup/font-array validation).
Split exhaustive variant selection/conditions into arm body, no suppression,
preserving diagnostics/evaluation. Residual Pos/Spread V19 is uniform: no named
font AST expression, use evaluated occurrence.

## Shared selection-nucleus pin evidence

Measurements/shape-RTL refinement in
`lab/results/construction/diagnostics/bibliography-hanging-2026-10-18`
precede new shared selection pin. This owner receives only pin; executable code/
API/phase/other responsibilities remain unchanged in that refinement.

## Closed-domain decision and preservation

### Evidence before decision

At checkpoint `370d78355bd646d1abead5bcacef215288cc8834`,
`01_core/src/compiler/eval/rules/set/text.rs:11–466`
and the caller/producer evidence recorded in
`lab/results/v16-corrections-2026-10-19/batch-c/agents/structural/l0-audit.json`
show the current decision and its refusal path. That receipt records UTC,
working-tree diffstat and exact source/owner SHA-256 before this amendment.
The existing clauses above establish the behavior to preserve; an open Rust
match is structural evidence, not proof of additional language admission.

### Exclusive policy

Str yields a family; Dict yields one only when its name member is Str. Dict with Regex
or absent/non-string name yields no literal lookup. All listed complement Value entries
yield None at this stage; most are disallowed by the earlier ordinary Str/array
validator or font dictionary parser. That reachability must be documented from producers
rather than assumed from the filter itself.

Close both the outer item Value and the inner optional dictionary name Value. None is a
separate Option arm; only Str gives a literal family. Regex names, missing names and
every non-Str name skip literal lookup. The earlier producers accept ordinary Str/Str
arrays and parser-built dictionaries; the defensive complement must not turn into a new
font schema. Test actual set text literal and dictionary literal warnings, regex
dictionary absence of literal warnings, and prior rejection of invalid array/scalar
inputs; preserve lowercase family diagnostics and spans.

The explicit nominal complement is: `None`, `Bool`, `Int`, `Float`, `Array`, `Module`, `Datetime`, `Func`, `Content`, `LocatedContent`, `Auto`, `Length`, `Relative`, `Ratio`, `Angle`, `Color`, `Stroke`, `Fraction`, `Align`, `Location`, `Gradient`, `Regex`, `Tiling`, `Bytes`, `Decimal`, `Duration`, `Version`, `Selector`, `Symbol`, `Args`, `State`, `Counter`, `Label`, `Dir`, `Path`, `Type`, `SpotColorant`.

### Acceptance and refutation

Preservation controls run before and after the repair. A real temporary enum
variant in a disposable complete workspace must fail with E0004 at this exact
decision after repair; failures at other decisions alone are insufficient.
Exercise nested closed domains separately where present. The structural RED is
the original V16/open evolution boundary, not a fabricated runtime defect.
Any changed result, message, span, callback count, argument evaluation or refusal
route refutes preservation. Retain informational V19 groups with their rationale;
add no suppression, hidden catchall, linter/configuration weakening or new policy.

Internal continuous ADR-0127: no public field/trait/signature, product default,
phase or compatibility change. L0 precedes code; reseal only valid owner pairs
after V15/V26. Require focused and full workspace tests, build/all-targets, fmt,
strict Clippy/Rustdoc, path checks, direct/reverse lineage and differential SARIF
without new errors or warnings outside the selected repairs. Heavy checks are
serialized under one job, 12 GiB maximum, 8 GiB high and zero swap. Historical
parity claims and unresolved scope exclusions above remain bounded.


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

Transport Value::Auto at canonical text.dir without resolving it, preserving named occurrence ordering and scope. Existing horizontal Dir validation and all invalid-value behavior stay unchanged. Explicit Auto must mask an inherited explicit direction.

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


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Capture the existing boolean text.fallback property in the existing custom style channel for the approved SVG preparation context, including alias/set/constructor scopes. Invalid values report expected boolean; no public field or signature is added. Ordinary text fallback remains outside this SVG feature and is not silently certified. Preserve all other text casts and behavior.


## Laboratory selective family validation — 2026-11-12

Evidence first: fontdemand-validation/consumer-green-attempt1.log retains the failing whole-PDF catalog counter; trace.log identifies eval_set_text as the first complete-catalog caller. Source text.rs:325,411 eagerly acquires book then checks select_family existence. font_book.rs:378 and font_list.rs:50 both use identical ASCII-insensitive literal matching; select_pattern returns Some for every nonempty matching set independent of requested ranking.

Use the already human-ratified World::select_font with a literal name and default FontVariant to test family existence at the same evaluation point. Preserve extraction, validation order, lowercase warning spelling/span/multiplicity, regex exclusion, and missing-family complete lookup. This is an internal consumer correction, not a phase/default/public-contract change; no integration authorized. Existing whole-PDF acquisition RED precedes this correction. Require existing unknown-family tests, full core tests and whole-PDF GREEN, valid graph and seals.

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
the measured RED cases and the limits. Named and positional fill carry Color and Gradient through text.fill. Gradient with explicit relative self is rejected with the same message and hint as the constructor. Tiling keeps its no-effect route. This supersedes the Gradient half of the partial transport.
Apply the pinned text-gradient-paint nucleus. Verify a gradient case that asserts
paint, a solid control and the absence of tiling on this route.

## Diagnostic catalog migration (ADR-0133)

`#set text` reports `FontWeightOutOfRange`, `ExpectedLanguageCode`, `FontFallbackEmpty`, `TextDirectionHorizontal` and the warnings `UnknownFontFamily`, `TextFallbackSvgOnly` and `TextCostsPartial`. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/eval/rules/set/text.rs:256-344` parsed `font` from the argument syntax: any non-literal expression (`font: ubuntu`, `fonts.at(n)`) failed with `expected string, dictionary, or array`, and arrays accepted only string literals. Vanilla `lab/typst-original/crates/typst-library/src/text/mod.rs:995-1065` casts the value. Probes: suite `text/font.typ:text-font-types`, `foundations/context.typ:context-delayed-warning`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** Only string literals, arrays of string literals and the crystalline legacy dictionaries keep the syntax path; everything else is cast from its value, where a `(name, covers)` dictionary becomes its family name through `font_family_name`.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Vanilla `typst-library/src/text/mod.rs:347-349` declares `text.spacing: Rel<Length> = 100%`; `typst-layout/src/inline/shaping.rs:1274-1288` replaces each space advance by `spacing` relative to it, with the length converted at the glyph's own size (so `em` follows a synthesized script size). Base crystalline accepted `spacing` without effect (`stdlib/text/constructor.rs:306`, warning at `eval/rules/set/text.rs:608`) and measured `measure(super(text(spacing: 100% + 1pt + 1em)[A B])).width` as 7.66pt against vanilla 13.67pt; the candidate measures 13.67pt.

`#set text(spacing:)` uses the shared cast and records `text.spacing`; it no longer emits the unsupported-property warning.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Text option values (2026-12-10)

**Measurement.** Base `621810f18` (clean tree; release binary SHA-256 `923ab9daf55c438f03591854ac6fc8f02dc948eacb12a63b0c6138cf1daf0575`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-10. 144 option lists were compiled as `#set text(..)`, `#show: set text(..)` and `#text(..)[x]`, comparing acceptance, message, hints and position: 58, 58 and 47 agreed. The base warned that an unapplied option is not supported without looking at its value (`text.rs:580-603`), ignored a `lang` that is not a string, a `dir` that is neither direction nor auto and `weight: none`, and reported an unknown name before an invalid value.

**Decided behavior.** After evaluating the arguments once, the rule calls `check_text_options`; only then does it apply options and warn. `weight`, `style` and `lang` use the constructor's casts instead of a copy. An unknown name is reported after the options, as the first leftover argument in source order together with positional ones. Valid but unapplied options keep the `SetPropertyUnsupported` warning.

Approved on 2026-12-10 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of text option values.

## Quotes by language and region (2026-12-23)

**Decided behavior.** `set text(region:)` is applied: a code is stored in upper
case as `text.region`, and `none` clears it. It no longer warns. Only automatic
quotes read it (`lang/quotes`).

Prepared on 2026-12-23 after the request relayed by the coordinating session (“Peça para eles continuarem”): vanilla-parity correction of automatic quotes by language and region, without a pipeline phase change; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Text stroke (2026-12-25)

What must hold: `#set text(stroke:)` is captured instead of warned as unsupported.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

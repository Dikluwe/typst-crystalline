# L0 — compiler/eval/observation/elements
Hash do Código: cdb8087b


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/eval/observation/elements.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/eval/observation-relation.toml sha256:6f6d86b0ee72d314a84d86b12f9524b2959e075b29f99fcf6d2de9f30a4b338a
- 00_nucleo/prompts/_nuclei/figure-placement.toml sha256:86797e01ffab87b98e601e7530074daec3a66252c8dd93eb918af8e775b1b8d0
- 00_nucleo/prompts/_nuclei/image-source-provenance.toml sha256:19a4e9d6333f8000f9f64a3520c15a82f052dca270a845a38c727e630a512b5e
- 00_nucleo/prompts/_nuclei/layout/relative-line.toml sha256:4d97941169e8f16d10287bb1cb938752181434dab2c76b72cf90f355073c59b9
- 00_nucleo/prompts/_nuclei/raw-field-presence.toml sha256:93054c60b918734522155fc8d1140982c656478ffccbc1ce55b14911309e1a5c
- 00_nucleo/prompts/_nuclei/smartquote-semantics.toml sha256:d92a80d952b2cb79d90b96a75a0387cfde2da24f2fd41327de8ab0e647a97f8c
- 00_nucleo/prompts/_nuclei/svg-preparation.toml sha256:fe0ab743c1021c51893406cde3ae40925535e1739888ef9b8287f66edfdaf896
- 00_nucleo/prompts/_nuclei/table/cell-occurrence.toml sha256:bba33b336e651ccd6d41f88b0e16449932d0a986de1ee2cc3c1fdf5c8fb8c6dc
- 00_nucleo/prompts/_nuclei/table/cell-presence.toml sha256:f7d3050154813e1ea46c26e235383ae337781a4b28d10ef3248f6eaec96ce221
- 00_nucleo/prompts/_nuclei/table/cell-realization.toml sha256:2b9e828f5e0d958f4328d98a35320ba2ea321997e541e6ab90520d2e8811e7bf
- 00_nucleo/prompts/_nuclei/table/cell-style-defaults.toml sha256:041abef9e300ff0412d9631dced12480f8e0e6e65fb9cc3733f290e6664f649b
- 00_nucleo/prompts/_nuclei/transform-semantics.toml sha256:6345ad9c825988872fb53b94c574f61e85a7c21074597400c33bd13ae6a3f68d

## Source evidence

The current exclusive consumer defines the following owned boundaries:

- `01_core/src/compiler/eval/observation/elements.rs:11` — `impl ObservationEq for crate::entities::elements::align::AlignElem {`.
- `01_core/src/compiler/eval/observation/elements.rs:19` — `impl ObservationEq for crate::entities::elements::underline::UnderlineElem {`.
- `01_core/src/compiler/eval/observation/elements.rs:29` — `impl ObservationEq for crate::entities::elements::v_space::VSpaceElem {`.
- `01_core/src/compiler/eval/observation/elements.rs:38` — `impl ObservationEq for crate::entities::elements::enum_item::EnumItemElem {`.

## Contract

Own observation of the remaining non-math, non-page element carriers. Compare
variant identity and every causal field, including BlockHeight and ImageElem.alt.
Distinguish absent alt, an empty string and nonempty text. Do not compare
derived frames, execute callbacks/layout or substitute textual names for
identity. Dynamic elements without immutability guarantees remain Unproven.
Nominally exhaustive destructuring must prevent silent field omissions.

BlockHeight compares Relative/Fractional nominal variants and their payloads;
different variants are Different without resolving a reference or allocation.
Image alt remains distinct independently of identical image bytes/geometry.
Boxed observation includes its fractional width carrier.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.


## Ratified semantic SmartQuote observation

### Evidence before decision

smartquote-2026-10-06/{before,fields-before,partial-and-html,proposal-controls}.json.gz
records historical pin `9f2b6e8715237cb086899a42873660fe744622e8`, binary SHA,
HEAD/tree/exact diffstat/UTC/sources/argv/cwd/environment/stdout-stderr. PDF uses
extracted text, HTML DOM/text/diagnostics, not PDF-byte equality. Eval converts
markup quotes to Text, losing double/enabled. Stored quotes keep English glyph
when used with German/French or enabled:false.6'/2" primes become Tekt quotes.
Native show/public name were separately fixed/passing before gate; markup still
not SmartQuote. Empty constructor has empty vanilla fields; double:false known,
omitted double Unset. enabled:false remains SmartQuote. set double:false/filtered
show add positives. Literal HTML works from Text; programmatic SmartQuote rejects.
Literal title renders quotes; script takes string/rejects Content pre-export in
both.

markup_stream.rs:79–128 picks glyph in eval; layout/smartquote.rs alternates flags
without prior text; stdlib/text/smartquote.rs:112–117 erases disabled element;
observation/elements.rs:242–250 compares existing fields. Pinned markup.rs:141–146
creates explicit double; inline/collect.rs:196–211 resolves context/style;
text/smartquote.rs:119–158 separates prime/apostrophe/nesting.

### Ratification, exclusive observation and limits

Human approved2026-10-06: double public bool→Option<bool>, enabled:Option<bool>,
pure helper/context, glyph selection eval→render. Applies only to quotes,
superseding conflicting historical clauses; other ADR/nuclei/proposals intact.
L0/pins/sole owner before materialization RED→GREEN.

Eval retains SmartQuote identity/fields; each target renders glyph. Paged owns its
unit, HTML remains semantic/no paginated quote layout under ADR-0128. One pure
L1 context selector with flow/compilation-local state; no I/O/globals/vtable/
property registry/upstream memoization copy. Tekt stack mechanics distinct from
language/field presence/glyph/style acceptance. Escaping stays HTML owners.
No new mode/flag/unsafe/watch API/math phase.

Exhaustively destructure SmartQuoteElem double/enabled/alternative/quotes.
Observe each nominal Option through ObservationEq, None distinct from Some(true/
false) even if render equal. No callback/render/omitted field.

## Ratified lexical TableCell presence

### Evidence before decision

`lab/results/construction/diagnostics/table-cell-realizacao-2026-10-07/before.json.gz`
and presence-refuters.json retain HEAD
`06848cdcb5450f2c555626bf116bc7acd82bd82b`, working tree/diffstat/UTC/binaries/argv
against historical pin `9f2b6e8715237cb086899a42873660fe744622e8`. Upstream
model/table.rs:734–778 uses Smart/Option; local table_cell.rs:40–51 keeps only
value Option. x:auto/omitted collapse; fill:none/stroke:none lose presence.
Refuters: auto is accepted for x/y/fill/align/inset/breakable and rejected for
colspan/rowspan/stroke; none is accepted only for fill/stroke. These are language
observables, not required upstream representation.

### Exclusive responsibility and acceptance

Exhaustively destructure TableCellElem and compare nominal presence plus body/
current values. Identical pixels with different presence cannot prove Equal.
No callback/render.

Require RED→GREEN for body/presence/methods/JSON,
clone/map/observation and span-anchored negatives, build/suites/lint, D08A/D05/D07
and new refuters with exact provenance. The human approved new public fields/
types on 2026-10-07; receipt
`lab/history/construction/records/00_nucleo/materialization/table-cell-presenca-aprovacao-2026-10-07.json`.
This changes no render phase/default. Position/style/padding/show realization is
the separately ratified insertion package, not implicit scope of lexical presence.


## Ratified Table insertion and incomplete Cell scope

The approval receipt `lab/history/construction/records/00_nucleo/materialization/table-cell-realizacao-d08b3-aprovacao-2026-10-07.json` records user confirmation `comfirmo`, manifest `5fec42835e38e9a28ee2ea2714b30135f069f111c140bb5e918a0902a06cc82b`, and materialization with documented metric residuals. This satisfies the original D08B3-A gate; it does not complete the Cell domain or promote the excluded scope. Retain the receipt’s limitations on raw default typography, D08B3-B isolated Cell/fresh reconstruction, and generic Table equality/rich properties.

### Measurement before the proposal

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree. `lab/results/construction/diagnostics/table-cell-realizacao-d08b3-2026-10-07/{before,additional,order,aliases}.json.gz` records pin `9f2b6e8715237cb086899a42873660fe744622e8`, UTC, diffstat/status, sources/binaries, arguments, and results. Oracle binary SHA-256: `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`; Tekt binary: `7c0957f45fe40290aa809e3358c9a87979aa1e28058511ad0ee978feea6713a2`.

Vanilla `lab/typst-original/crates/typst-library/src/layout/grid/resolve.rs:204–278` resolves fields, `:1500–1530` rejects conflicts in order, `:1665–1703` creates empty cells, and `:1945–1988` derives breakability. Tekt `grid_placement.rs:91–112` prioritizes explicit placement and `:262–270` knows only `GridCell`; `realize/mod.rs:160–200` visits recipes bottom-up; `table.rs:127–152` discards wrappers without attributes. `order` measures zero cell effects when a table is replaced and zero heading effects when a cell hides it; `aliases` measures `LOCAL a`, `OUTER LOCAL a`, and `NEW a`. These are language observables, not requirements to copy mechanics, bytes, or Rust equality. Unknown fields, hidden effects, or wrong order after a change would refute the hypothesis; cache/pagination equivalence is not inferred.

### Exclusive prepared-carrier observation

Exhaustively destructure Table/Cell/new carriers; observe source_span/rows_explicit/
plans/properties/visual/nominal stages without callback/render. Neither text nor
language Hash/PartialEq proves reuse.

### Ratified gate, acceptance, and explicit scope split

The ratified package adds five public fields, two public carriers, and one new public facade, and changes the logical phase before Cell show. The receipt above establishes ratification for this scope. Continue to require RED→GREEN, suites/build/lint/restricted preservation, and D08A/B2, D05/D06/D07/query collections. Acceptance is language, effect, and actual geometry behavior; byte equality or whitespace normalization cannot close render acceptance.

This first package D08B3-A is incomplete in the Cell domain: D08B3-B is to complete isolated Cell defaults (`raw-cell-no-placement`/`outside-fields`) and the separate decision on fresh generation by `show-cell-reconstruct`. Generic Table defaults/fields (`table-root-equality`), rich styles/functions/paint/strokes/insets, rich rows/gutters, multi-page spans, and PDF/UA conformance remain outside certification. Do not change additional legacy D08B2 casts, syntax, flags, or global non-locatable policy in this package.



## Ratified prepared-Cell occurrence termination

### Evidence before decision

`lab/results/construction/diagnostics/table-cell-isolada-d08b3b-2026-10-07/complete.json.gz`
contains 53 probes collected 2026-10-07T14:47:56.340144+00:00 through
14:48:12.375245+00:00. HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted
working tree, diffstat/status/hashes/sources/argv/cwd/environment and full outputs
are recorded. Historical vanilla pin `9f2b6e8715237cb086899a42873660fe744622e8`,
binary SHA-256 `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`;
Tekt `6ca44e46ae2c1b1f8b44207052ea2fd63e3b24b4136c3fc3d25b6d20e9b6a20f`.
Do not count before/refuters/complete as additional independent rounds.

isolated-default exposes vanilla x/y/inset/align/fill/breakable auto, spans 1 and
empty stroke dict; Tekt omits defaults and emits two metadata versus one.
isolated-x fails only in Tekt; raw-fields remains body-only in both and raw-x
fails in both. isolated-table-style proves Table defaults are not standalone
Cell defaults. raw-vs-prepared is false in vanilla, true in Tekt.
nested-effects/body-effects/late-rule refute once-only execution/lexical origin.
Tekt wrongly accepts fresh-isolated/table, fresh-block, fresh-styled and
multi-fresh; vanilla rejects `maximum show rule depth exceeded` at the new
constructor. identity/body/alias and fresh-conditional/hidden remain valid.
multi-identity/multi-return-table show that returning it must permit an earlier
unconsumed recipe. isolated-query remains `cell is not locatable` and location
none in both, without false Location. cell-set is separately excluded.

Upstream model/table.rs:734–778 declares defaults/properties;
typst-realize/src/lib.rs:367–386 prepares/guards arguments, :418–429 visits
products with depth, :491–505 distinguishes per-element guards, :571–586
materializes properties. Local table_cell.rs:111–143 projects only lexical or
positioned plans; realize/table_cells.rs:110–129 reapplies raw Cell unprepared;
:280–304 terminates the whole snapshot; show_rule_termination.rs:65–70 treats
equal form as fixed point; rules/apply.rs:139–166 revokes globally during callback.
Fields/effects/order/termination/causal error are language; upstream guard/storage
structure is mechanics. Infer no upstream intent. Aliases/two rules/new
generations/hidden content can refute the nominal policy.

### Ratification and exclusive responsibility

The human confirmed manifest
`3375b0a09a4d39d02c2f0bafbcaf3016c6afde27acdf632331da7a98de31e1df`;
`lab/history/construction/records/00_nucleo/materialization/table-cell-isolada-d08b3b-aprovacao-2026-10-07.json`
records 2026-10-07T14:53:19.127601+00:00 and materialization completed
2026-10-07T15:21:50.581533+00:00 with documented scope limits. The original public
field/type gate is satisfied by this receipt, not by the earlier Table package.
Historical candidate-only prose remains archived rather than a fresh stop gate.

Exhaustively destructure TableCellElem/TableCellStandaloneResolved/TableCellResolved.
Observe presence/visual/stage/causal guards plus all other fields. ObservationEq
for reuse must retain state language equality ignores. No text/pixel/Hash proof
or callback/render.

### Acceptance and incomplete scope

Install only ratified candidates with language tests and valid RED before code;
reseal only changed owners. Require the collections/additional bilateral reviews,
once-only effects, equality/getters/selection, HTML product and real text/styles/
geometry, with causal messages/spans and no erased differences. Validate debug/
release builds and pertinent core/infra/shell suites; crystalline-lint without
errors and no owner V5/V6/V15/V26. Revalidate D08A/B2/B3-A, Raw defaults/blocks,
Equation/math/matrix/query. Preserve the previous tree through snapshot/restricted
diff, without commit/reset/global resealing.

The scope completes intrinsic standalone-Cell defaults and distinguishes alias
from a new show generation, not all Cell behavior. set table.cell/style defaults
remain the separately measured/specifiable Cell-style package; no deadline or
implementation promise follows from that scope-out. General Table defaults/
equality, rich casts/paint/strokes/insets, rows/gutters/multipage spans, PDF/UA
and general nonlocatable policy remain open. Do not fix/normalize the preexisting
empty-file eval warning merely to claim parity.


## Declarative Cell defaults

### Evidence before decision

`lab/results/construction/diagnostics/table-cell-styles-d08b3c-2026-10-07/before.json.gz`
records 58 probes, UTC `2026-10-07T15:24:58.038947+00:00` through
`2026-10-07T15:25:13.727872+00:00`, HEAD
`06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working tree,
full diffstat/status/sources/argv/cwd/environment. Historical vanilla pin
`9f2b6e8715237cb086899a42873660fe744622e8`, SHA
`7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`;
Tekt `721b7c2ae63b32b77e71913cc8f86788ce1c8bbc1090f54cd59138ac6ead5bf3`.
isolated/table-set, individual fields, late/local/reuse/spread and rejections
refute empty-target warning/missing defaults. padding-span-one/empty-fixed-rows
require padding spans1; auto-table-fallback preserves explicit Auto as delegation
to Table, not Cell set. show-cell-set-self changes standalone, not positioned
Cell's known fill. Stroke/alignment fold. refuters-before.json.gz adds header,
partial inset, arguments/condition and Table snapshot; alias-inside-table is valid
in vanilla but wrongly recurses in Tekt.

Upstream model/table.rs:734–778 declares fields; layout/grid/resolve.rs:203–278
reads styles before resolving/overwriting positions/fill; model/table.rs:785–800
pins packed padding spans1. Tekt rules/set.rs:23–27 uses target text_str, misses
FieldAccess; table_cells.rs:262–310 uses lexical properties only for placement/
inheritance; grid_placement.rs:80 directly reads x/y/spans; standalone Cell has
no private effective properties. These fields/order/effects/style/errors are
language. Private representation is Tekt's decision, not required Packed/Rust
equality. Refuters: any negative control, lost lexical source, mutated raw value,
repeated effect, lost alias guard or geometry/cache regression.

### Exclusive private-property observation

Exhaustively destructure standalone carrier with properties/closed private schema.
Observe every value/presence/edge/causal state without callback/layout. Reuse proof
is not language equality; silently omitting private data is forbidden.

### Acceptance and bounded completeness

Internal mapping/parity correction, ADR-0127 continuous: no public contract/
external compatibility/product flag-default/new phase. Props/helpers are private
inside already externally nonconstructible carrier; lexical data unchanged.
L0 first, restricted reseal and RED→GREEN. Require bilateral errors/caret/effects,
source/binary/HEAD/UTC, real geometry, debug/release build/suites/lint without
errors. Preserve prior tree without commit/reset/global reseal. Certified subset:
integers/autos, Color/None/Auto, uniform Stroke/None, alignment, Length/partial
Length inset/Auto, Bool/Auto and existing typed schemas. Gradient/tiling/functions,
side strokes, percentage inset/rich constructor casts, groups/multipage spans/
PDF-UA, positional set/text and general Table defaults remain incomplete and need
measurements/L0 before expansion. Warning fallback proves no certification;
copy no upstream defect.

### Observed spans versus occupied spans

refuters-before/self-set-does-not-change-placement measures vanilla colspan2
for real Cell x0, colspan1 for padding x1/x2. resolve.rs:218–244 captures
occupancy spans without setting content fields; model/table.rs:785–800 sets
padding1. Thus occupancy and later getter are distinct. Keep positioned
TableCellResolved as physical plan. Private standalone carrier may coexist only
for recipe-observed properties, keeping resolved fields and overriding lexically
omitted spans from show-set. Getters/canonicalization read that projection;
complete-plan placement still uses TableCellResolved. Sourceless padding has
lexical spans1 to prevent show-set changes. Guards/stage remain causal, no
public contract/source mutation. Require span-getter RED then GREEN plus geometry/
regressions. stroke-constructor-fold/align-constructor-fold preserve whole
constructor against Cell set; observed colspan2 after placement with1 is no proof
of new occupancy.

### Stroke declaration and rendering folds

extra-first.json.gz (full source/HEAD/state/UTC/binaries) measures two-stroke-sets:
stroke:red then 2pt gives 2pt+red in vanilla standalone/positioned getter.
stroke-render-inherits-cell-style resolves constructor 2pt with Cell red before
Table 3pt fallback, although standalone stroke-constructor-fold exposes constructor
2pt alone. model/table.rs:765 has #[fold]; resolve.rs:225–237 uses
stroke.resolve(styles), unlike raw getter. Successive declarations fold specified
components when publishing declarative Value::Stroke, storing no carrier/callback
in Styles. Standalone constructor getter stays whole; positioned resolution folds
constructor with captured Cell base then Table. Add only private
stroke_inherited: Option<Stroke> in TableCellProperties for that causal base,
without baking into lexical getter. ObservationEq includes base; canonicalization
ignores render-derived base. Already resolved Table has base None. Clone/aliases
keep prior base; explicit None wins. RED→GREEN before code; private continuous
correction, no public/phase/default change. Whole-constructor precedence applies
to standalone getter, not positioned stroke fold.

## Ratified Raw lexical presence

content-serialization-2026-10-14/{before,raw-controls}/results.json.gz records
HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, working tree/UTC/sources/
binaries at historical pin9f2b6e871. raw.rs:21–25 loses omission;
native_raw markup.rs:78–136 collapses absent/false/none. Pin fields/equality/
encoders distinguish them: language semantics/morphology, not Rust mechanics.

ObservationEq includes set_fields with exhaustive destructuring, distinguishing
presence even with equal value. Approved manifest
`b799576490d06bb6fde27c32c78572b63e1279b599d4684629fe4484bc4e0a45`,
`lab/history/construction/records/00_nucleo/materialization/raw-presenca-2026-10-14/approval-receipt.json`.
Completes only Raw's earlier incomplete presence, superseding no-mask clauses.
Keep other contracts/no new phase/default/render; require RED→GREEN/suite/build/
lineage.

## Approved typed-transform observation

transformacoes-2026-10-14/results.json.gz/supplemental controls record identity/
presence lost in matrix/body. Premigration source/owner in
`lab/history/construction/records/00_nucleo/materialization/transformacoes-tipadas-2026-10-14/base-files.json.gz`,
hashes/lines consumers.json. Approved manifest
`960f20a8593874da3f3588281dbefa535e4e0ade8109ae117acbd4f5a038281d`
authorizes new representation/layout resolution. Language semantics/morphology
versus Rust/reconstruction mechanics.

Conservative Transform comparison distinguishes variant/presence/every typed
value before body observation. Matrix compares all coefficients. Do not equate
operations via final matrix. RED→GREEN/dependent revalidation; build closes no
X1–X5.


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

Exhaustively destructure ShapeElem including origin and retain comparison of
every existing field. Implement conservative ShapeOrigin observation nominally:
Geometry/Geometry and Circle/Circle are Same, cross variants are Different.
Both sides must be exhaustive so a new variant requires an explicit decision.
No geometry, callbacks, textual name or language Hash/PartialEq shortcut proves
reuse. Require same/cross-origin controls with equal other fields and unchanged
existing field-sensitive behavior.


## Approved Figure/Grid occurrence amendment (2026-10-19)

### Evidence before specification

Baseline `731f0ffdf4c7c152f590551e72ff63f7bd85ef85` preserves the measured proposal in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, its `agents/contracts/design.md`, semantic partition, independent audit and counter receipts. The fixed oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree `cac836c07e4dec2a89219370428292393a3216b5`. Constructor string kind loses function identity; constructor inference precedes occurrence styles; separated Grid fields lose source order. Typed identity, lexical presence, field traversal and counter results are language semantics/morphology. The chosen Rust carriers are implementation mechanics. The owner explicitly approved the linked public fields, contracts, phases and compatibility changes on 2026-10-19 under ADR-0127; this amendment materializes that bounded decision.

### Exclusive contract

Figure observation conservatively compares all six causal fields, nominal FigureKind Element/Name and all FigureSupplement states. Kind identity uses exact typed function identity, not global Func name equality; Func supplement comparison retains conservative existing function observation and causal spans. Use exhaustive nested enum decisions so future FigureKind/FigureSupplement additions fail compilation. Grid compares source_order, exhaustively considering Cell/Header/Footer/HLine/VLine. Preserve every existing observer field and policy.

### Acceptance and limits

Preserve all unrelated prior obligations and nucleus pins. This amendment supersedes only conflicting Figure/Grid clauses stated above. Require independent semantic RED→GREEN, exhaustive decision extension builds, existing workspace/build/tests/all-targets/Clippy/Rustdoc/fmt, canonical paths, strict forward/reverse lineage and valid V15/V26 before scoped resealing. No suppression, severity downgrade, weakened assertion or global hash repair. The bounded package does not certify full Figure/Grid parity: standalone HTML rendering, complete caption synthesis, supplement-dependent selector preview, external Dynamic enumeration, Grid footer phase and complex Table supplemental target order remain visible debt.

## Figure kind capability reflexivity

The integrated own-hidden/query controls fail contextual reflexivity. The actual
stdlib raw Func carries a namespace containing the dynamic raw.line constructor
(`stdlib/registry/structural.rs:93–108`). FigureKind observation currently adds
generic Func observation, which recursively yields Unproven for that Element
value even when the complete immutable Func Arc is the same retained clone.
`context_reads.rs:384` correctly rejects this unproven full query result; the
query-length membership guarantee must remain strict.

For FigureKind::Element, exact typed nominal identity remains necessary. A shared
immutable Func representation may prove all its stored capabilities identical;
this is stronger evidence than call-pointer equality alone. Distinct native
namespaces and diagnostic metadata remain compared by their existing causal
protocol, including namespace content changes. Independent stdlib generations
with fresh opaque dynamic constructor capabilities remain Unproven until an
explicit proof covers them. Do not omit namespaces, stringify kind values, or
broaden global Element/Plugin observation as a shortcut. Focused RED→GREEN must
use the real registry raw function with namespace, retain changed namespace and
constructor detection, and preserve the independent-capability Unproven control.

The released proof after `integration-tests-6/tests.log` observed clone RED is
strictly scoped to FigureKind: identical immutable Func representation Arc plus
equal outer diagnostic Span proves identical stored representation, namespace
and origin. It makes no claim about executing those capabilities. Compare the
outer Span even though it is outside the shared Arc; changed origins remain
Different. If representation Arcs differ, retain the existing generic Func
observation, including independent raw.line capabilities remaining Unproven.
Global Func/Element/Plugin observers and strict query membership remain unchanged.



## R13 — approved materialization

Owner approved the saved proposal SHA-256 d8c9a01413232bac7113d1148af3c1b3bcd671bb37eeca68a94d5749d671db00, including the public carrier and eval-to-layout boundary. Approval and measured baseline are retained in lab/results/construction/diagnostics/relative-lines-r13-2026-10-25/. The previously pending section is now ratified within that exact scope. Apply the pinned nucleus before code; RED→GREEN and complete validation remain mandatory.
Exhaustively destructure the new optional field. Observe RelativeLine start/end coefficients through existing ObservationEq implementations, never through rendered geometry or Debug equality.


## Approved TableAlignment consumer migration — 2026-10-29

The table-column-alignment-approval.json receipt ratifies review SHA256
1e73466f33e416cb14541575124b16244272079ac336e04159ac89ce1bdef66e.
Actual table-alignment-green1 compilation identifies this owner as a productive
consumer of the field type changed by that gate; the failed attempt is retained.
This migration adds no other public field, trait, signature or phase. L0 first:
Own private ObservationEq for the newly approved TableAlignment. Compare nominal
Auto/Uniform/Columns and every declared axis/member in order through the existing
relation; different variants are Different, never text/render equivalence. This
is the existing causal reuse certificate, not a new language equality, Rust
PartialEq change, callback or public trait. Table's existing align observation
continues to distinguish omission from explicit Auto. Add local controls for
nominal/axis/column differences and unmodified Table fields.
Require original tests plus focused RED→GREEN, valid graph/reseal, full gates
and unchanged native geometry/JPEG criteria. Function alignment, general Table
reflection, Grid column arrays, rich paint/inset, multipage spans and PDF/UA
remain outside certification.


## Issue 8954 — approved integration

### Evidence before implementation

`lab/results/construction/diagnostics/issue-8954-2026-10-31/implementation-before.json.gz`
retains this exact owner/source, UTC, HEAD and dirty diffstat/status; measurements.json.gz
contains the fresh combined native probes and actual glyph baselines. The original
case is rejected, while distinct levels reorder 0,A,B,1 into A,B,0,1. Ordered
replacement/repeat controls establish group-level language behavior independently
of Cell kind or upstream panic mechanics. Human ratification is approval.json
in that directory, patch SHA 18e5019618e3c08e71c3a9d2f51a4f50d9b4a2e624fc70ab6d8de6c4aac6ee20.

### Exclusive amendment

Migrate only the approved literal additions: raw Table items=None, legacy plans header_groups empty, Header level 1 unless cloning an existing header (preserve its level). Preserve every old semantic assertion and all other data; no new APIs/default/phase. Representation-only test assertions that freeze the superseded duplicate-header rejection must be replaced by positive source-order/range safety acceptance, without weakening unrelated controls.

L0 and restricted reseal precede RED/code. Preserve prior ratifications, purity and
static dispatch. Validate original source order, adjacent/replaced/nonrepeating
groups, effects and no hidden admission, spans/conflicts/padding, finite region
progress, legacy controls, native PDF/SVG/HTML, proportional suites/build and full
forward/reverse lineage/lint. All compilation/tests use only the exclusive RAM
target /dev/shm/typst-crystalline-8954-target; no fallback to disk. Rich interactions
remain bounded; no global parity or PDF/UA claim. Additional public/phase changes
require a new gate; the approved fields are not inferred from diagnostics.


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

Include both approved Figure placement presence fields in the exhaustive destructure and observation relation. Distinct lexical/resolved placement must not converge as observationally equal. Preserve other nominal/function/body relations.

### Gates and limits

L0 and scoped reseal precede real RED, code and GREEN; valid V15/V26 precede repairs. Preserve all other ownership, previous clauses/ratifications and concurrent changes. Use only /dev/shm/typst-crystalline-8890-materialization-target for this amendment's compilation/test temporaries, one job, 12GiB virtual ceiling and zero swap. This target supersedes older task-specific target paths only for the present amendment. Record state/hash/UTC around every measurement. Revalidate original and link PDF/SVG, controls and finite progress with all A–E once; page count itself is not an oracle for a known vanilla defect. No new phase/default/compatibility change beyond the approved fields. Do not suppress lint, weaken tests, copy upstream defects, commit or claim global qualification from scoped checks.


## Approved PNG byte source — first raster subset

Evidence: `lab/results/construction/diagnostics/image-input-scope-2026-10-31/`
contains bilateral source/format/reflection/render probes before this decision.
`lab/results/construction/diagnostics/png-bytes-2026-10-31/approval.json` binds
the explicit human approval and exact public proposal. ADR-0127 public/compatibility
gate is satisfied only for path:Option<String>, source:Option<Value> and PNG bytes
with original source. Raster phases, defaults and public constructor signatures
remain. SVG/PDF and format/raw pixels stay pending. JPEG/GIF/WebP byte admission and the measured WebP decode correction are completed by the subsequent explicit user request below.
The partial constructor is incomplete: temporary task admissao-png-bytes owns this
subset; admissao-demais-raster-bytes and cor-webp-pdf complete the named remaining
raster subsets. No claim of full image parity or #8996 closure.

Explicitly cover new source field and optional path in Image semantic observation. Preserve source presence/type/value using existing observation semantics; do not replace this with render bytes or generic Rust equality.


## JPEG, GIF and WebP byte admission — completion

Evidence and explicit user request: `lab/results/construction/diagnostics/raster-bytes-2026-10-31/`.
The original ImageElem schema gate remains ratified. This extension adds no public
field, signature, trait, default, phase or compatibility change. ADR-0127 continuous
flow covers raster admission and the measured internal WebP color correction.
PNG behavior and source invariants remain; SVG/PDF and format/raw pixels stay out.

Extend the existing admitted byte raster set to JPEG/PNG/GIF/WebP while preserving the ratified optional path and original source semantics. The previous temporary pending subset admissao-demais-raster-bytes is completed here; original source contract and legacy absence remain. No new public schema, phase, flag or vector support.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Migrate legacy image literals to the approved optional format/SVG metadata; do not synthesize original source. Preserve format on reconstruction, existing frame geometry and raster behavior.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Explicitly account for approved image metadata. Keep source/path/payload semantic observation; captured diagnostic span is not content morphology and does not bake occurrence render context into language equality.

## List containers (2026-11-24)

The list container compares kind, named arguments and label count besides its items.

Approved on 2026-11-24: `00_nucleo/diagnostics/lists-package-2026-11-24.pt-BR.md`.

## Grid and table package

The declared surface of `grid` and `table` is observed as equal only when it is equal; otherwise unproven.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Layout family package

The layout presence bits (`given`) and raw options are carried, not observed.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Grid headers and footers package

Grid header observation compares the header level.

Approved on 2026-11-26 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-headers-package-2026-11-26.pt-BR.md`.

## Grid lines package

Cell observation compares `side_strokes` next to `stroke` for grid cells, table cells, their resolved form and their properties.

Approved on 2026-11-30 (“Aprovo A–D”): `00_nucleo/diagnostics/grid-lines-package-2026-11-30.pt-BR.md`.


## Value-cast parity (2026-12-04)

**Measurement.** The observation relation over `CurveSegment` must stay exhaustive after the derived segments were added.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** Derived segments compare their controls and points; `CurveControl` compares by equality.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Figure, counter and introspection parity (2026-12-07)

Measurement and the full section list are recorded in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (same section). `FigureCaptionElem` observation compares its new `synthesized` Figure data. `CaptionSynthesis` destructures exhaustively and compares `figure_kind` through the existing `FigureKind` relation (`01_core/src/compiler/eval/observation/elements.rs:991–1017`), then `supplement` and `numbering`; its `kind` and `counter` Values are pure projections of `figure_kind` and are not compared again, because an element-function Value is observed as `Unproven` even against itself (tests `figure_reference_eligibility_proves_only_exact_typed_kind_keys` and `figure_reference_eligibility_rejects_malformed_projection_slot_proofs`).

Provenance: base commit `c68510984` (clean tree), release product binary SHA-256 `a64b315aed05de23a6cd7cace4eac80b66822103df4c69849fb222efb5595c74`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of figure fields, counters and introspection without a further pipeline phase change.

## Internal link destination parity (2026-12-07)

Measurement and the full owner list are recorded in `00_nucleo/prompts/core/compiler/stdlib/structural/markup.md` (same section). What must hold: `LinkElem` observation compares `dest` through `LinkDest`'s observation relation — same variant and observation-equal payload (string, label, page and point bits, location) — and `body`; different variants are Different.

Provenance: base commit `1932bf904033b238808912cdd03d05317cb19aef` (clean tree), base release binary SHA-256 `ae579e09fc067a0774443e96bcfe07e51bef6f46c37bc7ca34165cf57cd7104e`; after: uncommitted working tree of this package; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of internal link destinations without a pipeline phase change.

## Footnote reference and numbering parity (2026-12-07)

**Measurement.** Vanilla's footnote body is `FootnoteBody` = `Content | Label` and its numbering is `Numbering` = pattern | function (`lab/typst-original/crates/typst-library/src/model/footnote.rs:81`, `:86`, `:185–197`). A label body references another footnote: its marker displays the counter of the declaring footnote with the referencing note's own numbering, it steps no counter (`:175–179`) and the flow lays out no entry for it (`crates/typst-layout/src/flow/compose.rs:636`); `declaration_location` reports `referenced element should be a footnote` and `footnote cannot reference itself`, and a missing or repeated label reports the label query error (`footnote.rs:157–170`). A numbering function is applied through `counter.display_at` with the declaring location as context, for the marker and for the entry (`:150`, `:323`). At base `72ca50f2c`, `native_footnote` accepted only a content or string body and a string numbering (`01_core/src/compiler/stdlib/structural/footnote.rs:36–41`, `:48–57` at base), so `layout/flow/footnote.typ` `footnote-ref-call` and `footnote-self-ref` and `pdftags/footnote.typ` `footnote-tags-ref-to-other-footnote` failed only in Tekt with `expected content or label, found label`, and `pdftags/link.typ` `issue-7301-link-tags-empty-link-body-footnote` failed with `expected string or function, found function`; `set footnote(numbering: f)` warned that it had no effect (`01_core/src/compiler/eval/rules/set.rs:207–210` at base). Classification: the accepted body and numbering, the counter, the marker text, the entries and the errors are language semantics. Applying the numbering function in the existing runtime introspection post-pass, as equation numbering functions already are, is mechanics and changes no pipeline phase.

**Decided behavior.** The observation relation of `FootnoteElem` (`01_core/src/compiler/eval/observation/elements.rs:65–73`) also compares the reference label.

Provenance: base commit `72ca50f2c` (clean tree), release product binary SHA-256 `e1b7c5a3778d3b727e22c1e326871392cb37bc89330700e4b2be4b6d02915474`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `layout/flow/*.typ`, `model/*.typ`, `pdftags/*.typ` and `introspection/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of footnote references and numbering functions without a pipeline phase change.

## Fractional flow spacing parity (2026-12-08)

Measurement: `BlockElem` gained the field `fractions: FlowFractions` (fractional `above`/`below` and the `v(fr)` weakness marker), owned by `00_nucleo/prompts/core/entities/elements/block.md`; vanilla `layout/container.rs` keeps `above`/`below` as `Smart<Spacing>`. Observation equality destructures every field.

What must hold: `BlockElem` observation is `Different` when `fractions` differ; other fields keep their relation.

Provenance: base commit `e91b0cc2b` (clean tree). Every section of layout/*.typ, layout/flow/*.typ, model/*.typ and visualize/*.typ (and, as a wider control, every other suite file) was compiled with the shared test preamble by the pinned vanilla `lab/typst-original/target/release/typst`, the base release binary and the release binary of the uncommitted working tree of this package (`git diff HEAD --stat`: entities/elements/block.rs, stdlib/layout/block.rs, stdlib/layout/spacing.rs, layout/sequence.rs, layout/sequence/fractional_preflight.rs, eval/observation/elements.rs, content/construction/layout.rs and BlockElem test literals); renders were compared with pdftoppm and word positions with pdftotext.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of flow spacing without a pipeline phase change.

## Cited entries and unnumbered title (2026-12-11)

`BibliographyElem` gained `full: Option<bool>` (`00_nucleo/prompts/core/entities/elements/bibliography.md`, same section). Its observation is `Different` when `full` differs; the other fields keep their relation.

Approval: granted by the owner on 2026-12-11, including the new `full` field of `BibliographyElem`.

## Image figure outline target (2026-12-12)

`OutlineTarget` gains `Images` (`00_nucleo/prompts/core/entities/elements/outline.md`, section “Image figure target”). What must hold: two targets observe the same only when they are the same variant, `Images` included.

Approved on 2026-12-12 (“Approve phase change”) with the figure-outline parity correction.

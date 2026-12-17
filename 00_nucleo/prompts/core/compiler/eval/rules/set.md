# L0 — compiler/eval/rules/set — Set rule evaluation
Hash do Código: f8c348f0

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/builtin-module-identity.toml sha256:e79fb4e7f291d69f9108a4b17738b205861d818c6e9eeea873c337dc64bad2f8
- 00_nucleo/prompts/_nuclei/compiler-feature-gates.toml sha256:09b32666fb1b1fa7ba8f2ef7c979c60cbc64cc515b8d9c46818bec19d7471fb1
- 00_nucleo/prompts/_nuclei/eval/core.toml sha256:9a193bdaa08a4eb5b41e9d4124388d0de24bd66776fedf04ef9273c1390462ec
- 00_nucleo/prompts/_nuclei/figure-placement.toml sha256:86797e01ffab87b98e601e7530074daec3a66252c8dd93eb918af8e775b1b8d0
- 00_nucleo/prompts/_nuclei/layout/footnote-entry-settings.toml sha256:69e358bd5dd06f821f96981bef9ab5c6b6d35b3bc592d2ee41d9f7ecf767698a
- 00_nucleo/prompts/_nuclei/layout/footnote-numbering.toml sha256:3436aea5265f2a8dde1c1a5915b98f8fd8a3f3f211cc5f5ba8e5e9aa6a2638d4
- 00_nucleo/prompts/_nuclei/layout/paragraph-hanging-indent.toml sha256:12bf17ff10c443c56512c508693160e37e80f6ee925c506912718231b39ced12
- 00_nucleo/prompts/_nuclei/layout/raw-block-boundary.toml sha256:a3772778f9e542de87823509c8eac57904fc73fea9526cebe6052833a69ef806
- 00_nucleo/prompts/_nuclei/math/bare-insertion.toml sha256:c54d66589196680f0db26d0b6328d20c5d28d474458f0661275e871139d07d9b
- 00_nucleo/prompts/_nuclei/paragraph-break-policy.toml sha256:41e38095ab33ab1710ba11f43d6a5ca50def5a703f77a0001a066b72964c4165
- 00_nucleo/prompts/_nuclei/paragraph-composition.toml sha256:ace259e7d5754e74aba13c5ee64698b7d296f51b8905fc17dbe8b62ee1f01564
- 00_nucleo/prompts/_nuclei/paragraph-costs.toml sha256:d6c54bdd10c4ee5884a9a46bbdabaad3ffdea3aa0e4ad905411f6b43d1b6286b
- 00_nucleo/prompts/_nuclei/paragraph-hanging-validation.toml sha256:00e900edd4f7f3d6cd9aef545f6631615d612b377b17e9dd37f0254c4fd7cf51
- 00_nucleo/prompts/_nuclei/paragraph-selection.toml sha256:7cea0505e4f98de6425e650b3617635e6d6baa3646b1cf8572d930c9b282b4dd
- 00_nucleo/prompts/_nuclei/selectors/format-native-identity.toml sha256:a933254df6e90a505910759d443fe8b06f2646e2d4a9949bc179326fc9c5c329
- 00_nucleo/prompts/_nuclei/set/declared-properties.toml sha256:f6c29c882bcf71b8a9c01b5821c5de90850ae02f92c81cc18162cdfd6299a5db
- 00_nucleo/prompts/_nuclei/smartquote-semantics.toml sha256:d92a80d952b2cb79d90b96a75a0387cfde2da24f2fd41327de8ab0e647a97f8c
- 00_nucleo/prompts/_nuclei/table/cell-style-defaults.toml sha256:041abef9e300ff0412d9631dced12480f8e0e6e65fb9cc3733f290e6664f649b
- 00_nucleo/prompts/_nuclei/table/declarative-alignment.toml sha256:011aad6ca3199e192d8eb8eecd55d718b4d7ce7097f7987f982cb7a5f12f9a10


Layer: L1
Exclusive consumer: `01_core/src/compiler/eval/rules/set.rs`

## Extraction evidence and contract

The uncommitted tree captured in
`lab/results/construction/diagnostics/atomizacao-eval-rules-2026-09-30-before.json.gz`
contains this family's routines in rules.rs. L1 passed6401 tests/two ignored
before extraction. Structural measurement, no benchmark/fresh bilateral vanilla
proof. Historical measurements/pin caveats remain in
`00_nucleo/prompts/core/compiler/eval/rules.md`.

Validate targets/args and build Styles deltas without partial mutation, preserving
evaluation order/current defaults. Keep page/heading/par/text/format/other parent
schemas. Disabled HTML gate precedes args only after common condition reaches
target, as refined below.

Preserve observed signatures/identities/casts/defaults/error precedence/eval
phase. Parent keeps shared diagnostics/static bindings; selector matching,
termination and textual realization retain exclusive owners, no duplicate
algorithms. L1 suite/crystalline-lint without regression; language semantics/
syntax/morphology under ADR-0107/0108, sole ownership/valid pins ADR-0129/0130.

Static target order stays. page/text arms have exclusive owners
`00_nucleo/prompts/core/compiler/eval/rules/set/page.md` and
`00_nucleo/prompts/core/compiler/eval/rules/set/text.md`; this owner retains other
targets/static forwarding, no public/default/phase change from extraction.

## Ratified SmartQuote set schema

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

Add smartquote.double Bool to existing set table with current type_mismatch/span
and push_custom smartquote.double, matching compile-set-double-native positive.
Keep enabled/alternative/quotes validation. Populate no leaf field from chain or
change other targets.

## Inherited automatic-Equation block

math-bare before.json.gz block-style/local-block/number-style measures inherited
block in vanilla. set.rs:583–630 handles numbering/other fields but omits block.
For existing math.equation target evaluate block once, Bool-validate and transport
equation.block lexically; omitted keeps chain. Same signature/default/enum/type
diagnostic. Prepared automatic-Equation owner resolves it. Test local block not
leaking/block numbering/invalid value.

## Raw block margin evidence and delegated physical boundaries

These measured refinements constrain set transport and its dependent layout
owners; no rendering algorithm transfers to this dispatcher.

after.json.gz/after-additional.json.gz (complete binary/snapshot/UTC) refute initial
formula: consecutive extra gap2.64pt; Cell prefix5.49796pt high, standalone2.59598pt
high; explicit margins absent because set.rs:976–1006 misses Native block.
refuters-red.json.gz Strong-cell loses height, After83.27018 versus89.95610,
plain-cellAfter87.36012; preexisting sizes-up/down paragraph negatives delta10.8pt.

Raw weak default uses80% size:10.56pt, not13.2pt. Outer 11pt paragraph contributes
13.2pt, consecutive Raw10.56pt. Existing prev_margin_is_parbreak handles weak
paragraph margin including inherited Raw; explicit below remains strong/outside
that branch. Cursor collapses weak margin with actual par.spacing, leaving strong/
regional/fractional/checkpoint paths. Prior closed subframe paragraph contributes
above. First Raw in subframe uses initial cursor minus outer top-edge because
cell_body.rs:253–260 recomposes legacy subframe with ascender-top-edge. Terminal
boundary classifier crosses Strong/Emph, with explicit complement/no dropped
data; predicate, not enum projection.

Set accepts typed Native block/aliases only for spacing/above/below Length|Auto,
evaluated once/delta published after whole validation. Other fields/types retain
previous fallback/warning, uncertified. Apply transports properties/size as Length.
Render margin uses effective Raw size default/show-set; prior paragraph contributes
separate outer size. Styles does not measure glyphs. Remaining negative controls
refute hypothesis; preexisting sizes-down not claimed fixed. Expand no prior-
paragraph-size rule without own measurement.

edges-red.json.gz: below0 overlaps After74.95612 versus82.19410; negative
After72.95612 versus77.19410; auto+spacing20 Raw98.10418 versus91.30420;
first below0 must beat next Raw auto above (def97.99011, not108.55011).
Explicit edge wins in either direction; two explicit/two weak max-collapse. Auto
edge interrupts spacing shorthand/resumes par.spacing/weak default. Explicit
below≤0 leaves cursor real end+below with pending geometric baseline; weak below,
even zero, enters Cursor weak path adding next text top-edge.

suites-third.log refutes unconditional FontMetrics init: two nontext place image/
shape controls started acquiring font book. Initialize regional ascent only in
legacy subframe with terminal Raw block product. Geometric/nontext retains route
without new font query; nontext data gains no font dependency from repair.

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

### Exclusive declarative Cell set

Recognize Native table.cell by typed identity through pure Ident/FieldAccess and
aliases. Reuse eval_args ordered evaluation/spreads; false condition evaluates
no args. Named schema x/y/colspan/rowspan/fill/stroke/align/inset/breakable rejects
body/unknown/positionals at causal spans. Reuse owned constructor casts without
double declaration evaluation/second rich schema. Publish only declarative
cell.<field> values after complete validation. StyleChain/custom stores declarations,
never resolved plan/carrier. Keep other target arms/rich-uncertified warnings.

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


## Ratified compact Value carrier adaptation

Before deciding,
`lab/results/construction/diagnostics/value-compacto-memoria5-2026-10-08/before.json.gz`
and inventory.json freeze this consumer/all Value::Stroke file:line occurrences.
sizes.json measures external Value model272→144 bytes, no RSS proof. New public
carrier belongs only to `00_nucleo/prompts/core/entities/value.md`; this unit
consumes without shared ownership. Earlier implementation gate was satisfied by
human `confirmo` on2026-10-08, manifest
`6badf07a4f58f08e7c60ad2e34dfb9a14a3a6ba55db90045afe046be8e988237`;
proposed clauses are current for materialization.

Borrow inherited stroke into fold_stroke as Option<&Stroke>; publish result through
existing From<Stroke>. Keep capture/fold order, mutate no other alias payload.
Keep tests/oracles, pertinent RED→GREEN if new isolation behavior exists,
owner-only reseal/revalidation. No semantic/default/phase expansion.


## Common condition before target

### Evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree;
`lab/results/construction/diagnostics/set-condicoes-2026-10-14/{before,extra-before}/results.json.gz`
retains UTC/sources/owners/status/diffstat/commands/binary hashes at historical
pin9f2b6e871. set text/page/par/block if false executes argument panic; condition
mutation N=0 false/N=2 true versus1/12, also show-set. Disabled format.html accessed
though false skips target in oracle; invalid condition precedes access.
set.rs:44–54 checks only Cell condition after target probe; integer error says int.
Pinned rules.rs:15–34 evaluates/casts condition before target/args: language
order/effect/diagnostic. extra-before heading true/no-condition swallows argument
panic; set.rs:193–194/1119–1120 turns Err into None for heading/registered element.
Not short-circuit. Registry target is Tekt extension: keep open schema but propagate
SourceResult causal eval errors; current-registration pure test gives own RED.

### Current condition and error propagation

Evaluate optional condition exactly once at eval_set_rule entry before target
probe/resolution/features/args. False returns Value::None with no delta/carrier/
target warning/argument execution. True/absence proceeds; other type
`expected boolean, found <long name>` at condition span via vanilla_type_name;
eval errors intact. Remove Cell-specific duplicate evaluation. HTML pre-args gate
applies only reached target: false touches no binding/feature. Active path keeps
gate/hints; false control proves short-circuit, not disabled-HTML parity.
capture_set_styles inherits condition with same scratch/style restore; markup
lexical false-set boundary remains own owner.

At heading/registered-element argument-error→None sites propagate SourceResult
message/span/trace. Change no valid casts/defaults/schema/target admission.
Only this consumer/owned tests, internal continuous ADR-0127/no public type/
signature/flag/phase. RED→GREEN false/no-target-effect, true condition-before-args,
once-only condition/types/ranges/failure order/Cell-alias/show-set/previous styles/
active heading-registry errors. Bilateral CLI feature/numbering/condition-arg
failures/label-after-false; build/suite/strict-reverse lineage/warning inventory.
No all-set-schema/target/special-show-selector parity claim.

## Approved native-transform set routing

transformacoes-2026-10-14/style-contract/results.json retains pin/commands/UTC:
contextless error/alias identity/With rejects set-getter-show/two origin sets
axis-fold. layout/tests.rs:21648 directly builds Matrix. Approved manifest
`960f20a8593874da3f3588281dbefa535e4e0ade8109ae117acbd4f5a038281d`.
After common condition resolve aliases by executable identity of four natives.
Validate through same typed construction without layout/body execution; set only
declared parameters in existing custom styles. Origin axis-folds inherited.
Reject With as pinned; artificial empty body never becomes future lexical field.
Validate corpus/causal tests; construction is not layout/release.

## Feature-gate causal continuation

candidate-1/validation-green.log records four passing controls and real argument
test failure: std.html(panic(...)) panics before gate. before-set-probe.json.gz
retains UTC/hashes/sources/bilateral outputs at same HEAD/uncommitted tree:
called std.html/format.html/std.asset/format.bundle evaluate args before gate;
set std.html/std.format.html/alias hides target error/ignores args. Missing
set variable/field wrongly accepted; false condition short-circuits. Active-HTML
set alias ignores panic only in Tekt. Language order/diagnostic/effect.
collection_methods.rs:36 evaluates args before module authentication;
set.rs:44 uses ok() resolving target, :326 authenticates HTML by literal syntax.

After existing false/true/type condition, propagate pure_path target-resolution
error instead of ok() erasure, including feature/missing variable/field refuted
by probes. Do not generalize non-pure_path resolution. Keep target_function
available through as_ref while extracting native_target. Existing HTML set arm
uses actual FuncRepr::Format(FormatElementKind::Html, _) identity, never spelling.
Move only it before remaining FieldAccess block; remove duplicated literal gate
inside, since ordinary resolution authenticates/features. Real alias/std/native
root uses existing pretty validator; ordinary homonym never enters by name.
Keep pretty body/spans/false condition/other formats-targets/priorities, no public
API/new phase.

L0 precedes correction; internal/parity continuous ADR-0127, pinned
builtin-module-identity unchanged, no public field/fallback/suppression change.
Keep controls/eight-profile matrix; add bilateral effect/set checks with/without
feature. Full suite reruns after new source freeze; changed source cannot reuse
old gates.


## Heading callback evidence and responsibility

The 2026-10-17 evidence records HEAD
`b1b486f3d42431f8ea360bc5712637ee1e3d4f6c` and working-tree/UTC/hash provenance
in `lab/results/construction/diagnostics/lote-a1-callbacks-reflexao-seletores-2026-10-17/before.json.gz`.
`before-pdf-probe.json.gz` records `heading-supplement-panic` succeeding in Tekt
and producing `A1_HEADING` in vanilla
`bd5ebec285505889e8ff1d4f68804ab147a699f3`. Both accept
`heading-supplement-valid`, but only vanilla uses `Custom` in the reference.
Upstream `model/heading.rs:249–289` synthesizes supplement per occurrence;
`model/reference.rs:393–415` applies the function and display.
`Set.rs:286–320` ignores supplement and clears numbering;
`snapshot_fields` at `heading.rs:55–68` fixes translation. These are observable
callbacks/values, not required upstream mechanics.

Heading target evaluates arguments once through existing route, transporting
supplement auto/none/Content/Str/Func as custom heading.supplement. No callback
in set. Supplement-only set leaves prior numbering; change numbering only when
provided. Keep other heading scope-outs, no all-field support claim.

Internal parity continuous ADR-0127, no new Rust API/public field/eval-layout
logic transfer. Existing post-walk Engine owns callback application; L0 first/
RED/bilateral controls, no encoder/walk/layout callbacks/universal-field parity.

## Sequence construction/selection facade

### Evidence before decision

HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree.
`lab/results/construction/diagnostics/sequence-constructor-2026-10-17/{before,expanded}.json.gz`
and before-sources.json.gz retain UTC/diffstat/status/binaries/sources/bilateral
cases at `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Vanilla
content/mod.rs:724–728 requires children; value.rs:644–650 casts Content/string/
symbol/none; typst-macros/src/elem.rs:573–604 generates constructor. Tekt
field_access/content_methods.rs:358–410 still exposes noncallable fallback;
element_where catalogue/selector_matching.rs:272–337 lack Sequence identity;
rules/set.rs:55–76 rejects only transform With, misses Sequence set. Language
semantics/morphology/diagnostics, not required upstream storage. Earlier pending
children() message already matches current baseline: fixed getter lets existing
owner produce correct error. New evidence rectifies debt; edit no diagnostic code.

### Exclusive Sequence set

Recognize only actual native_sequence callback. Empty set no-op; any extras fail
in causal order. Required constructor children is not settable. Evaluate args once
before validation, value panic first. False condition precedes target/args.
Reject With of this identity before args with existing transform-With diagnostic.
Classify no local names/change other target/default/delta. Completes earlier R1-named R2 responsibility. Continuous
internal table/composition/callback correction, no new external field/trait/Rust
signature/default mode/phase/compatibility break. L0 before tests/code, functional
RED/GREEN/bilateral corpus. Certify no global show guards/all casts-elements/
universal render parity. Residual refuters stay reportable with owner/L0 before
intervention; change no tests to hide them.

Require separate build/workspace/doctests, strict Clippy/Rustdoc/fmt,
V1/V5/V15/V26/reverse/differential SARIF without new error-warning. Prescribed
nominal V19 allowed visibly without suppression, alternatives tested. Heavy tasks
sequential, MemoryMax 12 GiB/High 8 GiB/swap0/jobs1; debug0/incremental0 in validation
environment only. Reseal after valid V15/V26/exact provenance.

## Bibliography block boundary and hanging validation

### Evidence before decision

`lab/results/construction/diagnostics/bibliography-indent-2026-10-18/before.json.gz`
contains60 probe pairs at HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`,
uncommitted tree/UTC/status/exact diffstat/sources/argv/binaries/text/boxes;
before-sources.json.gz preserves full L0/source. Oracle commit
`bd5ebec285505889e8ff1d4f68804ab147a699f3`,tree
`cac836c07e4dec2a89219370428292393a3216b5`,binary
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`;
Tekt baseline `97f6fa3078bdd6c40aabb80d6f93f3fd019b405ce70fbf2266686d8fb42271cb`.
Untitled MLA starts at citation Silva x41.84/y5.168 versus8/27.463995; titled
Tekt mixes title/citation y6.7568/8.108/interleaves custom-CSL extraction, pin
separates. Eight positive Par tests lack indent; ten none/auto/int/ratio/string
set/constructor negatives wrongly accepted versus expected length.
bibliography.rs:106–123 dispatches title/cache inline without closing prior line;
set.rs:1180–1192 unknown hanging-indent, structural/par.rs:173 ignores it.

Pinned rules.rs:463–531 realizes title/entry blocks; no-prefix indent uses inset+
compensating HElem, prefixed uses two columns. par.rs:431 Length, collect.rs:
146–148 keeps initial absolute advance. Language position/type/error, no required
Rust graph/bytes/storage algorithm. Inferred missing block boundary mixes title/
citation/body and missing validation admits invalid types, refutable by positions/
types-hints-spans/other controls. No one-offset cure or all-extraction-mechanics claim.

### Scope split and initial validation

Internal continuous ADR-0127/no public field-trait-signature/default-flag/Rust
compatibility/phase. L0 first. Historical validation step incomplete:
A2-Structure owns CSL hanging_indent/prefix/body/margins/columns;
A2-HangingTransport per-occurrence overrides/priorities; A2-ParIndent ordinary
Par set/constructor/strategies/directions; A2-Multi attribution/cache per bibliography.
Later physical contract below completes only its measured subset. Keep incomplete-
support warnings until consumers exist; rejecting negatives does not fix positives.

Resolve Par by existing effective native_par typed fn_addr_eq after dispatcher,
direct/alias/std.par, no constructor/name-only identity. argument-before.json.gz
first type GREEN still accepts invalid alias, retained as bypass refutation.
Other target routes unchanged; general nonelement rejection separate/unclosed.
Validate hanging-indent via pinned paragraph-hanging-validation before fallback.
Initial valid Length retained warning/behavior until later transport below; invalid
uses expected_length_error at expression span. Other keys/scopes/casts/arg count/
show-set unchanged by initial gate.

Precode real RED/GREEN title-citation-body-fallback/negative controls including
zero/negative/affine/empty. Re-measure PDF boxes/extraction, retain indent/multiple-
bibliography REDs, no unsourced Tekt advantage. Build/workspace/doctests/strict
Clippy-Rustdoc/fmt/V1/V5/V15/V26/reverse/SARIF no new error-warning.
12GiB/High 8 GiB/swap0/jobs1/debug0/incremental0/heavy sequential; no commit/push/
release.

## Measured physical hanging-indent transport

### Evidence before decision

bibliography-hanging-2026-10-18/before-sources.json.gz retains same HEAD/uncommitted
tree/status/diffstat/UTC/2099 sources-L0. before.json.gz92 pairs, extra-before26,
boundary-before10, repeat-before4. Same oracle pin/SHA above; Tekt initial
`2cc69a555e9738dc659c06ed6d933853ab981cbb73e93c388a5b43c55afad095`.
160pt/margin8/font12 hanging10: first x8, continuation8→18; negative−5 x3.
RTL first right152, continuation142. Tekt ignores Length. MLA default 18pt(1.5em),
ambient 3em does not override, show-set 3em requires 36pt; IEEE/Plain gain none.
bibliography.where(style:"mla") does not match vanilla probe: preserve selection,
force no override. Inline-only Block/Box ignores hanging10; explicit Par inside/
Block with Parbreak applies. Simple Heading/Raw/List/Quote does not. Partial/
zero/repeated/empty scope declarations close boundaries: FIRST/MIDDLE/LAST
5.168/27.464/49.76 versus all5.168 Tekt. Initial literal-bracket probe refuted,
corrected to #[...] and archived extra-before-initial, not Styled-scope evidence.
Extreme values clip ink in extractor: absent pdftotext is not erased Content.
partial-font 24pt does not change shared 12pt em.

Pinned realize lib.rs:1061–1085,1190–1219 distinguishes fragment/Par/interruption;
flow/collect.rs:72–134 selects flow; inline/mod.rs:174,216–221/collect.rs:141–147
resolves shape; line.rs:496–503 positions; rules.rs:510–523 CSL inset/compensation;
bibliography.rs:112–127,367 defaults/precedence. Language geometry, not required
Rust structure/historical intent. Lost boundary/run-em/double indent/page reset/
forced greedy fallback/lost copy/repeated callback/control regression refutes closure.

### Current exclusive transport and acceptance

Internal continuous ADR-0127, no public field/signature/new external default-flag/
phase/realization order. Initial/continuation shape supersedes corresponding
constant-width limitation only. Certified Latin RTL follows pinned nucleus,
no active BidiCursor/tracking/invented BidiSpan; other limits stay. Offpage values/
copy require frames/SVG inspection, not equal clipped extraction. Earlier physical
scope did not itself authorize later textual-causal package.

Par arm validates/evaluates hanging-indent once and transports Length/local
occurrence. Alternate private eval.par.hanging-boundary Bool per chain frame so
diff_styles retains repeated set; consumer tests key presence, never bool value.
Remove only hanging unsupported-property warning, preserving other properties/
warnings. This supersedes earlier valid-Length warning-only limitation.

Precode RED→GREEN/source-layout/bilateral sign/boundary/variant/restoration
controls. Grouped-arm execution proves no all-alternative coverage; closed inline/
flow classifications require class/variant controls. Valid V15/V26 before reseal,
tests/build/strict Clippy-Rustdoc/fmt/reverse/differential Tekt at pin1279707,
12GiB/High 8 GiB/swap0/jobs1. No publication.

## Closed-domain decision and preservation

### Evidence before decision

At checkpoint `370d78355bd646d1abead5bcacef215288cc8834`,
`01_core/src/compiler/eval/rules/set.rs:37–43`
and the caller/producer evidence recorded in
`lab/results/v16-corrections-2026-10-19/batch-c/agents/structural/l0-audit.json`
show the current decision and its refusal path. That receipt records UTC,
working-tree diffstat and exact source/owner SHA-256 before this amendment.
The existing clauses above establish the behavior to preserve; an open Rust
match is structural evidence, not proof of additional language admission.

### Exclusive policy

Ident is true; FieldAccess recursively requires its target to be a pure_path. Every
listed complement Expr, including Parenthesized and calls, returns false and skips this
optional target probe. Earlier false set condition must short-circuit before this
classification, target/args evaluation or warnings.

Ident is a pure path; FieldAccess recursively classifies only its target. Every other
Expr including Parenthesized and FuncCall is explicitly false and skips this optional
probe, without a new general target-resolution policy. Keep false set condition before
this classifier, all target resolution and all arguments. Test missing Ident/field
diagnostic ordering, false condition with panic target/args, real native aliases and a
parenthesized/call target control retaining the existing route.

The explicit nominal complement is: `Text`, `Space`, `Linebreak`, `Parbreak`, `Escape`, `Shorthand`, `SmartQuote`, `Strong`, `Emph`, `Raw`, `Link`, `Label`, `Ref`, `Heading`, `ListItem`, `EnumItem`, `TermItem`, `Equation`, `Math`, `MathText`, `MathIdent`, `MathShorthand`, `MathAlignPoint`, `MathDelimited`, `MathAttach`, `MathPrimes`, `MathFrac`, `MathRoot`, `None`, `Auto`, `Bool`, `Int`, `Float`, `Numeric`, `Str`, `CodeBlock`, `ContentBlock`, `Parenthesized`, `Array`, `Dict`, `Unary`, `Binary`, `FuncCall`, `Closure`, `LetBinding`, `DestructAssignment`, `SetRule`, `ShowRule`, `Contextual`, `Conditional`, `WhileLoop`, `ForLoop`, `ModuleImport`, `ModuleInclude`, `LoopBreak`, `LoopContinue`, `FuncReturn`.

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


## Approved Figure/Grid kind repair (2026-10-19)

### Measurement and classification before decision

The frozen proposal at baseline `731f0ffdf4c7c152f590551e72ff63f7bd85ef85` in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, its `agents/contracts/design.md`, `agents/contracts/semantic-partition.json`, and `agents/counter/design.md` bind measurements and full source/oracle provenance. The oracle for this measurement was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Constructor inference loses typed identity and lexical occurrence styles; semantic inspection and final supplement need separate phases. These are language semantics and causal effects, not a requirement for upstream Rust mechanics. The human explicitly approved the exact public carriers, phase changes and compatibility migration in the current session under ADR-0127.

### Exclusive responsibility

Figure set/show-set transport kind and supplement plus numbering in lexical StyleChain custom keys figure.kind, figure.supplement, figure.numbering. Validate kind by exact registered native function identity or actual FuncRepr::Element, never name; accept custom Str and explicit Auto. Supplement accepts Auto/None/Content/LocatedContent/Str/Symbol/Func, retaining callback span through transport; numbering accepts Str/None/Func. Evaluate each expression once and preserve existing ordering and unrelated set behavior. Explicit constructor properties beat inherited settings.

### Acceptance and boundaries

Require functional RED→GREEN, frozen kind/set/show-set/supplement/hidden-parent cases, alias/homonym and field snapshots, full build/tests, paths, strict forward/reverse lineage, V15/V26 and differential lint. No suppressions, opaque catchall, fake neutral child or weakened assertion. Caption omission/none, complete caption synthesis, supplement-dependent preview selection, complete function-number formatting, HTML implicit captions/references, Dynamic field enumeration, and mixed Table header/ordinary-cell supplemental target order remain explicit bounded debts.

Private source-span transport: each Figure set supplement stores its original value under figure.supplement and a companion figure.supplement-origin Value::Args with empty items/named and its exact last named value span. This carrier transports only span metadata, never arguments, entities, callbacks or user fields. Func diagnostic origin alone is insufficient because it preserves the first definition origin. Preparation reads the companion span without executing anything.

## Measured remaining HTML and Length parity correction

### Evidence before decision

`lab/results/remaining-parity-2026-10-22/agents/html-length/measurement-before-decision.json`
pins receipt SHA-256 `96025a9ff9d2c5a6057e9873285e43e4e81501bb40b55fe43b1244743e8ed09c`,
UTC `2026-10-22T11:53:10.657191+00:00`–`2026-10-22T11:53:35.064880+00:00`,
uncommitted HEAD `cf21f47a3b63f0e9fc5308925e1d0b67925e7227`, complete dirty stat,
source archive, commands/fonts/fixtures/build/tool and verified oracle pins.
All provenance checks pass. Oracle commit is `bd5ebec285505889e8ff1d4f68804ab147a699f3`,
tree `cac836c07e4dec2a89219370428292393a3216b5`, binary SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
Length rendering, numeric Raw paint, page warnings, native page aliases and two
container refusals differ. False-condition/uninserted/scalar controls pass. The
coordinator froze exact source rejection in `lab/results/remaining-parity-2026-10-22/html-negative-policy.json`
before implementation; no failed render is waived. Pinned `foundations/value.rs:192–205`,
`text/raw.rs:563–606` and `typst-realize/src/lib.rs:635–655` distinguish actual
content morphology, token styles, target-specific warnings and container errors.

### Exclusive correction and acceptance

Recognize native page by its actual existing native function identity as well as
the current direct route, delegating to the same exclusive page owner. A plain
renamed alias gets the same schema/origin and executes arguments once. Do not
recognize an arbitrary function merely because its chosen name resembles page;
preserve condition-before-target/arguments and existing refusal policies.

Internal continuous ADR-0127 parity correction: no public field/trait/signature,
new mode/default, phase or compatibility break. L0 precedes code and meaningful
RED→GREEN; validate paths, valid owner/Nucleus graph, restricted hashes, tests,
build, strict Clippy/rustdoc, reverse lineage and complete unsuppressed Tekt.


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

`rules/set.rs:914–936` already distinguishes numbering values, evaluation errors and omission. Qualify only its omission pattern as `Option::None`; retain unchanged style on omission, None clearing, function/string transport, validation and exact evaluation-error propagation.

Use ADR-0127 continuous internal flow: no public contract, default, phase or
compatibility changes. Add no lint exception, allow/expect attribute, severity
change, suppression or match-to-if rewrite. Preserve all existing assertions
and pending limitations. The initial V16 gate is structural RED; preservation
tests may already pass before implementation and must not be misreported as
behavioral RED. Require the final unfiltered linter, tests, strict Clippy,
rustdoc, formatting, canonical paths and both lineage directions.


## R12 — shared-flow footnote entry settings

Measurement before decision: `lab/results/construction/diagnostics/footnote-entries-r12-2026-10-24/{baseline.json,received-source.json.gz,before/receipt.json,before-expanded/receipt.json,type-probes.json}` binds the received R11 dirty tree at HEAD212aed044, fixed oracle bd5ebec285505889e8ff1d4f68804ab147a699f3/tree cac836c07e4dec2a89219370428292393a3216b5/SHA9b237315..., sources, binaries, UTC and exact changed-file list. Original indent/gap are ignored; explicit separator:none retains a rule. The short clearance control alone is not an admission witness. Expanded54 sources include actual three-font settings, affine units, aliases, text/string/line separators, shared versus local and late scopes, and literal continuation. Clearance30pt at80pt page height yields three vanilla pages (carrier, empty region, complete entry); received yields one. Local block overrides and late settings do not change the shared entry configuration; a global2em indent also applies to an entry called under a local0pt override. Pinned rules.rs:400–410 resolves indent inside the85% entry; flow/mod.rs:275–282 resolves separator/clearance/gap from shared outer styles, and flow/compose.rs:645–677,794–833,977–994 uses actual separator height and gap for admission/placement. Integer lengths including0 are rejected, string separator accepted, positional and unknown settings rejected. These observed geometry/syntax/diagnostics are language; storage and dispatch mechanics need not mirror upstream.

Classification: internal parity correction under ADR-0127 continuous flow. Keep all public entity fields, traits, signatures, modes and pipeline phases unchanged. New state is private layout state only, not a new language setting. Preserve the exact received R11 source and historical evidence outside this declared scope.

Exclusive owning obligation: Recognize the existing native footnote.entry function by identity, including lexical aliases, before the unsupported-target fallback. Evaluate supplied arguments exactly once in original order. Accept only separator/clearance/gap/indent named declarations, cast lengths and Content/string/none according to the measured surface, reject positional/unknown/wrong-type settings with actual argument spans, retain omission versus explicit none. Transport canonical footnote.entry.* values through the existing StyleChain custom channel. Do not add public Style variants or entity fields and do not repurpose constructor fields where None conflates omission with explicit suppression. False conditional ordering and unrelated targets retain their current routes.

Require source-bound assertional module RED→GREEN before runtime changes; actual PDF complete per-page words/page sizes and SVG glyph/rule geometry at unchanged0.001pt in debug/release; preserve original R8–R11 corpora and all A–H/R1–R7 language/render controls, full workspace/tests/Clippy/fmt/rustdoc, full lint and both lineage gates, resource/stress gates and received evidence. Configuration warnings and old unrelated limits remain explicit.


## Approved declarative Table alignment — 2026-10-29

### Measurement and authorization before decision

readiness-fixes-2026-10-28/table-align-before/receipt.json and
 table-align-extra-before/receipt.json under lab/results/construction/diagnostics/
retain the exact physical12/pinned64c5e8c0 binaries, HEAD, dirty input/diffstat,
UTC, source hashes and bilateral geometry/errors/effect order. The signed review
review-table-column-alignment.md SHA256
1e73466f33e416cb14541575124b16244272079ac336e04159ac89ce1bdef66e
was approved by the human as “Aprovar o contrato proposto”; receipt
lab/results/construction/diagnostics/readiness-fixes-2026-10-28/table-column-alignment-approval.json.
This gate covers exactly TableAlignment and TableElem.align plus the explicit
runtime-none rejection and unsupported-function diagnostic. It adds no other
public signature, Grid field, trait, callback, default mode or phase.

### Exclusive amendment

Identify Table by native function identity, including aliases and excluding same-name closures. Preserve the existing condition-first boundary. Evaluate the argument sequence once in source order through existing call dispatcher; share the structural classifier for align, store the validated existing Value under table.align only after validation. Preserve numbering string/none validation, prior unrelated-field behavior and lexical restoration; no function execution or parser duplication.

### Gates and bounded scope

This amendment supersedes only conflicting legacy scalar/None and name-based
Table-set clauses. General Table root reflection including .align remains
unsupported; functions, Grid column arrays, rich paints/insets, multipage spans
and PDF/UA remain negative scope. Require genuine source RED before code, GREEN
for arrays/cycle/auto/presence/aliases/late/local/condition/effects/errors/spans,
header/footer/padding/colspan and hidden/replaced Table/Cell, raw/prepared and
unchanged legacy controls. No relaxation of expected output/tolerance or cache
controls. Rebuild financial original and compare PDF/SVG, words/pages/0.001pt
and independent paint without normalization; compilation does not certify the
whole financial document. Final stable batch requires valid V15/V26, resealed
forward/reverse lineage, full warning-denying lint, twelve gates, historical
1720 flags and both original JPEG resource/timing campaigns under one job,
12GiB/High8GiB/swap0. Keep failures and unrelated readiness debt explicit.


## Approved issue8890 Figure placement — 2026-10-31

### Measurement before decision

`lab/results/construction/diagnostics/issue-8890-2026-10-31/{analysis.json,svg-geometry.json,report.md}` preserves the exact HEAD3c6b0ce7, UTC, clean/dirty state, pinned vanilla64c5e8c0 executable/source/inputs and PDF/SVG measurements. Original Figure placement is rejected in Tekt at stdlib/figure_image.rs:342-360; vanilla loses D after deferring the float. The supported Place control preserves A–E but puts its float on page3 after continuation text, so it does not certify the original trigger. Current source/owner bytes and concurrent dirty state before this amendment are preserved under `lab/results/construction/diagnostics/issue-8890-placement-2026-10-31/before/` and before.json. Geometry/presence/positions are language; queue/carrier mechanics need not copy vanilla.

The user explicitly approved the concrete public-contract proposal with “Aprovo” in this chat; approval.json binds its exact scope. This satisfies ADR-0127 for FigurePlacement and the two public fields only, with existing layout phase/default in-flow behavior retained. The prior placement scope-out is superseded only for this approved subset.

### Exclusive responsibility

Include placement in the typed Figure property filter, validate via the same pure placement cast, and transport figure.placement in the existing style chain. No early physical page/float decision or callback. Preserve unrelated set behavior and validation ordering.

### Gates and limits

L0 and scoped reseal precede real RED, code and GREEN; valid V15/V26 precede repairs. Preserve all other ownership, previous clauses/ratifications and concurrent changes. Use only /dev/shm/typst-crystalline-8890-materialization-target for this amendment's compilation/test temporaries, one job, 12GiB virtual ceiling and zero swap. This target supersedes older task-specific target paths only for the present amendment. Record state/hash/UTC around every measurement. Revalidate original and link PDF/SVG, controls and finite progress with all A–E once; page count itself is not an oracle for a known vanilla defect. No new phase/default/compatibility change beyond the approved fields. Do not suppress lint, weaken tests, copy upstream defects, commit or claim global qualification from scoped checks.


## Footnote column and lexical-numbering correction — 2026-11-01

### Measurement before decision

`lab/results/construction/diagnostics/footnote-columns-numbering-2026-11-01/{before.json.gz,baseline-build.json.gz,baseline-tekt.json.gz,baseline-vanilla.json.gz,general-before.json.gz}` binds HEAD3c6b0ce7, uncommitted tree/exact diffstat and source/L0 bytes, UTC, argv and executable SHA. Oracle commit64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17, binary22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34. Global/alias/local set is ignored at the call (H1/ref1 instead of Ha/refa); query numbering field is missing. Short standalone columns already match; long explicit columns use three product pages versus two oracle pages, and Box notes occupy the wrong column while main rows ignore note area. Existing pending queues and page_column_notes distinguish ownership, but refresh refuses columns, flow selects fixed segments on any colbreak and final flow guesses page bottom. Native physical text/coordinates and lexical values govern acceptance; buffer/match shape is mechanics. No intent is inferred from source inspection alone.

### Exclusive obligation

Transport the existing accepted string/none numbering subset for native Footnote set rules into the lexical style chain, using native identity so aliases work. Explicit call arguments retain precedence. Retain the constructor signature and existing unsupported function-numbering boundary; validate bad property types through existing diagnostics, do not add a Func carrier or execute callbacks.

This is internal convergence/restoration of existing language behavior under ADR-0127 continuous flow: no public entity/trait/signature, user mode/default, compatibility break or eval/layout phase change. Preserve the constructor's raw morphology and all #8935 identity, measurement and header replay corrections. Nucleus obligations are shared only through these full pins; each source retains its canonical sole owner. Require minimal real RED before production code, GREEN, prior14 #8935, footnote/subframe/column suites, bilingual source controls, full PDF extraction and SVG paint checks. Use only the task's exclusive /dev/shm target, one compilation job, 12GiB process limit, preserve concurrent work and do not commit/push. Global combined qualification remains separate. Any new public carrier or phase need stops at a concrete proposal for human approval.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Unblock integrated validation of the shared tree: the footnote lexical-pattern test must access ordinary Module content through the existing optional content() accessor and assert presence before traversing. Do not alter footnote implementation or Module API. This mechanical fixture correction follows the observed E0615 compiler failure.

## Declared set properties

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/set-contract-package-2026-11-24.pt-BR.md`.
This owner resolves the target, evaluates arguments once, checks them with
`00_nucleo/prompts/core/compiler/eval/rules/set/schema.md` and dispatches. A target
that is not a function fails with `expected function, found TYPE`; a function that is
not an element, a partial application included, fails with
`only element functions can be used in set rules`. Aliases of an element behave as the
element. Spread arguments are equal to written ones.

This supersedes, for every target, the fallback that warned without evaluating and the
arms that skipped unlisted names. An admitted property without effect warns
`set: ELEMENT.PROPERTY ainda não tem efeito`; nothing else is dropped. A conversion
the constructor does not support yet is treated the same way, never as an error.
Declarations take effect together, after the whole rule was admitted.

Declared here with effect: table columns, rows, fill, stroke, inset and align; block's
constructor properties; heading numbering, supplement and offset; figure kind,
supplement, numbering, placement and gap; footnote numbering. `set block(spacing:)`
declares above and below as well. A stroke declaration is stored folded over the
current one, inset and outset by side. Other owners keep their targets.
The ratified explicit rejection of alignment functions in `set table` remains an error.
A document title given as content is stored as its plain text.

## Approved shapes package

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/shapes-package-2026-11-24.pt-BR.md`.
rect, square, circle, ellipse, line, polygon, curve and box declare through their
construction owners. radius declares width and height of circle, size those of square.

## List containers (2026-11-24)

The properties of `list`, `enum` and `terms` are declared through
`compiler/stdlib/structural/lists.md`.

Approved on 2026-11-24: `00_nucleo/diagnostics/lists-package-2026-11-24.pt-BR.md`.

## Grid and table package

`set grid` carries every grid property and `set grid.cell` its fill, align, inset and stroke as raw declarations, applied when the grid is inserted. `set table` also carries the three gutters, and fill, stroke and inset given as arrays or functions.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Layout family package

`set` of `pad`, `place`, `stack`, `repeat`, `outline`, `quote`, `raw`, `figure.caption`, `pagebreak` and `linebreak` carries the declared properties of `compiler/stdlib/layout`. `set figure(outlined:)` is carried.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Get rules package

After a set rule, record its declared arguments for get rules on a level of their own, so the levels the rule pushed keep their identity; a conditional rule records only when it changed the chain. Entries are keyed `element.field` by the schema key, with no effect on any other channel. The arguments come from their one evaluation, captured through the context slot `set_args`; a rule that evaluates its arguments item by item has them evaluated again only when the syntax assigns nothing and calls no mutating method, and records nothing otherwise. A positional `text` argument records `fill` for a paint and `size` for a length; a `page` paper, named or positional, records its `width` and `height`; a positional `rotate` angle records `angle` and a positional `scale` factor records `x` and `y`; `block.spacing` records `above` and `below` unless the same rule gives them.

Approved on 2026-12-01 (“Aprovo A–D”): `00_nucleo/diagnostics/get-rules-package-2026-12-01.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch6` (ADR-0133): the tests of this unit assert the keyed messages (`Key(args)`) of the eval `bindings`, `call_dispatch` and `math` migration instead of their former English text; no production message of this unit changed. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Set rules report `UnexpectedArgument`, `UnexpectedNamedArgument`, `DuplicateArgument`, `ExpectedFound`, `Expected`, `OnlyElementFunctionsInSetRules` and the warnings `SetPropertyNoEffect` and `ParGlobalSelectionPartial`.

## Footnote reference and numbering parity (2026-12-07)

**Measurement.** Vanilla's footnote body is `FootnoteBody` = `Content | Label` and its numbering is `Numbering` = pattern | function (`lab/typst-original/crates/typst-library/src/model/footnote.rs:81`, `:86`, `:185–197`). A label body references another footnote: its marker displays the counter of the declaring footnote with the referencing note's own numbering, it steps no counter (`:175–179`) and the flow lays out no entry for it (`crates/typst-layout/src/flow/compose.rs:636`); `declaration_location` reports `referenced element should be a footnote` and `footnote cannot reference itself`, and a missing or repeated label reports the label query error (`footnote.rs:157–170`). A numbering function is applied through `counter.display_at` with the declaring location as context, for the marker and for the entry (`:150`, `:323`). At base `72ca50f2c`, `native_footnote` accepted only a content or string body and a string numbering (`01_core/src/compiler/stdlib/structural/footnote.rs:36–41`, `:48–57` at base), so `layout/flow/footnote.typ` `footnote-ref-call` and `footnote-self-ref` and `pdftags/footnote.typ` `footnote-tags-ref-to-other-footnote` failed only in Tekt with `expected content or label, found label`, and `pdftags/link.typ` `issue-7301-link-tags-empty-link-body-footnote` failed with `expected string or function, found function`; `set footnote(numbering: f)` warned that it had no effect (`01_core/src/compiler/eval/rules/set.rs:207–210` at base). Classification: the accepted body and numbering, the counter, the marker text, the entries and the errors are language semantics. Applying the numbering function in the existing runtime introspection post-pass, as equation numbering functions already are, is mechanics and changes no pipeline phase.

**Decided behavior.** `set footnote(numbering: f)` stores the function in the lexical `footnote.numbering` style (`01_core/src/compiler/eval/rules/set.rs:206`) instead of warning that it has no effect; the walk, the post-pass and layout use it as an explicit numbering function. Strings and `none` are unchanged.

Provenance: base commit `72ca50f2c` (clean tree), release product binary SHA-256 `e1b7c5a3778d3b727e22c1e326871392cb37bc89330700e4b2be4b6d02915474`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `layout/flow/*.typ`, `model/*.typ`, `pdftags/*.typ` and `introspection/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of footnote references and numbering functions without a pipeline phase change.

## Measure, columns and text parity (2026-12-08)

**Measured.** Vanilla `set super(size: 0.5em, typographic: false)` styles every later superscript (`measure(super[A B])` is `7.67pt` at `10pt`, the same as `super(size: 0.5em, typographic: false)[A B]`). Tekt warned “no effect yet” and measured `9.2pt` (the default 60 % synthesized size).

**Decided behavior.** `set super` records `size` (a length) as the custom `super.size` and `typographic` (a boolean) as the custom `super.typographic` (`01_core/src/compiler/eval/rules/set.rs:1477-1486`); `StyleChain::superscript_size` reads `super.size` (`00_nucleo/prompts/core/entities/style_chain.md`), and the layout already reads `super.typographic`. `size: auto` and `baseline` keep the “no effect yet” warning. `set figure(scope:)` keeps its “no effect yet” warning (protected by `04_wiring/tests/language_and_export_contract.rs:1608-1618`); only the constructor argument is carried (`00_nucleo/prompts/core/compiler/stdlib/figure_image.md`).

Test: `super_set_rule_carries_script_size_and_typographic_flag` (RED before, GREEN after).

Provenance: base commit `a2449c152` (detached) plus this package's uncommitted changes (working tree of 2026-12-08); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from the base commit and from that working tree.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of layout without a pipeline phase change.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Vanilla `typst-library/src/text/smallcaps.rs:44-55` declares `SmallcapsElem { all: bool = false, body }`; `typst-layout/src/rules.rs:659-661` turns it into `TextElem::smallcaps` `All`/`Minuscules`, and `typst-library/src/text/mod.rs:1431-1435` enables `smcp` and, for `All`, `c2sc`. `repr(smallcaps(all: true)[x].all)` is `true`, `smallcaps[x].has("all")` is `false`, and `#set smallcaps(all: true)` reaches every later smallcaps.

`#set smallcaps(all: bool)` records `smallcaps.all` in the style chain instead of the `has no effect yet` warning.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## PDF element set rules (2026-12-10)

**Measured.** In the pinned vanilla `pdf` and `format.pdf` are the same element: `#set pdf(..)`, `#set format.pdf(..)`, an alias and spread arguments all declare `pages`, `standard`, `tagged` and `pretty` (`lab/typst-original/crates/typst-pdf/src/format.rs:102-349`, `:835-872`), and export resolves them after the caller options (`typst-pdf/src/lib.rs:95-150`). At base `a080da2b7` the arm at `01_core/src/compiler/eval/rules/set.rs:642-644` recognized the target by the spelling `format.pdf`. `#set pdf(standard: "ua-1")` therefore reached the generic fallback, warned `pdf.standard has no effect yet` and exported a PDF without the PDF/UA marker and without its validation; invalid values, conflicts and unknown names were accepted. Of 46 option probes compared by exit code, messages, positions, header version, page count, tagging and profile markers, 5 agreed with vanilla through `pdf` and 33 through `format.pdf`. The suite had 88 sections that vanilla rejects with `missing document title` and Tekt accepted. Classification: the accepted spelling, the declared options and the errors are language; the spelling comparison was mechanics and contradicted the pinned `format-native-identity` nucleus.

**Decided behavior.** The PDF arm selects the target by its `FuncRepr::Format(FormatElementKind::Pdf, _)` identity, never by spelling, as the HTML arm does. It evaluates the arguments once, so spread arguments equal written ones, and checks `pages`, `standard`, `tagged` and `pretty` in the element's declaration order, the last occurrence of a name winning. The first remaining argument is an unexpected argument reported at its own position. All declarations take effect together in the existing `format.pdf.*` style keys, after the whole rule was admitted. Accepted values, diagnostics, normalization of `standard`, root and container boundaries, option precedence and export stay with their owners. `pages`, `tagged` and `pretty` take effect through `pdf` because it is the same element; keeping them as ignored declarations would split one element in two.

**Result.** Both names agree on 40 of the 46 probes. In the 3,829 suite sections, 114 leave the accepted-only-by-Tekt class (196 to 82): 95 report vanilla's message and 19 stop at the missing title while vanilla reports another PDF/UA error first. With a document title, the 137 sections that set PDF options show no regression, and those 19 checks, with one spot colorant check, remain accepted: they belong to the exporter and are not part of this package.

**Limits.** The six remaining probe differences keep their previous results: three combined-option errors and the container error carry no position, one of those combined errors also omits the page-range warning, reading `pdf.standard` in a context fails, and a `show` rule of an element that sets PDF options is rejected as nested. A selection that matches no page still writes a PDF without pages where vanilla writes one blank page, as `format.pdf(pages:)` and `--pages` already did; the exporter owns it. This adds option resolution, not PDF/A or PDF/UA structural conformity.

Tests: `pdf_element_declares_the_same_options_as_format_pdf`, `pdf_element_is_selected_by_identity`, `pdf_element_rejects_invalid_options` and `pdf_element_accepts_spread_options` in `01_core/src/compiler/eval/rules.rs`, and the binary controls of `04_wiring/tests/format_pdf_standard.rs`.

Provenance: base commit `a080da2b7` in a clean detached worktree, release binary SHA-256 prefix `7aa491d0857409e9`, probes at 2026-12-10T22:07:50Z; pinned vanilla SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`.

Approved on 2026-12-10 (“Sim, começar”): the document PDF standard takes effect on export, a vanilla-parity change of the default product behavior without a pipeline phase change.

## Option contents (2026-12-11)

**What must hold.** `#set math.equation` and `#set par.line` checks a `numbering` pattern with `check_numbering_pattern` (`compiler/stdlib/numbering.md`, same date, with the measurement) at the span of the value, and reports `InvalidNumberingPattern` before applying anything from that option.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of option contents; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

## Cited entries and unnumbered title (2026-12-11)

`#set bibliography(full: ..)` pushes the checked boolean as `bibliography.full`, which the layout of the bibliography reads (`00_nucleo/prompts/core/compiler/layout/bibliography.md` (same section, with the measurement)), and no longer warns that it has no effect. The other options of the element keep the warning. Inside a show-set rule the same declaration applies to the matched bibliography.

Approval: granted by the owner on 2026-12-11, including the new `full` field of `BibliographyElem`.

## `par.first-line-indent` has an effect (2026-12-12)

`set par(first-line-indent: …)` is validated by the schema as before and
recorded as its declaration. `00_nucleo/prompts/core/compiler/layout/paragraph_indent.md`
now applies that declaration, so the `par` arm accepts the property without the
SetPropertyNoEffect warning. Properties without a consumer, such as
`justification-limits`, keep the warning. The eval test
`eval_set_par_known_target_com_leading_passo_134` documents the warning with
`justification-limits` and asserts that `first-line-indent` no longer warns.

## Document format outside the bundle target (2026-12-14)

**What must hold.** Outside the bundle target, `set document(..)` with a `format` argument fails with `DocumentFormatOnlyInBundle` (`setting the document format is only supported in the bundle target`) at the set rule's span, as vanilla does (`typst-realize/src/lib.rs:621-628`); it previously warned that the declaration was ignored. In the bundle target nothing changes. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/mod.md` (section “Page rules and page breaks inside containers”).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of page rules and page breaks inside containers; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Document set rules inside containers (2026-12-17)

**What must hold.** A `set document(..)` that applies with at least one argument writes the private custom style `document.set.rule` with the rule's span (`Value::Int` of the raw span), so that the realization can find the rule inside a container; `document_info` is filled as before. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/realize/mod.md` (section of the same date).

Approved on 2026-12-17 (“Pacote A (document)”): vanilla-parity correction of document set rules inside containers; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Raw syntax and theme files (2026-12-17)

**What must hold.** `set raw(theme:)` loads the theme through `raw_theme_source` and writes `raw.theme` (the given value) and `raw.theme.data` (the bytes, or `none`); `set raw(syntaxes:)` loads the syntaxes through `raw_syntax_sources` and appends them to the `raw.syntaxes` (values) and `raw.syntaxes.data` (bytes) arrays already in the chain, so successive rules fold. `raw.syntaxes` no longer warns that it has no effect. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/stdlib/structural/markup.md` (section of the same date).

Approved on 2026-12-17 (“B1 completo”): vanilla-parity correction of raw syntax and theme files, reversing the earlier refusal of theme files; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

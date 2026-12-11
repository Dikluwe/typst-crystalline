# L0 — compiler/eval/operators/equality
Hash do Código: 653d3477

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/introspection/content-snapshot.toml sha256:d9b2ab50748dec1246d8a55c0b702fa2ee5e23dd737bedf3689e6c9f0297ac29
- 00_nucleo/prompts/_nuclei/selectors/format-native-identity.toml sha256:a933254df6e90a505910759d443fe8b06f2646e2d4a9949bc179326fc9c5c329
- 00_nucleo/prompts/_nuclei/selectors/native-bare-identity.toml sha256:7e7373acce2b00247d18b9c5ea1b9d53833275997cd2c304e9d919d2cce10648

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/eval/operators/equality.rs`
**Governance:** ADR-0107, ADR-0108, ADR-0127, ADR-0129, ADR-0130.

## Source evidence

The current exclusive consumer defines the following owned boundaries:

- `01_core/src/compiler/eval/operators/equality.rs:21` — `fn apply_binary`.
- `01_core/src/compiler/eval/operators/equality.rs:91` — `fn value_eq`.
- `01_core/src/compiler/eval/operators/equality.rs:103` — `fn values_eq`.
- `01_core/src/compiler/eval/operators/equality.rs:138` — `fn selector_contains_element`.
- `01_core/src/compiler/eval/operators/equality.rs:163` — `fn selectors_eq`.
- `01_core/src/compiler/eval/operators/equality.rs:203` — `fn counter_keys_eq`.
- `01_core/src/compiler/eval/operators/equality.rs:210` — `type ContentFields =`.
- `01_core/src/compiler/eval/operators/equality.rs:213` — `fn raw_content_fields`.
- `01_core/src/compiler/eval/operators/equality.rs:226` — `fn content_values_eq`.

Prior source readings supporting these clauses (snapshot provenance is
retained in the assigned history diagnostic, not asserted as a fresh measurement):

- `foundations/content/raw.rs:354–361`.
- `foundations/selector.rs:75-81`.
- `foundations/value.rs:295-299`.
- `introspection/counter.rs:243,256`.

## Contract

Own Eq/Neq/In/NotIn, values_eq and value_eq. This is language equality, not
derived Rust PartialEq or ObservationEq. Coerce Int/Float and Int/Decimal
recursively, including array/dictionary values; Int/Decimal is exact and
Decimal/Float never coerces. Approved on 2026-11-24:
`00_nucleo/diagnostics/value-comparison-package-2026-11-24.pt-BR.md`. Containers preserve their existing key/cardinality
comparison; raw Content uses morph_canon and ignores baked render style while
retaining semantic morphology. Version compares all components with zero padding.
Length equals Relative only with zero relative component; Ratio equals Relative
only with zero absolute component and |rel-ratio| < 1e-9. Other existing families
retain their derived fallback. Neq is the negation of the same relation, with no
separate formula; NaN operands are unequal to everything, themselves included.

For any comparison involving LocatedContent Some, use the pinned snapshot
contract: compare canonical element function and linguistic field sets excluding
label; recursively compare values. For raw/None counterparts use only their
explicitly projected fields, without filling defaults. Field insertion order,
Location and carrier discriminant do not determine this equality. Different
field sets differ; raw is neither automatically equal nor automatically unequal
to its realized counterpart. Keep raw/raw and None fallback unchanged.

Selector::Element compares canonical Func using current function equality and
the ordered filter sequence by name position and recursive values_eq. Empty
group differs from bare Kind; aliases retain identity; NaN filters remain
nonreflexive. Propagate through nested containers and selector compositions,
preserving antecedent comparison for pairs without Element. Counter keys with
Element use the same recursive selector relation, including field order. Do not
exclude Int/Float-equal pairs by structural hash bucket or shortcut with Arc
identity. Before compares base/end/inclusive recursively; After compares
base/start/inclusive; distinct variants differ, with no document query.

Membership uses this same relation for array elements; string-in-dictionary
tests key existence and string-in-string tests substring presence. NotIn negates
these supported combinations. Unsupported combinations use the canonical
quoted-operator diagnostic. Do not modify public PartialEq/Hash, morph_canon or
the content IR to achieve language equality.

## Ratified bare table.cell selector

### Evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree;
`lab/results/construction/diagnostics/math-residuos-table-cell-2026-10-06/{before,table-additional-before,table-aliases-before}.json.gz`
retains UTC/diffstat/inputs/commands/source-executable hashes. Historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`: selector(table.cell) gives cell,
where() cell.where(:), equality false, query/counter reject nonlocatable cell.
Real CodeBlock alias preserves results. Earlier document-only alias was unavailable
to expression eval, no positive-alias proof; table-aliases-before corrects fixture.

Pinned selector.rs:309–321 distinguishes dict None/Some; :421–450 separately
validates locatability. Tekt selector.rs:34–37 represents only present Element
group; foundations/selector.rs:69–77,348–354 omits native cell; other limits/hashes
in d08-owner-audit.json. Form/identity/query rejection are language; closed new
carrier is chosen mechanics. Source makes distinction explicit, no inferred
intent solely from output. Inference: variant suffices for selection/locatability
slice, refuted by public no-group/identity case not representable. No presumed
Cell realization correction.

### Approval and current equality contract

Human `confirmo` receipt on2026-10-06:
`lab/history/construction/records/00_nucleo/materialization/table-cell-selector-aprovacao-2026-10-06.json`,
UTC `2026-10-06T22:36:30.591466+00:00`, manifest
`f80f85c4ac3ab747d20d98ef3f5758c59727bcf5f5d762082660099aef4dcc9c`.
Earlier proposal gate is satisfied for D08A only.

Extend selector_contains_element to NativeElement recursively. Two NativeElement
leaves compare actual static native function identity fn_addr_eq, preserving
aliases sharing native and distinguishing homonymous functions. NativeElement
differs from empty-group Element. Change no Func/Value PartialEq-Hash or legacy
branches without new leaf. Counter keys/Value::Selector use same language
relation; exclude no pairs by mechanics hash/name. Test language alias,
differently named Rust alias and different function named cell.

D08A covers only carrier/construction/repr/equality/composition/locatability.
D08B's direct show/body-fields/explicit-implicit preparation/positions/padding/
spans/header-footer/lexical scope requires measured own L0/gate for public-phase
change; D08A approval authorizes none of it. Hide no negative or claim universal
parity. Atomic approved set, language tests/valid RED before code/static safe
Rust,1:1/V26 before manifest-owner-only reseal; build/core/lint without errors.
Revalidate bare/where/alias/equality true-false/direct-composed query-counter/
homonym/partial-closure, preserving D05/D07/query.

## sRGB language equality after component preservation

### Evidence before decision

HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree;
`lab/results/construction/diagnostics/limites-cor-2026-10-13/equality-before.json.gz`
retains sources/L0/UTC/status/diffstat/binary hashes. Historical pin9f2b6e871
compares rgb(50%,0%,0%) with rgb("#800000") equal, including arrays/dictionaries/
in-not-in/alpha. Tekt differs after correctly preserving f32. Distinct-byte,
LinearRgb/different-space controls stay false. Upstream visualize/color.rs:2064–2083
compares four Rgb u8 components; :1780–1783 uses `(x * 255).round() as u8`, not
hex ties-even.90.5/255 witness keeps to-hex #5a0000 but equals rgb(91,0,0),
not rgb(90,0,0). equality-tie-before.json retained in evidence.json.gz.

### Exclusive projection and acceptance

==/!=/membership are language observables unlike structural Rust equality.
Continuous internal ADR-0127: change no public signature/PartialEq-Hash/components/
serialization/phase/default. Refine only Srgb/Srgb Value::Color pair in values_eq:
compare r/g/b/alpha after measured u8 projection, ties-away-from-zero round, not
to_srgb/to_hex ties-even. Existing recursion propagates to containers/operators.
Keep other spaces/heterogeneous pairs/structural identities. Tests first:
RGB/alpha/tie positives; channel/alpha/different-space/LinearRgb negatives;
==/!=/in/not-in/arrays/dictionaries. Show structural PartialEq may stay false.
RED/GREEN/build/seals/bilateral probes without normalization. Certify neither
Luma/spot nor all equality consumers.

## Styled child equality in this operator

### Evidence before decision

`lab/results/construction/diagnostics/text-styled-equality-2026-10-17/before-corrected-measurement.json.gz`
records24 pairs/48 invocations/17 divergences, HEAD
`06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/UTC/status/
diffstat/source-binary hashes. Historical pin9f2b6e871 content/mod.rs:779–782
compares StyledElem child only; :376–385 coalesces adjacent Styled on nonempty
map. Tekt morph_canon then structural PartialEq still observes Styles. Complete
text-size transport exposes two true→false regressions, relative-zero/affine-
absolute-part, while pin stays true. Declared-value equality cannot be inferred.
Initial corpus had two nested bodies as literal markup and missing calc.nan,
invalid RED for those cases. Corrected run uses call expressions/float("nan"),
all24 execute.

### Current private comparison projection

Only raw Content paths in Eq/Neq, recursive values_eq and raw/None fallback in
content_values_eq use private content_language_eq. First keep existing morph_canon;
then create ephemeral comparison-only projection: Styled retains variant/child,
coalesces only directly adjacent Styled and replaces only its map with empty
Styles. Other nodes retained completely with bottom-up visited children.
Passthrough returns whole node, no neutral default/V16 suppression/Arc identity.

Never render/store in Value-Engine/publish as morph_canon/use for Hash-ObservationEq-
termination this empty projection. No second size/fake scalar/all-wrapper erasure.
Do not morph_canon it again: wrapper versus plain stays distinct. Strong/Emph/
Heading/body/field distinctions retain identity. Rust PartialEq/public morph_canon
stay; structural Styles comparison elsewhere allowed. Snapshot Some/fields/labels/
other-value coercions keep prior contract.

Propagate relation to arrays/dicts/membership/!=. Ignoring discarded style NaN
never makes Float NaN reflexive. Preserve first Source origin; evaluate no
argument/body/style function. Internal continuous ADR-0127, no new signature/
field/Rust compatibility/product-default/phase. Historical custom-only morph_canon
transparency is neither changed nor universally certified.

### Acceptance and limits

Six functional tests first: styles versus structural equality, wrapper coalescing,
nominal-node/Sequence children, containers/operators, negatives, Source/NaN.
Require RED→GREEN/all24 matching pairs/no formerly matching regression. Revalidate
text-size corpus/Par-Box/RG1 preserving intentional equality corrections. Full
suite/build/Clippy -D warnings/-D unfulfilled_lint_expectations/Rustdoc -D warnings/
four indexes/fmt/diff/strict-reverse lineage/differential SARIF under 12 GiB/
MemoryHigh 10 GiB/zero swap/jobs1. No commit/push/merge/release; not all Content
certified resolved.

## Closed selector decisions and measured admission

### Evidence before decision

`lab/results/v16-corrections-2026-10-19/batch-c/agents/selectors/oracle-probes.json`
records the verified oracle commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`,
tree, binary SHA-256, recipe receipt, UTC, HEAD and exact working-tree diffstat.
`source-evidence.json` beside it freezes the consulted source. Upstream
`lab/typst-original/crates/typst-library/src/foundations/selector.rs:108-124`
defines literal/regex validation, :178-194 accepts Selector for logical operands,
:204-241 and :285-297 use LocatableSelector for contextual boundaries, :354-364
casts element functions by identity and :421-450 separately validates locatability.
These are language admission/equality/selection obligations, not required storage
or function-pointer mechanics. Successful eval of a show expression records
construction only, not realization; actual selection requires a compile probe.

The local adapter at `01_core/src/compiler/eval/bindings/value_methods/selector.rs:20-40`
only admits heading/figure; the constructor at
`01_core/src/compiler/stdlib/foundations/selector.rs:34-91` admits other element
identities and preserves a separate Tekt String-to-Kind extension. Current-pin
probes refute treating the adapter's refusal as intentional language behavior.
Native page equality is true against an alias and false against page.where().
The catalogue admits engine-native page/op; the old equality address accessor
excludes this ABI. The native matcher exits on engine ABI before causal descent.
Inference: existing representations suffice for these corrections; a case
requiring new public identity or phase would refute that bounded inference.

### Format-witness evidence before identity refinement

`01_core/src/compiler/stdlib/format.rs:95-153` attaches five distinct private
FormatElementKind witnesses to a shared native_format callback in the existing
factory. Func::native_fn_addr erases this distinction; Func PartialEq intentionally
retains name compatibility. `oracle-format-probes.json` in the selector evidence
records current-pin bundle+html feature probes: pdf/svg, svg/png and html/bundle
selectors differ; cloned pdf alias equals pdf; bare pdf differs from pdf.where().
These are language identity observations, corroborated by the pinned
format-native-identity nucleus's explicit typed-witness obligation, not a demand
to change public Rust equality. Preserve the factory, namespace, dispatch and
feature gates. Tests obtain all five actual factory functions, compare their full
pair matrix, cloned aliases and both Format/ordinary-Native directions using the
same callback and name. Change no public Func/Value Eq/Hash. The selected identity
relation closes both FuncRepr axes as well as both QuerySelector axes; new
representations cannot silently inherit pointer-only identity.

### Owned closed relation and acceptance

Keep the early legacy relation when neither selector contains an element leaf.
Close both nominal QuerySelector axes at the actual pair decision. Same-constructor
families retain ordered recursive comparisons and inclusive flags; different
constructors are unequal. Legacy same-leaf pairs are unreachable after the early
return, but explicitly handled with their existing relation. No wildcard may
absorb a future selector variant on either axis.

Bare native identities compare the actual typed callback within each existing ABI:
Native uses its plain callback; Format retains both its nominal kind and plain
callback; NativeWithEngine uses its own engine callback. Format and ordinary
Native differ even if their callback and public Func equality coincide.
Different ABIs differ; no erased address cast, function name, Arc shortcut, or
change to Func/Value PartialEq/Hash. Unsupported non-native representations remain
unequal here. The catalogue currently admits an Element named raw.line before
its typed-native checks; this is an existing dynamic identity debt, not evidence
that name-only admission proves native identity. Keep this limitation visible;
this correction certifies the two native ABIs only. Preserve bare versus
present-empty filter groups, recursive Int/Float equality and NaN nonreflexivity.
Tests cover engine-native page aliases/homonyms/cross-ABI controls and propagation
through compositions, arrays and CounterKey, plus ordered filter/inclusive flags.
Both tuple axes require independent future-variant structural witnesses.

### Structural and integration gates

L0 first and restricted reseal precede Rust changes. Preservation controls pass
before/after; semantic corrections require real failing tests before code. A real
copied-workspace enum extension must produce attributable E0004 at every selected
closed match after repair, including both pair axes; use no stubs. Keep V19 groups
visible and review their semantic domains. No suppression, scan/severity/exclusion
change or equivalent open fallback hidden in another syntax. Validate full tests,
paths, direct/reverse lineage, V15/V26, build, all-target Clippy, fmt, Rustdoc and
exact SARIF delta. Preserve all earlier contracts and separately reported debts.


## Approved Figure/Grid kind repair (2026-10-19)

### Measurement and classification before decision

The frozen proposal at baseline `731f0ffdf4c7c152f590551e72ff63f7bd85ef85` in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, its `agents/contracts/design.md`, `agents/contracts/semantic-partition.json`, and `agents/counter/design.md` bind measurements and full source/oracle provenance. The oracle for this measurement was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Constructor inference loses typed identity and lexical occurrence styles; semantic inspection and final supplement need separate phases. These are language semantics and causal effects, not a requirement for upstream Rust mechanics. The human explicitly approved the exact public carriers, phase changes and compatibility migration in the current session under ADR-0127.

### Exclusive responsibility

Figure-owned kind field filter comparison uses exact FigureKind identity, including Element selector ordered field groups and nested Where/And/Or. Identify the Figure constructor by typed function pointer, never name. Generic Func equality and non-Figure field equality remain unchanged; typed element aliases are equal despite diagnostic names, homonyms unequal. Keep morphological language equality separate from causal carrier equality.

### Acceptance and boundaries

Require functional RED→GREEN, frozen kind/set/show-set/supplement/hidden-parent cases, alias/homonym and field snapshots, full build/tests, paths, strict forward/reverse lineage, V15/V26 and differential lint. No suppressions, opaque catchall, fake neutral child or weakened assertion. Caption omission/none, complete caption synthesis, supplement-dependent preview selection, complete function-number formatting, HTML implicit captions/references, Dynamic field enumeration, and mixed Table header/ordinary-cell supplemental target order remain explicit bounded debts.

## Opaque Context comparison

### Evidence before decision

At baseline HEAD `4382891f0d5f0839669597cb5c90a98f24cfb8bd`, the immutable
29-expression receipt
`lab/results/v16-corrections-2026-10-19/batch-g/agents/core/equality-probes/receipt.json`
SHA-256 c03c9e8653b09d21fe0cd55ada2a920e6820b2efcf5a06a77454eca896b128a6
records current pinned oracle commit/tree/executable, product build4,
source/commands/UTC and unchanged binaries/sources. Context aliases and
independently created Contexts compare equal in the language, including distinct
bodies/captured environments, while the measured raw product comparison falls
through false. Unlike Context/body/empty pairs remain unequal.

`context-intent-probes/receipt.json` beside it, SHA-256
3523208ad9be23fcc87960083db10fa7a1805910b758cdb44de83f2eb42fb86c,
confirms explicit parentheses/assignments, empty fields and content type;
opaque panic bodies do not execute. A separate document renders AB in both
binaries while metadata records equality true/false. Pinned ContextElem
`foundations/context.rs:63–87` deliberately hides its required func field and
executes it later with insertion context; `typst-macros/src/elem.rs:393–425`
excludes internal fields, and `foundations/content/raw.rs:354–361` compares
exposed fields. Language documentation `docs/content/reference/language/context.typ:11,23–36`
explicitly states created Context content is opaque and may execute zero, one
or multiple times at insertion. It does not explicitly prescribe every equality
result; the narrower inference is that hidden closure/result is not linguistic
morphology. A source requirement exposing Context identity/function/output as
an equality field would refute this inference. Detailed source review is in
`lab/results/v16-corrections-2026-10-19/batch-g/agents/core/context-intent-review.md`;
complete pre-change owner/source hashes are in language-equality-before.json.gz
in the same evidence directory.

### Exclusive private comparison responsibility

Only this owner's ephemeral comparison projection is refined: after existing
morphology, nominal ContextBlock contributes its opaque Context kind without
private id/closure as language fields. Keep the existing comparison-only Styled
map removal/coalescing policy. A private local ContextBlock representative may
retain the original unevaluated Func and substitute only an irrelevant
comparison id. Never replace it with Empty, text, another kind or an evaluated
result. Original content/IDs/closures remain unchanged. Mechanical Content and
ContextBlock Eq/Hash retain their owned id rule. Language equality does not
control query membership, allocation, observation, caching or emission deduplication.

Traverse effective comparison bodies, including immediate bodies beneath Source
and Located whose callback root can be suppressed by the bottom-up mapper,
Sequence, Styled, Title and HtmlFrame. Retain Source/ShowRecipe/Located
transparency and Realized.visual; never compare Realized.original as emitted
morphology or execute recipes. Preserve the static mapper protocol and semantic
node distinctions; change no generic traversal or public morph_canon. Arrays,
dictionaries and Eq/Neq/In/NotIn share the existing recursive relation.

No projection or fabricated id escapes into Engine, Value, source, original or
rendered content, public morph_canon, Hash, ObservationEq, termination, registry/
locator or snapshot payload. No closure/style function executes. No blanket
all-content equality or Arc shortcut is permitted. Preserve the complete Some
snapshot field-set relation, label exclusion, None fallback, Figure kind identity
and selector/filter comparisons. Nested content field values retain existing
recursive equality; erase no snapshot field or presence distinction.

### Acceptance and limits

Require functional RED→GREEN for distinct raw Contexts, explicit-parenthesis
source equivalents, suppressed carrier roots, nominal containers, arrays/
dictionaries/operators and nonexecution. Original ids/Func Arcs, public morphology
and both actual AB emissions remain unchanged. Unlike-kind/empty/body/Float NaN
negatives and unequal snapshot field sets remain; matching fields ignore label/
Location while preserving Some/None semantics. Existing Styled/Figure/snapshot
tests remain binding. Replay fixed oracle expressions and rendered/query source
against a provenance-bound candidate; mechanical id tests do not replace the
language corpus.

This is ADR-0127 continuous parity in the existing comparison phase, with no
public signature/entity/trait/default/compatibility change. L0-first
implementation, actual RED→GREEN, relevant enum-evolution witnesses, full
validation, paths and graph-valid bilateral resealing remain required. No broad
equality/hash rewrite, suppression or complete Content parity claim follows.

## Get rules package

Language equality compares strokes by the components they give, not by how they were built or by their layout overhang; when either side gives no components, all components are compared. Arguments are equal when their positional values and their named values, in order, are equal; spans are not part of them.

Approved on 2026-12-01 (“Aprovo A–D”): `00_nucleo/diagnostics/get-rules-package-2026-12-01.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

`apply_binary` returns a keyed `Message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/eval/operators/equality.rs:60-80` had no regex arm for `in`. Vanilla `lab/typst-original/crates/typst-library/src/foundations/ops.rs:563` tests a regex against a string. Probe: `#test(regex("\\d") in "1234f", true)` (suite `foundations/str.typ:string-contains`).

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** `regex in string` and `regex not in string` test for a match.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla compares elements by their fields; `state.update` exposes only `key`, its update is internal (`lab/typst-original/crates/typst-library/src/introspection/state.rs:393-402`). Measured: `state("hello").update("world") == state("hello").update("world")` and `== state("hello").update("other")` are both `true`, a different key is `false`. Crystalline returned `false` for every pair (`01_core/src/entities/content/equality.rs:222-224`), failing `scripting/return.typ:return-no-discard`.

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** Language equality compares two state updates (also inside `Source`/`Located` roots) by key only; the Rust `PartialEq` stays untouched. RED-first test: `script_evaluation_state_update_equality`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla compares stroke paints as colors (`visualize/stroke.typ:stroke-repr`: `stroke(red) == stroke(eval(repr(stroke(red))))`). Crystalline `stroke_eq` (`01_core/src/compiler/eval/operators/equality.rs:1082-1103` at the base) compared paints with Rust equality, so a color rebuilt from its `repr` was unequal even though `red == rgb("#ff4136")` holds.

**Decided behavior.** Solid paints of two strokes compare with the language color equality of `values_eq`; other paints and components keep the existing comparison. RED-first test: `stroke_paint_compares_like_a_color`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Field and context parity (2026-12-05)

Measured before deciding at clean HEAD `8430de9c284709709931cd4c11a600ccf59110df` (release product binary built from that tree, 2026-12-05) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (binary SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), running the upstream suite sections with the standard test preamble. Vanilla content equality compares element fields only; the label and spans are not fields (`crates/typst-library/src/foundations/content/raw.rs:354–361`). `model/heading.typ:heading-trailing-whitespace` failed only in Tekt (`heading(...) != label("a")`), and `foundations/content.typ:content-spanned-field-equality` found `heading(supplement: [A])[B] == heading(supplement: [C])[B]` in Tekt because the comparison projection dropped the constructor styles that carry heading fields. The projection now replaces a label wrapper by its body, and two constructor headings additionally compare their constructor fields (all `heading.*` constructor entries except the marker) with language equality, so spans stay ignored.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element fields and context.


## Shape field and block stroke parity (2026-12-08)

Measurement: at HEAD `4d4a2d50d` (clean tree) the base release binary and the vanilla oracle `lab/typst-original/target/release/typst` (pin in `lab/parity/vanilla.json`) ran every section of visualize/*.typ, layout/container.typ, styling/*.typ, layout/flow/*.typ and layout/table.typ with the shared test preamble. Only `visualize/stroke.typ` `stroke-fields-complex` (`shape does not have field "stroke"`) and `styling/show.typ` `show-selector-where` (`unexpected key "left"`) differed among the sections this package concerns. Base `equality.rs:1132` compared only `dash`; a stroke with `4em` and one with `40pt` in the same entry would compare their point parts only. Vanilla compares the declared `Length` values.

What must hold: when dash is specified, equality also compares `dash_em`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of shape fields and block strokes without a pipeline phase change.

## Measure, columns and text parity (2026-12-08)

**Measured.** Vanilla compares metadata by its value (`metadata("revoke") == metadata("revoke")` is `true`, also inside a show rule; `par-show-styles` relies on it). In Tekt the Rust equality of `Metadata` is documented as always unequal (`00_nucleo/prompts/core/entities/content/equality.md`), so `content_language_eq` (`01_core/src/compiler/eval/operators/equality.rs:165`) returned `false` for `revoke == revoke` once the value was wrapped in its source span.

**Decided behavior.** The language equality compares two metadata roots (through source and location wrappers) by `values_eq` of their values, like the existing state-update root case (`equality.rs:206-224`). The Rust `PartialEq` is unchanged.

Test: `metadata_compares_by_its_value_across_occurrences` (RED before, GREEN after).

Provenance: base commit `a2449c152` (detached) plus this package's uncommitted changes (working tree of 2026-12-08); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from the base commit and from that working tree.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of layout without a pipeline phase change.

## Nested metadata and state equality (2026-12-11)

**Measured.** Base `25fb9507b` against the pinned vanilla (`lab/parity/vanilla.json`): `box[#metadata(1)] == box[#metadata(1)]`, `[a #metadata(1)] == [a #metadata(1.0)]`, `box[#state("x", 1)] == box[#state("x", 1)]` and `box[#state("x").update(1)] == box[#state("x").update(2)]` are `true` in vanilla and `false` in Tekt; `box[#metadata(1)] == box[#metadata(2)]`, `box[#state("x", 1)] == box[#state("x", 2)]`, `box[#state("x").update(1)] == box[#state("y").update(1)]` and `box[#metadata(1)] == box[]` are `false` in both. Vanilla compares these elements by their fields (`lab/typst-original/crates/typst-library/src/introspection/metadata.rs:23-28`); `content_language_eq` (`01_core/src/compiler/eval/operators/equality.rs:165`) compared them by value only at the root (`:218-224`) and fell back to the Rust equality inside other content, where they are never equal.

**What must hold.** Inside compared content, metadata compares by `values_eq` of its value, a state by its key and `values_eq` of its initial value, and a state update by its key, as the root cases already do. The rest of each tree keeps the existing comparison. The Rust `PartialEq` is unchanged. `content_language_eq` is visible within the crate so that the show rule fixed point (`00_nucleo/prompts/core/compiler/eval/show_rule_termination.md`, same date) uses the same equality.

Test: `nested_metadata_and_state_compare_by_their_fields` (RED before, GREEN after).

Approved on 2026-12-11 (“Aprovar e commitar”): vanilla-parity correction of content equality without a pipeline phase change.

# L0 — Shell CLI semantic content projection
Hash do Código: 43789aa1

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/semantic/content.rs`


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/caption-projection.toml sha256:b57c37587932a65caedce0b0df5691463ad336b90126a978ea88a7c369432738
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/introspection/content-snapshot.toml sha256:d9b2ab50748dec1246d8a55c0b702fa2ee5e23dd737bedf3689e6c9f0297ac29
- 00_nucleo/prompts/_nuclei/math-attach-slot-presence.toml sha256:cf64af6ef56faaa1ba19fa32ec6c134dc3f4f16a4a74fde21eca40259cf3b6ba
- 00_nucleo/prompts/_nuclei/math/equation-constructor-origin.toml sha256:947456f05619642c93f67721453e4ad5577557679dbc422a20a48f397ae97ded
- 00_nucleo/prompts/_nuclei/math/matrix-morphology.toml sha256:dced4bcb1e45b09423bb3b9739af4da3cd440d500d6a620e08e13219236d1735
- 00_nucleo/prompts/_nuclei/raw-field-presence.toml sha256:93054c60b918734522155fc8d1140982c656478ffccbc1ce55b14911309e1a5c
- 00_nucleo/prompts/_nuclei/smartquote-semantics.toml sha256:d92a80d952b2cb79d90b96a75a0387cfde2da24f2fd41327de8ab0e647a97f8c
- 00_nucleo/prompts/_nuclei/table/cell-presence.toml sha256:f7d3050154813e1ea46c26e235383ae337781a4b28d10ef3248f6eaec96ce221
- 00_nucleo/prompts/_nuclei/table/cell-realization.toml sha256:2b9e828f5e0d958f4328d98a35320ba2ea321997e541e6ab90520d2e8811e7bf

## Ownership and boundary

This owner holds the projection of `Content` into `SemanticValue`: `content_to_semantic`, `content_semantic_func_name`, `figure_caption_to_semantic` and `is_equation_constructor_content`, with the end-to-end content serialization regressions that exercise them through `serialize_eval` and `serialize_query`. This prompt was split out of `00_nucleo/prompts/shell/cli.md` by the atomization below; the root owner keeps the command tree, parsing, intent dispatch and the clauses that span units. Clauses moved here keep their wording and their evidence.

## Snapshot and legacy projection

LocatedContent with fields present uses its authoritative ordered snapshot recursively, adding func with the element's public name. It must not synthesize extra render fields, fall back field-by-field, leak selector metadata as an explicit label, or serialize locations. Absent snapshots and raw Content use the existing legacy public projection; an incomplete legacy fallback is not a promise to expose every element's complete language fields.

Legacy Content projection preserves func and its public recursive fields. Label wrappers add the public label notation only to the projected object. Important cases:

- Text: text; Sequence/MathSeq: children; Paragraph/SmallCaps: body; ordinary Styled: child and styles.
- Heading: level and depth equal level, offset 0, numbering null, supplement obtained from the core heading-language owner with None, outlined, bookmarked as bool or auto, hanging-indent auto, and body. Do not duplicate the English supplement table or infer another locale without a style chain.
- Figure: body, alt null, placement null, scope column, kind (default image), caption, supplement, numbering 1, gap 0.65em, outlined true and its kind-specific counter repr. Caption includes separator content `: `, body, kind, supplement, numbering and counter. Preserve the existing Figure/Table/Listing supplement selection.
- Equation: block, numbering null, number-align end + horizon, supplement Equation, alt null and body.
- MathAttach: func attach, base plus public t/b/tl/bl slots. Primary t/b use the corresponding right slot only when Omitted; ExplicitNone blocks fallback and serializes null; Present serializes even empty content. Omitted fields are absent, not null. Do not infer omission from empty content or collapse it with explicit none.
- Shape: its rect/ellipse/line/polygon func, width/height as auto or serialized lengths, fill and optional stroke. MathText has func text; MathIdent has func symbol.
- Metadata: value; Quote: block/quotes/body/nullable attribution. Other legacy elements expose the current body fallback only when available.

Heading supplement policy belongs to its L1 owner, not an English successor literal in L2. The pinned content-snapshot and math-slot nuclei remain authoritative; this prompt must not weaken them to bless legacy fallback gaps.

## Exhaustive content projection boundaries

At clean HEAD `5e1a01066b9eef0eb3c478e8b49e15e1da15b0b9`, inspected on
2026-10-19, `02_shell/src/cli.rs:1152-1177` returns through Source, ShowRecipe,
Located and Realized before processing Label. Its legacy field dispatch at
`:1178-1418` preserves specialized fields and otherwise probes only `body`.
The name projection at `:1421-1446` overrides selected public names and delegates
the remainder to core. `01_core/src/entities/content/fields.rs:156-265,316-429`
and the delegated getters show that a stored Rust body is not sufficient to
expose a public body. Transform's getter at `elements/transform.rs:101-105`
withholds even body for Matrix; Dynamic delegates the field inquiry. These are
source observations, not new upstream parity measurements. The audit and
preservation matrix live in
`lab/results/v16-corrections-2026-10-19/batch-e/agents/serialization/`.

Preserve these language projections with nominal exhaustive Content patterns:
the initial dispatch returns through the same four carriers (Realized uses
visual, never original), while every named ordinary variant continues to Label
handling or field projection. Label appends its notation after its body's
projected fields; no carrier metadata or recipe execution is introduced.

In the legacy field decision, retain every specialized branch. The residual
body-probe class is Boxed, Block, Transform, MathStretch, MathLr, MathUnderbrace,
MathUnderbracket, MathUnderparen, MathUndershell, PdfArtifact and Dynamic. Keep
the optional `get_field("body")` lookup and recursive value conversion, including
Transform Matrix's absence and Dynamic's conditional presence. Explicitly name
the remaining func-only variants and separately identify the already-handled
Source/ShowRecipe/Located/Realized/Label cases. Do not infer fields from Rust
members, enumerate all language fields, add panics, or claim completeness for
legacy omissions. A newly exposed promised field requires its own measured
correction; it is not silently ratified as absent by this classification.

Canonical naming retains its current overrides, exhaustive ShapeKind decision,
and core `elem_name()` delegation for explicitly named remaining variants.
Transform's operation-sensitive names and Styled's constructor-heading identity
remain core-owned. No shell-owned duplicate name catalogue is authorized.
Pinned upstream `bd5ebec285505889e8ff1d4f68804ab147a699f3` declares required
Styled child/styles at `lab/typst-original/crates/typst-library/src/foundations/content/mod.rs:759-768`;
`:584-591,710-719` serialize known fields. The current-pin JSON/YAML controls
`serialize-styled-json` and `serialize-styled-yaml` in the language agent's
`supplement-receipt.json` confirm this morphology. This corrects only the earlier
summary saying `Styled: body`; ordinary Styled remains child/styles.

Some snapshots, including empty and deliberately different known fields, remain
authoritative and bypass all legacy fields. Preserve Empty, Raw, matrix, cell,
caption, entry and typed attachment-slot contracts above. Regressions must cover
nested carriers, Label ordering, Realized visual/original distinction, residual
body and func-only examples, conditional Transform body, canonical names,
snapshot presence, JSON/YAML projection, query field filtering, cardinality
before field lookup and exact missing-field diagnostics. Existing morphology
tests remain required. Compiler-negative probes must independently identify each
of these three decisions. In disposable complete workspace copies, remove the
positive Source arm from the initial carrier decision and from the function-name
decision, and remove the positive Raw arm from the legacy field decision. Each
baseline wildcard must absorb its omission; each repaired nominal complement
must produce a primary E0004 at that exact decision. Preserve the exact original
and mutated sources and independently audit spans. This paired omission proves
the local exhaustiveness brake without changing the productive enum or API;
it is not a compiled new-variant experiment across the shell's core dependency.
Functional preservation tests are expected to pass before and after this
behavior-preserving correction.

The explicit classification is mechanical; its acceptance preserves language
morphology and diagnostics under ADR-0107/0108. A variant whose getter or public
name contradicts its class refutes that classification. This is continuous
ADR-0127 flow, with no public signature, mode/default, phase or compatibility
change. Ownership remains 1:1; the constructor correction below adds its shared nucleus pin.

## Equation constructor transport serialization

The current-pin constructor and external-Styled observations in the language
receipts above, and upstream Equation's declared fields at
`lab/typst-original/crates/typst-library/src/math/equation.rs:62-131`, distinguish
an option-bearing Equation from an external Styled. The current shell's Styled
branch at baseline `cli.rs:1408-1411` otherwise serializes either as child/styles.

For valid marked equation constructor transport only, use a private structural
classifier following the pinned constructor-origin nucleus; never infer this
class from elem_name. Project known getter fields in order
`block,numbering,number-align,supplement,alt,body` with recursive value conversion.
Do not synthesize omitted defaults or emit constructor metadata, child or styles.
Keep the existing bare Equation legacy branch and its separately scoped default
expansion unchanged; this correction does not certify that branch's full parity.
External/unmarked Styled remains child/styles, even around marked transport.
Some snapshots still bypass legacy projection. Add RED→GREEN controls for known
constructor fields, optional absence, recursive body, JSON/YAML and query fields,
plus opaque external Styled and invalid markers. No new public API or phase.

## Semantic smart quotes

### Evidence and approval

`smartquote-2026-10-06/{before,fields-before,partial-and-html,proposal-controls}.json.gz`
records historical pin `9f2b6e8715237cb086899a42873660fe744622e8`, binary SHA-256,
HEAD/working tree/diffstat/UTC, sources, argv/cwd/environment and stdout/stderr.
PDF observations use extracted text; HTML uses DOM/text and diagnostics.
Markup was converted to Text in eval, losing double/enabled fields; a variable
retained English glyphs under German/French or enabled:false; primes 6'/2"
became quotes. Native-function show and the public name had separate successful
repairs before the semantic gate, but markup was still not SmartQuote.
Vanilla's empty constructor has empty fields; explicit double:false is known,
omitted double is Unset, and enabled:false retains SmartQuote. Filtered show and
set double:false have positive controls. Literal HTML worked through Text while
programmatic SmartQuote was rejected. Literal titles rendered quotes; script
required strings and rejected Content before export in both binaries.

Sources: `markup_stream.rs:79–128` selected glyphs during eval; layout
`smartquote.rs` toggled two flags without preceding text; `stdlib/text/smartquote.rs:112–117`
deleted disabled elements; `observation/elements.rs:242–250` compared existing
fields. Vanilla `typst-eval/markup.rs:141–146` constructs explicit double;
`typst-layout/inline/collect.rs:196–211` resolves style/context;
`typst-library/text/smartquote.rs:119–158` distinguishes primes, apostrophes and nesting.
Human approval on 2026-10-06 ratified public double bool→Option<bool>,
enabled:Option<bool>, the pure helper/context and glyph selection eval→render.
Only conflicting quote clauses are superseded; other ADRs/nuclei/proposals survive.

### Owner responsibility and boundaries

Serialize `Content::SmartQuote` as canonical `smartquote`, including Some field
snapshots, without changing its internal elem_name. The name-only repair did not
certify field presence; the ratified semantic contract does. JSON/YAML emit only
Some properties; preserve omitted None, explicit markup double Some(bool), and
programmatic enabled:false without changing type. Use existing canonical Quotes
Value types; do not include inherited Styles properties or fabricate defaults.
Captured fields remain exact.

The domain preserves SmartQuote identity/fields in eval, then selects glyphs in
each target's rendering composition. Paged uses its owner; HTML remains semantic
and cannot call paginated layout for quotes (ADR-0128). Context selection uses
one pure L1 helper with per-flow/compilation state, no I/O, globals, vtable,
property registry or copied upstream memoization algorithm. Stack/state is a Tekt
mechanical choice; acceptance observes language, known/omitted fields, glyphs
and style. HTML escaping remains with its owners. No new modes/flags, unsafe,
watch API or math-phase change is authorized. General Styled morphology remains
independent debt measured by eval-markup-disabled; this contract certifies no
global equality for that case. Use exclusive ownership, pinned invariants and
RED→GREEN.

## Matrix and table-cell public morphology

### Evidence

`lab/results/construction/diagnostics/matrix-morfologia-2026-10-06/before.json.gz`
records HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC,
diff, sources/binaries and historical pin `9f2b6e8715237cb086899a42873660fe744622e8`.
Raw/query Mat emitted `{func:math.matrix}` without rows; getters/methods lost
fields and func-equality was false. Upstream `math/matrix.rs:91–221` declares
properties/rows; Tekt `math_matrix.rs:45–52` retains rows/explicit but default
Element.get_field, absent mat enumeration at `content_methods.rs:151–191` and
body fallback at `cli.rs:1154–1348` lose morphology.

`table-cell-realizacao-2026-10-07/{before.json.gz,presence-refuters.json}` retains
the same HEAD, working tree/diffstat/UTC, binaries/arguments and pin. Upstream
`model/table.rs:734–778` has Smart/Option; Tekt `table_cell.rs:40–51` retained
only Option values, collapsing x:auto/omission and fill:none/stroke:none presence.
Refuters allow auto in x/y/fill/align/inset/breakable, reject it in colspan/
rowspan/stroke, and permit none only in fill/stroke. These are language
semantics/morphology; no Rust structure, PDF-byte or inferred-intent obligation
follows. Human approval on 2026-10-07 covers public per-field/new-type changes;
receipt: `table-cell-presenca-aprovacao-2026-10-07.json` in historical records.

### Contracts and acceptance

MathMatrix serializes func `mat` and only known fields in order
`delim,align,augment,row-gap,column-gap,rows`. Use the domain getter and existing
recursive `value_to_semantic`; preserve text/symbol/sequence cell forms. Getter
padding Empty becomes sequence with children []. No plain_text body conversion
or baked render/default fields. Preserve JSON/YAML, cardinality, Some snapshots
and diagnostics. Require RED→GREEN and bilateral fields/has/at/func, JSON/query,
padding/presence controls, build/lint, and smartquote/related morphology/query
regressions preserved in the archive. Public types/traits/signatures and phase
remain unchanged under continuous ADR-0127. Mat selectors, render, general Styled
and unmeasured elements are not certified.

TableCell JSON/YAML projects the ten known fields in order
`body,x,y,colspan,rowspan,inset,align,fill,stroke,breakable`, using Content.get_field
and recursive value_to_semantic; func is `cell`. Omitted is absent, auto uses
canonical repr, explicit none is null. Some snapshots remain authoritative;
never invent resolved properties. Require RED→GREEN for body/presence/methods/
JSON, clone/map/observation, spanned rejections, build/suites/lint, exact provenance,
new refuters and existing table/raw/matrix regression collections named in the
archive. This lexical contract changes no render phase/default; positional/style/
padding/show realization is separately scoped below.

## Table realization and transparent source carriers

### Evidence

`table-cell-realizacao-d08b3-2026-10-07/{before,additional,order,aliases}.json.gz`
records HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC,
diffstat/status, sources/argv/results and historical pin `9f2b6e8715237cb086899a42873660fe744622e8`;
oracle SHA `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`,
Tekt SHA `7c0957f45fe40290aa809e3358c9a87979aa1e28058511ad0ee978feea6713a2`.
Upstream `layout/grid/resolve.rs:204–278` resolves fields, `:1500–1530` rejects
ordered conflicts, `:1665–1703` creates empties and `:1945–1988` derives breakable.
Tekt `grid_placement.rs:91–112` prioritizes explicit cells and `:262–270` knows
only GridCell; `realize/mod.rs:160–200` visits recipes bottom-up; `table.rs:127–152`
unwraps without attributes. Order controls observe no cell effects when a table
is replaced and no heading effects when hidden by a cell; aliases observe
`LOCAL a`, `OUTER LOCAL a`, `NEW a`. Unknown fields, hidden effects or wrong order
would refute the language hypothesis; cache/pagination equivalence is not inferred.

`{after-second,refuters-second}.json.gz` in the same diagnostic retain full
provenance. after-second/resolved emitted body func:text without text:
`content_to_semantic:1153–1182` did not unwrap ShowRecipe although
`entities/content/fields.rs:21` already delegated fields.
`table-origens-d08b3c2-2026-10-07/baseline.json.gz` retains source/HEAD/tree/UTC/
argv/binaries/pin for Source transparency. Human `confirmo` on 2026-10-07 is
recorded at `lab/history/construction/records/00_nucleo/materialization/table-origens-d08b3c2-2026-10-07/contract.md`.

### Ratified realization boundary and transparency

Historical ratification receipts resolve the old candidate-status wording:
`lab/history/construction/records/00_nucleo/materialization/table-cell-realizacao-d08b3-2026-10-07.md:3`
records owner `comfirmo` on 2026-10-07, manifesto
`5fec42835e38e9a28ee2ea2714b30135f069f111c140bb5e918a0902a06cc82b`;
`lab/history/construction/records/00_nucleo/materialization/table-cell-isolada-d08b3b-2026-10-07.md:3`
records owner `confirmo`, materialized status and manifesto
`3375b0a09a4d39d02c2f0bafbcaf3016c6afde27acdf632331da7a98de31e1df`.
These approvals supersede only the corresponding pre-approval candidate gates.
The insertion package excludes isolated defaults until that separate approval;
the isolated-default package still excludes cell-set/style defaults and all other
uncompleted scope listed below. Historical candidates are receipts, never a
replacement for current canonical owning L0.

The insertion package covers five public fields, two carriers, a public facade and
a logical phase before Cell show. This owner only projects known public fields;
plan/source/stage never leak as new properties. Some snapshots and func cell stay
exact. Require RED→GREEN, suites/build/lint/restricted preservation and the table
lexical, smartquote, matrix and query collections named in the archived contract.
Acceptance observes language/effects/real geometry, never byte equality or whitespace
normalization to close render.

The insertion package alone is incomplete for Cell; isolated-Cell defaults
(raw-cell-no-placement/outside-fields) and fresh show-cell-reconstruct generation
are covered only by the separately ratified isolated-default package, whose
cell-set/style-default scope remains open. Generic Table defaults/fields
(table-root-equality), rich style functions/paints/strokes/insets, rich lines/
gutters, multipage spans and PDF/UA conformance are not certified. Do not change
extra legacy lexical casts, syntax, flags or global non-locatable policy.

The measured transparency refinement projects JSON/YAML bodies through mechanical
ShowRecipe/Located/Realized wrappers without executing recipes or changing the
lexical body. Bilateral observations, effects exactly once and geometry remain
required; neither whitespace normalization nor ratified contract changes are
allowed. Ratified Source semantic serialization publishes only body, no carrier/
span or execution. Preserve exclusive ownership/static dispatch; no I/O, new
signature/trait/flag or eval↔layout phase. Source/table/macro tests and collections,
builds and lineage are required before certification.

## Empty content and lexical Raw fields

### Evidence and approval

`content-serialization-2026-10-14/{before,raw-controls}/results.json.gz` records
HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/UTC, sources/owners,
status/diffstat/argv/binary hashes and historical pin
`9f2b6e8715237cb086899a42873660fe744622e8`. CLI emitted func empty without
children for []; raw-default/lang emitted only func raw. JSON.encode separately
lost Source fields. `cli.rs:1152–1192` already unwrapped Source; Empty/Raw branches
were missing. The pin exposes empty sequence and explicitly known text/lang.
`raw.rs:21–25` and `markup.rs:78–136` lost omission and collapsed absent/false/none;
the pin distinguishes them through fields, equality and encoders. These are
language semantics/morphology, not Rust mechanics.

Manifesto `b799576490d06bb6fde27c32c78572b63e1279b599d4684629fe4484bc4e0a45`
was approved; receipt:
`lab/history/construction/records/00_nucleo/materialization/raw-presenca-2026-10-14/approval-receipt.json`.
This approval completes Raw lexical presence and supersedes only earlier
absence-of-mask/incomplete-presence restrictions. It grants no other render/
default/phase change.

### Contract and acceptance

Empty is sequence with empty children, including nesting, in JSON/YAML/query.
Canonical function-name projection traverses Source/ShowRecipe/Located/Realized
also for LocatedContent with Some snapshots. A present snapshot, even empty,
remains authoritative and gains no render-reconstructed children/text/lang.
Raw CLI uses the getter for known `text,block,lang` in that order across
JSON/YAML/eval/query. Never derive lexical presence or default fields from a bool,
None or render state. Keep Some snapshots exact, including empty.

The initial presentation correction changes no public struct/signature/flag/mode/
phase. Require RED before code and RED→GREEN, suite/build/lineage plus JSON/YAML,
query/snapshot/default regressions. Preserve outputs without claiming YAML byte
identity for valid alternate representations of the same value.

## OutlineEntry and FigureCaption legacy projection

### Evidence

`tekt-v16-introspect-walk-2026-10-16/{before,shell-before}.json.gz` retains
HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/UTC/hashes/diffstat/
sources and historical vanilla `9f2b6e871`. body(), bare/where index/order and
embedded state/counter reads were correct. Query --field level returned [] for
a direct entry and [1] mixed instead of [1] and [1,1]. `cli.rs:1121` filters
missing fields; `content_to_semantic:1185–1400` lacked OutlineEntry and its body
fallback lacked level/element/fill. Synthesized Some snapshots already contained
them. This is presentation omission, not new index-cardinality loss.

`tekt-v16-figure-casts-2026-10-17/{caption-shape-before.json,caption-after.json}`
retains sources/UTC/binaries, HEAD/tree from validation-result.json and historical
pin `9f2b6e8715237cb086899a42873660fe744622e8`. Caption's carrier existed but CLI
emitted only func:figure.caption; body/getters/fields were absent. json.encode
shared the defect; kind metadata rejected the valid caption function. Upstream
`model/figure.rs:510` makes caption Locatable; `:511–594` declares public
position/separator/body plus synthesized kind/supplement/numbering/counter and
internal figure_location. The pre-existing element-function approval is retained
in the archived prompt; it does not authorize synthesizing these data here.

### Contracts and acceptance

Only add the legacy `Content::OutlineEntry(entry)` projection: level as
`entry.level as i64` (the domain getter's representation), element via
`content_to_semantic(&entry.element)`, fill recursively for Some, Null for None.
Keep func `entry`, field order level/element/fill, existing Source/Located/Label
transparency, JSON/YAML and --field/--one. Do not invent an L1 snapshot to bypass
this omission. Some snapshots, even empty or with a different level, remain exact
and receive no fallback defaults. Nested serialization keeps its converter;
other families' complete fields are not certified.

Co-located tests precede the branch: raw values/wrappers with morphological body
and fill:none; query LocatedContent(None) with label/--field level, JSON/YAML and
--one; Some(empty)/Some(different level) controls. Functional RED must fail the
first two while Some stays green. Repeat all nine historical CLI probes without
relaxing expectations, including query field/embedded data. External API, structs,
parser, flags/defaults, phases and snapshot policy remain unchanged. The original
batch limited resealing to this additional pair (ten total owners), required
build/workspace/fmt/strict Clippy/Rustdoc/lineage/reverse lineage/differential
SARIF under 12 GiB, zero swap, one job, prescribed seven V19 and three existing
message adjustments and six V16 removals, and prohibited suppressing this
consumer's three pre-existing V16, new V20, commit, push or release. Those are
historical batch limits, not claims of newly executed validation.

Map FigureCaption to public func `caption`; project known getter fields
position, separator, body in declaration order with recursive value_to_semantic.
Do not call figure_caption_to_semantic, which synthesizes Figure defaults under
a different contract. Preserve legacy Figure and Some snapshots; JSON/YAML share
projection and no L1 validation is duplicated. Internal parity correction uses
continuous ADR-0127, no public field/trait/signature, phase, mode or default.
Require L0 before tests/code, real RED for getters/metadata/encoder/CLI, GREEN and
external corpus without weakened body/name expectations; all batch gates under
12 GiB, zero swap, one job, owner-only resealing after V15/V26. The caption
follow-ups recorded as FG1/SY1 in follow-ups.md remain incomplete; no pending API
is authorized here.

## Approved Figure/Grid occurrence amendment (2026-10-19)

### Evidence before specification

Baseline `731f0ffdf4c7c152f590551e72ff63f7bd85ef85` preserves the measured proposal in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, its `agents/contracts/design.md`, semantic partition, independent audit and counter receipts. The fixed oracle is commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree `cac836c07e4dec2a89219370428292393a3216b5`. Constructor string kind loses function identity; constructor inference precedes occurrence styles; separated Grid fields lose source order. Typed identity, lexical presence, field traversal and counter results are language semantics/morphology. The chosen Rust carriers are implementation mechanics. The owner explicitly approved the linked public fields, contracts, phases and compatibility changes on 2026-10-19 under ADR-0127; this amendment materializes that bounded decision.

### Exclusive contract

Figure semantic projection uses L1 get_field for typed lexical/resolved kind and supplement; raw omitted fields remain absent. Do not infer kinds/default supplements during serialization and never turn Name("table") into native table by text. Prepared values use exact L1 projection. Audit legacy fixture intent and retain existing unrelated semantic-tree defaults as explicit uncertified debt. Caption omission/presence, synthesized position/separator/default locale and full serialization parity remain outside this amendment.

### Acceptance and limits

Preserve all unrelated prior obligations and nucleus pins. This amendment supersedes only conflicting Figure/Grid clauses stated above. Require independent semantic RED→GREEN, exhaustive decision extension builds, existing workspace/build/tests/all-targets/Clippy/Rustdoc/fmt, canonical paths, strict forward/reverse lineage and valid V15/V26 before scoped resealing. No suppression, severity downgrade, weakened assertion or global hash repair. The bounded package does not certify full Figure/Grid parity: standalone HTML rendering, complete caption synthesis, supplement-dependent selector preview, external Dynamic enumeration, Grid footer phase and complex Table supplemental target order remain visible debt.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Handle Symbol explicitly as a native childless textual leaf in exhaustive complements and existing projections. Preserve the complete Unicode payload and reconstruct the same variant when mapping. Do not silently classify Symbol as a bare equation outside math.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Approved issue8890 Figure placement — 2026-10-31

### Measurement before decision

`lab/results/construction/diagnostics/issue-8890-2026-10-31/{analysis.json,svg-geometry.json,report.md}` preserves the exact HEAD3c6b0ce7, UTC, clean/dirty state, pinned vanilla64c5e8c0 executable/source/inputs and PDF/SVG measurements. Original Figure placement is rejected in Tekt at stdlib/figure_image.rs:342-360; vanilla loses D after deferring the float. The supported Place control preserves A–E but puts its float on page3 after continuation text, so it does not certify the original trigger. Current source/owner bytes and concurrent dirty state before this amendment are preserved under `lab/results/construction/diagnostics/issue-8890-placement-2026-10-31/before/` and before.json. Geometry/presence/positions are language; queue/carrier mechanics need not copy vanilla.

The user explicitly approved the concrete public-contract proposal with “Aprovo” in this chat; approval.json binds its exact scope. This satisfies ADR-0127 for FigurePlacement and the two public fields only, with existing layout phase/default in-flow behavior retained. The prior placement scope-out is superseded only for this approved subset.

### Exclusive responsibility

Migrate only existing Figure fixture literals/destructures for the approved two-field addition: absent placement/resolved_placement for all legacy in-flow inputs. Preserve every prior expected language result and all unrelated implementation. No behavior redesign is authorized in this owner.

### Gates and limits

L0 and scoped reseal precede real RED, code and GREEN; valid V15/V26 precede repairs. Preserve all other ownership, previous clauses/ratifications and concurrent changes. Use only /dev/shm/typst-crystalline-8890-materialization-target for this amendment's compilation/test temporaries, one job, 12GiB virtual ceiling and zero swap. This target supersedes older task-specific target paths only for the present amendment. Record state/hash/UTC around every measurement. Revalidate original and link PDF/SVG, controls and finite progress with all A–E once; page count itself is not an oracle for a known vanilla defect. No new phase/default/compatibility change beyond the approved fields. Do not suppress lint, weaken tests, copy upstream defects, commit or claim global qualification from scoped checks.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/semantic/content.rs`, split from `00_nucleo/prompts/shell/cli.md` with no behavior change; the exhaustive `Content` decisions stay exhaustive and their pinned nuclei move with the clauses they serve.

Approved on 2026-12-03 (“vamos atomizar o cli”; “Sim, confirmo”): ADR-0109 atomization of the L2 CLI.

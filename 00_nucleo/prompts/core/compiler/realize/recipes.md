# L0 — compiler/realize/recipes
Hash do Código: 4ccd9d93

Layer L1. Sole productive consumer:
`01_core/src/compiler/realize/recipes.rs`. Owner-ratified contract; seal the
consumer during materialization.


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/eval/textual-recipe-frontier.toml sha256:983b118684c0ddab1fbb3c619744957c2e1f93af7708b82c97f665e47410fbf3
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/math/external-flow-body.toml sha256:2f215ea73f3cbfdeb8c8ae01cfb8fe41814609a80bf1a98b1d936599be6155b5


## Causal realization evidence and ratification

`lab/results/construction/diagnostics/textual-realization-2026-10-18/{before,scope,refuters}.json.gz`
retains HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted working
tree, UTC/status/diffstat/sources/argv/binary hashes and vanilla pin
`bd5ebec285505889e8ff1d4f68804ab147a699f3`. before-sources.json.gz contains
complete current sources/L0. No candidate code was implemented at measurement.
matching.rs:118–150 applies reverse regex then literals in declaration order;
:194–207 exposes products to later passes. textual.rs:102–123 captures full
snapshot. realize/mod.rs:177–217 visits recipes bottom-up. apply.rs:620–648/
matching.rs:218–225 call functions without capturing children.
expression_dispatch.rs:125–129 already distinguishes insertion_rules from local
state.

Measured pairs: identical literals C/B; literal/regex tie R/L; overlap X/YB;
first effect LATER/FIRST; inverse chained function BBBB/BB; separate product
AB/X; product+neighbor X/AB; Strong hiding child gives panic HIDDEN/Q;
captured global followed by new global L/R, captured local L/L; local CJK
水\n果 gives 水果/X. Pinned foundations/selector.rs:110–125 unifies escaped
literal/regex; typst-realize/src/lib.rs:1328–1405 chooses start and carries
revocation into product. These are language/effects, not ratification of Rust
mechanics/buffer equality/PDF bytes. Scope separation and earlier child visits
are inferred causes, refutable by acceptance.json, equality/fields/style/query
and error controls.

Human confirmation of manifest
`47e714dfbb813eae9f2be20b8f57de5c197cda13db1871c8bb3da49a08430302`
ratified the pinned textual-recipe-frontier nucleus and this order. Within this
scope it supersedes provisional ContentBlock show execution and pending-recipe
bottom-up visits. Ordinary expression evaluation order stays. Do not reevaluate
the program, advance State/Counter, bake render into morphology or create a
public Rust contract.

## Exclusive recipe coordination

Coordinate only causal execution of pending recipes/products with existing
Engine/EvalContext, static nominal dispatch. Install causal lexical frame,
compose current rules with local deltas by identity, realize root through its
Sequence/apply/textual owners, then descend only into emitted children. Never
visit Realized.original as emitted content. Preserve original provenance for
query and product's causal namespace.

General Content maps retain their contracts. Use existing preorder reconstruction,
returning Some after root processing to prevent a second automatic descent. If
an internal map API is strictly needed, specify its owner L0 first; this approval
changes no public map signature. Duplicate no selection/space normalization/
Table-Cell preparation/math/layout construction/termination.

Keep one boundary per product, shared snapshots and existing depth budget. A
single emitted unit may group its own textual nodes; products of distinct matches
stay separate. Restore environment on every return and preserve first effect,
spans and causal traces. Final normalize_insertions must retain information
needed by later contextual realization. Publish no API/field/trait/language
element/flag.

## Integration evidence and current dispatch refinements

A protected Located Table delegates to existing Table preparation, skipping only
its applied recipe; neither skip Cell preparation nor treat its tree generically.
Keep real identities. All Content matches have complete nominal complements:
realize_children excludes only unguarded Located/Sequence/Styled/Equation;
visit excludes ShowRecipe/Realized/Styled/Table/TableCell/Sequence and, under the
later Context capture below, ContextBlock. Guarded Located remains in complement.
Keep visible V19 groups with one responsibility (continue descendant catalogue);
executing a group does not prove every alternative covered.

Candidate4 finished without abort: 7373 passed, 15 failed, five ignored.
Alias/local failures show Location protection cannot skip every rule. For a
protected Location exclude only active applied RuleIds; earlier/local rules with
distinct identity stay eligible. Fresh occurrences inherit no exclusion. When
revisiting completed product also protect original Location without executing
original. Coalesce compatible generic-product packets before visiting, as for
textual product, preserving completed boundaries/root effects. During full_error
causal visit retain morph_canon in path, restoring on error. Recognize Source on
entry; anchor only detached errors to innermost preserved span without changing
mapper contract. For exclusively Par-rule packets call owner realize_paragraphs
before selecting prepared roots; duplicate no logic or layout-time Par synthesis.
Explicit Empty/Sequence under Sequence rules receive a nominal decision before
text grouping; markup owner removes consumed slots.

Located with Table root must pass through realize_table_insertions before child
visits: skipping Located root cannot skip Table preparation. Candidate6 RED has
zero metadata and unprepared Table. Existing facade decides recipe and prepares
placement/Cells; coordinator visits finished product without rerunning root.
Old Table packets also enter this coordination, retaining legacy rule-composition
fallback.

Send apply_root only eligible rules actually matching root via existing
selector_matches. Nonmatching rules cannot allocate identity early for raw
contributions. Without effective recipe preserve root data and coordinate emitted
children. Whole-document canonical finalization keeps its owner.

## Acceptance

Require every T family in acceptance.json and owner revalidation. Specifically
test error before siblings, parent hiding child, alias-returning product,
composite product, once-only effects and restoration after error. Test both
targets, contexts/fixpoint, original/product queries, Table/Cell and Equation
without repeated callbacks. Revalidate alias/local/fresh/query/Table/context
controls without relaxing tests.

## Context textual-inheritance evidence

HEAD `b7e7c83223e5daa67bbdf124c36b5b7f93200731`, productive source clean.
`lab/results/construction/diagnostics/context-paridade-2026-10-18/before.json.gz`
contains UTC/argv/diffstat/executable SHA; fresh build is in
baseline-build-resources.json, full freeze in before-sources.json.gz. Vanilla
pin `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Global/local probes return
A/A in Tekt versus R/L; creation before rule, nesting, regex and product also lose
rule. Local-inside-Context control gives L in both. realize/mod.rs:240–269 captures
only Equation/Table; recipes.rs:343 treats Context as generic leaf;
textual.rs:46–103 preserves baseline and composes local delta by RuleId.
Pinned foundations/context.rs:78–86 executes with contextual-point styles;
typst-realize/src/lib.rs:353–418 prepares root/applies rule/visits product.
This measures language scope/effects, not required upstream structure. Inferred
rule-loss cause is refuted by failing scope/nesting/product/parent-hiding-child
controls.

### Current Context capture boundary

Internal parity correction within ratified contextual realization preserves
deferred execution, API and phases. This scope does not repair Location collisions
with offsets/hashes, remove Located or change contracts. Ordinary Styled stays
opaque in textual matching; change no mapper.

When visiting emitted ContextBlock, delegate effective insertion capture to the
realization hub's private helper and end visit with Some. Execute no closure.
Remove ContextBlock from this match's nominal complement. Capture occurs only
after the parent's decision permits this child; preserve style/source wrappers
and Located's prepared identity.


## Approved Figure/Grid kind repair (2026-10-19)

### Measurement and classification before decision

The frozen proposal at baseline `731f0ffdf4c7c152f590551e72ff63f7bd85ef85` in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, its `agents/contracts/design.md`, `agents/contracts/semantic-partition.json`, and `agents/counter/design.md` bind measurements and full source/oracle provenance. The oracle for this measurement was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Constructor inference loses typed identity and lexical occurrence styles; semantic inspection and final supplement need separate phases. These are language semantics and causal effects, not a requirement for upstream Rust mechanics. The human explicitly approved the exact public carriers, phase changes and compatibility migration in the current session under ADR-0127.

### Exclusive responsibility

Reached Figure roots obtain a pure kind preview after installing lexical styles and before has_root_effect, root filtering and show-set eligibility. Match against one preview throughout; then fold all matching show-set deltas and prepare a final distinct occurrence before replacement. The no-rule path performs the same final preparation before emitted children, locating the prepared root. Parent-hidden Figures never prepare. Original provenance stores final prepared Located Figure; a returned prepared alias retains its snapshot. Errors preserve nearest Source span.

### Acceptance and boundaries

Require functional RED→GREEN, frozen kind/set/show-set/supplement/hidden-parent cases, alias/homonym and field snapshots, full build/tests, paths, strict forward/reverse lineage, V15/V26 and differential lint. No suppressions, opaque catchall, fake neutral child or weakened assertion. Caption omission/none, complete caption synthesis, supplement-dependent preview selection, complete function-number formatting, HTML implicit captions/references, Dynamic field enumeration, and mixed Table header/ordinary-cell supplemental target order remain explicit bounded debts.

## Actual Figure caption children

The feature owner's nested-supplement fixed-oracle receipts and actual
integration-tests-5 RED distinguish semantic retention from emitted Content.
At a Figure root, delegate child realization to figure's owning helper and return
Some to prevent generic entity mapping from visiting a nonemitted retained
supplement. Keep Located, Source and style identity/restoration. The owner visits
body, the selected supplement only for the current actual numbered caption
prefix, then caption. This does not change semantic maps or introduce a Ref phase.

## Ratified reference supplement admission

The frozen Ref phase proposal SHA1578cbea and human approval receipt authorize
post-root emitted Ref admission. Parent/own show replacement decides before
capturing a generated contextual producer; private already-prepared and
passthrough transports prevent re-admission. Delegate producer construction and
prepared selected-child realization to reference_supplements, preserve guards,
lexical capture and original Ref fields. A no-rule prepared Figure now retains
Realized.original as its prepared snapshot before actual child realization and
visual as same Located Figure afterward, so later reference uses can clone the
raw selected resolved template. Do not descend original children, rerun outer
supplement callbacks or introduce a cache/new public carrier.

Source entry scopes a private eval.reference.origin empty Args span carrier while
realizing its body, restoring Engine styles on every result; reference producer
binding reads the nearest such actual source span. This is internal metadata,
never argument execution or user field. Reached raw ContextBlock visits consult
context_occurrences' scoped template flag so ID instantiation survives lexical
ShowRecipe style restoration, while Located aliases and classified generated
producers preserve identities. Prepared/passthrough Ref token-only Styled roots
are recognized before inherited-style descent; skip their single-root private
token and do not re-admit returned Refs. Actual selected child realization occurs
once under the feature owner, not by generic terminal Ref entity mapping.

Nested generic traversal consumes traversal owner's new internal nearest-origin
preorder callback, retaining the old callback opacity/once contract. Scope the
nearest proven Span around the whole visited/root-child operation, restore styles
on every result, and never call the callback on Source itself. This is necessary
for captured Ref Args spans inside generic containers, not a new public map or
runtime phase. Source's first-origin and ordinary content mapping remain intact.


## Captionless default product Location boundary

Measurement before decision: realize_children:74–81 currently rewraps every Located root. For the narrow Paged captionless default Block product this would bind an actual Block or its replacement at the original Figure Location; walk.rs:415–467 intentionally skips an already indexed non-Figure/Table alias. Layout::realized::layout at realized.rs:558–576 already registers the immutable prepared original before the actual visual. Caller audit: realize_root:494–502 retains original Located Figure in Realized; its guards-empty path cannot bypass that special empty-rules Figure branch; Table entrypoints descend Figure children through ordinary visit/realize_root; sequences::capture_scope:94–109 admits only Empty/Sequence, not root Located Figure; completed products preserve their originals.

For precisely an existing Located captionless Figure under Paged realization, return its actual default Block realization without rewrapping that product at Figure Location. Keep the surrounding canonical Realized.original unchanged. Full-caption Figure numeric Location transport and all other Located cases retain existing behavior. A replacement product's own Located objects remain exactly as returned; do not force Figure identity onto Strong/Block/other output or broaden canonical alias traversal. No new public API/phase/registry rule. Verify same original label/query Location and page capture plus a normally reached raw Context/nested Figure body, independently of the None-pruning control.

## Deferred physical page-template capture

### Measured boundary and ratification

At the implementation baseline, `recipes.rs:25–38` delegates ordinary child
visits to the generic preorder mapper; `:73–110` specially coordinates reached
roots, while SetPage/PageRun remain generic complements. The entity mapper is
SetPage-opaque and traverses PageRun static fields. Consequently this consumer
must own the operational interception rather than changing the global catalogue.

The frozen bilateral `lab/results/set-page-header-2026-10-21/baseline-parity/receipt.json`
compares source-bound executables against vanilla commit
`bd5ebec285505889e8ff1d4f68804ab147a699f3`: raw SetPage headers/footers
render but their Figure/Context contributions are absent from productive
semantic stores; overwritten headers remain inert. Native PageRun already
prepares raw static fields before knowing physical repetitions, so repeating
that prepared raw object would incorrectly turn independent insertions into
aliases. These are language effects, morphology, order and Location/page
observations, not a requirement to copy upstream mechanics.

The separate `lab/results/set-page-header-2026-10-21/ambient-baseline/receipt.json`
SHA-256 6291efca219a3558ad2192f99f1208d64ad3e70b38ec96db2d417527549fcb05
refutes freezing creation-time 10pt as insertion styles: the measured header
uses page-effective 20pt, then inherited page-effective 30pt on the next page.
Explicit inner header18pt/footer12pt remain binding preservation controls.

The approved review is `lab/results/set-page-header-2026-10-21/review.md`,
SHA-256 cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039.
The direct human decision is preserved in
`lab/results/set-page-header-implementation-2026-10-21/approval.json`.
It authorizes only the frozen five public facades, opaque carriers and physical
page phase; it does not authorize additional public contracts or generic
observer/traversal changes. The implementation baseline is HEAD
`cf21f47a3b63f0e9fc5308925e1d0b67925e7227`. Exact owning source/L0 bytes,
SHA-256, UTC and working-tree state before these amendments are archived in
`lab/results/set-page-header-implementation-2026-10-21/agents/realization/before.json`.

### Capture and insertion environment

After the parent's/root's show decision permits a reached SetPage, capture raw
Content in background/header/footer/foreground using the existing immutable
ShowRecipe (`textual=false`). Capture full lexical rules/guards/file/context-ID
floor and nearest proven Source; run no descendant, kind preview, Figure
supplement, closure, counter/state update or Context producer. Omitted, Auto,
None and explicit Empty retain their distinct fields. Preserve an existing
captured recipe or prepared Located alias rather than recapturing its environment.

Apply the same boundary to PageRun: capture its four operational templates and
realize only its ordinary lexical body; retain lexical restoration/configuration
semantics. Generic maps and ordinary nonoperational recipe behavior are unchanged.
No inspection clone with cleared semantic fields may be published as a snapshot.
Any feature-owned interception must stop automatic descent after rebuilding this
boundary; replacements still prune hidden fields before capture.

Only an actual typed physical request permits later template insertion. Retain
lexical capture and actual page-effective environment as separate private
provenance. At that boundary, rebase only the operational ambient capture root
onto the actual page environment; preserve explicit inner Styled deltas, genuine
captured local recipe deltas and prepared aliases. Do not install creation10pt
as insertion style, substitute a last-body style heuristic, collapse raw chains
or rewrite unrelated ShowRecipe semantics. Existing pending recipe entry/restoration
remains causal; all borrowed Engine/context state restores on every Result path.

Acceptance requires capture without effects, overridden/hidden inert templates,
page-effective20/30 and explicit inner18/12, captured local/global rules, sources,
prepared alias reuse and fresh raw repetitions. Existing Figure/Ref, contextual,
Table/Cell, textual, termination and HTML contracts remain independently binding.

## Retained actual Context producer witness

Measured recipes.rs:240–248 creates a fresh ContextBlockElem Arc at each raw
running-template replay although the context-occurrence owner has already
certified its operator cohort and creation slot. The integrated descendant-query
RED and exact pre-correction sources are preserved under the physical-page
implementation's runtime-observation-1 and agents/realization/stable-context-before.
For the existing instantiating-template branch, delegate construction to the
context-occurrence owner's private helper: it preserves an immutable producer Arc
only within a certified running cohort and only for the same retained ID and
actual owned Func representation. Outside that boundary construction stays fresh.
Do not execute the closure, compare by function address/name/body/ID, weaken
observations or equate fresh style carriers. Generated reference producers retain
the existing exclusion. This changes no public API, recipe order or phase.

## Prepared operational Context transport re-entry

Source-boundary-9 certifies actual request chains20/30, while round8 integrated
Context execution observes11 because the custom-only capture delta loses its
ambient chain at L3 collection. The page-running owner defines an authenticated
passive ShowRecipe over an already prepared Context carrier. Before entering
realize_pending, recognize only that owner's exact body-local prepared transport
and return the node unchanged. Its marker must not be recognized by inherited
StyleChain lookup: fresh captured Table recipes can copy the ambient chain without
a new head delta. The original operational template marker is not this prepared
transport and must still execute normally. Preserve all ordinary pending-rule,
Table/Cell, Source and Context instantiation behavior. No generic observer/map,
public API or phase changes. Require unchanged integrated style RED controls,
prepared Context identity on revisit and actual fresh pending products executing
under inherited metadata.


## Guarded paragraph packets retain inline authority (2026-10-22)

### Measurement before decision

`lab/results/remaining-parity-2026-10-22/agents/repeat/inline-paragraph-correction-before.json`
retains the exact uncommitted source/L0, HEAD, diffstat and UTC before this
correction. Candidate-8's successful build receipt and archived source identify
product SHA-256 `339e5a90739470d82799ac70a4841854d24d9950d93f1b1648d4aef9f84d3d42`.
Its unchanged `composition_show_par_preserves_inline_style_without_extra_paragraph`
test fails in `candidate-8/validation/tests-domain-infra.log:7901-7914`: two
emitted Par nodes instead of one. The bilateral receipt
`agents/repeat/inline-paragraph-before/bilateral/measurement.json.gz` under the
same result root binds that executable and the ratified oracle to the exact
source `#show par: set text(fill: red)` followed by
`alpha *beta gamma* delta`. Product emits three actual PDF text baselines;
oracle emits one, with the same four words and successful diagnostics-free
compilation. This is an extra language block boundary, not output-byte parity.

`eval/markup.rs:26-68` evaluates Strong's markup body recursively;
`eval/markup_stream.rs:333-350` intercepts paragraphs at that nested markup
frontier as well as the assembled outer flow. The captured packet therefore
need not be an independent paragraph root. `recipes.rs:501-560` keeps applied
outer RuleIds active during emitted-child realization. `realize_pending` installs
both inherited and captured guards before its all-Par preparation branch.
The newly scoped singleton entry currently wraps even a packet whose entire Par
recipe set is already guarded, creating the inner block without an eligible
recipe. The shared RuleId revocation contract supplies the causal distinction;
style fields, names, numeric values or text equality do not.

### Bounded correction and acceptance

For a nonempty exclusively Par-rule packet, establish a scoped singleton flow
only when at least one of its captured Par RuleIds remains unguarded in the
installed causal environment. If every captured Par recipe is guarded, retain
the preexisting `realize_node` preparation, which leaves singleton Text inline
while preserving existing authored Sequence, Par, container and Source handling.
Then coordinate the result through the same realization path and restore all
lexical state as before. Explicit Par remains an authored boundary; no rule is
removed, guard weakened, callback replayed or product swallowed. Genuine root
packets with eligible recipes retain the corrected scoped singleton entry.

The existing realization owner remains sole owner of both transformations; the
eval rules hub may reexport its existing crate-private `realize_node` beside
`realize_paragraphs` solely for this delegation. Add no public signature, field,
flag, phase, global state or second paragraph algorithm. Preserve the unchanged
inline regression, the four singleton/frontier controls, original paragraph
identity/function/product-effect tests and local recipe/guard controls. Recheck
actual bilateral text/baselines, complete suites, strict Clippy/rustdoc, raw
parity, hashes and lineage without suppressions or changed tolerances.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

Measured symbol-render-v2-before/receipt.json and pinned typst-realize/src/lib.rs:242-260,317-345 show the kind-dependent boundary precedes native show rules: outside math convert direct/source-wrapped Symbol to Text before root rules and textual grouping; inside math retain Symbol and apply textual regex per element before native element rules. Preserve source spans, wrappers, guards and existing realization order without phase migration. Adjacent textual runs may span the converted symbol.

Actual math depth excludes textual grouping of adjacent elements (including Symbol), preserving the measured per-element regex rule. Outside math, normalize selected Symbol to Text before existing grouping so compatible adjacent text/symbol/text captures can match one regex.


## Unmodified prepared show-set original — readiness 2026-10-29

### Measurement before decision

`lab/results/construction/diagnostics/readiness-fixes-2026-10-28/unmodified-show-before7/receipt.json`
SHA256 3d49e1f07cc125676b6927a5e9d358d99b27fb8d4cb525a816a4c5d858294e32 records actual release7,
HEAD 212aed0449150dd296ceea13fc2be665cc5db01a, uncommitted exact dirty stat, source/archive/inputs,
UTC 2026-10-29T18:45:09.689711+00:00 through 2026-10-29T18:45:14.050776+00:00, argv and pinned64c5e8c0 oracle.
Empty show-set text duplicates Equation and Heading query entries (2 versus
native1); identity Func and Figure empty/identity controls retain1 in both.
Finite-page PDF extraction is clean; earlier auto-page Figure syntax warnings
remain separate negative evidence, not render acceptance.

Local recipes.rs:566-571 selects raw node for original when apply returns a
non-Realized result. apply.rs:758-762 returns its already prepared Located node
when neither replacement nor nonempty style delta applies. Reusing that actual
returned identity is the bounded inferred correction; unchanged duplicate
query counts or loss of raw body/guards would refute it. Query/label/counter
identity is language behavior; no upstream algorithm/bytes requirement.

### Exclusive correction and acceptance

Inside the existing guarded root path, keep Realized decomposition first.
If the returned result's Source projection is Located, retain result.clone() as
original and result as product instead of pairing an unprepared raw original
with that prepared product. All other fallbacks stay unchanged. Preserve
emitted-child order, guards, protected locations, actual Source, raw morphology,
captionless Figure special handling, physical-template captures and once-only
effects. Add no lookup, new Location, Session gate relaxation, traversal role,
public API or phase. This is a private identity formula/parity correction under
ADR-0127 continuous flow; it does not repair nested Equation kind.

Before implementation add co-located raw Source eval + existing introspect
REDs for Equation/Heading empty show-set and identity Func/Figure controls.
Do not use eval_for_test: that helper deliberately strips Located/Realized.
Require query count1 with existing body/morphology contracts intact, full core,
recipe/context/Table/Figure tests, build, strict twelve gates and source-bound
PDF/SVG/history/resource validation with unchanged criteria. No completion claim
for the full Equation document, unresolved containers or overall readiness.


## Measured nested Equation own-show boundary (2026-10-29)

### Measurement before decision

The actual release8 receipt `lab/results/construction/diagnostics/readiness-fixes-2026-10-28/equation-after8-before-kind/receipt.json`
retains source, commands, UTC, dirty HEAD212aed0449 and the ratified
64c5e8c02fe0394d913ead36e42ef8c1334d2107 oracle. An outer block Equation
whose body is `$x$` incorrectly applies the inline Equation show and emits BAD;
the oracle retains x and only the outer Equation is queryable. The independent
`equation-kind-refuters8/receipt.json` and `equation-boundary-before6/receipt.json`
measure external Flow bodies of Box, Block, Pad, Footnote, Figure and Columns,
but Math-preserving Align, Strong, Emph, Text, Quote, Underline and Hide.
`math-equation-role-before/receipt.json` is the morphology authority:
the outer body field retains its raw nested Equation. Pinned
`typst-realize/src/lib.rs:302-310` visits nested Equation.body before own-show
and preparation in Math. This classifies observable show effects and morphology,
not Rust equality, allocation mechanics or a new product default.
Exact before owner/source texts, SHA-256, UTC and dirty stat are retained in
`equation-own-show-before9.json.gz` under the same diagnostic directory.

### Bounded internal contract and explicit incompleteness

Within the existing recipe_math_depth scope, an Equation encountered while
already in Math bypasses its own show/preparation and recursively realizes only
its emitted body. Preserve the Equation carrier and fields as language
morphology, actual existing Located identity, source spans and descendant
realized provenance. Transparent Source/Located carriers must not accidentally
prepare the nested root before reaching this decision. A top-level Equation
still executes its existing own-show before entering its Math body.

Only after an actual parent root's replacement decision, emitted Box, Block,
Pad, Footnote, Figure and Columns bodies temporarily reset recipe Math depth to
Flow. Restore the previous scope on success and errors using the existing
save-and-restore boundary. Preserve Math through inline wrappers, real lexical
show rules, Symbol identity, argument evaluation and hidden-child behavior.
Do not infer this boundary from rendered style, Location, pointer/hash identity
or the generic needs_external_layout predicate. Do not visit stored originals
as emitted children. Add no public field/method/signature, new allocation,
callback pass, pipeline phase, solver, budget, mode or compatibility break.
This measured own-show correction follows ADR-0127 continuous flow.

This subset is deliberately incomplete: temporary task
`readiness-math-kind-source-plan` must complete Math-kind-aware typed SourcePlan
membership, legacy index traversal and transparent nested-equation painting.
The extra nested Equation query result, empty nested formula PDF and full docs
contextual-stability failure remain open. This owner change alone must not be
reported as closing them or general Math-kind parity. Preserve all existing
source-plan admission/coverage and five-attempt/contextual-read requirements.

Require genuine functional RED then GREEN for nested own-show suppression,
retained Equation body morphology, top-level show execution, measured external
Flow boundaries and inline Math-preserving wrappers. Preserve all old tests,
prepared identity controls and actual source-bound positive compile controls.
Seal lineage and run the existing strict gates before final qualification.


## Measured external Flow restoration after Math suppression (2026-10-29)

### Measurement before decision

`lab/results/construction/diagnostics/readiness-fixes-2026-10-28/equation-scope-boundaries9/receipt.json`
retains31 source-bound bilateral probes, exact UTC/HEAD/dirty stat/source hashes,
actual9 SHA c2a75337e8ddda54731a4e16e1df95d4e3aac308a3acd6732834610f6eb71558
and the pinned64c5e8c0 oracle/tree/full binary SHA. The immutable8 backcheck
`equation-scope-boundaries8-backcheck/receipt.json` verifies its source archive
against every build8 input and explicitly reuses unchanged native9 observations
with original argv/UTC at the exact same paths. Actual8 emits INNER but9 emits x
under Par, Heading, Title, ListItem/EnumItem, Place, Grid, Table, Transform and
Stack; native emits INNER. These are newly exposed regressions from the bounded9
own-show correction, not accepted visual tolerances. Native Repeat also emits
INNER, while both productive baselines reject its physical source plan; that
compile debt remains independent. The frac fixture is rejected by both and
is not valid scope evidence.

`equation-scope-extra9/receipt.json` measures replacement/cell refuters before
this amendment: Table/Heading/Grid replaced by an Equation preserve Math and
must not emit INNER; a Cell replaced within an actual Table emits INNER.
Standalone TableCell and GridCell preserve Math (native one Equation), unlike
cells emitted by actual Table/Grid parents. Rotate/scale/move/skew all use Flow.
Existing inline9 controls keep their inner rule inactive. Source language effects,
query membership and retained morphology are evidence; no native mechanics or
Rust equality is a parity requirement. Exact before owner/source texts, hashes,
HEAD, UTC and dirty stat are in `external-flow-before10.json.gz`.

### Internal classification and preservation

This is ADR-0127 continuous parity correction with existing recipe_math_depth;
no public contract, default mode, compatibility break or pipeline phase changes.
Consume the pinned external-flow-body nucleus. Retain Table show→placement→Cell
show→actual body order, no callback replay or hidden-body preparation, all existing
Cell defaults/guards/fields/aliases, shared arena and strict physical coverage.
No SourcePlan, semantic index, renderer or context capture is changed by this
scope repair. The temporary task `readiness-math-kind-source-plan` remains
explicitly incomplete for nested membership, labels/counters, transparent painting
and deferred Context kind. The later boundary refuters distinguish explicit Quote.block true (Flow) from
inline Quote (Math). Unsupported set quote(block:) and inactive inline attribution
are separate existing feature debts; this repair adds no set target or quote field.

The independent actual9 full replay recovered compilation of the original
`docs-math-equation.typ` in PDF/SVG (native0), contrary to the earlier pre-replay
forecast of an open stability error. Its glyph/paint mismatch and unsupported
set-block warning remain open. Do not discard this actual compile improvement
while repairing external scopes, and do not claim full document parity.

Require functional RED before productive edits; source-level INNER versus
inactive inline controls, Table/Cell replacements, standalone-cell preservation,
sibling scope restoration and Table success/error restoration. Preserve every
old test and all prior positive compile/0.001pt/PDF/SVG criteria. Seal valid
V15/V26 before V5/reverse lineage; full strict lint and all12 technical gates,
fresh release/source archive, broad bilateral remeasurement and explicit no-new-
regression checks are mandatory. Final historical/JPEG qualification is separate.

### Exclusive recipe-owner amendment

At the existing already-decided-root body descent, extend the measured Flow
boundaries to Par, Heading, Title, ListItem, EnumItem, Place, Grid, Transform,
Stack, Repeat and an actually emitted Table, retaining the prior six boundaries.
Preserve incoming Math for standalone Cell/GridCell and inline wrappers. Roots
with no own rule still establish their actual body boundary through the existing
realize_children path; never normalize the parent's replacement as Flow merely
because its original was external. Preserve the existing save/restore scope and
own-show ordering; do not alter completed-cell/table guard policy or layout.


The archived `equation-scope-boundary-refuters9b/receipt.json` further measures
standalone ListItem/EnumItem and TermItem bodies as Flow, standalone Cell/GridCell
and pdf.artifact as Math, and explicit Quote(block:true) as Flow. The initially
attempted refuters9 was refused by its workspace-equals-build guard after new
L0/tests were added; refuters9b instead verifies every archived build9 input and
explicitly separates immutable product provenance from the new observer workspace.
It is not a fresh build9 or a relaxed source identity claim.
`equation-scope-final-refuters9/receipt.json` confirms block Quote body and
attribution both execute INNER. The valid native Terms constructor remains a
Tekt syntax/argument debt (native succeeds, Tekt rejects), while the original
Terms tuple fixture was invalid in both; neither establishes successful Terms
construction parity. Existing Terms/TermItem domain bodies follow the same Flow
boundary without changing constructors or their errors. Inline attribution
emission and set quote support remain separate, unchanged limitations.

Conditional Quote body scope reads only the existing QuoteElem.block boolean;
it does not infer kind from a render-math style flag, execute a setter or bake
styles into morphology. A guarded Quote(true) arm retains Quote in the exhaustive
false complement. Root own-show still decides before actual body scope. Terms
and TermItem use the measured external body scope; standalone Cell/GridCell stay
inherited. These amendments refine the earlier finite list, not a public API.

## Declared set properties

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/set-contract-package-2026-11-24.pt-BR.md`.
Table declarations of the insertion point overlay the chain captured with the content,
so a table captured before a template's set rule receives it. Declarations inside the
captured content still apply after both. Other captured styles are unchanged.

## List containers (2026-11-24)

While a list, enum or terms rule is in force, consecutive items of a sequence are
grouped before they are visited.

Approved on 2026-11-24: `00_nucleo/diagnostics/lists-package-2026-11-24.pt-BR.md`.

## Grid and table package

An unprepared grid is prepared like a table insertion before its children are realized.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch8` (ADR-0133): the show depth limit is built by `show_rule_depth_exceeded_error` (`MaxShowRuleDepth` with its hints). The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Locatable elements parity (2026-12-04)

See the measurement and evidence in
`00_nucleo/prompts/core/compiler/introspect/locatable.md` (same section).

Evidence: with Terms locatable, `#show list: it => [#it X]` rendered `XX`
(baseline `X`), and two list show rules rendered `CCA • a BDD` (vanilla
`CA • a BD`). `eligible_root_rule` (`recipes.rs:552-564`) accepted any node
with a payload that was not protected, ignoring the set's own guards.

Decided behavior: a bare set stays guarded only by its own rules; a set
wrapped in its occurrence (`Located(Terms)`) is eligible for a rule unless
the set's guards contain it or the rule already has a result for that
occurrence (`occurrence_show_results`). Other nodes are unchanged.

Approved on 2026-12-04 (“Sim, corrija”): vanilla-parity correction of locatable elements.

## Prepared element parity (2026-12-07)

Evidence: `visit` (`01_core/src/compiler/realize/recipes.rs:243` at base) treats a `Label` as transparent and descends into its body, which reaches `realize_root` (`:470`) or a table insertion (`:294`). Decided behavior: visiting a `Label` records its name in `EvalContext::occurrence_label`; `Source` and `ShowRecipe` wrappers pass it on; the next visit takes it, and only the realization of an occurrence (`realize_root`, a table insertion) hands it to `realize_occurrence`, clearing it afterwards. No other traversal order, guard or replacement changes.

Measurement, provenance and the field sets are recorded in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (same section): vanilla prepares an element before its show rule (`lab/typst-original/crates/typst-realize/src/lib.rs:353–402`, `:540–600`); at base `1417721e0f262903ace6f9f40c07709a237f250b` Tekt passed the bare located node (`01_core/src/compiler/eval/rules/apply.rs:661`).

Approved on 2026-12-07 (“Aprovar e seguir”): vanilla-parity correction of prepared elements in show rules without a pipeline phase change.

## Grid cell realization parity (2026-12-07)

Evidence: at base `fc94ba378` a prepared grid (`01_core/src/compiler/realize/recipes.rs:318`) and a generic container were realized by `realize_children` alone, so a `grid.cell` rule product replacing a cell left the grid's children without their positions. Decided behavior: after realizing the children of a grid, `recipes` hands the prepared grid and the result to `realize/grid::settle`, which keeps each resolved cell in its place; nothing else in the traversal, guards or replacements changes. Measurement and provenance are recorded in `00_nucleo/prompts/core/compiler/realize/grid.md` (same section).

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of grid cell fields without a pipeline phase change.

## Paragraph show rule and list parity (2026-12-08)

Measurement: the last case of `introspection/tags.typ:tags-grouping` (`#case(link("A")[A])`, expected `"<p><a></a></p>"`) passes under the pinned vanilla. At base `bb216ad38` (release SHA-256 `2f910b0ca475d10194123540fe43326b4a87c3a325f24bc98b217ea2763a7f31`) it yields `"<a></a>"`. A reduced probe, `#let L = link("x")[A]` then `#context { show par: it => { metadata("p"); it }; L }`, queries `p` in vanilla and nothing in crystalline. Instrumented tracing at base showed the path. The body `L` reaches `realize_pending` as a pending recipe whose rules are the context's local rules (`par` plus `link`). Because not all of those rules are paragraph rules, `realize_pending` (`01_core/src/compiler/realize/recipes.rs:855-868` at base) realizes the body without forming paragraphs, so the new `show par` rule never sees a paragraph. Vanilla groups the lone inline link into a paragraph whose trunk styles are those of the context and applies the local rule (`crates/typst-realize/src/lib.rs:1061-1075,1206-1219`). A body that is a sequence already gets its paragraph from the nested markup recipe, which is why the four earlier cases already passed.

What must hold: when a pending body is a lone inline link (`compiler/eval/rules::is_lone_inline`) and the pending scope has a paragraph rule that is not guarded, the body is realized through `realize_paragraphs`. The link therefore becomes a paragraph that the local rule can show. The all-paragraph-rule branch, sequence bodies, textual and sequence-marked recipes, guards and context-reuse identity (ADR-0072) are unchanged. There is no phase change.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of show rules without a pipeline phase change.

## Shown reference keeps its occurrence (2026-12-11)

**Measurement.** Base `25fb9507b` (clean tree) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`). With `#set heading(numbering: "1.")`, `= A <a>` and `@a`, the rule `#show ref: it => [(#it)]` gives `(Section 1)` in vanilla and `()` in crystalline; `it => it` and `set text(red)` give an empty reference, and so does a reference to a figure or to a bibliography entry. Vanilla continues the same element with its location and only revokes the applied rule (`lab/typst-original/crates/typst-realize/src/lib.rs:353–402`, `:540–600`), so the built-in rule then shows it.

**Cause.** The rule returns the located occurrence, `Located(Ref, L)`. `realize_children` (`01_core/src/compiler/realize/recipes.rs:87–104` at base) descended into its body and rebuilt the `Located` wrapper around the result, while `capture` (`01_core/src/compiler/realize/reference_supplements.rs:232–236` at base) gave the producer a second location `M`. The walk already knows `L` from the original of the `Realized` pair and does not descend into that wrapper (`01_core/src/compiler/introspect/walk.rs:1464–1530` at base), so the producer was never registered, never ran and printed nothing.

**What must hold.** `realize_children` hands a located reference whole to `reference_supplements::capture` and returns the result without another `Located` wrapper, so that the producer is the visual of the occurrence and the walk reaches it. Rule selection, guards, depth limits and every other located element are unchanged.

Classification (ADR-0127): vanilla-parity correction of an internal transport; no public signature, diagnostic, default or pipeline phase changes.

## Delayed contexts count as show steps (2026-12-11)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/realize/mod.md` (section “Delayed contexts keep the shown occurrence”).

**What must hold.** Visiting a `ContextBlock` hands it to `realize::refuse_deep_context` (owned by `00_nucleo/prompts/core/compiler/realize/mod.md`): when the show depth has already reached `Route::MAX_SHOW_RULE_DEPTH` returns the existing depth diagnostic of `show_rule_depth_exceeded_error` at the body of the refused context (vanilla `f(n - 1)` for `#let f(n) = if n == 0 [x] else { context f(n - 1) }` with `#f(65)`), instead of preparing the block; a block whose function is not a closure leaves the position to the enclosing `Source` carrier; so 64 nested contexts compile and 65 do not, as in vanilla. A reference supplement producer is not refused here: it keeps its own call-depth limit, although its contribution still counts as one step. Rule selection, eligibility, order, guards and replacements are unchanged; the protected locations and the rules recorded for them arrive with the context.

Classification (ADR-0127): vanilla-parity correction; no public signature, diagnostic text, default or pipeline phase changes.

## Show rule guards per element instance (2026-12-16)

**Measurement.** Base `4aff8e4da7` (clean tree; release binary SHA-256 `03615876721a69aaadc1a7aa77f3e5509b812013bf40e5ac851fb7ca2d79d469`) against the pinned vanilla (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), 2026-12-15 and 2026-12-16. Of 18 probes of nested show rules, four differed: `#show rect: it => [X#it]` with `#rect(rect())` showed `X` (vanilla `X X`), the same with `box(box[a])` showed `Xa` (vanilla `XXa`), and a rule that matches inside its own product through math was accepted (`show rect: it` inside a `math.equation` recipe with a rectangle inside `cancel`, `frac`, `sqrt`, `abs`, `vec` and others, 12 of 12; vanilla: `maximum show rule depth exceeded`). The upstream section `scripting/recursion.typ:recursion-show-math-realize-indirect` was accepted. Strong, emph, heading, figure, list and textual rules already matched. Vanilla marks only the copy of the element passed to the recipe (`crates/typst-realize/src/lib.rs:384`, `Content::guarded` in `crates/typst-library/src/foundations/content/mod.rs:154`); a content or string transformation ignores the element, so nothing in its product is guarded. The deferred path of this owner (`realize_root`) guarded the whole product with the applied rule (`engine.active_guards.extend(guards)`), so elements inside `it` and elements produced again by the product were never shown by the rule. This is language behavior.

**What must hold.** When a function rule shows an element without a location, the element passed as `it` is a fresh instance (`Content::fresh_instance`), and its occurrences in the product are marked by `realize::guard_instance`. Only the root of a marked occurrence is excluded from that rule (`recipe_root_exclusions`, consumed by the next visit); its children and the rest of the product follow the rule, and the rule does not guard the product. A content or string transformation does not guard its product. Located elements keep their location guard; table cells and term lists keep the guards they carry. Show-set rules keep their guard. The depth limit stops a rule that matches inside its own product.

**Limits.** The error is reported, with the vanilla message and hints, on the element of the cycle where crystalline's depth reaches the limit; vanilla also counts prepared elements and nested layout routes, so the position may land on the other element of the cycle (measured: `recursion-show-math-realize-indirect` reports at the inserted `it`, vanilla at the rectangle; figure and rectangle report at the rectangle, vanilla at the figure). Elements without a shared allocation (paragraphs, text, dynamic elements) keep the guard of the whole product; `issue-5690-oom-par-box` needs the regrouping of paragraphs in the product as well. Nested fractions shown through a show rule still render linearly, and a math rule whose product builds a new element of its kind (`show math.frac: it => $frac(1, #it)$`) is still accepted where vanilla exceeds the depth; both are separate.

**After.** Uncommitted working tree on base `4aff8e4da7` (2026-12-16; files: `01_core/src/entities/content/identity.rs`, `01_core/src/compiler/eval/mod.rs`, `01_core/src/compiler/eval/rules/apply.rs`, `01_core/src/compiler/realize/mod.rs`, `01_core/src/compiler/realize/recipes.rs`, `03_infra/src/pipeline/tests.rs` and the six owning prompts), release binary SHA-256 `e37a1842398011627060a2940ae7a3b9c6cce3755e4b63e4e8873018df92de6a`. Probes: 15 of the 18 nested show rule probes agree with vanilla (the three left are the limits above and a nested `quote` marker that is unrelated), and every recursion probe through math, figures and headings fails with the depth error. Upstream suite: only `recursion-show-math-realize-indirect` changed, from accepted to the vanilla error (`tekt-accepts` 20 → 19); no other class or image diff changed.

Approved on 2026-12-16 (“Seguir com invólucro”): vanilla-parity correction of show rule guards per element instance; reviewed and approved by the user on 2026-12-16 (“Sim, aprovo”).

## Regrouping of a paragraph show rule product (2026-12-17)

**Measurement.** Base `0c4fa41881` (clean tree; release binary SHA-256 `e37a1842398011627060a2940ae7a3b9c6cce3755e4b63e4e8873018df92de6a`, equivalent to it for the compiler) against the pinned vanilla (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), 2026-12-17. The upstream section `styling/show.typ:issue-5690-oom-par-box` (`#show par: box`) was accepted; vanilla fails with `maximum grouping depth exceeded`. In vanilla the product of a paragraph rule is realized in the flow, its inline content is grouped into a new paragraph, the rule shows that paragraph again, and after 512 groupings realization bails (`crates/typst-realize/src/lib.rs:738-748, 855-866`). Probes of 22 products: text, `box`, `emph`, `strong`, `link`, `underline`, `smallcaps` and `text(red, …)` around `it.body`, `h()`, `linebreak`, a symbol, inline `raw` and inline equations fail; `block(it)`, `text(red, it)`, `strong(it)`, a display equation, `none`, spaces and metadata are kept. Crystalline groups paragraphs once before the rules (`01_core/src/compiler/eval/rules/apply.rs:115-120`) and never grouped a product again. This is language behavior.

**What must hold.** When a non-style paragraph rule shows a paragraph whose body is inline, and the product would form a paragraph (`forms_paragraph`: through source carriers, styles, show recipes and sequences, at least one inline item and only inline or neutral items; strong, emph, link, decorations and small caps are inline when their body is), the rule is applied again, one step (`apply_sequence_rule_once`), to a paragraph made of the product. After 512 groupings this fails with `MaxGroupingDepth`. A product that no longer forms a paragraph ends the regrouping and is realized as before. Any variant not listed as inline or neutral ends the regrouping.

**Limits.** `Parbreak` carries no span in crystalline, so the error has no position, as vanilla reports when the paragraph ends the flow; vanilla points at the following paragraph break or block. A product that mixes inline content with the paragraph (`[x#it]`) still nests without the vanilla show rule depth error. Crystalline also forms a paragraph for a lone inline body of a container (`#block[Hello]`) and none for a figure body, where vanilla does the opposite; these pre-existing differences decide whether a product is regrouped there. A rule that inspects `it.body.func()` sees the product itself as the body of the new paragraph, where vanilla sees a sequence.

**After.** Uncommitted working tree on base `0c4fa41881` (2026-12-17; files: `01_core/src/compiler/realize/recipes.rs`, `01_core/src/entities/source_result.rs`, `02_shell/locales/en.json`, `02_shell/locales/pt-BR.json`, `03_infra/src/pipeline/tests.rs` and the three owning prompts), release binary SHA-256 `7b064a66eed5fb026799f6bfed49c929708b9f67163b6834e21dcc414c99366d`. Probes: 31 of 35 paragraph rule probes agree with vanilla; the four left are the limits above and give the base result. The regrouping applies the rule one step per grouping; growing products (`strong(it.body)`, `box(it)`) fail in under 0.2 s. Upstream suite: only `issue-5690-oom-par-box` changed, from accepted to the vanilla error (`tekt-accepts` 19 → 18); no other class or image diff changed.

Approved on 2026-12-17 (“Continue com o próximo pacote de tekt-accepts e as esperas”): vanilla-parity correction of the regrouping of a paragraph show rule product; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Show rules over the symbols that math creates (2026-12-26)

**Measurement.** Measured 2026-12-26 on `0b7fd383e9` (clean tree) against the
pinned vanilla (`e36333ee02be2066…`). A textual show rule (`show "(": …`,
`show sym.paren.l: …`, a regex) reached a symbol written on its own, and none of
the symbols that a math element creates: delimiters of typed groups, `lr`,
`mat`, `vec`, `cases` and `binom`, the comma of `binom`, the slash and added
parentheses of a horizontal or skewed fraction, the radical, accents, braces and
primes. Vanilla applies the rule to all of them
(`typst-library/src/math/ir/resolve.rs` creates each one as a symbol and
realizes it; `typst-realize/src/lib.rs:302-327` applies textual rules per
element in math). Of nine suite sections about these rules, seven match the
pinned vanilla exactly when the rule is removed.

**Classification.** Language: which symbols a show rule reaches. It changes what
a document shows, so it is a contract decision (ADR-0127), taken by the user on
2026-12-26 (“Opção C”): delimiters, radical, braces, accents, comma, slash and
primes; colour, size, font, stroke and another character. Arbitrary content in
place of a symbol stays out.

**What must hold.**

- Inside math, when a textual rule matches a symbol that an element creates, the
  rule is realized once for that symbol and the result travels with the element
  as the internal style `math.symbols`. Entities do not change.
- Elements with no matching rule are returned as before.
- A comma that `binom` inserts, and a punctuation mark held as math text, follow
  the rules of their symbol.
- Two to four primes are the symbols `″`, `‴` and `⁗`. A longer group of primes
  is not reached, as in vanilla.

**Limits.** A rule whose result is not a single styled symbol or a text, such as
a box or a sequence, leaves the symbol as it was.

Prepared on 2026-12-26; reviewed and approved by the user on 2026-12-28 (“Sim, aprovo”).

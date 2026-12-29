# L0 — Source plans and incremental physical-page introspection
Hash do Código: 11a490f3

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/bundle-numbering-input.toml sha256:2e87970ea88f2802436705618856cc6aff0563d0fdbe8724d3d0221e59d494d9
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/math/equation-membership.toml sha256:c453fc4847b1ceadea125f4901cfcfe4efcb5d0b320a6ddf9ae22d3ada05a21b
- 00_nucleo/prompts/_nuclei/math/external-flow-body.toml sha256:2f215ea73f3cbfdeb8c8ae01cfb8fe41814609a80bf1a98b1d936599be6155b5



Layer L1. Exclusive productive consumer: `01_core/src/compiler/introspect/page_running.rs`.



## Evidence before decision

The approved package is `lab/results/set-page-header-2026-10-21/agents/core/proposal.md`, SHA-256 `f509e593d67ec2c2ca19f9c32f2d561a9149d4db903e5b12f11d76dbf9cbdaa2`; its exact additive public declarations are frozen in `lab/results/set-page-header-2026-10-21/agents/core/api-declarations-final.json`. Human approval of review `cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039`, recorded in `lab/results/set-page-header-implementation-2026-10-21/approval.json`, ratifies this exact public/phase scope under ADR-0127. Approval provenance and implementation receipts belong under `lab/results/set-page-header-implementation-2026-10-21/`; the reviewed package remains immutable.

The clean baseline is HEAD `63b7b96b99109b61655b373dc0d248beb7838f86`. Exact before texts/hashes, UTC and working-tree state for this ownership domain are in `lab/results/set-page-header-implementation-2026-10-21/agents/index/before-l0.json.gz`. Fresh current-pin bilateral receipt `lab/results/set-page-header-2026-10-21/baseline-parity/receipt.json`, SHA-256 `38520d31351eb01fe7a191243a6a36318aba0c60473e0a2cc54103b36d8866bf`, records four distinct raw header/body Figure occurrences across two pages, source query order background/header/body/footer/foreground, located per-page Context metadata, distinct footer updates, and an inert overwritten panic template. Product omissions and PageRun position debt remain explicit. Ambient evidence records page-effective 20/30pt styles rather than template-creation 10pt. These are language values and refusals, not Rust equality, allocation counts or frame-order mechanics.

`01_core/src/compiler/introspect/walk.rs:391-404,785-1011` and `01_core/src/compiler/introspect/populate.rs:19-311` record both ordinary roots and auxiliary nonquery execution facts. `01_core/src/compiler/introspect/heading.rs:152-280` creates derived facts sharing a Location; `01_core/src/compiler/introspect/labelled.rs:233-345` also records facts without a locatable root. `01_core/src/compiler/introspect/parent_index.rs:14-57` derives source parents from balanced source tags. These measurements require a complete source plan and independent source-parent relation; a marginal-only or Location-only list cannot schedule every semantic fact.

## Exact public contract

Expose only the ratified `PageRunningIndexInput<'a> { body: &'a PageRunningBody, target: EvalTarget, running: Option<(&'a PageRunningTrace, &'a SealedPageRunning)> }`, `prepare_page_running_body(content: &Content, ctx: &mut EvalContext) -> SourceResult<PageRunningBody>` and `introspect_with_page_running(documents: &[PageRunningIndexInput<'_>], features: Features, ctx: &mut EvalContext, engine: &mut Engine<'_>) -> SourceResult<(TagIntrospector, Vec<LocatorSeed>)>`. No additional public constructor, packet ID, event enum, getter/setter, entity field, trait method or legacy signature change is authorized.

## Source plan and authority

Preserve the original Content unchanged: no Located/Styled/metadata marker is inserted for packet addressing, and semantic fields are not cleared in a clone later exposed as a language snapshot. Own a complete closed, static typed Content partition and finite owner-typed child-edge/index plan. Existing original-versus-visual and selected Table/Cell/Outline/Ref rules remain authoritative. Source roots, no-Location facts, root/derived facts at the same Location, generated Context execution roots, labels, metadata, state/counter actions, bibliography and deferred derived projections have explicit source operations. Store complete chain/language/span/label/field snapshots and source-parent provenance at their causal source boundary.

Packet addresses are transient private plan identities, never Locations or language objects. The immutable Arc-owned plan is protocol authority; exact shared authority proves stored provenance only, not arbitrary callback equivalence. Retain complete immutable environment data separately from template creation capture. Environment IDs identify a declared source/capture/page-effective frontier in that plan; never deduplicate or prove styles by generic Value/Func equality, Debug/hash, collapsed chains or text. A changed effective environment invalidates its old resolution even when page/slot/geometry is unchanged.

Reserve existing Located and Context identities in all operational SetPage/PageRun templates, including overwritten templates, before assigning any raw occurrence. Reservation admits no element, action, producer or callback. Allocate every newly needed actual occurrence through the installed existing ContextOccurrenceArena retained frame and its allocator; obtain a Location without wrapping the publicly retained original Content. Preserve intentional Located aliases and first observation; repeated raw physical insertions have distinct retained occurrences. No second arena, standalone private Locator domain, numeric/page-derived Location or hash identity.

Operational templates remain deferred until actual requests. The ordinary PageRun body is planned; PageRun running fields and opaque SetPage templates are reserved/captured rather than indexed as emitted children. Existing entity traversal and legacy unplanned entrypoints retain their own contracts. Source evaluation, kind inference and callbacks do not run in preparation of this plan.

## Incremental semantic construction

Validate exact body/source/environment authority, complete admitted packet coverage, correct parent/child edge, selected four-slot request provenance, physical ownership, deliberate aliases and rollback state before Complete. Unknown, stale, foreign, duplicated/conflicting or missing admission never becomes an empty successful index. The trace is typed data, not FrameItem/PDF inspection or sorted coordinates.

Schedule source operations into the existing incremental population/helpers before any order-sensitive history/query projection is calculated. Do not permute counters after copying body-only kind/label/metadata/bibliography/state vectors. Install complete causal order independently of numeric Location identity, then populate root snapshots and actions in that order. Derived heading/label/outline facts read the correctly ordered candidate at their specified root/post-child boundary; retain source operands instead of stale preliminary numbers. Source parent relations remain independent from flattened physical operation order. Marginals are separate roots, not children of whichever body node spans their page.

For each accepted physical page use background → header → body → footer → foreground. Nonpaint CounterUpdate/StateUpdate/Metadata/Context facts and existing Realized original-only registrations are not omitted. Actual selected running plans join the body at the admitted slot; dormant templates contribute nothing. Preserve shared bundle arena/document starts and actual per-document Paged/HTML targets. HTML does not gain paged running-template admission.

Coordinate existing bibliography conversion, outline construction, Counter/State display and Equation/Heading callbacks, typed Figure demand and Page current/final snapshots only after the candidate's source-derived stores have the complete admitted causal order. Preserve demanded-only State behavior, callback diagnostics, strict contextual read replay and the existing five-attempt transaction. No source reevaluation, alternate solver, result cache, fabricated fold read or global observation weakening. Return a fresh private candidate and publish only after existing per-store sealing agrees with the accepted physical generation.

## Private cooperation and acceptance

Private compiler-descendant types/helpers may connect the approved layout/realize protocol by parent descent; do not add `pub(crate)` convenience bridges or reverse entity-to-compiler imports. The finite dispatch catalogue `lab/results/set-page-header-2026-10-21/agents/parity/descendant-site-classification.json` defines inspected source, generated-wrapper, generated-only, measurement and deferred paths. Uncertain rich/cached paths require their owning L0 proof before implementation Complete; this is not permission for unknown public APIs. Preserve immutable Content morphology and legacy None/unplanned rendering. Follow ADR-0109 static feature delegation and ADR-0073/0074 separate store sealing; do not resurrect global from_tags/Frame introspection. The source-planned physical schedule is the specifically approved extension of the intr-accessible incremental construction boundary.

Require actual functional RED before productive repair and independent source-language tests: repeated headers/footers and raw reuse, four-slot counter/query order, page-effective styles/local overrides, actual Context here/get/final locations, overwritten inactive templates, no-paint updates, repeated-label refusal and source origin, bundle starts/HTML isolation, original/visual snapshots, source parents across pages, packet authority/coverage/edge rejection, retained retries and aliases, measurement/deferred rollback. Preserve all prior tests and F/G evidence/policies. New Content alternatives must force owner review through attributable E0004 witnesses, without catchalls, suppressions or moved neutral fallbacks. Validate all existing suites/build/strict lint/Clippy/Rustdoc/fmt/forward and reverse lineage/Nucleus DAG. Retained unrelated geometry, full caption/HTML and diagnostic gaps remain separate measured obligations; no complete page-running parity claim.

## Provisional discovery boundary

The existing ordinary source-realization owner may privately request a source-order body-only provisional index after its canonical occurrence finishing, when operational templates require physical discovery. This is not the public Paged index facade and is never a completed physical result. Reuse the same typed source plan/incremental facts, preserve all already canonical body identities and exclude operational templates without modifying the retained Content. This private path assigns no new source identity, executes no callback or demanded runtime fold, and manufactures no position/page/history. A missed unlocated productive body root is an invariant failure for the ordinary realization owner to correct. The public preparation facade still requires the installed shared retained frame and does not publish stores in ctx; the public Paged index still requires a matching actual trace/store pair. Existing retained read validation decides provisional observations against the eventual complete candidate.


## Retained document scope and derived identities

### Evidence before decision

`01_core/src/compiler/introspect/entrypoints.rs:159-172,201` returns the Locator checkpoint preceding each document's Page counter boundary; `03_infra/src/pipeline/context_stabilization.rs:1962-1994` deliberately reconstructs that boundary as `Locator::from_seed(start).next()`. A preparation-time high-water checkpoint is not such a boundary when the body's roots already carry Locations, and the first physical root can instead be a header Figure. The implementation diagnostic audit is recorded under `lab/results/set-page-header-implementation-2026-10-21/agents/index/`; this is an internal causal correction within the approved shared document-start contract, not a new language identity API.

### Contract

Public document-body preparation reserves one retained document Page-scope occurrence through the installed shared arena/frame, preserving its original allocation seed alongside its Location. Contribution and provisional source plans reserve no document boundary. Return exactly that stored document seed; its existing Locator replay reconstructs exactly the stored Page boundary. Observe the boundary before that document's source operations and apply the existing Page Set(1) action before those operations. It is an internal scope boundary, not a query element or fabricated position. The root's first physical element never substitutes for this boundary. The plan retains the arena's nominal private capability; actual preparation and source/contribution binding reject a foreign installed owner before effects. Retrying the retained frame preserves seed, Location and owner together.

Derived OutlineEntry identities are allocated only after all admitted heading prerequisites exist, through the same arena and a retained index frame installed by the existing caller. The feature owner receives a private allocator callback; legacy Locator-based entrypoints remain unchanged. Do not synthesize an independent allocation domain or infer identity from numeric/page order.


## Reservation at suppressed carrier roots

`01_core/src/entities/content/traversal.rs:436-437` deliberately preserves public bottom-up Located-root callback suppression. Consequently a public map callback at Located(SetPage) observes the wrapper but not the immediate opaque SetPage root or its deferred template fields. The physical source preparer's private reservation traversal explicitly recurses into that body root, observing its wrapper Location first. It reserves both original and visual aliases of Realized without admitting either tree; visits captured recipe floors and Context IDs; and recursively reserves all four opaque SetPage templates. Use private pre-order static enumeration with explicit carrier decisions, never alter entity traversal's callback contract or interpret reservation as semantic admission. A dormant template's Location and Context floor must remain reserved even when its SetPage is immediately inside Located.


## Conditional bibliographic reference sources

The existing bibliography owner converts known Ref roots to Cite before ordinary population (`01_core/src/compiler/introspect/bibliography.rs:17-26,48-55`), and `01_core/src/compiler/layout/references.rs:57-66` renders that same selection by delegating to Cite. Cite's selected supplement is an actual rich child; an ordinary nonbibliographic Ref supplement remains terminal. The source plan must preserve this established selection without changing original Content or eagerly admitting Ref children.

Reserve a private prospective Citation identity at an actual non-original Ref source, reusing a forced Located alias when present. Keep it auxiliary, never make ordinary Ref publicly locatable. Plan its CitationSupplement subtree with an explicit owning-Ref conditional provenance. Only bibliography keys from actually admitted Bibliography sources activate that projection and subtree; dormant SetPage/PageRun templates and inactive Ref supplements supply no keys or effects. Resolve bundle-global keys before population, preserving the existing known-key conversion. The selected Ref root populates the existing Cite snapshot/payload at its reserved auxiliary identity and does not create a Figure numeric-reference demand. The layout owner records that selected Citation's actual geometry and routes the exact conditional child. Validate active conditional coverage before Complete and reject inactive phantom admissions; Pending may source-splice a newly selected, not-yet-painted child exactly as for a newly bound running contribution. Preserve aliases, citation/back-reference order, source parents and both target boundaries; no global Ref traversal or source reevaluation.


## Deferred source anchors and physical positions

Current-pin `lab/results/set-page-header-implementation-2026-10-21/oracle-crosspage` records `note-causes-next-body-page` and `note-child-on-later-page`: query order remains H1(1,page1), FIRST(2,page1), NOTE(3,page2), H2(4,page2), SECOND(5,page2). The note's eventual position does not move its source insertion after the next page's header. This refutes ordering semantic packets by their final geometric page. Admission.page is the owning source-emission page/slot anchor; deferred subtree source events retain that anchor through frame moves. Sealed Position.page independently records the actual accepted physical paint page. The index orders source anchors and slot admissions, never assigns an admission page from coordinates or sealed geometry. Ordinary running slot keys still refer to their actual selected physical page. Preserve the measured source-relative note/header ordering and both actual page fields without geometry-derived semantic reconstruction.


## Original-view lineage

`01_core/src/compiler/introspect/walk.rs:408-413,596-624,1025-1032` preserves a subtree-wide original-walk depth independently of its root-only decision. Every unprepared Figure under an original subtree is pruned, including beneath Sequence/transparent carriers; a prepared original Figure, Table or Block root is registered without its children. The planned builder retains an independent original-lineage bit, marks genuinely pruned unprepared Figures explicitly, and allocates/adopts no source facts for those pruned subtrees. Descending ordinary children must not reset this lineage. Prospective bibliographic conversion, bibliography-key collection and actual Figure/Ref formatting demands use the visual view only, matching their established separate walkers; canonical original root snapshots remain queryable under the existing rules. A pruned original is neither an operational template nor an unknown leaf. Complete coverage excludes its explicitly pruned operations, while real visual children retain all required phases.


## Page-wide environment frontier

Measured source evidence precedes this qualification: `01_core/src/compiler/eval/markup_stream.rs:305` marks the lexical set-rule flow tail with `eval.flow.scope=true`; native partial text styling lacks this provenance. The actual unchanged `physical_page_partial_body_styles_do_not_replace_page_environment` regression fails in `lab/results/set-page-header-implementation-2026-10-21/focused-diagnostic-7/tests.log`: the selected header receives 11pt rather than the surrounding page-wide 20pt. The four source-level measurements are retained by the layout protocol owner. This is a continuous internal parity correction within the approved physical phase, not a new style/default capability.

The source plan shall classify page-wide environment frontiers from its owned source-edge ancestry. Root and transparent Source/Located/ShowRecipe/Realized visual carriers may lead to ordinary top-level Sequence parts. StyledBody may continue that frontier only for an actual lexical flow-scope marker. PageRunBody is a physical body frontier; ColumnsBody continues only for the generated page_columns wrapper. All feature/local bodies and original/operational/conditional lineages stop this route. This nominal decision does not compare StyleChain, values, contents, functions or pointers. Root environment provision remains available even when no further body frontier exists. Layout observes only this classifier and the already stored exact environment; a singleton global set-rule body is eligible without requiring a Sequence wrapper.

Acceptance preserves the existing four-case language regression (partial inline, local Block set, partial inline between root text, and full-root set), page-effective inherited20/30, explicit inner override, PageRun/page-columns and unchanged Request.matches authority. The private classifier and its source-tree tests do not authorize a public field or signature. Existing invalid-frame controls remain unchanged; validate an actual allocation owner before reserving any source identities.


### Prepared Table source coverage

The unchanged language `physical_page_cells_and_columns_preserve_source_routes` actually passes its Grid case and fails the prepared Table case with an unverified source plan; the exact evaluated source and frozen generation log are in `lab/results/set-page-header-implementation-2026-10-21/runtime-observation-1/physical_page_cells_and_columns_preserve_source_routes.log`. The raw synthetic Grid/Table phase control independently passes in `lab/results/set-page-header-implementation-2026-10-21/grid-route-observation-2/receipt.json`. These measurements distinguish raw routing from prepared TableCell/Realized transport; neither establishes a convenient exception for prepared content.

Acceptance shall include the actual evaluated caption-bearing Table source, its complete required root/post phases and unique packet admissions, preserving both Figure aliases/labels and selected caption/body descendants. Missing and duplicate phases must be attributable to the precise prepared source packet before changing the owning router. The language source, expectations and strict verification remain unchanged. A pure in-memory World test may execute the existing eval/runtime-index entrypoints to construct that actual prepared boundary; it does not add a phase or authorize the legacy renderer to reconstruct physical source membership.


The prepared isolated Table control passes in diagnostic round8 while the unchanged full-source Table program still refuses source verification; the latter includes a captured SetPage header and a retained body Context. The special template-aware occurrence finishing branch is therefore part of the source-bound acceptance boundary. Preserve every required body packet/phase exactly once in the first Pending physical transcript even before the requested header has been resolved; operational template packets remain dormant. Diagnose this actual complete evaluated source rather than guessing from an isolated prepared Table or weakening whole-document verification.


## Transform source descendant preservation

Source measurement: `01_core/src/compiler/introspect/walk.rs:1301` descends Transform.body; `01_core/src/compiler/layout/transform.rs:48,526` already obtains the declared TransformBody cursor for actual paint, keeping measurements unplanned. The source-plan edge vocabulary declares that edge, but the current builder still places Transform in its terminal complement. These are precise mechanical source/transport observations, not evidence that a transform changes source membership. The new source-plan contract already requires preserving actual source descendants through these wrappers; omitting this entry is an implementation gap, not a new public capability or phase.

A Transform must own its exact TransformBody child address and preserve the existing source parent, styles, aliases and descendant semantic facts. The source-tree change does not alter any transform operation, geometry, default, measurement or cache. Acceptance includes an identity transform containing a real Heading: the Heading remains one queryable source member with the same body, and actual physical paint covers its required phases once and supports incremental construction. Preserve the ordinary unplanned transform behavior and all existing source-plan controls. An observed difference with vanilla in transform language behavior would require independent bilateral evidence, rather than treating Rust traversal mechanics as parity by themselves.


## OutlineEntry original snapshot and actual body

Bilateral source-bound measurements distinguish the cases before changing this policy. `lab/results/set-page-header-implementation-2026-10-21/route-probes11/receipt.json` and `lab/results/set-page-header-implementation-2026-10-21/route-probes-baseline/receipt.json` record prepared body-show Metadata/Figure programs accepted by both the verified baseline and pinned oracle while the new channel rejects their source plan. Actual-outline Metadata/Figure programs separately fail new-channel stabilization. Raw body-show and default-entry acceptance/diagnostic gaps also exist at baseline and remain separate debts. Global metadata observations are meaningful; empty `<probe>` queries are not additional observer proof.

An OutlineEntry reflected in an own-show `Realized.original` retains its exact element/borrowed-body template and root identity. That immutable original is not an actual second child emission: a raw descendant in that stored template must not acquire an allocation or a required semantic child phase solely because the original is reflected. The actual realized replacement remains an independent source contribution with its real allocated identities. A canonical or actual visual OutlineEntry may still emit its selected borrowed body and retains its typed body route; this original-only distinction does not make that language content terminal. No structural equality, fabricated Location, alias equivalence or fake leaf is authorized.

Acceptance includes a real-arena original Entry snapshot with a raw Metadata template and an independently located actual replacement. Allocation-free provisional indexing must preserve the Entry/root template, admit the actual Metadata once and never attempt to allocate a stored original child. The unchanged prepared body-show language programs must compile again; the existing borrowed-child count difference with the pinned oracle is not certified away. Actual-outline stabilization requires an independent causal diagnosis, not an extra solver or this original-only test as a proxy.


## Actual Outline title versus the legacy fallback slot

Source evidence before decision: `01_core/src/compiler/introspect/page_running.rs:556`
reserves an auxiliary title for every Outline, and its post-child operation at
line1803 adds that slot to Heading membership. The baseline
`01_core/src/compiler/introspect/walk.rs:1433` used that compatibility projection
because its published index preceded Outline realization. The new physical index
instead includes actual realized children. `01_core/src/compiler/stdlib/foundations/query.rs:69`
returns bare Location when a compatibility slot has no source snapshot; the actual
infra diagnostic13 observes this as field access on Location. This is mechanical
source evidence, not a ratified new language object.

An Outline without a realized body may retain its existing fallback title slot.
Once its actual realized body contains its title Heading, that actual Heading is
the sole title occurrence; no extra compatibility title slot may be allocated or
added to Heading membership. Preserve its actual snapshot, own Location and
outlined=false source style, and preserve the separate source Heading. No global
Heading filtering, query suppression, borrowed-body removal or fake Location is
allowed. Acceptance constructs one realized title plus one source Heading in a
real retained arena and requires exactly two Heading locations with complete
actual snapshots, not three memberships or an unreflectable auxiliary.


## Actual Outline entries versus compatibility synthesis

Source measurement before decision: the public source-plan facade at
`01_core/src/compiler/introspect/page_running.rs:2502` invokes
`01_core/src/compiler/introspect/outline_entries.rs:16` after admitting actual
source packets. That compatibility algorithm iterates all retained Outline
records without distinguishing an already realized body; it can add a second
entry for an actual entry already emitted by that body. The legacy ordinary
published index precedes the realization phase, while this candidate includes its
actual products. These mechanical paths must not define duplicate language
objects.

A realized Outline's admitted actual entries are authoritative. Compatibility
synthesis applies only when the actual realized body is absent, and preserves
all existing ordering/depth/prefix/fill/temporal-location rules for that case.
Do not discard actual Entry bodies, suppress selectors, deduplicate unrelated
locations by content or merge genuine repeated entries. Acceptance uses the real
public target-aware index facade under a retained arena/Engine: an explicitly
untitled realized Outline containing one actual Entry and a separate source
Heading has one Entry snapshot, not an additional synthetic compatibility Entry.


## Plan-local payload ownership of transparent carriers

The nominal-ancestry diagnostic at
`lab/results/set-page-header-implementation-2026-10-21/outline-path-17/receipt.json`
rejects canonical Source wrappers around actual Outline and Heading roots before
SourceBody descent. The source at
`01_core/src/compiler/introspect/extract_payload.rs:20` intentionally unwraps both
Source and Located for its generic consumers. Consulting that transparent helper
as if it classified a plan packet's own payload assigns semantic ownership to a
carrier and can reject a valid Source(Located(actual)) during allocation-free
provisional indexing. A Located carrier can also publish the child too early,
preventing the real Heading packet's own begin/post-child projections.

Use a private plan-local own-payload decision that excludes Source and Located
carriers while retaining the generic extractor unchanged. Apply that decision
consistently to builder allocation, semantic parent ownership, required phases,
semantic-root lookup and root application. Keep the Located node's real alias
Location, allocator reservation and forced child identity; Source keeps its span
and transparent typed child. The actual child alone publishes payload, query
snapshot and Heading projections. A raw unlocated actual child still rejects
allocation-free indexing; no Source allocation, subtree suppression, fabricated
Location or generic transparency change is allowed. Bibliography's existing
closed actual-Ref-only projection remains unchanged.

Acceptance wraps a real Located Heading and its real Located Metadata child in
Source, then allocation-free indexing must retain exactly those two identities,
one Heading/TOC entry, the actual child snapshot and Metadata parent relation.
Unlocated Source-wrapped Heading/Metadata still reject. Preserve a sourced Located
known bibliography Ref and selected rich supplement without a carrier-owned Cite.


## Private source-builder structure and explicit allocation decisions

The actual strict Clippy receipt
`lab/results/set-page-deferred-corrections-2026-10-21/candidate-2/validation-remainder/clippy.log`
reports `too_many_arguments` on `PlanBuilder::build` and `type_complexity` on
its six-field child tuple. The complete SARIF at
`lab/results/set-page-deferred-corrections-2026-10-21/candidate-2/lint-candidate/after.sarif.gz`
reports V17 on the `None` allocation arm combining non-template role and
allocation permission. Exact before source/owner texts, full SHA-256 hashes,
HEAD, UTC and dirty-tree stat are retained in
`lab/results/set-page-report-blockers-2026-10-21/agents/index/before.json.gz`.
These are mechanical maintenance findings, not evidence of a language defect.

Represent the inherited node-building inputs and pending child descriptions
with distinct private nominal carriers and named fields. Keep every source edge,
child order, environment, source parent, label, forced Location, role and span
unchanged. Preserve the exhaustive static Content partition and the existing
original/conditional lineage save-and-restore boundaries. No private carrier
authorizes a public API or a new identity domain.

Make the location decision explicit: a forced Location wins; an unforced
operational template remains unallocated; every other unforced source requires
allocation permission and otherwise returns the existing invalid-plan error.
Invoke the existing allocator exactly once only on the permitted branch. Do not
hide a conjunction in a helper, suppress diagnostics, widen authority, skip
coverage or change a phase. This is ADR-0127 continuous internal flow.

Acceptance retains all existing source-plan and physical-page controls with
unchanged expectations, and requires the actual strict Clippy/V17 findings to
clear. Root integration validates full tests, forward/reverse lineage, Hash,
strict rustdoc and the complete unsuppressed Tekt stream under the existing
resource limits. No new language-parity or performance claim follows.

The source-index consumer may access the same transcript facts through a
compiler-private boxed `PageRunningTraceData` carrier owned by the layout
protocol. This representation change keeps `PageRunningTrace` public and opaque
with exactly the same public result and field types. Read the original nominal
source authority, completeness, requests, admissions, positions and page stores
from that carrier without changing their order, ownership, clone semantics or
verification. Do not expose a public Deref or accept a transcript by numeric,
structural or allocation-address similarity in place of shared source authority.


## Zero-copy Repeat dispatch and inactive source contribution

### Measured language boundary

`lab/results/nested-fractions-repeat-2026-10-21/zero-source-oracle/receipt.json`
records exact UTC/HEAD/dirty stat, immutable source/fonts and the ratified oracle
commit/tree/binary. The source preserves the earlier positive Repeat body and
changes only its known Box width to80pt and gap to−100pt. The oracle composes the
body but emits no X, and its final observable results are STATE0 COUNTER0 LABELS0.
The positive body source remains STATE1 COUNTER1 LABELS1 in the immutable
`acceptance-before/measurement.json.gz` receipt under that same task. Composition
once therefore does not imply active final semantic membership when no copy is
selected. These are language effects and query membership, not painted-frame
inference or integer identity.

### Private selection and strict acceptance

Retain the complete raw source-dispatch transcript, including each required
Root/PostChildren phase, source authority and order. A zero-copy Repeat may record
only an opaque private inactive-RepeatBody proof bound to the current actual
Repeat source, its exact typed RepeatBody child in the same Arc source plan, and
the completed one-body dispatch. Do not substitute bibliography conditional_ref,
source equality, packet-number intervals, absent ink or missing geometry for this
source-owned selection. A positive count retains one active source occurrence;
its repeated visuals cannot create more source membership. Parent and siblings
outside the selected body remain active. Nested inactive bodies compose by actual
source ancestry without losing any raw dispatch proof.

Validate source/slot authority, foreign-plan rejection, complete required phases
and duplicate phases against ALL raw events before any semantic filtering.
Validate each inactive proof, reject forged/wrong typed edges and duplicate or
incomplete proofs, then filter only that exact source subtree's semantic
contribution before bibliography-key selection and index population. A missing
or duplicated event cannot be excused by inactivity. Ordinary zero-paint metadata
and updates remain active unless this source-owned zero-copy Repeat selection
excludes them. Inactive source identities stay reserved; no reevaluation,
reallocation, extra Context solver or retry-budget change is authorized.

Keep ordered() as ALL raw events. Store private selection state inside the cloned
PlannedPass/trace transaction so checkpoint restore is atomic. Preserve normal
positive Repeat bodies, actual source/effect order, ordinary source positioning,
foreign capabilities, complete-candidate gates and all prior tests. Add causal
actual-layout tests for zero versus positive membership, nested source boundaries
and missing/duplicate/foreign raw corruption before implementation. Final
acceptance must reproduce both measured 1/1/1 and0/0/0 with all real copy counts,
page/text/position/diagnostic controls unchanged.

This is an ADR-0127 continuous internal parity correction within the existing
layout→source-index channel: only private implementation metadata/methods change.
No public entity field, public method/signature, product mode/default, compatibility
break or pipeline phase is authorized. Preserve the pinned physical-page nucleus
and its complete coverage, transactional admission and source-derived-index
obligations. Source-dispatch coverage and active final contribution are distinct;
inactivity never weakens coverage or reconstructs membership by walking paint.

The existing conditional-source completion and Label target search also inspect
the source plan (`compiler/introspect/page_running.rs:1538` and `:1806`). They must
not reactivate a privately excluded body: apply the validated activity selection
to completion expansions and conditional-effect requirements, preserving every
active conditional obligation. Resolve a Label's payload target only through
Root packets already observed in this candidate; transparent no-fact wrappers
may still be traversed. Track actual source-plan authority and packet membership,
never Location equality, source-value equality or painted-frame contents. This
consumes the private proof owned by
`00_nucleo/prompts/core/compiler/layout/page_running_requests.md`; it does not own
proof construction or layout dispatch. Source-only provisional/HTML behavior
remains unchanged, and final positions continue to project only selected events.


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

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Approved document-local numbering input (2026-10-28)

Measure before decision: readiness-fixes-2026-10-28/physical-candidate-execution.json,
its source archive and full preservation log bind dirty HEAD212aed0449, exact
diffstat, inputs and UTC. p1486 keeps /St20 and /St22 but the last PDF paints10
instead of20, because run_planned consults global PageStore by local ordinal.
The review review-bundle-numbering-input.md SHA-256
d248aa88694a06da945a2036ec33887fcbba0f67adf3e3bd7ccb30757354670d was approved
in direct human reply, retained in bundle-numbering-input-approval.json.
This ratifies only the named additive method and its local transport, superseding
earlier no-new-API clauses only for that method; all other boundaries remain.

The existing source builder initializes the new private numbering input absent.
SourcePlan fields, document boundary, source parents, root IDs and allocation
authority remain identical. The input is wrapper-local layout data, never a new
source packet, source plan field, fabricated position or first-element boundary.

Require functional RED→GREEN, original integrated controls, complete technical
gates and independent PDF/SVG/word/page/0.001pt validation with source provenance.
Finite tests do not certify general parity, geometry, performance or JPEG.

## One membership per actual Entry Location

Measured physical4 identity query reports three entries; the source-bound
outline-entry-alias-before receipt confirms all three carry the SAME Location.
Construction::apply already records a payload root only when absent from
intr.elements, but OutlineEntry's post-child special registration appends its
location unconditionally. Retain every raw phase/admission/completeness check
and original/visual snapshot; register OutlineEntry kind membership only once
for the same actual Location. Distinct Locations remain distinct even with
identical Content. This is a semantic membership correction after complete raw
validation, never suppression of raw events, content dedup or a fake entry.
The original source/template and actual-body contracts above remain mandatory.

Functional RED receipt: entry-text-weight-red.json/log and source archive retain
exact inputs/HEAD/dirty list/UTC and --no-fail-fast execution. Core records one
actual suffix at81.391pt instead of the regional right edge; four actual Entry
query tests and one real static-font emitter fail in infra. The hidden Entry
control and all prior readiness tests remain green. Preserve those logs rather
than treating later tests as historical RED.


## Measured Equation membership and original snapshots (2026-10-29)

### Measurement before decision and diagnosis

`lab/results/construction/diagnostics/readiness-fixes-2026-10-28/equation-kind-extra9/receipt.json`
records native nested block counter(1,) versus product(2,), and native one Equation
versus three product memberships. Fresh immutable product10, SHA
681cea51ff5325b36fe1845f822c059ef8971a19b56f70bac4b921d8887937eb,
is bound to full source/build/UTC/HEAD/dirty stat by math-private-build10.json
and its source archive. `equation-membership-label-before11/receipt.json`
measures native missing-label errors for inner references while product compiles;
Flow Box and outer references succeed in both. Native nested styled/metadata
cases have one Equation, product two.
`equation-membership-original-before11/receipt.json` independently measures
identity/show-set direct Metadata=M once in both; nested variants add an unwanted
product Equation. Hiding or replacing the outer Equation yields metadata=[]
natively but [M] in product, proving admission of stored original children.
Pinned oracle commit64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17
and binary SHA22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34
are checked by these receipts. Source, argv, UTC and exact state are retained.

The existing generic contracts omitted Math-specific root eligibility and did
not include Equation in the bounded original-only shallow policy. This is an L0
coverage gap materialized in code, not merely hash drift. General semantic promises
do not substitute for an explicit productive rule. Amend L0 first. Acceptance
concerns language queries, counters, fields and errors, not Rust traversal identity.
Before texts/hashes/HEAD/dirty stat/UTC are archived in membership-before11.json.gz.

### Internal decision and preserved approvals

Consume equation-membership and the measured external-flow-body nucleus. Keep
all four readiness approvals exactly as ratified: no public surface change or
phase move. This is ADR-0127 continuous language parity within the existing index
construction boundary; compatibility there means binary/API. Private inherited
Math provenance is not Figure-kind inference, evaluation or callback execution.
No public field, trait/signature, arena, solver, default, retry or budget change.

Preserve canonical raw body fields, original/visual identity and active source
parents. Exclude only the nested Equation semantic root and its own label/counter;
retain every actual descendant fact and all raw source phases/authority checks.
Stored original Equation body is a snapshot, not an actual second child source;
its fields stay intact. Root-only original and actual visual policies apply only
to Equation in addition to the already documented Table/Block/Figure cases.
Do not generalize to arbitrary originals, filter queries after population,
deduplicate by value/text/hash, clear snapshots or suppress unknown packets.

### Acceptance and remaining scope

Functional RED then GREEN in legacy and typed-plan owners: nested root/counter,
inline versus actual Flow boundaries, untouched canonical body, ignored inner
label with no unreferencable fallback, preserved outer/Flow labels, hidden
original Metadata absent and actual visual Metadata once at its actual Location.
Retain strict missing/duplicate/foreign raw-source rejection and opaque math.
Native-label diagnostic remains missing label; do not silently retarget it.
All old tests/expectations stay. V15/V26 before V5/reverse seals; full warning-
denying lint, all12 technical gates, actual fresh release, broad PDF/SVG/0.001pt
and independent paint preservation, historical1720 and both original JPEG
campaigns remain required for final qualification. No tolerance/flag/recipe hacks.
Nested glyph painting and deferred Context own-show are separate remaining debts;
this index correction does not certify full math or product parity.

### Exclusive typed source-plan transport

Retain inherited Math in compiler-private PlanBuildContext/PlanNode data, derived
from actual typed parent boundaries through the shared exhaustive decision.
Initialize document/contribution roots in Flow. This is provenance propagation,
not source evaluation or semantic Figure-kind inference during preparation.
Keep private root Locations, allocation policy and required actual raw phases
unchanged. Only semantic payload application, semantic-parent selection and
label-target lookup exclude a Math-nested Equation. An OriginalOnly Equation
has no planned body child, while its full raw Content remains stored unchanged;
its independent visual Equation still owns the actual EquationBody edge.
Labels of nested canonical Equation roots contribute no association or fallback;
track the exact typed transparent target, not adjacent flattened tags.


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

Unprepared items=Some is the exclusive raw Table child stream, routed by existing indexed TableRawChild edges. Resolved tables still select row-major resolved cells only. Do not visit parallel legacy fields or create new Location/source facts. Preserve caption, source parents, guards and all existing aliases.

L0 and restricted reseal precede RED/code. Preserve prior ratifications, purity and
static dispatch. Validate original source order, adjacent/replaced/nonrepeating
groups, effects and no hidden admission, spans/conflicts/padding, finite region
progress, legacy controls, native PDF/SVG/HTML, proportional suites/build and full
forward/reverse lineage/lint. All compilation/tests use only the exclusive RAM
target /dev/shm/typst-crystalline-8954-target; no fallback to disk. Rich interactions
remain bounded; no global parity or PDF/UA claim. Additional public/phase changes
require a new gate; the approved fields are not inferred from diagnostics.

## Issue 8935 — actual repeated Table source trace regression

Measurement first: issue-8935-2026-10-31/stage1-tekt.json.gz, source/L0
stage2-before.json.gz and exact HEAD/dirty stat/UTC under
lab/results/construction/diagnostics/ show original/repeat:false now compiling
after measurement isolation; the genuinely multipage compact header still fails
contextual stability. cell_emission.rs:221–257 reuses exact header source cursors
in recursive paint, while page_running_requests.rs:441–466 appends phases for
each such dispatch. Hypothesis: repeated raw admissions, to be verified before
productive protocol decisions; preserve the source validator's strict rejection.

Add an actual planned-table layout test with a labeled Footnote in a repeated
header and fixed small page/row heights. Prove header paint on multiple pages,
required source phases present exactly once, and successful scheduled source
construction. Raw missing/duplicate/foreign corruption tests stay unchanged.
Factor only the existing evaluated-table fixture setup into a private test helper
if needed; preserve every old captioned-table assertion and expected source.
This amendment authorizes test code only, no productive source-index change or
phase/API/default/compatibility change. L0/seal first, meaningful module RED and
then owner-specific productive corrections; unique RAM target/resources preserved.


## Laboratory SourcePlan query acceleration — 2026-11-16

### Measurement before decision

The frozen element-origin-stability candidate (SHA-256
90c3face599d41111d0af409625d0233168b2f9d440938040d553ce6185a25d0)
was measured in lab/results/construction/diagnostics/full-flow-profile-2026-11-16/.
The exact source manifest, dirty HEAD48e5a2570159c6fc325babe883bac7d1c1fbd4b2,
UTC, inputs, commands and CPU samples are in its initial/final/nominal/profiles
receipts. References500 consumes1100.96ms median complete warm CPU; frontier
and child queries occupy39.1% of sampled stacks, construction below1%.
page_running.rs:172-277 linearly finds typed children and recursively searches
from the plan root per frontier query; page_running_requests.rs:849-868 consumes
that source-wide proof. The same owner currently requires unchanged source
partition, typed edges, environment provenance and immutable plan authority.

### Classification and scope

This is private RAM mechanics under ADR-0029/0030/0107/0108/0127 continuous flow.
No public field/signature/trait, language behavior, default flag, phase, shared
Nucleus, or different plan/epoch reuse is authorized. Only this owning unit and
its private tests may change in the isolated laboratory source. The productive
checkout and prior source/ELFs must remain unchanged. This is an experiment,
not a claim that the measured39% is recoverable. Retaining whole plans could
have indirect physical-memo benefits, which this query experiment does not test.

### Immutable derived query data

After the existing PlanBuilder has completed the SAME nodes/root/environments,
derive private query data once before publishing its existing Arc. Never sort,
rewrite, omit, deduplicate, renumber or wrap authoritative nodes/children,
locations, captures, source parents, roles or allocation authority. No callback,
query evaluation, font/clock/environment/file access or mutable global is added.

A private per-packet frontier table may encode the exact existing root-path
predicate. Reject original, conditional-reference, OperationalTemplate and
PrunedOriginal nodes before marking even the root. Traverse only the existing
exhaustively classified carrier/sequence/page-flow edges; StyledBody requires
the actual eval.flow.scope=true delta, ColumnsBody actual page_columns=true.
Other edges do not continue. Preserve the existing strictly forward packet
constraint, invalid-packet/root refusal and source authority boundary. Increasing
paths imply every ancestor index is below the target; this is the proof for
replacing the old per-target pruning with one forward traversal. Use an iterative
worklist, with each admitted node expanded at most once. Query is bounded O(1).

A private flat typed child lookup plus per-node ranges may be derived without
changing original child order. Derive a total order for private PlanEdge only;
its ordinal is never language identity. Stable sorting of an auxiliary copy and
lower-bound lookup must return the FIRST original equal-edge child, including
malformed duplicate controls. Unknown parent/edge returns None as before.
A stored dangling child value is not silently replaced by None. Query work is
O(log degree); storage O(nodes+edges), with no per-query allocation or tree walk.
All derived data belongs to that one immutable SourcePlan and is rebuilt for
another plan. Clone retains exact authority and derived answers; no cross-plan
interning or new proof of callback/result equality.

### Tests before implementation and acceptance

A temporary instrumentation scaffold may factor the EXISTING slow algorithms
through private monomorphized pure operation-visitor closures and add an empty
initialization hook. It is not the acceleration. Production query facades use a
no-op visitor; tests count actual visited nodes/comparisons through those SAME
paths, without timing or global counters. Record this scaffold separately.
RED must be an executed assertion: large late-packet frontier queries exceed a
constant probe budget and high-degree typed child queries exceed a logarithmic
comparison budget. Compilation errors and tests asserting a placeholder are not
RED. GREEN requires the same actual query paths satisfy the bounds and results.

Retain the old algorithms as test-only differential reference. Check every typed
edge, lexical versus local style, page columns, all role/original/conditional
ref exclusions, root singleton, missing/dangling nodes, forward constraints,
duplicate child first-match, construction order, distinct-plan invalidation and
large/deep/wide plans. These mechanical checks complement, not replace, language
acceptance. Existing physical page, source/effect, invalid/stale/foreign authority,
rollback and memo tests remain; no gate or counter/state/query effect is weakened.

Measure baseline and candidate with matched fresh release recipe, serial builds,
and separately delimited complete cycles (publication/drop/evict included),
without census/sampler/timings in the nominal runs. Include references100/500,
outline100, scaling, empty/prose/math/Unicode/mixed/header controls, same bytes,
comments, visible edits and dependency-changing edits. Preserve exact sources,
diagnostics and fresh/candidate PDFs, text/geometry/link/bookmark controls.
Replay source/style changes to refute stale precomputation across generations.
Use paired balanced order with an A/A executable alias control and exploratory
intervals; do not sum historical gains or claim precision unsupported by A/A.
Profile separately if needed. Record HWM and added table storage; enforce serial
builds, AS and monitored RSS ceilings, disk-only targets, no integration/commits.
A speedup is refuted if complete-cycle CPU does not fall, source/effects change,
lookup cost merely moves into construction, or retained memory grows unbounded.


### Measured test-fixture dependency and storage controls

The sole other SourcePlan literal is cfg(test) tests::body in the layout request
owner, measured by source scan after RED. That owner's L0 explicitly permits
transporting the SAME source fields through a cfg(test)-only compiler-private
fixture constructor owned here, which initializes derived data before returning.
The query tables remain private to this module; no productive constructor/API
is added. Preserve all old fixture fields/assertions and source identity. This
narrow dependency supersedes only the earlier one-consumer-change limit above.
Also test a deep forward path without recursive query stack growth and report
actual private table capacity in bytes with a linear nodes+edges upper bound.


## Laboratory semantic event uniqueness — 2026-11-16

### Evidence before decision

The unchanged source-plan-queries candidate was frozen and profiled in
lab/results/construction/diagnostics/semantic-index-profile-2026-11-16/.
Its initial/final receipts pin HEAD48e5a2570159c6fc325babe883bac7d1c1fbd4b2,
uncommitted diffstat, full source manifests, ELF SHA and UTC. The normal ELF
is db72cdbb6d25014f3141dee1359185cdcbe4e92257fb502a9869f80b838a0dea.
page_running.rs:2628-2638 scans every prior event for each unique event, using
exact Arc::ptr_eq + PacketId + PlanPhase equality. Its planned-index samples
in references500 are90.1% duplicate validation,1.9% coverage,2.8% application;
the planned index is25.2% of cycle samples. Nominal complete comment CPU is
988.36ms. These are separate sampling and timing campaigns, not exact substage
clocks. The debug observer perturbed other workloads, so normal instruction
mapping and its limits remain part of the evidence. No recoverable gain is
assumed from those percentages.

### Classification and authorized scope

Private internal RAM mechanics; ADR0018/0029/0030/0107/0108 and ADR0127 continuous
flow. Only this owner and its consumer may change in the isolated laboratory
copy. No public fields, signatures, traits, default behavior, pipeline phase,
shared Nucleus, retained store or compatibility change. Preserve productive
checkout, earlier experiment sources and ELFs. No integration or commits.

### Exact ephemeral membership

Replace ONLY the final duplicate-event membership scan inside scheduled_document.
A key is the actual Arc allocation address of SourcePlan, PacketId and PlanPhase.
All event Arcs remain alive for the entire lookup, so the address cannot be
reused during validation. Pointer equality is the existing Arc::ptr_eq equality;
never dereference the raw pointer, cast it to a Location, expose it, persist it,
or treat equal plan contents, Content, Debug/hash or a Location alias as authority.
Hash collisions must compare complete keys and cannot conflate authorities.
A private generic pure membership helper may share the actual algorithm with
counted-key tests; production maps events directly to the exact key tuple.
No new authority/index/certificate survives this invocation or a retry.

Use an allowed rustc_hash FxHashSet local to this pass, bounded by event count,
with expected linear work and O(events) transient storage. No worst-case bound
against adversarial hash collisions is claimed. Empty inputs remain accepted.
Return the identical detached invalid-plan error on the first duplicate; keep
original event order unchanged. Drop the table before subsequent repeat-activity
validation and active-contribution filtering. Required packet/phase coverage,
source/owner checks, slot schedule order and their diagnostic precedence stay
before uniqueness exactly as now. All callbacks/population/effects stay after
validation. Do not optimize coverage, plan assembly or activity in this step.

### Tests before implementation

Factor the original Vec scan into the pure helper without accelerating it.
Add a counted Eq/Hash key with local Cell and demonstrate an executed RED on
actual Eq comparisons through that same production algorithm for large unique
inputs. No timer, global counter or assumed operation count; compile errors
are not RED. GREEN must satisfy a linear comparison budget for a fixed ordinary
key family at several sizes. A test-only old scan provides differential evidence.
Check empty/singleton/first/middle/last duplicates, two actual distinct plans with
identical payload and packet values, Arc clones, distinct packets at the same
Location, Root/PostChildren, repeated invocation and different generations.
Force hash collisions and retain correct acceptance/refusal; never claim those
colliding keys satisfy the ordinary expected-work bound. Observe transient
capacity with test-only support if needed, not retained productive state.
Run all existing source-plan, missing/foreign/duplicate/zero-copy, order/effect,
rollback and memo controls and the full core suite. No acceptance gate weakened.

### Complete-cycle acceptance and resources

Use the byte-frozen normal baseline, candidate built with the same release
recipe (s/ThinLTO/one codegen unit/alignment, debug off), and byte-identical
baseline alias A/A. Complete CPU includes publication/drop/evict; nominal runs
have no profiler/census/timing JSON. Balance all six orders twice across12 blocks;
references100/500, outline100, mixed/prose/Unicode/math/header and tiny/empty.
Measure startup/same bytes/comment edits/visible edits, fresh CLI and scaling;
mutate/restore source/style/dependencies and state/counter/query controls.
Separate census from nominal. Compare exact input fresh/watch semantic text,
styles, geometry, links, bookmarks and metadata, retaining language morphology
controls and the verified current oracle pin. Bytes/pixels are auxiliary mechanics.
Record full source/ELF/input hashes, UTC, changed-file list and raw results.
Refute success if full-cycle gains are unsupported relative to paired variability
and A/A, if any source/phase/diagnostic/effect or invalidation changes, or memory
is unbounded. No new source-plan reuse claim follows from cheaper membership.
Serial disk builds:12GiB AS,8GiB process-tree RSS and MemAvailable>=6GiB.
Runtime:1GiB AS,64MiB stack. No target on tmpfs or parallel compilers.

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

## Grid and table package

Grid literals carry the declared surface unchanged.

Approved on 2026-11-25 (“Aprovo A–F”): `00_nucleo/diagnostics/grid-package-2026-11-25.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch8` (ADR-0133): the internal-invariant failures of this unit are keyed Crystalline-only messages (`PageRunningPlanUnverified`). The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Locatable elements parity (2026-12-04)

See the measurement and evidence in
`00_nucleo/prompts/core/compiler/introspect/locatable.md` (same section).

Evidence: with `#outline()` in the probe the planned construction
(`page_running.rs:2244`, `Construction::observe` at `:1874`) built the queried
introspector, and the derived occurrences recorded by the walk were absent
(strong 1, figure.caption 0, footnote.entry 0 after the walk change).

Decided behavior: `Construction::observe` records the same derived
occurrences in event order: `footnote.entry` at the PostChildren event of a
Footnote node, `figure.caption` at the Root event of the node under the
`FigureCaption` edge, and `strong(term)` at the Root event of a TermItem
inside a term-list Terms. Each uses the walk's derived band and the host's
selected location.

Later evidence in this package: the term strong slot comes from the
`TermsItem(index)` edge above the TermItem. `Construction::apply` skips the
payload of a math node that `walk::laid_out_by_math` excludes. The test
`page_running_unknown_reference_supplement_and_located_set_page_remain_dormant_but_reserved`
now admits the reference itself as the only element; its dormant
supplement still adds none.

Approved on 2026-12-04 (“Sim, corrija”): vanilla-parity correction of locatable elements.

## Balanced columns parity (2026-12-07)

Measured from base `fc94ba378` (clean tree) against the pinned oracle `lab/typst-original/target/release/typst`, with the uncommitted working tree of this package (changed files listed in the package report) on 2026-12-07. `ColumnsElem` gained `balanced: bool` and `separator: Option<Content>` (`01_core/src/entities/elements/columns.rs:27-28`). This owner constructs or matches `ColumnsElem`; its test fixtures spell the two new fields with their defaults (`false`, `None`); behavior is unchanged.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity feature — balanced columns.

## Footnote reference and numbering parity (2026-12-07)

**Measurement.** Vanilla's footnote body is `FootnoteBody` = `Content | Label` and its numbering is `Numbering` = pattern | function (`lab/typst-original/crates/typst-library/src/model/footnote.rs:81`, `:86`, `:185–197`). A label body references another footnote: its marker displays the counter of the declaring footnote with the referencing note's own numbering, it steps no counter (`:175–179`) and the flow lays out no entry for it (`crates/typst-layout/src/flow/compose.rs:636`); `declaration_location` reports `referenced element should be a footnote` and `footnote cannot reference itself`, and a missing or repeated label reports the label query error (`footnote.rs:157–170`). A numbering function is applied through `counter.display_at` with the declaring location as context, for the marker and for the entry (`:150`, `:323`). At base `72ca50f2c`, `native_footnote` accepted only a content or string body and a string numbering (`01_core/src/compiler/stdlib/structural/footnote.rs:36–41`, `:48–57` at base), so `layout/flow/footnote.typ` `footnote-ref-call` and `footnote-self-ref` and `pdftags/footnote.typ` `footnote-tags-ref-to-other-footnote` failed only in Tekt with `expected content or label, found label`, and `pdftags/link.typ` `issue-7301-link-tags-empty-link-body-footnote` failed with `expected string or function, found function`; `set footnote(numbering: f)` warned that it had no effect (`01_core/src/compiler/eval/rules/set.rs:207–210` at base). Classification: the accepted body and numbering, the counter, the marker text, the entries and the errors are language semantics. Applying the numbering function in the existing runtime introspection post-pass, as equation numbering functions already are, is mechanics and changes no pipeline phase.

**Decided behavior.** The page-running construction runs `apply_footnote_numberings` after the equation numberings (`01_core/src/compiler/introspect/page_running.rs:2945`), as the runtime entry points do.

Provenance: base commit `72ca50f2c` (clean tree), release product binary SHA-256 `e1b7c5a3778d3b727e22c1e326871392cb37bc89330700e4b2be4b6d02915474`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `layout/flow/*.typ`, `model/*.typ`, `pdftags/*.typ` and `introspection/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of footnote references and numbering functions without a pipeline phase change.

## Labelled element locatability parity (2026-12-08)

The measurement, the vanilla and Tekt evidence and the package results are in `00_nucleo/prompts/core/compiler/introspect/locatable.md` (same section).

**Decided behavior.** The plan builder gives a Label for which `label_owns_location` holds a location like a payload-owning root (its forced location, otherwise a fresh allocation; `01_core/src/compiler/introspect/page_running.rs:713`). Replay emits its root through `walk::planned_root` outside math (`:2028`), and its end event records the label as unreferenceable with `classify_unreferencable_body` unless already classified. Labels on locatable targets and Ref originals keep their existing replay.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of labelled element introspection without a pipeline phase change.

## Spacing, smallcaps and bibliography parity (2026-12-08)

This owner only follows the new `all: Option<bool>` field of `Content::SmallCaps`: read-only matches bind the body and ignore the field; any reconstruction keeps the same `all`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Citation occurrence of a prepared reference (2026-12-11)

The measurement is in `00_nucleo/prompts/core/compiler/introspect/walk.md` (same section); the planned path showed the same wrong order and count with a page header or numbering. A planned `Ref` reserved its citation at the forced location when it had one, which for the passthrough transport is the location of the captured `Ref`, so the index found that element registered and dropped the citation. While the builder visits the direct children of a passthrough transport, its private `continues_reference` flag is true and the `Ref` reserves a fresh citation location. A `Located` reference that is not such a copy keeps its location, so aliases still count once.

Approved on 2026-12-11 (“Sim, commitar”).

## Shown bibliography counts once (2026-12-11)

The measurement is in `00_nucleo/prompts/core/compiler/introspect/walk.md` (same section). In the original role a planned `Bibliography` has no title child, like the `Block` root; the produced copy plans its title. With page numbering, `#show bibliography: it => it` and a reference failed in the base with `page running source plan could not be verified`.

Approved on 2026-12-11 (“Sim, commitar”).

## Shown elements introspect only their product (2026-12-11)

Approved on 2026-12-11 (“Aprovo”): vanilla-parity correction of introspection under show rules.

The measurement is in `00_nucleo/prompts/core/compiler/introspect/walk.md` (same section). The planned path kept the same children of the original. A planned node in the original role has children only when it is a carrier: `Source`, `Located`, `ShowRecipe`, a `Styled` that is not an occurrence, `Label` and `Realized`, whose original is its only child there. The carrier passes the original role on. Every other original is a leaf: it reserves no location and admits no event for its stored children. A `Footnote` original whose product holds no copy of the note keeps its body, because its entry is still laid out. The rule replaces the separate cases of `Equation`, `Figure`, `Table`, `Block` and `OutlineEntry`, and the sentence “Do not generalize to arbitrary originals” of “Measured Equation membership and original snapshots (2026-10-29)”. The produced content is planned as before, except that it receives the label of the original only when the original is not an occurrence.

RED→GREEN: `page_running_shown_original_is_a_leaf`.

## Footnotes inside a formula (2026-12-28)

**Measured.** In a document with page numbering, `$x #footnote[a]$ B#footnote[b]` numbered both notes 1; the pinned vanilla numbers them 1 and 2. Math content is opaque in the plan, so the introspector built from it never saw the footnote inside the formula.

**Class.** Vanilla-parity correction with no protected contract change (compiler-private plan data); continuous flow under ADR-0127.

**Decided behavior.** An `Equation` packet of the current (not original) pass lists the footnotes held by its opaque math descendants as `auxiliary_locations`, in document order, allocating a location for each one that is not already `Located`. No source packet is created for them. Replay registers each footnote with `walk::planned_root` after the equation root; the pre-observation, the document location list and the page positions include these locations. Show rules, callbacks and the required Root/PostChildren events are unchanged.

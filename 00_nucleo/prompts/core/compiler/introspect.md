# L0 — introspect
Hash do Código: abfc8b3a

```text
Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/introspection/content-snapshot.toml sha256:d9b2ab50748dec1246d8a55c0b702fa2ee5e23dd737bedf3689e6c9f0297ac29
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
```

## Ownership and evidence

Layer: L1. Sole productive consumer: `01_core/src/compiler/introspect.rs`.
ADRs: ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

The current bodies of `01_core/src/compiler/introspect.rs:287`, `:718`,
`:782`, `:828`, `:885`, `:922`, `:1376` and `:1897` establish the
concrete trait implementation, entrypoints, store population and causal walk.
They return `TagIntrospector`, not a separate counter-state object.
`03_infra/src/pipeline/context_stabilization.rs` uses the runtime entrypoints;
the full reevaluation helper is specified separately in
`00_nucleo/prompts/core/compiler/introspect/fixpoint.md`.

This owner retains the public `introspect` compatibility wrapper and
coordinates the static child units. The behavioral owners for bibliography
conversion, concrete queries, entrypoints, outline synthesis, time
materialization, store population, parent indexing, target classification and
causal traversal are respectively the individual Prompt L0 files under `00_nucleo/prompts/core/compiler/introspect/`.
Their extraction preserves the contracts below as shared context and does not
introduce a second implementation. The parent wrapper remains the sole
productive behavior of this owner. Child owners specify payload extraction
(`00_nucleo/prompts/core/compiler/introspect/extract_payload.md`), classification
(`00_nucleo/prompts/core/compiler/introspect/locatable.md`), heading projections
(`00_nucleo/prompts/core/compiler/introspect/heading.md`), label text
(`00_nucleo/prompts/core/compiler/introspect/labelled.md`), runtime postprocessing
(`00_nucleo/prompts/core/compiler/introspect/from_tags.md`), tag hashing
(`00_nucleo/prompts/core/compiler/introspect/convergence.md`) and the bounded helper
loop (`00_nucleo/prompts/core/compiler/introspect/fixpoint.md`).
Shared snapshot invariants belong to the pinned content-snapshot nucleus,
not to competing parent/child definitions.

## Entry contracts

`introspect(&Content) -> TagIntrospector` delegates to
`introspect_with_introspector(&Content) -> TagIntrospector`. These pure
entrypoints convert bibliography references to citations, create a fresh
Locator, tags, introspector, auto-label counter and default StyleChain,
walk once, synthesize outline entries and construct parent relations.
They do not evaluate deferred functions.

`introspect_with_runtime(content, engine, ctx) -> SourceResult<TagIntrospector>`
performs that preparation and one walk, then coordinates the child-owned
runtime passes: counter functions, fallible State runtime reads/displays, counter
displays, equation numbering, equation supplements, equation realization and
Heading finalization before queries. The separately ratified demand-driven State
reader contract supersedes automatic eager State replay; the explicit legacy
helper remains child-owned.
Fallible passes propagate diagnostics. This API processes supplied content;
it does not reevaluate the whole document or establish pipeline convergence.

`introspect_bundle_documents_with_starts(bodies: &[Content])` returns
`(TagIntrospector, Vec<LocatorSeed>)`.
`introspect_bundle_documents_with_runtime_and_starts(bodies, engine, ctx)`
returns `SourceResult<(TagIntrospector, Vec<LocatorSeed>)>`.
Both use one global Locator and introspector, collect bibliography keys across
all bodies and return one checkpoint taken before each body, in input order.
They perform global outline/parent preparation once. The runtime variant
coordinates the same passes with the child-owned Page-aware counter replay.

Before each bundle body, record Page = [1] at its next Location without
consuming the Locator or adding a Content/Tag occurrence. An empty body still
has a seed but consumes no Location. Local Page updates take precedence;
headings, other counter keys, labels, states and cross-document queries stay
global. Do not define multi-document `.final()` semantics here. Seeds must
come from the causal walk, never element-store sizes or approximate offsets;
a transformation that changes occurrence order invalidates their alignment.
These APIs execute no layout, context expansion or output writes.

## Walk and causal capture

Keep the closed Content dispatcher exhaustive and static. Walk mutates only
local analytical stores; no I/O, global mutable state, FontMetrics, visual
frames or Engine callback execution belongs here. Thread Locator, tags,
TagIntrospector, the local auto-label counter, optional language, StyleChain
and optional parent label through the traversal.

For a payload-producing occurrence, allocate its Location, capture effective
lexical properties, populate stores and record the content/snapshot, then emit
Start before descending. Emit End at the same Location with
`hash_content(content)` after descending. Derived Labelled, TOC and bookmark
records reuse the target Location and paired zero-hash tags; they do not create
a new real occurrence or overwrite parent relations. Build parents from real
occurrences, including NativeElement, not from those derived records.

Styled pushes its styles only for its body and forwards the causal label.
Sequence visits children in order without spreading a label to all children.
Transparent structural wrappers keep their established descendant traversal;
Repeat visits its body once, not once per physical repetition. Bibliography
entries are data; its title is traversed. ContextBlock and Dynamic are leaves
in this walk, not an invitation to execute a closure or invent child traversal.

SpaceFromNewline is cloned and classified like Space without normalizing its
origin; it creates no tag, Location, counter or state action. Mathematical
carriers are terminal in these time/reference/counter walkers, including
MathLr, MathMid, MathStretch, over/under wrappers, MathPrimes, MathUnderline,
MathVec and MathLimitsOverride. Do not repeat the separate structural Content
transformation traversal. Flush is terminal and has no introspection effect;
its float behavior belongs to `00_nucleo/prompts/core/compiler/layout/flush.md`.

At Start, Heading uses the child-owned complete modeled snapshot.
Strong captures ordered fields delta = 300, body, then the causal label if
present; Emph captures body then label. Each own Strong/Emph node, including
empty and repeated bodies, has its own occurrence and descends once.
Styled is not an extra occurrence. The fixed delta covers the modeled
producer only: new variable-delta producers require their own L0 and causal
capture; this contract does not silently accept them. Other initial entries
retain absent snapshots and their contracted projections; equation runtime
realization belongs to the postprocessing child. Never recover a snapshot
from body equality, a later caller's styles or synthetic TOC labels.

Time materialization freezes location-aware CounterDisplay text while keeping
semantic container structure and existing Boxed width_fraction data. It does
not query the counter anew at outline render time or reinterpret box fractions.

## Indexes, actions and labels

The effective chain is the source of numbering gates; payload fields freeze
their values for consumers that no longer have that chain.
Heading always enters its kind index but advances its hierarchical counter
only when heading.numbering is Bool(true), at its depth.
Equation advances only for block equations with Str/Func numbering; None or
absence disables it. Capture numbering specification, supplement and target
language, effective number-align (default end + horizon) and alt at the target.
Figure requires a caption and numbering not explicitly None, with the default
enabled; maintain its per-kind key (default image) and element-function key.
Table requires a caption and string numbering. Footnote advances its
element-function counter once per note, without resetting at column boundaries.
A user string counter named "footnote" is a different key.

Record automatic effective actions and manual full-key actions, including
Func, in the immutable counter event log at the same occurrence. NativeElement
and Citation automatic events use Step(1); auxiliary figure writes and derived
records are not duplicate automatic events. The child runtime resolves
Element-containing filtered keys; query and the pure walk never run Func.

Populate metadata, bibliography/citation order, state initialization, Set
updates and typed counter Step/Set snapshots during Start processing.
Func remains deferred. Numbered targets retain their label-to-counter mapping;
Heading records its key even when its numbering gate is false. Do not restore
the obsolete removal of numeric mappings to force the resolved-text fallback.

The exhaustive walk delegates its Heading and Label arms to static free
functions in their existing same-layer child modules. The parent allocates
real occurrence locations and brackets real Start/End; each child owns its
branch recursion and derived records under the same causal chain.

For an auto Label, walk its target first with the causal label, identify the
first newly emitted Start and attach supported resolved text to that same
Location. Capture chain.lang() at the wrapper, falling back to the explicit
language argument only when the chain has none. A target without a real Start
is classified for the non-referenceable diagnostic, not assigned an invented
identity. Explicit labels preserve known associations and classify unsupported
targets without a competing counter-state object.

Heading traversal freezes context-dependent title content at the heading's
Location before later counters can change it. Coordinate child heading helpers
and emit TOC/bookmark records according to independent outlined/is_bookmarked
gates; generate the sequential auto label regardless of those gates.
Outline title registration is synthetic Heading indexing only when the title
is default or present: no section counter and no self-entry in the TOC.

After the walk, synthesize one OutlineEntry for each eligible heading and each
heading-target outline within depth. Pair the recorded heading Location with
its snapshot; retain public level, LocatedContent element and fill, and private
prefix/source Location. No outlines means no synthesized entries.
Record outline.prefix-info maxima by key/level while traversing Styled,
without a new occurrence or text. Realized outline bodies can be traversed for
those observations; rendering/reevaluation is owned by
`00_nucleo/prompts/core/compiler/eval/mod.md` and the pipeline L0s, not a second query
implementation here.

## Concrete queries and positions

Element selectors use the language matcher in
`00_nucleo/prompts/core/compiler/eval/selector_matching.md`. Present snapshots are
authoritative; absent snapshots use only contracted projections. Do not derive
functional identity from NativeElement or reconstruct fields from caller styles.
If a selector tree contains Element, return unique Locations in document order,
including interleaved Or branches. Other trees retain existing order and
behavior: And intersects, Or deduplicates first appearances, Within tests
strict ancestors, and legacy Regex/Where query branches return empty.

Before/After filter the base result against the first boundary-selector result
using canonical Location order. Inclusive admits a matching boundary; no
boundary returns the whole base. They are implemented behavior, not a dormant
proposal. Query is read-only and runs no constructor, update, callback or layout.

Trait projections read the existing stores: paginated position_of delegates to
SealedPositions; html_position_of reads the independent generation-local HTML
map. Missing data returns None. Never infer HTML islands, convert paginated
positions, or replace either view with an intrinsic logical page.
Page supplement/raw numbering and realized visible/reference views are read-only
store projections; their injection and realization belong to
`00_nucleo/prompts/core/entities/page_supplement.md` and pipeline owners.

## Acceptance and boundaries

Verify independent calls, forward/backward labels, lexical numbering changes,
numbered/un-numbered headings, independent TOC/bookmark inclusion, causal
snapshots surviving reuse/style changes, Strong/Emph identity/order/parents,
filtered keys with manual actions, and query boundaries.
Check bundle pure/runtime seeds and Page resets, including empty bodies and
Page functions, without altering other keys. Check independent HTML/paginated
position stores and newline-space/math terminal behavior.

Language semantics, syntax and morphology are acceptance observables
(ADR-0107); tag/hash mechanics are not universal parity proofs. No new public
API, default, phase change or compatibility decision is authorized by this
sanitization. Audited limitations and unresolved classifier/extractor alignment
are recorded in
`lab/results/construction/diagnostics/sanitization-introspection-columns-history.md`.


## Single-evaluation identity reservation boundary

The internal walk identity-reservation service is accessible to layout, while
algorithm ownership remains in
`00_nucleo/prompts/core/compiler/introspect/walk.md`.

## State import evidence and current facade boundary

state-green.log in
`lab/results/construction/diagnostics/lote-a1-callbacks-reflexao-seletores-2026-10-17`
records an unused StateUpdate import after populate delegates actions to the
registry. Remove only that import from this hub. from_tags retains its own
import and public legacy explicit-application helper. The automatic read phase
was separately ratified in
`lab/history/construction/records/00_nucleo/materialization/state-reader-runtime-2026-10-17/review.md`,
SHA-256 `6d6a176b8e27cc53c38fe6650c03c217448059f4e7287fd8848fe54e80247fa4`.
Move no child logic and expand no hub contract.

## Ratified Heading finalization before queries

### Evidence and approval

HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted working tree;
`final-freeze.json.gz` and `target-controls.json.gz` in
`lab/results/construction/diagnostics/lote-a1-callbacks-reflexao-seletores-2026-10-17`
record UTC/diffstat/sources/argv. Pin:
`bd5ebec285505889e8ff1d4f68804ab147a699f3`.
`heading-raw-constructor-func` passes on baseline/vanilla and fails on the
candidate because transport `Styled` changes `func`. Query also observes a
temporary causal wrapper; HTML ignores a panic callback. Sources:
`walk.rs:930–945`, `pipeline/paged.rs:419–427`, `pipeline/html.rs:101–106`
prepare queries through the pure walk. These are language values/errors, not a
requirement to copy vanilla's structure or algorithm. The owner confirmed A1-H2
on 2026-10-17 in
`lab/history/construction/records/00_nucleo/materialization/heading-supplement-runtime-2026-10-17/review.md`,
SHA-256 `66739b13596013f4343bdc3ffacbdb9081151e3d9863e5d962e8ff13fd68775c`.

### Exclusive facade and acceptance

Reexport entrypoints' new realize_heading_supplements facade with its exact
ratified A1-H2 public contract. No realization logic belongs in this hub and no
new trait is authorized.

Require H1–H8 in the ratified review, with bilateral RED before code. No public
contract beyond the Heading facade is authorized by H2; A1-S2 separately covers
five State helpers. No new public fields. Ordinary `Styled` and other callbacks
retain their boundaries. Require workspace/doctests/build/Clippy/Rustdoc, fmt,
V1/V5/V15/V26/reverse lineage and no V16 increase; use
12GiB/High 8 GiB/swap0/jobs1 with heavy commands sequential. RAM gain requires
measurement, not intention.


## Approved Figure/Grid occurrence counter correction

### Evidence before decision

Baseline HEAD `731f0ffdf4c7c152f590551e72ff63f7bd85ef85`; the reviewed current-pin measurements and exact source anchors are retained in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, `agents/counter/design.md` and `agents/counter/counter-probes.json`. In that evidence, captionless/numbered Figures count; manual Set/Func actions make caption ordinal indexing incorrect; typed element kinds and custom names require distinct keys. These are language values/errors, not Rust or rendering-byte equality. The human explicitly approved the complete Figure/Grid contracts, phases and compatibility changes in the current implementation session. This approval satisfies ADR-0127 for this exact scope. Historical conflicting caption-only or productive string-projection clauses are superseded only as described here; unrelated contracts remain.

### Exclusive responsibility

Register private figure_counters and figure_demands owners and reexport only the approved additive target-aware bundle facade. No key/fold/traversal business logic in this hub. Migrate historical tests that asserted caption-only counting or productive auxiliary string histories to the approved numbering-only actions and typed key plus Location; preserve unrelated synthetic string histories and assertions.

### Acceptance and limits

L0 precedes functional RED and implementation. Require independent fixed expectations for complete demanded histories, captionless/hidden/None demand controls, manual actions before/after requested Locations, empty Set state, typed aliases/homonyms/custom names, actual Paged caption/reference text, both-target explicit reads, bundle metadata rejection before effects and candidate diagnostic retention. No callback count as parity oracle. Preserve the independent filtered-read/replay/Sink algorithms and HTML implicit-rendering debt. Require exhaustive real-enum extension probes at new owned decisions, all twelve established gates, full differential lint, canonical owner paths, V1/V5/V15/V26 and reverse lineage with scoped resealing. No lint suppression, contract weakening, new defaults, memoization or public changes beyond the reviewed approval. Record HEAD/dirty file list, UTC, argv and executable identity for measurements.


### Causal ownership refutation controls

`figure-kind-implementation/ownership-oracle-2/receipt.json` freezes ancestor-hidden Figure query/global/typed counts at zero, versus own-hidden prepared Figure at one; the same receipt fixes first-label typed identity and an unnumbered first target independently of later labels. Add focused unit RED controls before modifying action discovery or label-key insertion. Preserve synthetic standalone Figure compatibility and the first registry Location; no broad original-tree pruning or new shadow counters is authorized merely by these tests.


### Static reference demand fixture boundary

Source measurement before decision: the approved reference capture now converts a reached raw Ref into a contextual producer during realization (`compiler/realize/reference_supplements.rs`); the pure introspection unit has no L3 Session to execute that producer. The frozen reference-tests-2 core run therefore observed the captionless reference-demand unit returning no demanded history when its helper realized the complete Figure-plus-Ref sequence. Prepare the actual Figure first, then append the static Ref immediately before introspect_with_runtime in this focused collector test. Preserve its typed final history and label-scalar assertions. Real emitted reference producer execution remains covered by the separate actual Paged Session regressions; do not change productive admission, fake an execution or weaken the history expectations to repair this fixture.


## Approved physical-page source construction

### Evidence before decision

Clean baseline HEAD `63b7b96b99109b61655b373dc0d248beb7838f86`; exact source/owner bytes, hashes, UTC and working-tree state are archived in `lab/results/set-page-header-implementation-2026-10-21/agents/index/before-l0.json.gz`. Current-pin bilateral source/query evidence and independent source-driver anchors are in `lab/results/set-page-header-2026-10-21/baseline-parity/receipt.json` (SHA-256 `38520d31351eb01fe7a191243a6a36318aba0c60473e0a2cc54103b36d8866bf`) and `lab/results/set-page-header-2026-10-21/agents/parity/index-driver.md`. Repeated physical raw marginals contribute distinct located semantic occurrences; counter/query order is background/header/body/footer/foreground. Dormant overwritten templates remain inert. These are language semantics/refusals, not frame scanning, Rust equality or execution-count parity. The human ratified the exact additive API/phase package in the frozen `lab/results/set-page-header-2026-10-21/agents/core/proposal.md` (SHA-256 `f509e593d67ec2c2ca19f9c32f2d561a9149d4db903e5b12f11d76dbf9cbdaa2`).

### Exclusive responsibility

Declare and expose only the approved public compiler::introspect::page_running module. Keep legacy entrypoints and facade signatures unchanged. Its child owns the complete typed source plan and bundle-slice physical schedule; this hub performs no payload or layout business logic.

### Acceptance and preserved boundaries

Require owning L0 before productive code and actual functional RED→GREEN, complete source-packet/parent/authority proofs, fresh raw versus Located-alias controls, retained retries and no phantom dormant/measurement effects. Reuse the shared arena and existing strict read/Sink transactions. No additional public surface, default, field, phase or compatibility change beyond the frozen approved package; no global Frame introspection, copied histories, invented Location, I/O or observer weakening. Preserve old tests and immutable F/G receipts; maintain exhaustive closed decisions and validate full suites/build/strict lint/Clippy/Rustdoc/fmt/paths/forward and reverse lineage/Nucleus DAG. Unrelated bounded debts remain explicit.


## Approved issue8890 Figure placement — 2026-10-31

### Measurement before decision

`lab/results/construction/diagnostics/issue-8890-2026-10-31/{analysis.json,svg-geometry.json,report.md}` preserves the exact HEAD3c6b0ce7, UTC, clean/dirty state, pinned vanilla64c5e8c0 executable/source/inputs and PDF/SVG measurements. Original Figure placement is rejected in Tekt at stdlib/figure_image.rs:342-360; vanilla loses D after deferring the float. The supported Place control preserves A–E but puts its float on page3 after continuation text, so it does not certify the original trigger. Current source/owner bytes and concurrent dirty state before this amendment are preserved under `lab/results/construction/diagnostics/issue-8890-placement-2026-10-31/before/` and before.json. Geometry/presence/positions are language; queue/carrier mechanics need not copy vanilla.

The user explicitly approved the concrete public-contract proposal with “Aprovo” in this chat; approval.json binds its exact scope. This satisfies ADR-0127 for FigurePlacement and the two public fields only, with existing layout phase/default in-flow behavior retained. The prior placement scope-out is superseded only for this approved subset.

### Exclusive responsibility

Migrate only existing Figure fixture literals/destructures for the approved two-field addition: absent placement/resolved_placement for all legacy in-flow inputs. Preserve every prior expected language result and all unrelated implementation. No behavior redesign is authorized in this owner.

### Gates and limits

L0 and scoped reseal precede real RED, code and GREEN; valid V15/V26 precede repairs. Preserve all other ownership, previous clauses/ratifications and concurrent changes. Use only /dev/shm/typst-crystalline-8890-materialization-target for this amendment's compilation/test temporaries, one job, 12GiB virtual ceiling and zero swap. This target supersedes older task-specific target paths only for the present amendment. Record state/hash/UTC around every measurement. Revalidate original and link PDF/SVG, controls and finite progress with all A–E once; page count itself is not an oracle for a known vanilla defect. No new phase/default/compatibility change beyond the approved fields. Do not suppress lint, weaken tests, copy upstream defects, commit or claim global qualification from scoped checks.

## Diagnostic catalog migration (ADR-0133)

Batch `batch8` (ADR-0133): the test warning of `figure_warn` is built with `warn_diagnostic`, because the text-taking `Sink::warn_note` and `warn_note2` were removed. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Locatable elements parity (2026-12-04)

See the measurement and evidence in
`00_nucleo/prompts/core/compiler/introspect/locatable.md` (same section).

Evidence: `figure_counter_none_is_ineligible_even_after_numbered_target`
counted every automatic counter action with no key (expected 1). With a
reference now an occurrence, its own automatic step joins the figure's
(2), as for every locatable element in vanilla.

Decided behavior: the test counts only the automatic actions recorded at
figure occurrences; the figure expectation itself is unchanged.

Approved on 2026-12-04 (“Sim, corrija”): vanilla-parity correction of locatable elements.

## Locatable paragraphs (2026-12-10)

The measurement, provenance and the walk's obligations are in `00_nucleo/prompts/core/compiler/introspect/walk.md` (same section). In vanilla every paragraph is a locatable element, so text in flow is enclosed by the tags of its paragraph and each paragraph steps its own element counter (`lab/typst-original/crates/typst-realize/src/lib.rs:1205–1219`).

What must hold for this owner's tests: plain text at the root emits only the tags of its paragraph occurrence (`is_paragraph_occurrence`), and tag or counter-action counts that check citations, figures and other ordinary occurrences exclude paragraph occurrences. The sentence asserted by `walk_nao_emite_para_text_simples`, “text simples não deve emitir tags”, now reads: plain text emits only its paragraph's tags. Production code of this owner is unchanged.

Approved on 2026-12-10 (“Liberar query-within”): paragraphs become locatable occurrences for introspection as in vanilla; reviewed and approved by the user on 2026-12-10 (“Aprovar e commitar”).

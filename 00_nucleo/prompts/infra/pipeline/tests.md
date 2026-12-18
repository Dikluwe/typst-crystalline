# L0 — infra/pipeline/tests
Hash do Código: a2823ca4

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/compilation-metric-cache.toml sha256:966b8ac90f477d71d8a442f4139239da77c75c9f3e24e2c097a1609433cd7227
- 00_nucleo/prompts/_nuclei/expression-source-identity.toml sha256:a54eea6def2bac71520060ddf084fc434983bb1ca20eb59dde942a0778a130cb
- 00_nucleo/prompts/_nuclei/fonts/shaped-face-identity.toml sha256:06ae067763e4c77876f7d999903f2e5e4144df34eb799eb62f2c52a31d8a030b
- 00_nucleo/prompts/_nuclei/lab-legacy-physical-certificate.toml sha256:286d3ec27c85463e62b086abd2df51219197c0502164bac70a631898d7490868
- 00_nucleo/prompts/_nuclei/layout/column-note-regions.toml sha256:ce40781bf12cee5ae49390769448b1ca10968af4eaa5a109399374beab99e619
- 00_nucleo/prompts/_nuclei/layout/footnote-numbering.toml sha256:3436aea5265f2a8dde1c1a5915b98f8fd8a3f3f211cc5f5ba8e5e9aa6a2638d4
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/layout/text-separators.toml sha256:88391e330334a2221170109c82b5dbf1fb60c4d2f6e2660e732df24b67554d9f
- 00_nucleo/prompts/_nuclei/page-counter-snapshot.toml sha256:49304f0982abfe05ab825b90082a3448976340a8eacfeee2daa7c7a343013bde
- 00_nucleo/prompts/_nuclei/paragraph-bidi-origin.toml sha256:a4a76bdb3fa5069232468af724106217bcd1dc85231c9d2cf54b4da69e241425
- 00_nucleo/prompts/_nuclei/paragraph-product-reuse.toml sha256:69dd4f797e17336227f56e038f9d833a0c6eff81bfc8e6beef4cf268fec27430
- 00_nucleo/prompts/_nuclei/svg-preparation.toml sha256:fe0ab743c1021c51893406cde3ae40925535e1739888ef9b8287f66edfdaf896






**Layer:** L3
**Exclusive consumer:** `03_infra/src/pipeline/tests.rs`

## Current evidence

- `03_infra/src/pipeline/tests.rs:18` — `p1247_contexto_svg_filtra_pagina_e_posicao_homologa`.
- `03_infra/src/pipeline/tests.rs:41` — `MockWorld`.
- `03_infra/src/pipeline/tests.rs:47` — `library`.
- `03_infra/src/pipeline/tests.rs:50` — `book`.
- `03_infra/src/pipeline/tests.rs:53` — `main`.

These are local source anchors, not a new upstream parity measurement.
Reproduce discovery with `rg -n "fn |struct |enum |mod |pub use" 03_infra/src/pipeline/tests.rs`.

## Owned contract

- Own only the integrated pipeline suite and fixtures, using the existing public facades and descendant helpers. Tests do not authorize production behavior or a new pipeline phase.
- Preserve integrated format precedence, feature separation, contextual snapshots, callbacks, bundle, resources and diagnostics oracles. Use structure, text, DOM, dimensions and positions rather than complete serialized byte hashes.
- Characterize fractional boxes on finite lines: suffix position for 1fr, proportional positive shares, zero share, isolated negative share and safe zero-sum/nonfinite ratios. Preserve repeat ceiling 1000, link scope and strictly-more-copies-at-greater-width relation.
- Keep repeat controls with/without prefix at equal width, distinct sibling 1fr repeats/suffixes, a later block body and nested boxes. Observe paged output, not private repeat/fr indices; do not adapt expectations to the candidate.

Verify that resource collection and resolution for a paged document containing only shapes succeed with a World whose catalog and font accessors reject any access. Construct layout before applying the rejecting World: shape layout can legitimately require baseline and cap-height metrics. This checks export resource demand independently of installed host fonts or wall-clock timing.

Verify with the real Ubuntu Sans variable fixture that unknown-axis-only resource requests retain source bytes even with an unavailable configured Python. Keep a matching `wght` control: it must still fail with the existing dependency diagnostic when the tool is absent. Do not mutate process-global environment in tests; the isolated test command supplies the missing interpreter.

## Verification and boundary

Run `cargo test -p typst-infra --lib pipeline::tests -- --test-threads=1` when validating behavior.
Ownership is strictly prompt-to-consumer 1:1 (ADR-0129); referenced owners do not share this prompt.
Preserve existing public contracts, defaults and pipeline phases. Referenced child owners govern their own implementations; dependencies do not create shared ownership.

## Carrier, bundle and single-evaluation controls

RED source→PDF probes/handler inspection in `lab/results/construction/diagnostics/fatia-funcional-tekt-2026-09-28/` preceded public layout_types approval 2026-09-28. Adapt fixture projections/exhaustive traversal for TextSeparator with position transported and neutral point-count/ink/existing measurements. Approved identidade-hifen-discricionario-2026-09-28 initial/before/approved-before eight U+002D/SHY equal-bbox controls require transparent TextReplacement descendants, unchanged text/order/coordinates/calculation, recursive/literal-hyphen/text-box tests, no new advance/algorithm/PDF-byte/new-selection criterion.

`lab/results/construction/diagnostics/auditoria-composicao-construcao-2026-09-29/probe.json` shows standalone UA1 missing-title error while bundle emits claimed-UA1 PDF without title. Through existing World fixture require exact missing-title error/no returned file in bundle, supplied-title success and no non-UA title requirement. Test only canonical PDF/bundle owners' acceptance, never authorize production through tests. Successful bundle uses entry metadata `#document("one.pdf", title: [Okay])[...]`; #set document belongs to standalone eval, not bundle-entry metadata. Verify PDF title/UA1 identification and no inheritance by a second untitled document.

Context expansion after show keeps prepared producer/unified index: Original | Generated. A recipe carrying captured context and creating another producer preserves both; realization id allocator never recycles captured eval ids. These exercise productive pipeline, not L1-test projection adapters. Internal helpers preserve root Sequence without ContextBlock through preparation/outlines, observable content/no warnings/order/queryable headings. Arc::ptr_eq witnesses avoided mechanics, not language identity; shortcuts must not suppress callback/error/outline/context tests.

## Complete initial-candidate and local-cell sentinels

Canonical `00_nucleo/prompts/infra/pipeline/paged.md` supplies evidence/decision. Before implementation count wrapper entries per thread only cfg(test): simple multipage table without numbering uses one layout, preserves all PageStore logical bindings/text; ordinary explicit numbering uses two. Keep page-total context and outline/callback/error controls. Reject hidden SetPage context/unlisted types/residual show/unqualified Realized original. Counter measures work, not parity; preserve exact RED state/GREEN suites.

`lab/results/construction/diagnostics/table-local-scaling-followup-2026-10-09/layout-call-counts-before.json.gz` records release/HEAD/tree/UTC/fixtures/commands: local-set-1600 two complete passes versus no-fill one. paged.rs:13–53,434–468 ties excess to local-recipe rejection. Test multipage Table with set table.cell(fill:red), no numbering, one wrapper entry/all cells+pages. Captured local show and numbering retain two entries. No arbitrary ShowRecipe/function independence inference; test owner does not define algorithm/API/phase/default. Preserve text/boxes/pages/ink.

## Page snapshots and contextual metric lifetime

Test paged counter(page).display default/callback, two pages, explicit logical start. Compare emitted per-page text to1/2 and7/8, not PDF bytes; keep nonpage counters. RED precedes display-owner repair, no pipeline algorithm change here. Require current/final/both RED→GREEN for single/multipage, initial/intermediate/late update, page-aware Func callbacks, final pages without context, nonPage counters, standalone HTML and PDF/HTML/PDF bundles with distinct totals/updates. Verify language text/context selection before stability; unreproduced cases prove no parity. Preserve exact-state prior CLI/code Page/current/final/callback/HTML RED, then GREEN before suites/build/lint with full provenance.

Empty/multilevel Page states' realized get/final project one level including zero physical delta; prior oracle/source live with `00_nucleo/prompts/core/compiler/introspect/from_tags/counter_updates.md`. Small/large table retention fixtures verify returned current/final share one generation and per-occurrence finals equal realized total. Report entries/capacities/Vec payload separately from RSS/time. Invalid Page callback return fails; next valid compile in same World has complete correct snapshot. No unmeasured upstream-message equality.

Under paged/context owners' measured contracts, selected-context table using counter(heading.where(level:1)).final() must preserve text/pages and create no independent layout metric caches across attempts. Thread-local cfg(test) counts only fresh-wrapper branch, zeroed before compile, not other helpers; RED fresh→GREEN session handle. Selected final reconciliation similarly expects zero fresh metrics with preserved text/logical numbers; prepare without selection transports no settled result. Selected RTL text+Latin/numeric suffix tests bidi handle reuse, zero fresh coordinator metrics, preserving prior layout/reconciliation sentinels. Owner's baseline299 bidi computations is historical causal evidence, not a new parity threshold. No productive instrumentation/reconciliation-equation ownership change.

## Full-pipeline bidi envelopes

bidi-contexto-implementacao-2026-10-05/verification.json.gz preserves first candidate RTL mixed/LTR numeric still matching wrong baseline. pipeline-context.log RED shows all leaves lack spans; realize/mod.rs:38–44 inserts Located, unexercised by direct eval. Located is transparent only for certifying its complete textual body; never ignore opaque bodies or Location registration. Lexical-direction and collection traverse same wrapper. Require spans in every textual leaf and RTL order with leading Latin segment; keep failed-candidate artifacts.

## Ratified bidi and effective face fixtures


`lab/results/construction/diagnostics/bidi-contexto-2026-10-05/inventory.json`
records unit references/1:1 owners; confirmed manifesto 1ae7513e requires None for
uncertified constructors and `..` read patterns, preserving language observations
under the pinned origin nucleus without phase/API expansion.

`identidade-fonte-shaped-2026-10-05/{initial.json.gz,probe.txt,bilateral.json}`
distinguishes regular GIDs from Oblique selection. Human approval of public
TextShaped.font: Option<Font> is manifesto
`f4a17206500baf5952f898135944d55f9fca905285eafc995315ead1121dd409`;
implementation state/inventory: identidade-fonte-shaped-implementacao-2026-10-05/.

Migrate only this owner's references: legacy constructors None, transforms preserve
Font, shaped comparison/join distinguishes face/axes. The shaper supplies the actual
Font clone even on hits without semantic/style changes to force selection. Collectors/
subset/CMap/PDF bind the same original face and style coordinates. PNG/SVG prepare
local bindings and instance once per face/request before render, keeping original
resource index separate from instanced bytes; None follows legacy resolution.
Preserve public APIs/FontKey, no fabricated fonts/unsafe/globals/new phase; private
functions may receive Font/bindings explicitly.

Association uses original face bytes plus axes, never names/slots alone. Table
lifetime is export-local; preserve supplied resource order and append missing faces.
For multifont distribute items once before per-font collectors; no cross-face
GID/CMap reuse. References never share ownership. Require RED→GREEN/bilateral
miss/hit/variable-font controls without a promised speedup. Shared invariants remain
in pinned shaped-face-identity, no second productive owner.

## Source identity and compiled-query tests

diagnostic-paths-2026-10-06/identity-next-audit.json freezes source/UTC/HEAD/tree/binaries/commands at historical9f2b6e8715237cb086899a42873660fe744622e8. eval/mod.rs:609–615 and wiring/eval.rs:66–95 reuse world.main id, cache.rs:58–78 recycles ids, upstream typst-cli/eval.rs:159–179/world.rs:176–190 distinguishes expression/stdin/no input. Shown source/position/relative base are language, integer/global-interner mechanics not required. Owner `confirmo`2026-10-06 approved `lab/history/construction/records/00_nucleo/materialization/origem-fontes-expressao-aprovacao-2026-10-06.json`. Test document error/warning versus expression error with distinct Source ids/final introspector/parser failure. Prove one document eval via observable effect/test World, not one layout/fixpoint pass; keep import/callback origins/read base/legacy facades.

query-residuos-2026-10-06/before.json.gz freezes HEAD/tree/UTC/pin/binaries/source/commands/output/status: callback/nested error lost, contextual metadata missing, selector quote/where rejection and compilation-before-retrieval precedence. query.rs:34–66,86–105 and query_helpers.rs:488–522/pipeline.rs:182–214 support the compiled-query correction. Owner confirmed2026-10-06 in query-compilada-aprovacao-2026-10-06.json. Test public compiled facade: unknown callback variable fails original span/trace, generated metadata appears in final introspector, warnings retained once/no export artifact. Use isolated existing Sources/Worlds, not helper/match-only observations.

## Private fixture representation and exact decisions

pipeline/tests.rs:1492 and infra-imports-docs-ci-2026-10-13/before.json.gz preserve source/owner/spans/compiler output/HEAD 06848cdcb5450f2c555626bf116bc7acd82bd82b/dirty status/diffstat/UTC and productive/test/comment audit. Remove only proven unused private imports, retain public/required ones; no public/default/phase/formula/acceptance/suppression change. All-target/infra names+suite/build/workspace Clippy/Rustdoc/lineage, no import/comment mirror tests.

pipeline/tests.rs:3030 and type-complexity-2026-10-15/before.json.gz preserve hash-checked source/L0 and all-target-discovered caller. page_snapshot_retention_keeps_one_complete_generation destructures PagedCompilation.document/introspector as existing doc/intr, retaining entire program/cases4, 320/asserts/counts/retention probe. No tolerance/expected/carrier-mirror test. Paged owns result/compile; private continuous flow, workspace/lint/build/scoped lineage.

pipeline/tests.rs:388 clippy::redundant_guards, clippy-expressions-2026-10-16/before.json.gz/initial-diagnostics.json preserve source/L0/HEAD/tree/status/diffstat/UTC/suggestions/spans/type-use audit. Destination point counter matches LinkTarget::Destination(_) directly inside FrameItem::Link pattern instead of matches guard. Keep other wrapper recursion/count/fixtures/assertions. Internal expression change, no new API/default/phase/dependency/suppression/parity/performance; L0 first/scoped lineage/selected RED→GREEN/full workspace/build/all-target Clippy/fmt/Rustdoc/lineage, no syntax-mirror tests.

## Exhaustive existing FrameItem decisions


### Evidence

`lab/results/construction/diagnostics/tekt-frame-items-2026-10-16/before.json.gz`
retains HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/UTC/
sources/L0/configuration/hashes/status/diffstat. AST spans/patterns/guards/bodies/
complements were checked before code; classification.json records 70 cases across
26 owners under pinned CI AST. Rust exhaustivity is mechanics; product semantics/
morphology/geometry/effects/diagnostics stay. No new architecture/upstream intent.

### Exact owner complements

Only replace frame_items_text's `_` at pipeline/tests.rs:750 (historical F067) and contains_bold_text's `_` at:764(F068), each with FrameItem::TextSeparator/Line/Glyph/Image/Shape.
Preserve complete fallback bodies/prior arms/guards/transforms/calls/returns/order.
Callbacks/effects/metadata/clipping/fonts/positions/ink/width follow current owners;
no expanded traversal/wrapper-leaf change/text-or-ActualText geometry replacement.
Tests retain fixtures/expectations/tolerances/counts/Unknown failures; V19 group
notes stay visible without pretending one arm covers all alternatives.

Continuous ADR-0127 adds no enum/field/trait method/public signature/default/
dependency/compatibility/phase and approves no historical pending proposal.
L0 first, scoped bidirectional resealing; no suppression/higher threshold or
match→if-let evasion. Before code run new FrameVisitor control/workspace suite
with unchanged expectations and confirm AST RED for all 70 family warnings.
Afterward zero scoped-family V16/no new warnings; outside V16 remains pending.
For productive core matches reached by cargo check -p typst-core, use a disposable
FrameItem sentinel variant to observe absent E0004 before/present after. That
probe covers only compiled sites, never unbuilt cfg(test) or blocked L3 sites.
For the full batch replay patterns/guards/bodies, verify enum/signatures unchanged,
real build/tests, no stub bodies.

Revalidate full workspace suite/cargo build/strict workspace-all-target Clippy
(-D warnings, -D unfulfilled_lint_expectations)/fmt/Rustdoc -D warnings/four HTML
indexes/strict V1/V5/V15/V26/reverse lineage/SARIF/diff --check. Freeze sources/L0/
configuration during runs; heavy commands sequential under MemoryMax=12 GiB,
MemorySwapMax=0, CARGO_BUILD_JOBS=1. Structural cleanup is not new global parity,
memory gain or measured AI benefit.

## Ratified complete text-size fixture adaptation

text-argumentos-2026-10-17/before.json.gz, before-measurement.json.gz, morph-before-measurement.json.gz, audit.json preserve HEAD 06848cdcb5450f2c555626bf116bc7acd82bd82b/dirty tree/UTC/status/diffstat/source/L0/binaries/argv/historical9f2b6e8715237cb086899a42873660fe744622e8. named-em0pt versus24pt, affine3versus27, nested18→0versus36; six Size/Color/body orders accepted upstream/rejected locally; positional18pt ignored12versus18. Pinned text/mod.rs:290, 303, 924–930, 1136–1142, args.rs:178–247 establishes typed search/named priority/rest body/composition. style_chain.rs:513–517/constructor.rs:123 drops em, collapse:394–395, 419–422 top-wins instead of fold. Restoration/Raw/heading/math/capture/show/duplicates/spans/zero-negative/metrics refute incomplete fixes. Equality probe upstream text(size:2em)[A]==text(size:24pt)[A] true, content/mod.rs:779–782 compares child: equality is a separate defect, not closed by complete type.

Human ratified manifest 771f5fd3d36545eb4b4fb7f0c0f2c91061470d1f010fc9a887b001a636d8feba and its two public contracts; S1–S16/12GiB/swap0, no release/merge/push, lineage only after implementation/valid graph. RG1 independent. This test owner only adapts Style::Size(Pt) to Size(absolute Length) and StyleDelta.size expectations to Option<Length>. Preserve language/functional observables, never replace correct geometry with representation snapshots.

## Context textual inheritance and occurrence acceptance

context-paridade-2026-10-18/before.json.gz, before-sources.json.gz, baseline-build-resources.json preserve clean productive HEAD b7e7c83223e5daa67bbdf124c36b5b7f93200731/UTC/argv/diffstat/binaries/new recipe at current bd5ebec285505889e8ff1d4f68804ab147a699f3. Global/local probes A/A versusR/L, creation before rule/nesting/regex/product lose rules; inner-local L matches. realize/mod.rs:240–269 captures only Equation/Table, recipes.rs:343 treats Context generic leaf, textual.rs:46–103 already preserves baseline/local RuleId delta. Upstream context.rs:78–86 uses contextual-point styles, typst-realize/lib.rs:353–418 prepares/applies/visits. Lost-rule cause is refutable by scope/nesting/product/parent-hides-child controls. Internal correction within ratified R3-T1 preserves delayed execution/API/phases; no Location offset/hash/removing Located/public contract change, ordinary Styled stays opaque to textual matching/mapper unchanged.

Add paged/HTML global/local inheritance, pre-rule creation, nesting, regex, product, Styled, parent-hides-child regressions with body-local-rule controls. Record identity REDs(two equations,Heading prefix,it.location) separately, no ignored/relaxed expectations. Occurrence approval is `lab/history/construction/records/00_nucleo/materialization/context-occurrences-2026-10-18/review.md`, SHA 500e01cf0754a166deb7f493ff734f040ef38e0374cbf5aa0ba879a37d19f388 and approval-receipt.json; additive arena API only, no unrelated phase/API. Evidence at before.json.gz shows EQ EQ Q1/Q2, H EQ Q0/Q1, query00/01 from fresh per-producer allocators/dedup Location. Test distinct Context equations, Heading prefix, callback locating own it, equal producers/aliases/fresh products/nested Context/grow-shrink selected replay. Use real text/count/identity relations, no synthetic expected Locations/PDF bytes; functional RED before code, preserve textual/prior suites.

green-occurrences1.log/receipt/occurrences-candidate1-sources.json.gz preserves seven approved controls/three failures. Context owner retains unselected contributions; only actual filtered-counter/HTML-position reads join replay. equation-grow-numbered/shrink-numbered observes query in unselected producer, freezing Q0; equation-alias asserts initial empty query before legacy pass. Keep these divergent probes/external evidence/expected values, never declare GREEN. Isolate arena acceptance with observable Q counter instead of premature alias assert, and actual filtered-counter read in the query observer for grow/shrink, comparing upstream. This neither expands selection nor changes error tolerance. Core separately tests slot reuse/no ghost tags.

occurrences-html-before.json.gz/candidate2 recompiles textual freeze/arena:25 probes same status/text/primary error; ten textual match upstream, fifteen equations still diverge. prepare_html selects Position/Page, retains unselected query and rejects standalone filtered counters. Arena repairs collision but broader HTML query/it.location parity remains open; do not describe expanded battery as entirely green or alter that contract.


## Approved physical page occurrence integration regressions

Evidence precedes this test specification: the source-qualified baseline at
HEAD63b7b96b99109b61655b373dc0d248beb7838f86 and its immutable binary/input/UTC
receipts live under lab/results/set-page-header-2026-10-21. The original header
renders Figure1 twice/final1; the pinned bd5ebec285505889e8ff1d4f68804ab147a699f3
oracle requires header1/body2/final2. Repeated static headers/footers require four
distinct actual members with per-page ordered counter actions. Contextual headers
are missing, unused overridden templates stay inert, and repeated references
report missing labels instead of the oracle's multiple-occurrence diagnostic.
Ambient probes observe header20pt then30pt despite creation at10pt; explicit
inner18pt/12pt remains separate. These are language facts, not internal IDs or PDF
bytes. Full measurement identities/sources/commands are frozen in the receipts.

The human approved review SHA256 cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039;
record lab/results/set-page-header-implementation-2026-10-21/approval.json.
This test owner adds only integrated regressions and authorizes no productive
algorithm. Actual implementation belongs to approved page-running L1 and L3
owners, retaining the exact public declarations and contextual budgets.

Before implementation, require genuine semantic RED through current compiled
query/paged facades for physical_page_header_one_page_counter_membership,
physical_page_header_repeats_as_distinct_occurrences,
physical_page_footer_actions_follow_body,
physical_page_context_header_uses_real_pages_and_effective_styles,
physical_page_inner_styles_override_page_environment,
physical_page_repeated_header_reference_reports_ambiguity and
physical_page_all_four_slots_share_one_causal_order. Keep the positive
physical_page_overridden_dormant_template_is_inert control. Never classify a
compiler/setup error as RED. Assertions exercise language count/final/at/page
relations, actual retained metadata and sourced duplicate-label errors, not
synthetic numeric Location identities, mechanical equality, private flags or
function invocation counts. Preserve all historical fixtures and expectations.

The tests require correct completed candidates, genuine repeated occurrence
identity, page-effective styles and header-before-body/footer-after-body order.
No warning/error suppression, ignored tests or weakened assertion is permitted.
After focused GREEN repeat current F/G policies and frozen CLI sources, complete
workspace validation and canonical paths/strict ownership/Nucleus/lineage checks.

## Physical request diagnostic transactions

The approved request reuse protocol retains exact realization diagnostics even
when the physical template creates no Context producers. Add source-level
controls for a show rule emitting the existing Hebrew-zero numbering warning in
a repeated header, and the same warning followed by an actual panic. Require the
existing Sink's single-source diagnostic policy, original source spans and final
terminal error; no extra recipe execution or replacement warning is acceptable.
These supplement the initial eight semantic RED controls and must run against a
frozen implementation with the same productive pipeline entry point.

## Source-owned deferred and container acceptance

Measure before deciding: pinned bd5ebec285505889e8ff1d4f68804ab147a699f3
observations are bound by
`lab/results/set-page-header-implementation-2026-10-21/oracle-extended/receipt.json`.
The exact input programs start at `oracle-extended/{footnote-child-order,
top-float-order,bottom-float-order,hidden-child-membership}/source.typ:1` under
that result directory. All four record semantic header/FIRST/deferred/SECOND
counter states 1/2/3/4 and four distinct query members on page 1; footnote/float
paint order does not redefine those language facts. Grid, Table and segmented
Columns programs at their corresponding `source.typ:1` record header/FIRST/
SECOND states 1/2/3 and three distinct members. The prepared-show alias program
records four members across two pages, header states 1/3 and body states 2/4,
despite duplicate visual output of each prepared occurrence. These are language
semantics/identity observations under ADR-0107, not required frame algorithms.

Add integrated source-level regressions for those four deferred/hidden routes,
three cell/column routes and prepared header aliases. Require exact query
cardinality, distinct Locations and causal counter state at named source labels;
never infer those values from extracted PDF word order or weaken acceptance to
successful compilation. Keep physical page acceptance tied to the measured
program's actual page break/configuration. Further cross-page measurements remain
separately qualified and cannot silently replace these controls.

## Bundle physical-channel integration acceptance

The current Bundle owner requires one global index and per-document Page scopes;
HTML occupies no physical page and cannot execute operational page templates.
Test two Paged documents with an HTML document between them: both physical
headers participate in global Figure membership/counter order and exports use
only complete retained layouts. A failing HTML header remains inert. Separately,
Context headers must retain target `paged`, effective 20pt/30pt environments and
each document's logical Page reset to 1; body assertions observe the complete
shared metadata generation. These enforce existing target/scope contracts,
without introducing a Bundle option, new global counter policy or oracle claim
about an unmeasured experimental target. Require three actual emitted files and
preserve the ordinary Bundle regressions and diagnostic policy.


### Supported floating source route and inherited Figure surface debt

Measure before selecting the fixture: `03_infra/src/pipeline/tests.rs:3996,4003`
used `figure(placement:top/bottom)`. The immutable frozen-baseline and pinned-oracle
receipt at `lab/results/set-page-header-implementation-2026-10-21/baseline-float-surface/receipt.json`
records baseline rejection (`unexpected argument`) for both forms while the
pinned oracle accepts both. Both frozen binaries accept the existing
`place(top/bottom,float:true)[figure(...)]` route. The independent oracle receipt
at `lab/results/set-page-header-implementation-2026-10-21/oracle-place-floats/receipt.json`
requires header/FIRST/FLOAT/SECOND states 1/2/3/4 and four distinct Locations
for that supported route; its later-page controls show semantic source order
independent of geometric page order.

Use existing Place float syntax for this owner's two source-routing controls,
retaining every identity, membership, query and counter assertion unchanged.
Preserve the original Figure fixtures and observations in the diagnostic archive
as an explicit inherited parity debt. This correction neither implements nor
claims support for Figure's placement argument, and the failed Figure probes
must never be reported as successful controls. No public contract, acceptance
threshold, warning policy or retry limit changes.


### Effective page style versus partial body style

The pinned-oracle source/UTC/hash receipt
`lab/results/set-page-header-implementation-2026-10-21/oracle-partial-style/receipt.json`
measures a root20pt page with a contextual metadata header. Inline local10pt at
the end, a block-local10pt as the only body, and local10pt between root text all
produce header20pt. A full-root change to30pt produces header30pt. These are
language style observations, not style-chain pointer or layout-step requirements.

Add one integrated control with those four exact source forms through the
compiled-query facade. Require exactly one metadata value with the measured size
and no warnings. Do not let the last visited partial child redefine the physical
page insertion environment; preserve full-root style changes and inner marginal
overrides governed by the existing tests. No relaxed expectation or global retry
budget increase is authorized.


### Contextual marginal descendants under a body query

`lab/results/set-page-header-implementation-2026-10-21/oracle-context-descendants/receipt.json`
measures a header Context creating one captioned Figure, one body Figure and a
body Context observing query membership/identity/counter snapshots. The pinned
oracle compiles all assertions and returns metadata `(2,(2,))`. Preserve the exact
source in an integrated control: two members, two distinct Locations, ordered
states1/2 and final2. Actual source-generation reconstruction must not cause
unbounded descendant allocation churn; this does not authorize execution reuse
by Context id, payload equality, physical key or retry-budget changes.


### Changed running contribution must precede final paint

`lab/results/set-page-header-implementation-2026-10-21/oracle-changed-running-paint-numbered/receipt.json`
freezes the numbered-heading condition: a contextual header admits a Figure once
the heading counter is nonzero. The pinned oracle paints header Figure1:HC and
body Figure2:BC. The preceding unnumbered-heading measurement stays a separate
zero-counter control with no header; it does not establish this acceptance.

Use the exact numbered source through the integrated paged compiler and observe
actual page-layer text (whitespace-independent), requiring both measured caption
number/text combinations and no warnings. A discovery Complete made against an
older index is provisional: new running membership must reach the final paint
through the already approved source-build then sealed replay stage. Neither
caption numbers nor source selectors belong in production decision logic.

### Existing Outline realization under the physical channel

The exact source, binary, input and UTC receipts at
`lab/results/set-page-header-implementation-2026-10-21/route-probes11/receipt.json`
and `route-probes-baseline/receipt.json` distinguish a regression from inherited
debt. Both prepared own-show entries and ordinary outlines containing Metadata
or Figure bodies compiled with the preserved baseline. The new channel rejects
the prepared forms with a source-plan error and the ordinary forms with a
stability error. Raw own-show entries already fail in the baseline. The pinned
oracle additionally observes two borrowed occurrences where the baseline sees
one; restoring compilation alone does not certify that separate parity debt.

Add an integrated control for the four formerly compiling sources. Require
successful paged compilation, preserved original body facts, and no warnings.
For the default outline, require exactly one outlined source heading: a generated
title must not recursively enter its own TOC. The pinned source's existing
Outline show-set disables heading outlining and numbering
(`lab/typst-original/crates/typst-library/src/model/outline.rs:397-401`).
Do not bless the inherited one-versus-two borrowed-occurrence difference, delete
the real visual body, run a second Context solver, or replace the existing five
attempt budget. Preserve the ordinary outline and Bundle regressions.

The derived-producer branch additionally needs its own control; the four source
forms above do not establish it. Store a Context value before the outline's show
rule, return that exact value from an entry show callback, and let a body Context
observe its metadata. This makes a real producer appear only when the existing
Outline phase emits an entry. Require one value carrying the captured20pt
environment and no warnings. The same Session must retain its allocation
authority across candidates; source ordinals, integer ids, and result equality
are insufficient continuity proofs. This is a focused verification of the new
integration, not a claim that the earlier RED measured this branch.


### Deferred note and Place occurrences across physical pages

Measured evidence precedes the regression contract. The immutable source and
observation receipts under
`lab/results/set-page-header-implementation-2026-10-21/running-acceptance/extras/`
record `oracle-crosspage/note-causes-next-body-page` and
`note-child-on-later-page`, plus
`oracle-place-floats/top-place-float-next-page` and
`bottom-place-float-next-page`. The pinned vanilla oracle
`bd5ebec285505889e8ff1d4f68804ab147a699f3` compiled each without warnings
and emitted two physical pages; exact source hashes, observation hashes, original
measurement times and current dirty-tree provenance are retained in
`lab/results/set-page-deferred-corrections-2026-10-21/agents/tests/before.json`.
The measured candidate rejected all four with the source-plan verification error.
These results establish language membership, actual Location identity, source
causal counter order and physical-page observations; they do not prescribe an
internal allocation, traversal order or serialized PDF byte representation.

The first four observers were refuted only as isolation of the original
verification error by the actual RED run
`lab/results/set-page-deferred-corrections-2026-10-21/red-1/receipt.json`
and `tests.log`: all four compiled as Rust but failed on an in-flight Typst
assertion observing three members before running headers were admitted. They
did not reproduce the original source-plan verification error. The first test
and owner bytes, readiness and hashes remain in
`agents/tests/refuted-first-observer.json` under that correction directory.
Do not treat that run as evidence of the intended original cause. The Typst
assertion programs are valid language and expose an additional earlier Context
failure, not invalid fixtures or invalid assertions. Preserve those exact four
programs and retry them after the original programs pass; their final guarantees
remain mandatory and their earlier failure stays open until revalidated.

Keep four integrated `physical_page_deferred_*` regression tests using the exact
original complete source bytes, including their non-aborting contextual metadata
observer. Compile through the existing paged-with-introspector facade, then read
the actual returned introspector's metadata in Rust after successful compilation.
Require all nine typed dictionary fields from the measured observer, with five
Figure members, five distinct actual Locations, states `(1,)` through `(5,)`,
and final Figure counter `(5,)`. Require two actual document pages, an empty
warning sink and the original measured per-label snapshots. Do not add Typst
assertions to a provisional Context: doing so changes the original program and
can prevent the approved discovery/replay cycle from reaching its final index.
For both note cases, the complete queried page sequence is `(1,1,2,2,2)`; headers
have page/state `(1,(1,))`, `(2,(4,))`, the first Figure `(1,(2,))`, the
deferred Figure `(2,(3,))`, and the second Figure `(2,(5,))`. For both Place
cases, the complete page sequence is `(1,1,2,1,2)`; headers instead have
`(1,(1,))`, `(2,(5,))`, and the second Figure has `(1,(4,))`, while first
and deferred observations remain unchanged. This intentionally separates source
causal counter order from physical page order: never sort expectations by page.

The initial inference is that successful compilation must preserve these
observations. An actual mismatch after the verification error is repaired refutes
completeness of that repair; it does not authorize relaxing the test. These are
private tests and a parity correction under ADR-0127 continuous flow. They add
no public contract, phase, default, tolerance, warning suppression or retry
budget. Preserve all earlier acceptance programs and their failed receipts.


### Paint controls for the measured partial note continuation

The same two immutable note observations above include extracted page text:
`note-causes-next-body-page` paints `FIRST` and `NOTE TEXT` on page1, while
`note-child-on-later-page` paints `FIRST` and `START` there. Both paint the
Figure of the note and `SECOND` on page2. The oracle's numbered captions
identify the note Figure as `Figure 3: NC`, and the second body Figure as
`Figure 5: C2`. These are measured visible text/page observations, independent
of serialized PDF bytes or internal frame representation. Moving the entire
note to page2 would violate this measured partial continuation even if final
query metadata happened to match.

Strengthen only those two existing original-source regressions: after successful
compilation, read text from actual document page layers, remove whitespace only,
and require page1 `FIRST` plus `NOTETEXT` or `START` as applicable. Page1 must
contain neither `SECOND` nor the note's `Figure3:NC` caption. Require page2
`SECOND`, `Figure5:C2` and `Figure3:NC`. Preserve original complete source bytes,
all nine typed metadata fields, distinct actual Locations, source-causal counter
states, two physical pages and the empty warning sink. Place source programs and
acceptance observations remain unchanged. No test-derived constants enter
production behavior; these controls change no public contract or pipeline phase.


## Fractional geometry observers preserve world coordinates

### Measurement

`lab/results/nested-fractions-repeat-2026-10-21/agents/acceptance/affine-observer-proof.json`
records current source SHA and the historical full-suite observation
`middle=0` versus the unchanged `65.533 ±0.05` bound. The corresponding
`lab/results/cmyk-box-corrections-2026-10-21/final/validation/tests-domain-infra.log`
and rejected candidate artifacts remain preserved. Source inspection at
`03_infra/src/pipeline/tests.rs:449` and `:601` establishes that both existing
position observers recurse into Group while discarding Group.pos and its affine
matrix. `01_core/src/entities/layout_types.rs:1127-1140` defines the projection:
ancestor matrix, then Group translation, then Group matrix, then leaf position.
A leaf (3,4) inside translation (10,20) and scale (2,3) is at world (16,32),
while either flat observer incorrectly reports x=3.

The fresh exact-state bilateral measurement
`lab/results/nested-fractions-repeat-2026-10-21/original-before/measurement.json.gz`
records the pinned oracle and candidate, immutable sources, UTC, dirty-tree
state and unchanged inputs. Unequal ordinary sibling fractions preserve their
world origins within the existing 1e-8 geometric bound despite different local
translation decomposition. Nested-child and Repeat cases remain real language
RED. Observer correction must not relabel those failures as representation.

### Decision and acceptance

Add a causal translated-and-scaled Group witness before correcting either
observer and retain its actual RED. Compose every ancestor affine transform
exactly once when observing text or dots. Traverse Text and TextShaped and the
existing transparent Link, Semantic and TextReplacement wrappers exhaustively;
do not change each observer's matching predicate, order or multiplicity. This
is private test observation under ADR-0107/0108/0127, with no public API, product
default, phase, diagnostic or compatibility change.

Preserve all existing P1407/P1408/P1502 source programs and assertions, especially
middle 65.533 ±0.05, suffix >150, positive-negative difference <0.01, zero suffix
<40 and zero-sum suffix <50. Preserve source text, copy counts, complete pages,
styles, gap/justify and destination controls. The new affine witness retains
1e-8. Correcting an observer is not permission to alter an expected value, loosen
a threshold, suppress a warning, admit a formerly rejected language source or
claim unmeasured parity. Require witness RED then GREEN, all existing focused
controls and final test/hash/lineage gates.

## Ordinary Repeat physical membership integrated acceptance

Exact phase review SHA-256 `2609d1a9231b1b8a665f2d8284b7343366a1bc44b0471fdd6008b0f180a52bb2` is approved in `lab/results/nested-fractions-repeat-2026-10-21/phase-approval.json`. Before implementation, add pipeline tests embedding the immutable paired source language, not only synthetic Content/trace construction. No-header and empty-header zero-copy programs must compile without new warnings, display STATE0/COUNTER0/LABELS0, retain BEFORE/TAIL exactly once and emit no body X. Positive-copy, nested sibling, reached contextual Repeat, rollback, outside Label and conditional-reference controls must retain exact source authority without extra execution. Keep strict malformed/foreign/missing/duplicate proof tests, unchanged real-font55 corpus and1e-8 geometry, original target sources and baseline GREEN controls. Test HTML and mixed Bundle target separation; do not add an extra attempt, ignored failure or weakened diagnostic expectation. Raw observations, source state, original RED and final GREEN remain immutable evidence.

The actual-source Repeat tests must install their declared DejaVu Sans face from
`03_infra/fixtures/fonts/DejaVuSans.ttf`, SHA-256
`ae7b7855e115a5966d8b1b3f80f254ccc117ec86f9965e202ee2940453837280`,
using the existing SystemWorld/embedded FontSlot interface. Preserve the actual
source font and `warnings.is_empty()`; an unknown-font warning from a fontless
MockWorld is a failed test precondition, not the intended semantic RED. The
fixture retains its DejaVu license alongside it. No system-font discovery,
external path assumption, skipped assertion or warning suppression is admitted.


### Actual outside-Context position regression

The corrected phase receipt under `prototype-3/approved-phase-controls-corrected`
in the nested-fractions-repeat evidence root measures no-header here().position()
x=0pt/y=0pt versus pinned oracle158.33pt/16.36pt; empty-header returns those oracle
values. Extend the unchanged actual-source helper with both paired position
controls using its existing declared embedded font. Keep all original effect,
marker, metadata, label and warning assertions. Require PAGE1, POSPAGE1,
POSX158.33pt and POSY16.36pt in actual language output; page1 alone cannot
certify location lookup because absent paginated positions default to page1.
Stage RED before internal location transport changes. This test does not alter
terminal policy or invent a public API; the private Session owner separately
checks exact retained execution/current candidate Location and read proof.

The position observer removes exactly its single `POSX` field label before the
unchanged body-glyph X absence check; the label's X is reporting syntax. Assert
that field label occurs once so replacement cannot erase an extra marker. The
original nonposition controls retain their complete text observation.


## Complete finite-page observation — 2026-10-22

### Evidence before specification

`lab/results/remaining-parity-2026-10-22/baseline-nine/measurement.json.gz`
(SHA-256 `320e226fc9eb1b606cb155c4bfcba26046c2398f6fe0339102f1fd870ebd2aa1`)
retains UTC2026-10-22T11:48:44.824207+00:00–11:49:15.381299+00:00, exact
uncommitted HEAD`cf21f47a3b63f0e9fc5308925e1d0b67925e7227`, dirty diffstat,
full sources/fonts/commands/build identity and unchanged source inputs. Product
SHA-256`9f696f72294ea255cb5ef499e1882265c52e73b2d91dc1ca0bf76768ea803fcb`
versus ratified vanilla commit`bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, binary
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`
already matches both PDF pages and complete word sequence for finite-rollback.
Missing second product SVG is not GREEN: `pipeline/svg.rs:113` and its owner
explicitly preserve first-page string export. No default/API change follows.

### Exclusive test contract

Add an always-executed integrated test embedding byte-identical finite-rollback
source (SHA-256`c68a9a010261dabb2314f2a4c815f55f54c7ea6e9351f2bf903eb3651a800d69`)
and the declared existing DejaVuSans test font. Compile through the real common
paged pipeline, require empty warnings, two actual settled pages and complete
page text. Export every page using the existing resolved font bindings,
per-page destination context and glyph-font associations. A distinct
`TEKT_FINITE_SVG_PAGE` record carries each numbered actual SVG into the captured
LAB test log for unchanged strict geometry comparison, including page2. Do not
re-evaluate rewritten input, reconstruct a layout from PDF, skip the test based
on environment, ignore missing pages, or widen the first-page public facade.
Full geometry closure requires the independently recorded complete-page
comparison, not this test's page-count assertion alone. This is test observation
within existing phases and contracts under ADR-0127 continuous flow.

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

Add actual source tests for HTML direct/alias/empty-tail page warnings with exact
SetRule byte ranges, false/uninserted controls, nested and HtmlFrame exact refusal,
and mixed Bundle target separation. Compare message, span, hints/order and body;
never weaken warnings or classify missing-render observations as success. These
regressions authorize no independent productive policy beyond their owning L0s.

Internal continuous ADR-0127 parity correction: no public field/trait/signature,
new mode/default, phase or compatibility break. L0 precedes code and meaningful
RED→GREEN; validate paths, valid owner/Nucleus graph, restricted hashes, tests,
build, strict Clippy/rustdoc, reverse lineage and complete unsuppressed Tekt.

## Measured HTML diagnostic occurrence deduplication

### Measurement before correction

`lab/results/remaining-parity-2026-10-22/agents/html-length/heading-review-before/receipt.json`
SHA-256 `d30007c52b81b2d8a0b55c3c3715333619f1e17191a0b3f28f88a40b559c42ac`
records UTC `2026-10-22T13:26:12.931919+00:00`–`2026-10-22T13:26:13.108127+00:00`,
exact coordination HEAD/dirty stat, source, commands, cached product's separate
verified archived build and ratified oracle pins. Reusing one actual Heading
constructor twice emits two visual nodes and exactly one oracle warning at that
constructor span. The contrast receipt `agents/html-length/heading-distinct-before/receipt.json`
under the same result root, SHA-256 `bccdd179d7e4ff7f03aaa550b0e38c8175e6c13fa9ce89120254cc5af1722046`,
UTC `2026-10-22T13:27:25.099502+00:00`–`2026-10-22T13:27:25.429862+00:00`,
retains two distinct constructors with an intervening Page rule. Both Heading
warnings remain, ordered Heading/Page/Heading, with true individual AST spans
and unchanged two-node visual body. All provenance guards pass. Pinned
`lab/typst-original/crates/typst-library/src/engine.rs:224–233` deduplicates
warnings by actual `(span,message)` while retaining first occurrence order.
These are observable diagnostic semantics, not an alert waiver.

### Exclusive obligation

Test the exact reused-constructor source with two identical div nodes, exactly
one Heading warning, its true constructor byte range and both original hints.
Contrast two actual constructor spans separated by Page: retain both Heading
warnings and the intervening Page warning in causal order, with their individual
source byte ranges and complete two-node visual body. A GREEN contrast is a
preservation control, not fabricated RED evidence. Tests authorize no separate
productive diagnostic policy.

## Candidate HTML and Raw replacement refuters

### Measurement before correction

`lab/results/remaining-parity-2026-10-22/candidate-2/qualification/html-length-18/receipt.json.gz`
SHA-256 `8c7f679fd7633958fa7402be97c67b3f7b0c2ef846357b023076309601175c05`
retains UTC `2026-10-22T13:43:20.929159+00:00`–`2026-10-22T13:43:43.693372+00:00`,
exact uncommitted HEAD/dirty stat, full source archive, fonts, argv/artifacts,
and source-bound candidate SHA-256
`feb025296531c92350e29bff032f655cc2fa47542cf8ab4aca0e239108bc4e8f`.
The build receipt is `candidate-2/candidate-build/receipt.json` in that result root,
SHA-256 `df1ee28f39d889a05e9aba69b306736c7a500abfc8264781d8f2a9e7853ff5b2`.
Oracle remains commit `bd5ebec285505889e8ff1d4f68804ab147a699f3`, tree
`cac836c07e4dec2a89219370428292393a3216b5`, binary
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`.
All provenance guards pass. The ignored Page-only source has correct exact
warning/source but produces `<body><p></p></body>` instead of empty `<body>`.
Raw show replacement preserves actual text/paint/root extents, but glyph origins
differ by up to `5.005859375pt`: replacement glyph advances use exterior Sans
rather than the scoped Mono font; direct Raw passes. These are separate real
language failures, not a reason to relax diagnostics or geometry criteria.

### Exclusive correction

Add a real-source test requiring exact empty HTML body for a nonempty page-only
rule while its ignored-page warning survives exactly once, and for an empty page
rule with no page warning. Preserve all original assertions and negative policies;
the earlier empty-tail test's warning-only coverage was insufficient body evidence.

## Preserve Figure product origin through semantic HTML projection

### Measurement before correction

`lab/results/remaining-parity-2026-10-22/agents/html-length/c11-figure-boundary-before/receipt.json`
SHA-256 `e5985c169d029992f1c972ad27ddd3af3ea2a682898e47d29f05c5488f8c2ff7`
retains UTC `2026-10-22T16:34:08.846371+00:00`–`2026-10-22T16:34:09.036410+00:00`,
exact HEAD/dirty stat, unchanged source/config inputs, C11 source/build archive
bindings, binary pins and the original failed F target receipt. Candidate SHA-256
`140ea6f5c8d78355bd9912739bcefc586d3d638c8dda5d50f50e393a6e19810d`
and ratified oracle SHA-256
`9b2373155e9c05bbb0daf5755bf4be88a11e64bd6b4f8b376648fa27303373b9`
compile the exact original four-line source (SHA-256
`49560c2a3e13e9bb32fed8ea4a0a762b631b7f9eaefa5237f61ce5838e41a934`)
through the same source path. Both exit zero with identical complete experimental
HTML warning. Candidate body is `<p>raw table</p>`; native body is
`<p>raw</p><p>table</p>`. Kind values themselves are correct. The original F
expectation `rawtable` observes concatenated paragraph text; deleting spaces or
changing that expectation would hide a real language block-boundary failure.

The existing exporter owner `00_nucleo/prompts/infra/export/html/document.md`,
"Figure show-product paragraph morphology" and "Captured Figure product origin
transport", already specifies this measured Figure boundary. Its actual
project_visual_root needs Realized.original to recognize the consumed Figure
without rendering it. The newly reused earlier bundle projection discarded that
original before the exporter could observe it. Generic map_content's Realized
branch in entities/content/traversal.rs:438 maps only the visual child and retains
original unchanged; keeping the carrier executes no original recipe or body.

### Exclusive obligation

Add the exact original F source as a real standalone HTML pipeline regression.
Require two actual paragraph nodes containing raw and table in that order, with
no pipeline diagnostics. The CLI F/G control separately retains the exact
experimental HTML warning emitted by wiring. Keep the original source, semantic
kind values, diagnostic and F observer expectation unchanged. This test owns no
independent paragraph classifier or producer policy; bundle projection retains
the carrier and the existing export owner classifies Figure boundaries.

### New pipeline-warning precondition adjudication

`lab/results/remaining-parity-2026-10-22/green18-figure-html-carrier/receipt.json.gz`
SHA-256 `eea9c4a67000710c7662a94ab7c169b05beceaae3cb9703315a1e10c74a7a2b5`,
UTC `2026-10-22T16:40:19.645412+00:00`–`2026-10-22T16:40:39.316742+00:00`,
records that the new exact two-paragraph DOM assertion passes, then the added
warning-count precondition fails with zero rather than one. This test directly
calls the infrastructure pipeline with Html enabled. `04_wiring/src/compile.rs:359–360,579–585`
owns the experimental CLI envelope and prints it after the pipeline result;
`03_infra/src/pipeline/html.rs:71–91` only emits the feature diagnostic when the
required feature is missing. Requiring the CLI envelope inside the pipeline
warning vector was an incorrect new test assumption, not a product regression.
Preserve the exact DOM assertion; require the pipeline warning vector to remain
empty, while immutable CLI F/G retains its complete original warning requirement.
No runtime or diagnostic-emission code changes follow from this adjudication.

### Empty visual preservation before carrier-normalization decision

`lab/results/remaining-parity-2026-10-22/agents/repeat/realized-empty-probes-before/receipt.json`
SHA-256 `d06880fcd432de80a343585cb17b9c9067aa58ffa68fbb93eda1c9efc58dade9`,
UTC `2026-10-22T16:41:17.865825+00:00`–`2026-10-22T16:41:18.335595+00:00`,
retains exact sources, C11 source-bound build/archive, binary hashes, commands,
full CLI diagnostics and actual native/product DOM. Two suppressed nonFigure
Headings have an empty body in both C11 and the oracle. A suppressed Figure
between A/B instead preserves two oracle paragraphs; C11 incorrectly joins AB.

Add these exact real-source pipeline tests: `#show heading: none` followed by
`#heading[A]#heading[B]` must keep an empty HTML body; `#show figure: none`
followed by `A#figure[X]B` must keep `<p>A</p><p>B</p>`. Both enabled-feature
pipeline calls have zero diagnostics; the independent CLI policy still requires
its experimental warning. The nonFigure control is prior GREEN preservation,
not fabricated historical RED. Retaining Realized may expose it as a new RED;
measure that before selecting any further production owner/correction. Never
collapse Figure Empty before its existing classifier preserves the boundary,
strip generic empty paragraphs or change either expected DOM.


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

## Stack origins across physical fragments (2026-10-27)

Measure first: the finite image bindings in `lab/results/construction/diagnostics/stack-image-flow-fix-2026-10-27/effects-candidate3/binding.json` and shape-context/receipt.json disagree with vanilla after correct image/shape frame geometry. The stored Here Location and captured integer do not consistently match the child's final page. Add an integrated regression through the existing MockWorld and paged compilation: twenty source-ordered contextual children, each with metadata `(index, here().page(), here())` and a 30×20pt fixed rectangle, on a400×400pt page with5pt margins. Require two pages, source indices0..19, and both captured and final Here pages1 for first19 and2 for last; expose exact observed IDs/positions on failure. This specification owns only tests, authorizes no production fix or new phase, and retains all prior assertions. Image CLI variants remain independent acceptance.

## Approved physical eligibility: migrate only the obsolete wrapper counter

Measurement before decision: physical-candidate-execution.json and
physical-candidate-source.json.gz under
lab/results/construction/diagnostics/readiness-fixes-2026-10-28/ preserve exact
HEAD, dirty file list, UTC and sources. Its physical-preservation log reports
numbered_table_keeps_second_layout with correct margin 1 / 1 but zero ordinary
wrapper calls instead of two. The physical eligibility review SHA-256
9d52d041904a94221cae76e4d9d394afd3a758be31e0e4b8845c6839a0dcdc87 was approved
by the human, as retained in physical-number-outline-approval.json. This
explicitly supersedes the old ordinary-wrapper call requirement only for this
newly eligible source. That counter measures mechanics, not language parity.

Keep its historical name and exact source. Require successful compilation, one
page, unchanged exact margin 1 / 1, and A/B/C/D each once in body text. Require
zero ordinary-wrapper calls for the approved physical route. Do not claim a
performance improvement from this counter. Preserve all other table controls.
The failures p1160_page_run_restaura_numbering_externo, p1406 query-one and
p1486 mixed Bundle remain substantive regressions: keep all their expected
values and sources unchanged. No test adaptation authorizes production code.

## Actual Outline entry query preservation

readiness-fixes-2026-10-28/outline-entry-before/receipt.json binds physical4
4f4144d8… and pinned64c5e8c0 with source/build/UTC/dirty state. Exact default,
show-set and identity sources fail query-one as0/0/3; hidden passes one in both.
The alias receipt separately proves repeated Locations, not distinct sources.
Add independent actual-pipeline tests for all four exact modes, requiring one
query entry and Alpha twice when visible, once when hidden. Require two genuinely
separate outlines to retain two Entries. Keep all prior source/expected values.
This authorizes tests only; production fixes remain in their exclusive owners.

Functional RED receipt: entry-text-weight-red.json/log and source archive retain
exact inputs/HEAD/dirty list/UTC and --no-fail-fast execution. Core records one
actual suffix at81.391pt instead of the regional right edge; four actual Entry
query tests and one real static-font emitter fail in infra. The hidden Entry
control and all prior readiness tests remain green. Preserve those logs rather
than treating later tests as historical RED.

## Figure geometry integrated note regression diagnostics — 2026-10-29

readiness-fixes-2026-10-28/physical13-validation1 retains2179 frozen inputs,
source archive/UTC/diffstat, six passing gates and two existing integrated
failures at the domain/infra gate. physical_page_deferred_note_causes_next_body_page
and physical_page_deferred_note_child_on_later_page observe pages1,2,2,2,2 rather
than their unchanged1,1,2,2,2, with all states/identities retained. Keep both
programs, expected vectors and every assertion unchanged. Add only actual
per-page visible text to the failing metadata assertion's diagnostic context
through the existing frame_items_text observer. This distinguishes displaced
paint from wrong source attachment without authorizing a production fix,
rewriting observations or promoting a failed gate. Use the exact fontless
MockWorld, existing facade/features and source archive for reproduction.

## Rustfmt gate repair (2026-10-29)

The frozen `physical13-validation2/fmt.log` under
`lab/results/construction/diagnostics/readiness-fixes-2026-10-28/`
records a genuine formatting RED. Apply Rust 1.92.0 rustfmt to this consumer
without changing executable tokens, fixtures, expectations or assertions.
Preserve all behavioral obligations above; reseal both directions and rerun
the unchanged gates against the final frozen source. Internal ADR-0127 flow.


## Issue 8894 — occurrence-relative stroke integration

The official fixture and probe-existing.json in
`lab/results/construction/diagnostics/issue-8894-2026-10-31/` expose lost em
thickness independently of PDF cap omission. Under the approved entity contract
in `00_nucleo/prompts/core/entities/geometry.md`, add real-source regression
controls through MockWorld/paged compilation: dictionary 10em round stroke at
11pt and 20pt effective font, shorthand, mixed pt+em and reused aliases. Inspect
prepared shape width/cap and preserve coincident/nondegenerate path endpoints.
Use absolute 110pt controls; test expectations precede implementation and must
fail on lost em. No test-only font-size approximation or broad parity claim.


## Issue 8583 — approved consumer obligation

Measurement and explicit public/phase approval are bound by before/combined
source archives, baseline.json and approval.json under
`lab/results/construction/diagnostics/issue-8583-2026-10-31/`.
The radius caster at casting.rs:31–39 erases ratios and rect.rs:44–56 drops
side dictionaries. These are language geometry/paint losses.

Add source-level RED tests for the official rectangle, independent relative
radius and side stroke controls, aliases/fonts, None/default and mixed lengths.
Observe prepared geometry/paint, not XML tag choice. Keep all prior tests.

## Issue 8935 — measurement isolation (2026-10-31)

### Measurement before decision

`lab/results/construction/diagnostics/issue-8935-2026-10-31/` retains
baseline-{tekt,vanilla}.json.gz and stage1-before.json.gz with exact source/L0,
HEAD, UTC, dirty stat/status and binary identities. On HEAD3c6b0ce7 the official
case and repeat:false controls fail contextual stability; ordinary footnote
outside Table succeeds. Without a reference, the original non-repeated first
header already emits extra copies of its note body. These are observed language
errors/text, not upstream intent or an obligation to copy its duplicate-label
defect. Pinned footnote.rs:42–48 documents multiple references to one labeled
note; #8954's ratified Table contract retains one logical selected member.

Source tracks.rs:234 and573 measures through layout_sub_frame on the live
Layouter; footnote.rs:203–219 enqueues body/plan/frame. Ordinary subframe restores
reservation but retains queues/positions. The hypothesis is speculative Note
effects leaking into actual emission; a note-free finish after track measurement
and one NOTE after actual Table rendering are independent language refuters.

Classification: ADR-0127 continuous internal correction within existing
measurement/layout and source-owned transactions. No public entity/trait/API,
product mode/default, phase/order, compatibility or source re-evaluation change.
Only the named consumer is authorized by this amendment.

### Exclusive obligation

Add source-level regression for a referenced footnote in a nonrepeating Table
header, on a small multipage document. Require compilation, one visible NOTE and
resolved reference, without relaxing contextual stability or source coverage.
The failing baseline CLI source is independently frozen. Also preserve ordinary
note/duplicate-label controls and later qualify the genuinely repeated header.
This test owner authorizes tests only, not a pipeline algorithm.

L0 and restricted reseal precede behavioral module RED, implementation and GREEN.
Revalidate native original/height/repeat/reference controls and visible note
counts, source coverage, #8954/#8777, prior footnote/cache/checkpoint suites, full
build/tests/lint/forward/reverse seals. Compilation/tests use only the unique
/dev/shm/typst-crystalline-8935-01a191de target, one job,12GiB ceiling,debug0,
incremental0,swap0. All unrelated preexisting/concurrent work stays unchanged;
no commit/push/new branch. Other footnote/layout debts remain explicit.

### Issue 8935 — genuinely repeated header and later logical note

The same stage1-tekt.json.gz records the compact repeated-header source still
failing while repeat:false compiles. Add integrated source regressions with the
small fixed page/row fixture and a reference to its labeled note. Require visible
header paint on multiple pages, resolved reference, one logical query member and
footnote counter1. A later distinct note must remain a second member/counter2;
ordinary duplicate declarations retain their sourced error. This is language
identity/counter/reference acceptance, not PDF bytes or private flags. Keep the
nonrepeating test and every prior assertion intact; production remains outside
this test owner. No new public contract/phase/default.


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

Add actual-source integration tests before implementation: PNG bytes, func/has/fields/source reflection, alias/show callback and two actual Image frames with exact original payload, physical geometry and alt. Truncated PNG must fail deep validation rather than emit success. Existing backend/suite and external PDF/SVG landmarks must remain required.


## JPEG, GIF and WebP byte admission — completion

Evidence and explicit user request: `lab/results/construction/diagnostics/raster-bytes-2026-10-31/`.
The original ImageElem schema gate remains ratified. This extension adds no public
field, signature, trait, default, phase or compatibility change. ADR-0127 continuous
flow covers raster admission and the measured internal WebP color correction.
PNG behavior and source invariants remain; SVG/PDF and format/raw pixels stay out.

Extend the existing admitted byte raster set to JPEG/PNG/GIF/WebP while preserving the ratified optional path and original source semantics. The previous temporary pending subset admissao-demais-raster-bytes is completed here; original source contract and legacy absence remain. No new public schema, phase, flag or vector support.


## Issue 8935 residual integrated acceptance

Measurement before decision: the baseline paired receipts and original source/L0 snapshot under lab/results/construction/diagnostics/issue-8935-residual-2026-10-31 bind HEAD3c6b0ce7, dirty list, UTC and current oracle64c5e8c0 bytes. Table entries occur 0/1/2 instead of one per physical header region; a narrow Box note also misses the first page, while ordinary prose does not. Alphabetic references display decimal outside Table too. Require fixed page membership/entry multiplicity for the actual compact repeated Table and a narrow Box outside Table, preserving real note/query/counter/duplicate/hidden contracts and all seven original regressions. Assert alphabetic/roman/default references and no added note body; inspect actual PDF/SVG marker/style/entry positions separately. No whitespace normalization may conceal entry line/pagination errors. These tests own only this existing test consumer; production responsibilities remain the layout owners. L0 first then genuine RED→GREEN in exclusive RAM target, one job/12GiB; no public API/default/phase/compatibility change, no global combined qualification or edits to concurrent tasks.


## Approved SVG/SVGZ extension — 2026-11-01

Human ADR-0127 approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Exact contract and phase: `lab/results/construction/diagnostics/svg-image-gate-2026-10-31/proposal.md`. This scoped extension supersedes earlier SVG scope-out/prohibitions only for this feature; preserve unrelated contracts.

Before implementation add executable RED controls for SVG/SVGZ by file/bytes, gzip errors, fractional/CSS-unit geometry, fit, relative resource origin, per-occurrence fonts after alias/show, PDF/SVG/PNG paint and legacy raster controls. Distinguish blank-valid SVG from missing paint. Verify semantic source separately from pixels and inspect PDF/SVG/PNG landmarks rather than exit codes alone.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Apply the approved SVG extension while preserving original source and existing raster behavior.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Migrate legacy image literals to the approved optional format/SVG metadata; do not synthesize original source. Preserve format on reconstruction, existing frame geometry and raster behavior.


## Footnote column and lexical-numbering correction — 2026-11-01

### Measurement before decision

`lab/results/construction/diagnostics/footnote-columns-numbering-2026-11-01/{before.json.gz,baseline-build.json.gz,baseline-tekt.json.gz,baseline-vanilla.json.gz,general-before.json.gz}` binds HEAD3c6b0ce7, uncommitted tree/exact diffstat and source/L0 bytes, UTC, argv and executable SHA. Oracle commit64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17, binary22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34. Global/alias/local set is ignored at the call (H1/ref1 instead of Ha/refa); query numbering field is missing. Short standalone columns already match; long explicit columns use three product pages versus two oracle pages, and Box notes occupy the wrong column while main rows ignore note area. Existing pending queues and page_column_notes distinguish ownership, but refresh refuses columns, flow selects fixed segments on any colbreak and final flow guesses page bottom. Native physical text/coordinates and lexical values govern acceptance; buffer/match shape is mechanics. No intent is inferred from source inspection alone.

### Exclusive obligation

Add source-bound REDs for global/aliased/local Footnote numbering, original reference style and query field, plus standalone/page columns with explicit breaks and narrow Box calls. Require expected page membership, first logical column entry position, once-only counters/bodies, short controls and preserved #8935 tests. Validate full extracted PDF words and independent SVG geometry against the current pinned oracle. Keep earlier tests intact unless bilateral evidence proves an expectation obsolete; document such a decision first.

This is internal convergence/restoration of existing language behavior under ADR-0127 continuous flow: no public entity/trait/signature, user mode/default, compatibility break or eval/layout phase change. Preserve the constructor's raw morphology and all #8935 identity, measurement and header replay corrections. Nucleus obligations are shared only through these full pins; each source retains its canonical sole owner. Require minimal real RED before production code, GREEN, prior14 #8935, footnote/subframe/column suites, bilingual source controls, full PDF extraction and SVG paint checks. Use only the task's exclusive /dev/shm target, one compilation job, 12GiB process limit, preserve concurrent work and do not commit/push. Global combined qualification remains separate. Any new public carrier or phase need stops at a concrete proposal for human approval.


## Ratified selective-font consumers — 2026-11-12T19:19:44.102371+00:00

Measurement before decision: structural/repeat2/receipt.json isolates about 13ms
of catalog freshness work, not a safe optimization. selection-proof/receipt.json
checks actual prefix metadata/bytes/indices and minimum-score winners; impact.json
identifies eager chain and late PDF requests. Source font_metrics/resolution.rs:95
and shaper/font_selection.rs:73 construct unused later families; shaping.rs:302,542
and pipeline/resources.rs:214 demand full book for individual selection/metadata.
The approved World query contract now has default-method GREEN; foundation RED
proved ordinary prefix selection unnecessarily invoked the full loader, and GREEN
removes that demand with stable paired immutable data. No new performance is yet
claimed. User explicitly authorizes this candidate only in RAM, no integration.

Selective queries preserve complete current selection/metadata/bytes. A private
first-primary lookup follows the unchanged ordered declared-family/readability
policy; if none resolves, use the existing class fallback then common list. It
is NOT a complete-chain result and never enters a PrimaryResolution cache.
Existing complete functions/caches remain the fallback and regression oracle.
No family-name/phrase/fixture/paragraph-count special case, negative memoization,
cache lifetime extension, new public method, dependency, unsafe, phase or mode.
This narrowly supersedes previous mandatory eager full-chain query order only
where the result is proven unchanged, not source font/fallback/script semantics.

For ordinary metrics that use only the first readable face (vertical/edge/cap
properties), query that face directly. For direct ordinary text advance, a first
face with nonzero cmap coverage of every authored character already wins the
existing per-character covering_text rule. Math/native scripts/uncertain coverage
keep the full route. This proof concerns the unchanged direct-metric operation;
it is not certification of a raw shaping result.

Shaping may use a one-face primary vector only when non-math, non-superscript,
non-subscript and not a resolved BidiSpan occurrence. Prove full authored-text
nonzero cmap coverage in the first readable face; then run the EXISTING bidi and
script segmentation with that sole candidate and the existing raw owner, actual
ordered axes, language, direction, script=None/features=[] policies. Require
nonempty raw results and no zero glyph. Actual emission/measurement uses the same
unchanged segmentation and raw inputs and can hit the exact current-compilation
raw store. Any failure/uncertainty uses the unchanged full primary chain before
producing output. No partial primary result is cached as complete. No adjusted
glyph/position/width/cache-key changes. This certificate covers each original
sub-run, not a whole-text shape used to bypass script segmentation. Terminal
measurement keeps its current output algorithm; using the raw store for the
additional ordinary certificate does not replace its existing terminal policy.

RED first: complete ordinary PDF compilation must not invoke a full-catalog
loader, including metrics, shaping, metadata and export-resource resolution.
Verify full path on uncertain/default/regex/mutable/missing/longest-run cases;
keep existing snowman, scripts, math, axes, raw identity, missing-face and cache
controls. A successful prefix followed by a fallback request must match a fresh
full result and not poison complete caches. Full source/font-update/PDF/SVG/raster
controls and paired release CPU/allocation measurements remain required.

Exclusive owning obligation: Update calls to the private resources::resolve_font helper after removal of its explicit book argument. Keep every existing source/expected result; default World methods still exercise full selection. No tests are deleted, ignored or weakened.


## Laboratory subtree evaluation connection — 2026-11-12

Measured source: pipeline.rs:295–344 evaluates and validates assets; paged.rs:765
starts root evaluation; pdf.rs:385–416 carries PDF options into paged compilation;
compile.rs:126/469 and watch.rs:65–85 establish session lifetime and dispatch.
These are mechanics, not language requirements. Source freeze in subtree-validation.
User explicitly waives approval for laboratory experiments; no integration.

Exercise the public PDF session facade with a real MockWorld Source revision. Cold stub must fail the positive retained-hit assertion at runtime. Verify current-body changes invalidate, warm output remains compilable and the non-Bundle asset guard still rejects after a warm hit. Existing suite supplies PDF option and layout controls.


## Laboratory paragraph retention — 2026-11-12

Evidence first: subtree-layout-admission/receipt.json records102 preparations
and two refused complete plans per100-paragraph compilation at frozen subtree.
paragraph-validation records actual route geometry GREEN and cold-cache runtime
RED (22 vs11 calls). Prepared contains word/gap measurements and selectors,
without World, positions or callbacks. This experiment preserves all current
phase order and creates a bounded explicit product session. User waives gates
for laboratory work; no checkout integration.

Adapt earlier subtree facade tests to combined session without weakening any
assertion. Add real-font PDF/paged tests: preserved paragraphs after prefix edit
must hit, warm/fresh text/pages/geometry must agree. Changed width/style/axes,
current font owner and newly available prior font cannot reuse stale products.
Cold facade connection must fail the positive test at runtime before wiring.


## Laboratory direct-body and context product reuse — 2026-11-13

Evidence before decision: paragraph-layout-boundaries/receipt.json, bound to
freeze-paragraph, records60 refused try_parts calls but78 try_layout calls
(72 accepted) on each outline compilation. The older statement that all outline
plans refuse applied only to try_parts and is superseded by this wider census.
paragraph-native-phases/summary.json records29.509ms elapsed inside context
preparation, not exclusive CPU or a promised saving. paragraph_plan.rs:89-136
prepares/selects the direct body without using the product session;
context_stabilization.rs:923 constructs compilation-local metrics without it.
This is execution mechanics, not a new language rule. No gain is claimed until
paired release measurement. User permits laboratory work; no integration.

Add a real-font paginated outline test that fails at runtime because the
current route records no products. Warm source edits must hit intact body
products and match cold text/pages/coordinates/destinations. Change page width,
heading source and actual font owner and compare fresh results; these controls
do not allow skipping context effects or introspection. Retain all existing
context/counter/state/position/warning/nonconvergence tests unchanged.


## Laboratory independent Block guards — 2026-11-15

Measured detail block record in pipeline-returns-2026-11-15 shows two callback-layout calls and 202 material line commits despite stable numbering snapshot. The paged owner above specifies the exact proof extension; this test owner authorizes only module regressions for its behavior. Add positive complete-candidate count tests with content/logical-page checks for multipage/nested/styled/fixed Blocks; negative numbering/context/math tests retain at least two complete layout calls. Existing tests/expectations remain. No public/default/phase change or production test counter. RED before implementation, GREEN plus family suite and external text/geometry/diagnostic checks.

Test correction before implementation: INITIAL_LAYOUT_CALLS observes only the ordinary callback route (paged.rs:1261), not the approved contextual physical protocol. Existing numbered_table_keeps_second_layout explicitly expects zero. The initial negative test assumption was invalid. Negative guards now check exclusion by the actual proof and visible numbering; external detail probes retain physical pass evidence. First-attempt RED is preserved; no implementation change has occurred.

## Laboratory: Pad complete-document reuse certificate — 2026-11-15

Measurement precedes decision: reuse-certificates-2026-11-15/preflight.json, Pad/detail, binds UTC and exact source. initial.json binds HEAD/dirty files and diagnostic ELF. Plain multipage Pad executes two callback layouts (4052744 and1015561 ns inclusive instrumented, not nominal saving), ordinary snapshot same=true, nine pages. entities/elements/pad.rs:23-26 has only body and physical Sides<Option<Length>>. compiler/layout/pad.rs:24-81 resolves sides against current font size, measures body bbox, dispatches PlanEdge::PadBody and restores geometry. Body measurement is intentional and is NOT removed; no independent query/store/closure field exists outside body. Read owning Pad L0 and preserve its source-edge and parent-bbox semantics.

Internal laboratory-only positive-proof refinement: additionally accept Content::Pad iff its full body is initial_layout_independent. Require BOTH contextual and realized content and absent page numbering exactly as existing guard. Unknown descendants, counters/state/context/math/outline/references and dynamic styles still reject. Reuse the existing complete initial document only within this compilation, after constructing snapshot, warning effects and positions/page injections; retain final binding, bidi, shaping and exports. New source/width/style/font compilation always composes anew; no persistent PagedDocument cache or key. No new API/default/phase or compatibility change.

RED before implementation: multipage Pad with asymmetric physical sides, em padding, nested Block/Pad must report two ordinary callbacks where one is required, while text/logical pages remain correct. Negative proof tests preserve rejection for context, state, math and numbering. GREEN full pipeline:: tests, permanent external counterexamples including known counter/state values and missing-font diagnostics; warm/cold reference controls, negative fallbacks, nominal paired baseline Block-only vs Pad refinement vs vanilla with no observers. No expansion of Align or unrelated variants and no unsound mutation flags. Keep first-pass body measurement intact.

## Laboratory: independent Align complete-document reuse — 2026-11-15

Evidence before classification: reuse-align-2026-11-15/measurement.json records exact source/UTC and original/previous/detail outputs; initial.json binds HEAD, dirty files and ELF SHA. Align40-paragraph document executes two callback layouts,5057441 and2321560ns inclusive instrumented, same ordinary snapshot,3pages. Geometry and extracted words equal in original and previous; empty-page extraction warning is preserved and not repaired by this proposal. No nominal saving inferred.

entities/elements/align.rs:23-26 has only alignment:Align2D and body:Content. compiler/layout/align.rs:10-15 delegates to placement.rs:237-551; it reads current physical regions/style/metrics, dispatches PlanEdge::AlignBody, preserves incoming-line and subframe placement and carries pending coordinate fixups to finish/new_page. Align2D introduces no separate introspection/closure/PageStore dependency; children retain all their own dependencies. Source/L0 equality across product/previous/candidate is checked in source-audit.json. Existing coordinate/physical-source contracts remain authoritative; do not copy or alter formulas or settle Pending early.

Only this laboratory proof is extended: Content::Align is independent iff its complete body passes initial_layout_independent. Supersede prior unlisted-Align exclusion and the Pad amendment's prohibition on expanding Align ONLY for this measured scope. Require BOTH original contextual and realized trees, absent final numbering and the existing fail-closed style/body rules. Every unlisted descendant (including Place, Box, context, references/outline, counter/state, math/callbacks) still rejects. Do not change positional fixups, source plan, ordinary snapshot construction, effects, logical binding, bidi/shaping/export or stability algorithms. Reuse only the complete initial document in the same compilation; every new compilation still performs its initial layout. No persisted document/cache key, no new public API/default/phase/compatibility, no product integration.

RED before implementation: finite centered multiparagraph Align, nested Align/Pad/Block, bottom/horizon, Auto page dimensions observe two ordinary compositions where one required; text and logical numbering intact. Negative tests for context, state/query, math, explicit numbering and unproved Place retain proof rejection. GREEN pipeline:: suite plus all nine permanent counterexamples, warm/cold comparisons including finite/Auto axes, nested styles/regions, contextual callbacks/numbering and references; PDF/SVG/raster guards. Measure original vs previous(Block+Pad) vs cumulative(Block+Pad+Align) vs pinned vanilla, two balanced paired campaigns, with uninstrumented executables. Record adverse controls and distinguish incremental from accumulated benefit. No uniform performance claim or full-pipeline equivalence.

## Laboratory: legacy complete-candidate certificate — 2026-11-15

Evidence before decision: reuse-proof-cost-2026-11-15/profiles.json records Align-context three ordinary physical compositions and about13.6ms inclusive layout vs5.47us proof in tail; final introspective snapshot changes then stabilizes (reuse-align/fallback-route-probe.json). paged.rs:943-1098 always rebuilds after the newly realized snapshot unless initial syntax-only proof passes. context_stabilization.rs:2237 creates a new legacy Session and discards its actual executions immediately after expansion; Execution already contains original ctx/read transcript/input/sink/Location and with_replay_engine validates in isolated sinks. World source contract allows external reads and SystemWorld.today reads a live date; context-read validation alone is insufficient. ContextBlock PartialEq only compares id and MUST NOT be used as a cache key. All evidence has HEAD/dirty/ELF/UTC in prior receipts and this initial.json.

Internal-only classification ADR-0127: add private per-compilation proof/World forwarding records; no exported signature/trait/entity changes, no eval/layout movement or target/default/compatibility changes. Keep existing expand_legacy facade and behavior for all other callers. Only its new private companion may retain a successful Session to certify the document composed from that exact expansion. Do not change Session selection, actual closure evaluation order, budgets, occurrence arena or existing warning/error publication. New World guard is used only in the companion, delegates ALL World methods unchanged, permits the established immutable library/book/main/font/candidate resources and rejects any observed other World operation. Source accesses require the immutable-source authority defined below; file/path/include/package/inputs/today/plugin accesses poison certificate even on error. No guarded value caching. Captured plugin calls remain governed by existing PluginFunc.call memoization; new plugin-host access rejects.

Paged owner generalizes the existing positive predicate internally to a borrowed ContextBlock authorization callback, preserving the old strict facade with callback always false. Only the retained session may authorize exact active producer Arc membership (a provenance check, never standalone validity/deduplication); ambiguous topology and unknown carriers reject. Verify original session content, substituted output and actual final realized content with this predicate. Every active producer must have successful retained execution, no poisoned World guard, matching candidate Location, reflexive actual-read validation and validation against candidate, using existing L1 facilities. Require full conservative pagination_stability(input,candidate) coverage/equality for each execution. Validation errors return false and publish nothing; ordinary path then proceeds unchanged.

No certificate for the initial untracked prepare result. After the ordinary snapshot/PageStore/numbering/position injection, require final pages have no numbering and a prior certificate for the CURRENT complete doc. If valid, preserve doc, intr/format data and existing finalization; skip only the next legacy expansion/introspection/outline/layout cycle. If not valid, drop old certificate BEFORE new expansion. The new companion returns content + opaque private certificate; attach it only after successful physical composition from that content and retain at most one Session. Never use snapshot_same alone, compare newly executed closures or remove Pending loops. Context/state/query outputs with effectful/unknown carriers reject. HTML/Bundle and selected physical discovery/replay remain untouched.

Tests before code: actual final page output correct and ordinary layouts3→2 for plain and Align/Page-final contexts, invalid first snapshot forces recomposition, known initial0 must never survive; negative World date/read bodies retain3 layouts and diagnostics, unknown math/numbering/Place/effect bodies retain fallback, nested/position/location changes do not borrow stale candidates. Full pipeline:: suite, nine permanent regressions, warm/cold edits and source/World invalidation, PDF/SVG/diagnostic guards and paired baseline/candidate/original/A-A nominal with memory. Reject candidate if no gain, output/effect divergence or disproportionate resource cost. No integration/commits.


### Measured markup exclusion control — 2026-11-15

Source evidence: compiler/eval/markup_stream.rs:121-134 unconditionally attempts
World.source for a spanned markup node to recover its content-block origin.
The laboratory certificate explicitly rejects that observed read. Add a
negative test for plain/Align/Pad markup total-page contexts: correct final
text and three ordinary physical layouts are required. This control measures
the existing conservative exclusion; it does not authorize weakening it or
claiming that the bare numeric positive test covers markup. Runtime code,
shared nucleus and public contracts remain unchanged.

## Laboratory immutable source authority — 2026-11-15

Evidence before decision: the rejected legacy-certificate report and World
forwarding audit bind its ELF to 16/19 forwarded methods. markup_stream.rs:121-134
calls World.source to recover the current content origin. Source is immutable
Arc<SourceInner> (source.rs:28-50); reparse produces another immutable revision.
Source Eq only compares id/hash and is not revision authority. SystemWorld
source slots cache the first result in OnceLock (world/cache.rs:37-96), allocate
monotonic ids and never replace a successfully published slot (cache.rs:98-174).
Generic World has no source stability promise. These are mechanics observations;
language acceptance remains text/content morphology/geometry/diagnostics.

Authorization/classification: user explicitly requested correcting World and
testing immutable source certification in the laboratory, without integration
or commits. The Source owner records the earlier user instruction "Para o
laboratório não precisa autorização". This ratifies the following laboratory
capability addition only; no productive contract or phase/default is changed.

Exact laboratory public trait addition:
    fn immutable_source(&self, id: FileId) -> Option<Source> { None }

Some(source) is an explicit authority promise: source has the requested id,
is an owned immutable revision, and every subsequent source(id) query on THIS
World during its lifetime returns that same successful revision without new
observable source-query effects. No guarantee is inferred from bytes, ids,
hashes, root addresses or ordinary source() success. None is conservative and
permits arbitrary World implementations. Never override another World's source
answer or cache file/date/path/plugin results. SystemWorld may return its
successful OnceLock-backed world_source(id); the pipeline asks only after a
successful actual source(id) query. New Worlds have independent source slots.

LegacyWorldGuard must explicitly forward ALL trait methods, including font
epoch/select/info and immutable_source, preserving owned/reference identity and
overrides. The source method first delegates exactly once and returns its exact
result. Permit only the compilation input id, the exact immutable SourceInner
revision kept alive by the borrowed input, and a matching explicit authority
from the SAME World. Root-address comparison is provenance under that authority,
never a standalone semantic key. Different revisions even with same bytes/id,
other ids/imports, errors, missing authority, date/file/path/plugin/inputs reject.
Record whether source was observed in each retained execution; recheck its
authority before candidate reuse. Replay uses the identical guard. No extra
ordinary source() calls merely to validate, and no queries in unguarded routes.

All existing complete-document pagination/Location/read/structural proofs,
first-layout/snapshot requirements, budgets, warning/error policies and local
certificate lifetimes remain. No Unicode cache, cross-compilation context
result cache or selected/HTML/Bundle changes. Two manifested lab builds may
toggle a private constant CERTIFY_IMMUTABLE_SOURCE: false is forwarding-only,
true enables this capability. This is no product mode/flag/default.

RED before implementation: SystemWorld markup totals in plain/Align/Pad retain
correct text but must drop physical compositions from3 to2; sentinel World
font overrides must survive wrapping. Negatives: generic World without authority,
fresh equal-text revision, mutable external reads/date and imports retain fallback.
Preserve existing tests; run full pipeline tests and lint, permanent regressions,
warm/cold/export/edit controls and two balanced paired nominal campaigns versus
prior Block/Pad/Align and forwarding-only, with an identical-ELF A/A alias.
Record CPU/RSS/HWM and compare all states, including references and context scale.

The exact capability in the latest section supersedes the prior prototype's blanket source rejection and no-trait-change statements, solely in this laboratory tree. Product integration remains excluded.


## Laboratory stable heading origin across indices — 2026-11-16

Evidence BEFORE decision: element-origin-stability-2026-11-16/origin-trace.json
classifies actual element_at owner misses as replacement, after unchanged source
plan/page/epoch gates. pipeline.rs substitute_context_blocks_in_chain body!
unconditionally clones HeadingElem and allocates Arc, including a closed textual
body with no ContextBlock; outline_state_content and physical preparation call
this transformer repeatedly before source-plan/index production. queries.rs
returns the stored Content borrow and walk.rs stores the actual plan root clone.
This is allocation/origin mechanics, not language equality or Bidi/shaping.

Internal isolated laboratory refinement (ADR-0127 continuous flow): a PRIVATE
bounded closed-body certificate may bypass only Heading substitution when its
body is Empty, Text, Space, SpaceFromNewline, Parbreak, Sequence, Strong or Emph
recursively, depth<=8, nodes<=128, logical Content+text payload<=16KiB. Exhaustive
negative catalogue refuses all other Content variants. This structural proof
means no substitution operand, callback, style carrier, source/located wrapper
or effectful child is reachable in that subtree. Return the actual input Content
clone, preserving its original Arc and EVERY heading field, without value
equality, hashing, Debug, interning, matching unrelated origins or manufacturing
identity. No generalized tree cache. Unknown/oversized/complex bodies continue
through exactly the existing substitution with the actual resolution map/chain.

The stable certificate is at the reconstruction boundary: unchanged closed source
retains the original immutable owner. The existing Weak element_at certificate
and all SourcePlan/PageStore/provider epoch/font/channel/output/journal budget
gates remain unmodified and strictly reject a different actual owner. Distinct
source allocations even with equal text remain distinct; changed contextual body,
resolution, origin, variant, fields or current reads must invalidate as before.
No index retention, origin metadata added to language values, new public API,
phase/default/compatibility change, integration or commits. Preserve input tree,
canonical source ancestry, styles, labels, counter/state effects, selected
original/visual semantics, errors/warnings and discovery/replay protocol.

Tests first: exact original Heading Arc survives repeated certified substitution
with irrelevant resolutions; two equal origins are never coalesced; every scalar
field and nested morphology survives; actual ContextBlock resolutions A/B must
change body through fallback, leaving original unmodified; unsupported carriers
and all size/depth/node bounds decline the shortcut. Pipeline watch must compare
fresh/warm/cache-off to frozen prior candidate with edits and includes/effects/
errors/recovery, native links/bookmarks and PDF/SVG modes. Census logs actual
producer/hit counts and optional object addresses for diagnosis only; never use
addresses as keys. Nominal timing excludes all opt-in census; balanced paired
A/B and A/A plus no-retain ablation distinguish old/new reuse. Record exact
source manifest/UTC/ELF/HEAD/dirty state, preserve prior artifacts and root.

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

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the tests of this owner read the migrated diagnostics (`panic`, the Hebrew-zero warning, `format.svg()`) through a local `diag_text` helper that renders a keyed message as `Key(args)`, instead of reading the empty `message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch5`: the test of a fractional `box(height:)` asserts the `ExpectedFound` key and its arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch6` (ADR-0133): the tests of this unit assert the keyed messages (`Key(args)`) of the eval `bindings`, `call_dispatch` and `math` migration instead of their former English text; no production message of this unit changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch8` (ADR-0133): the tests of this owner assert the keys and arguments of the layout, realize, introspection and entity diagnostics instead of their former text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

The test helpers that render a keyed message as `Key(args)` cover the new `MessageArg::QuotedAnd` argument, and the tests that asserted syntax errors as text (`External(duplicate argument: x)`, `no text within stars`) assert their keys (`DuplicateArgument(x)`, `NoTextWithinStars`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `finalC`: The text helper of the L3 tests describes a keyed message through `Message::debug_description`, because `Message` has no `Display` outside the tests of L1. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Removal of unused production code (L3 package A)

Tests that called the removed `compile_to_html_string_with_features` now call `compile_to_html_string_with_features_and_serialization` with `HtmlSerializationMode::Crystalline` (owner `infra/pipeline/html.md`); assertions are unchanged. The four `first_font_from_doc_*` tests were deleted with `first_font_from_doc` (owner `infra/pipeline/resources.md`): `first_font_from_doc_documento_vazio_devolve_none`, `first_font_from_doc_sem_font_devolve_none`, `first_font_from_doc_com_font_primeira_vence` and `first_font_from_doc_font_em_pagina_segunda_encontrada`. Their behavior existed only in that test-only helper.

Approved on 2026-12-03 (“Aprovo A”).

## L3 package B (2026-12-04)

Tests that exercised only moved L1 functions moved with them: the six
`collect_context_blocks_*` tests (`03_infra/src/pipeline/tests.rs:1648–1771`) to
`00_nucleo/prompts/core/compiler/realize/context_blocks.md`, and the three
`origin_certificate_*` tests (`:6329`, `:6368`, `:6383`) to
`00_nucleo/prompts/core/compiler/realize/context_substitution.md`. Line numbers
refer to commit `43856f275`. Their expectations are unchanged.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package B, moving content-tree interpretation to L1 owners.

## Footnote reference and numbering parity (2026-12-07)

**Measurement.** Vanilla's footnote body is `FootnoteBody` = `Content | Label` and its numbering is `Numbering` = pattern | function (`lab/typst-original/crates/typst-library/src/model/footnote.rs:81`, `:86`, `:185–197`). A label body references another footnote: its marker displays the counter of the declaring footnote with the referencing note's own numbering, it steps no counter (`:175–179`) and the flow lays out no entry for it (`crates/typst-layout/src/flow/compose.rs:636`); `declaration_location` reports `referenced element should be a footnote` and `footnote cannot reference itself`, and a missing or repeated label reports the label query error (`footnote.rs:157–170`). A numbering function is applied through `counter.display_at` with the declaring location as context, for the marker and for the entry (`:150`, `:323`). At base `72ca50f2c`, `native_footnote` accepted only a content or string body and a string numbering (`01_core/src/compiler/stdlib/structural/footnote.rs:36–41`, `:48–57` at base), so `layout/flow/footnote.typ` `footnote-ref-call` and `footnote-self-ref` and `pdftags/footnote.typ` `footnote-tags-ref-to-other-footnote` failed only in Tekt with `expected content or label, found label`, and `pdftags/link.typ` `issue-7301-link-tags-empty-link-body-footnote` failed with `expected string or function, found function`; `set footnote(numbering: f)` warned that it had no effect (`01_core/src/compiler/eval/rules/set.rs:207–210` at base). Classification: the accepted body and numbering, the counter, the marker text, the entries and the errors are language semantics. Applying the numbering function in the existing runtime introspection post-pass, as equation numbering functions already are, is mechanics and changes no pipeline phase.

**Decided behavior.** Only the pin of `00_nucleo/prompts/_nuclei/layout/footnote-numbering.toml` changes: the nucleus gains the claim `function-and-reference` and its `reference-snapshot` claim names declaring notes with a string pattern. This unit's obligations are unchanged.

Provenance: base commit `72ca50f2c` (clean tree), release product binary SHA-256 `e1b7c5a3778d3b727e22c1e326871392cb37bc89330700e4b2be4b6d02915474`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `layout/flow/*.typ`, `model/*.typ`, `pdftags/*.typ` and `introspection/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of footnote references and numbering functions without a pipeline phase change.

## Codex numeral systems in numbering (2026-12-09)

**Measurement.** Base `d2d55ce89` against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), 2026-12-10 UTC; after: the uncommitted working tree of this package. The Hebrew-zero warning these tests retain is now the keyed `NumeralSystemCannotRepresentZero` with the system name, with the same vanilla text.

**What must hold.** The physical-request tests compare the retained warning with `NumeralSystemCannotRepresentZero(hebrew)`; the retention contracts are unchanged.

Approved on 2026-12-09 (“Liberar numbering”): numbering uses the codex numeral systems through the existing codex dependency; reviewed and approved by the user on 2026-12-10 (“Aprovar e commitar”).

## References in documents with a bibliography (2026-12-11)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/layout/mod.md` (section “Generated citation output without occurrences”). The tests compile `@knuth`, `@knuth[p. 3]`, `#ref(<knuth>)` and a reference to a numbered heading together with a bibliography whose entry renders a journal name in italics, and compare the citation text with vanilla's. One test places a heading on the page after the bibliography and requires `query(heading)` to report page 2 for it, which fails if a generated entry takes a location step.

Two tests cover the citation occurrence (`00_nucleo/prompts/core/compiler/introspect/walk.md`, section “Citation occurrence of a prepared reference”): `@bb x @aa` is numbered by first citation and `query(cite)` and `query(ref)` both count 2, without a source plan and with one (page numbering). One test compares supplements with vanilla's text in four styles.

One test covers show rules on the bibliography (`00_nucleo/prompts/core/compiler/introspect/walk.md`, section “Shown bibliography counts once”): a set rule, the identity rule and `none`, with and without page numbering, compile with a reference and count one title, or none when the bibliography is hidden.

Approved on 2026-12-11 (“Sim, commitar”).

## Cited entries and unnumbered title (2026-12-11)

The measurement is in `00_nucleo/prompts/core/compiler/layout/bibliography.md` (same section, with the measurement). The tests compile a bibliography of three entries and compare the text with vanilla's: absent, false and true `full`, with and without citations, from the call, from a set rule and from a show-set rule, in `ieee`, `apa` and `mla`, and an entry cited only through `cite`, inside a footnote or from a page header. Others require the default title to have no number, the next heading and the outline to skip it, a show-set rule to number it, and a heading show rule to read `none` as its numbering.

Approval: granted by the owner on 2026-12-11, including the new `full` field of `BibliographyElem`.

## Shown elements introspect only their product (2026-12-11)

Approved on 2026-12-11 (“Aprovo”): vanilla-parity correction of introspection under show rules.

The measurement is in `00_nucleo/prompts/core/compiler/introspect/walk.md` (same section).

**What must hold.** `shown_elements_introspect_only_their_product` compiles whole documents, with and without page numbering, whose assertions state the vanilla counts: a shown paragraph holds one heading, a shown quote next to a heading reference compiles, a removed element leaves no child, a copied element repeats its counter step, a figure replaced by its body has no caption, and a label inside a shown box occurs once.

## Show rule guards across context evaluation (2026-12-11)

The measurement and decided behavior are in `00_nucleo/prompts/core/compiler/realize/mod.md` (same section). `context_result_keeps_show_rule_protection` compiles `#show quote: it => context it` and `heading`, `strong`, `table` and `figure` variants through the paged pipeline and requires the shown text once, and requires the existing depth error for a fresh `quote` returned from a context.

Approved on 2026-12-11 (“Aprovar e commitar”): vanilla-parity correction of show rules without a pipeline phase change.

## Shown references keep their text (2026-12-11)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/realize/reference_supplements.md` (section “Shown reference keeps its occurrence”). The tests compile references to a heading and to a figure under rules that return the reference, wrap it, repeat it, combine two rules or only set a style, and compare the text with vanilla's. They also require `query(ref)` to count each reference once and a page-form reference to keep its text. One test requires the error of a missing label to point to the reference.

## Show rules reach the citation of a reference (2026-12-11)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/realize/reference_supplements.md` (section “A bibliographic reference produces its citation”). One test compiles `@x`, `@x` with a supplement, `@x` under both a `ref` and a `cite` rule, a replaced citation and a supplement with a context block, with and without page numbering, compares the text with vanilla's and requires `query(cite)` and `query(ref)` to count one per reference. A second test, for the walk section “Shown citation registers its supplement once” in `00_nucleo/prompts/core/compiler/introspect/walk.md`, compiles supplements holding a context block or a reference under `show cite` rules, with and without page numbering, and compares the text and `query(cite)` with vanilla.

## Locatable selectors of locate and query (2026-12-12)

**What must hold.** The package `locatable_selectors_package` compiles documents through the paged pipeline and asserts the errors of `locate` without a unique target, of `locate` and `query` outside a context or with text, the name of the missing argument, and the accepted cases with a unique target and with `selector(<label>)` (`core/compiler/stdlib/foundations/query.md`, same date, with the measurement).

Approved on 2026-12-12 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of the locatable selectors of locate and query; reviewed and approved by the user on 2026-12-12 (“Sim, aprovo”).

## References next to tables with locatable cells (2026-12-11)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/layout/grid/tracks.md` (section “Cell measurement allocates no locations”). One test compiles a reference to a numbered heading in documents whose `table` or `grid` cells hold strong text, a reference, a heading, a nested table, a spanning cell or a repeated header, and compares the text with vanilla's. Another test places a heading after such a table on the next page and requires `query(heading)` to report that page, which fails if measuring a cell takes a location.

A third test compiles context blocks, references and recipes inside table cells and compares the text with vanilla's (`00_nucleo/prompts/core/entities/elements/table_cell.md`, section “One visual for a prepared table cell”). A fourth test repeats one context value in several cells and requires each cell to show the counter at its own place, on the paged and on the HTML target.

## Show rules that return their element inside a context (2026-12-11)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/realize/mod.md` (section “Delayed contexts keep the shown occurrence”). The tests compile rules on several elements that return the element inside one or two contexts, alone or with another rule on the same element, and compare the text with vanilla's. They require endless rules and endless contexts to report the show depth limit instead of aborting, at vanilla's position where the context body is code (`list([b])`, `table([b])`, `f(n + 1)`, `f(n - 1)`). Where the body is markup, vanilla points at the repeated element inside it (`= B`, `link("x")[q]`); markup evaluated inside a context has no origin of its own (`01_core/src/compiler/eval/expression_dispatch.rs:129–131` records one only while rules are deferred), so those tests require only a position that encloses the element. They require 64 nested contexts to compile and 65 to fail.

## Products inside a shown copy of an occurrence (2026-12-12)

The measurement is the one of commit `b9533265d` (2026-12-12). In the integration onto `claude/integrate-tables-figures` (2026-12-13) the walk follows `00_nucleo/prompts/core/compiler/introspect/walk.md` (section “Shown elements introspect only their product”), which satisfies these tests without a mechanism of its own; the cases that still failed were the show depth of delayed contexts, covered by `00_nucleo/prompts/core/compiler/realize/mod.md` (section “Delayed contexts keep the shown occurrence”). The tests compile an outer rule that returns its element, or only sets a style, over an inner element shown by a rule with `context`, and a nested list under a list rule with `context`, and compare the text with vanilla's. They also require `query(strong)` to count a shown strong once inside a shown heading, as in vanilla.

## Descendants of a shown element count once per copy (2026-12-12)

The measurement is the one of commit `e330e9760` (2026-12-12). In the integration onto `claude/integrate-tables-figures` (2026-12-13) the walk follows `00_nucleo/prompts/core/compiler/introspect/walk.md` (section “Shown elements introspect only their product”), which satisfies these tests without a mechanism of its own; the cases that still failed were the show depth of delayed contexts, covered by `00_nucleo/prompts/core/compiler/realize/mod.md` (section “Delayed contexts keep the shown occurrence”). The tests compare with vanilla a counter stepped in a heading shown twice, three times, dropped and shown through `it.body`; a strong shown twice; a `metadata` query; a `state` update; a footnote; a step in a context and in the inner product of a shown strong.

## Copies of a shown entry in a product (2026-12-12)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/eval/rules/outline.md` (section “Copies of a shown entry in a product”). The tests compile `#outline()` under `outline.entry` rules that return a copy of `it` inside a larger product, with and without `context`, twice, with the level, the page and a numbered heading, and compare the text, without fill dots and word joiners, with vanilla's.

## Figure outlines (2026-12-12)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/eval/rules/outline.md` (section “Figure outlines realized like heading outlines”). The tests compare with vanilla the text of `outline(target: figure)` (localized `Contents` title, `Figure 1` prefix, full-width fill), an `outline.entry` show rule with and without `context`, `it.body()`, `outline.entry(fill: none)`, `lang: "pt"`, per-kind numbering across image, table and text figures, `figure.where(kind: table)` and `figure.where(kind: image)`, `outlined: false`, `numbering: none` and an empty supplement.

## Figure counters in the physical channel (2026-12-12)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/layout/figure.md` (section “Unseeded physical discovery covers the Figure”). The test compiles captioned table, raw and custom-kind Figures with page numbering, after `#outline()`, under a page header that reads the table counter and with a reference to a table, and compares the text with vanilla's.


## Figure outlines in the physical channel (2026-12-13)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/realize/physical_content.md` (section “Figure outlines select the physical channel”) and `00_nucleo/prompts/infra/pipeline/context_stabilization/page_running.md` (section “SVG images in physical discovery”). The test compiles, without page numbering or a heading outline, figure outlines whose `outline.entry` show rule uses `context` (alone, around `it`, reading `counter(page)` in a table outline, across two pages), and an image outline of an SVG figure under page numbering, and compares the text with vanilla's.

## Shown entries without a location (2026-12-14)

**What must hold.** The package `entries_need_a_location_package` compiles documents through the paged pipeline. It asserts that outline entries over text, a heading, a figure and a block equation, and footnote entries over plain content or an unshown footnote, are refused with the vanilla messages, hints and entry spans. It also asserts that outlines, entries built from a shown footnote, entries replaced by a user show rule and the documented `it.indented(it.prefix(), it.inner())` rule are accepted. The measurement is in `00_nucleo/prompts/core/compiler/layout/outline_entry.md`.

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of shown entries without a location; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Page rules and page breaks inside containers (2026-12-14)

**What must hold.** The package `page_rules_in_containers_package` compiles documents through the paged pipeline. It asserts the vanilla errors and hints for page set rules, page breaks and `page[...]` inside containers and for `set document(format: ..)` outside the bundle target, the spans of page set rules and of the format rule, and that page rules and breaks in content blocks, `align`, `hide`, text styles, `context` and `show:` are accepted. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/mod.md` (section “Page rules and page breaks inside containers”).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of page rules and page breaks inside containers; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Grid and table items of the other kind (2026-12-14)

**What must hold.** The module `foreign_table_items_package` compiles documents that put grid items into a table, its header or its footer, and table items into a grid header or footer. It asserts the vanilla error, hint and position of each, and that tables and grids with items of their own kind are still accepted. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/stdlib/structural/table_grid.md` (section of the same date).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of grid and table items of the other kind; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Shapes with an infinite size (2026-12-14)

**What must hold.** The module `infinite_shapes_package` compiles documents with lines, polygons and curves of infinite size and asserts the vanilla error of each; it asserts that such shapes stored but not shown, replaced by a show rule, or with only negative or NaN coordinates, and rectangles of infinite width, are accepted. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/shape.md` (section of the same date).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of shapes with an infinite size; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Spot colorants with distinct fallbacks in PDF/A (2026-12-14)

**What must hold.** The module `spot_fallback_package` exports documents with spot colorants under PDF/A-2b, PDF/A-4, PDF/A-1b and the default standards, and asserts the vanilla error and hint for one name with two PDF fallbacks under PDF/A-2 and later, and acceptance of the other cases. The behaviour and the measurement are in `00_nucleo/prompts/infra/pipeline/pdf.md` (section of the same date).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of spot colorants with distinct fallbacks in PDF/A; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Citations without a bibliography entry (2026-12-14)

**What must hold.** The module `cite_without_bibliography_package` compiles documents with citations and asserts, with the error position, the vanilla errors for a shown citation without a bibliography (also inside a container, a hidden body, a footnote and a page header) and for a key that the bibliography lacks, and acceptance of a stored or replaced citation and of a covered key. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/cite.md` (section of the same date).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of citations without a bibliography entry; reviewed and approved by the user on 2026-12-15 (“Sim, aprovo”).

## Contextual content inside math structures (2026-12-15)

**What must hold.** The module `context_in_math_package` compiles equations with a `context` block inside math structures and asserts that its content is shown, that an error inside it is reported at its position, and that a counter step inside a fraction is counted. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/introspect/walk.md` (section of the same date).

Approved on 2026-12-15 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of contextual content inside math structures; reviewed and approved by the user on 2026-12-15 (“Sim, aprovo”).

## Show rules inside the recipe of a located element (2026-12-15)

**What must hold.** The module `located_show_recipe_package` compiles headings and figures whose show recipe declares a show rule before returning `it`, and asserts that the rule reaches the body, that numbering, `query` and references are kept, and that the located `it` is accepted as a show transformation. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/eval/expression_dispatch.md` (section of the same date).

Approved on 2026-12-15 (“Bugs de heading/figure”): vanilla-parity correction of show rules inside the show recipe of a located element; reviewed and approved by the user on 2026-12-15 (“Sim, aprovo”).

## Show rule guards per element instance (2026-12-16)

**What must hold.** The module `show_guard_instance_package` compiles nested rectangles, boxes and table cells shown by a rule and asserts that elements inside the shown element follow the rule; it asserts the depth error for rules that match inside their own product through math, figures and headings. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/realize/recipes.md` (section of the same date).

Approved on 2026-12-16 (“Seguir com invólucro”): vanilla-parity correction of show rule guards per element instance; reviewed and approved by the user on 2026-12-16 (“Sim, aprovo”).

## Regrouping of a paragraph show rule product (2026-12-17)

**What must hold.** The module `par_regrouping_package` compiles paragraph show rules whose product is inline and asserts `MaxGroupingDepth`; it asserts that block, styled-paragraph, display-equation, empty and metadata products are kept, also for lists. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/realize/recipes.md` (section of the same date).

Approved on 2026-12-17 (“Continue com o próximo pacote de tekt-accepts e as esperas”): vanilla-parity correction of the regrouping of a paragraph show rule product; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Document set rules inside containers (2026-12-17)

**What must hold.** The module `document_in_container_package` compiles document set rules inside containers, show rule products and show-set rules and asserts `DocumentRuleInContainer` at the rule's span, also in the HTML target; it asserts that top-level rules, content blocks, inline styles, `align`, `hide`, top-level show-set rules, rules without arguments and rules whose condition is false compile with the document title kept, and that a rule in a top-level context body and a top-level rule in the HTML target compile. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/realize/mod.md` (section of the same date).

Approved on 2026-12-17 (“Pacote A (document)”): vanilla-parity correction of document set rules inside containers; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Raw syntax and theme files (2026-12-17)

**What must hold.** The module `raw_files_package` writes a syntax and a theme into the mock world and asserts that `set raw` and the constructor load them (fields, fold, highlighting colours), and that missing files, invalid data and wrong types fail with the vanilla messages at the argument. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/stdlib/structural/markup.md` (section of the same date).

Approved on 2026-12-17 (“B1 completo”): vanilla-parity correction of raw syntax and theme files, reversing the earlier refusal of theme files; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Equation font (2026-12-17)

**What must hold.** The module `math_font_package` checks the equation font precedence (show-set, set rule in a show rule, outer set), the error at the equation for missing families with `fallback: false`, the warning and hint for a base font without MATH table, and that `fallback: false` keeps out other fonts. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/equation.md` (section of the same date).

Approved on 2026-12-17 (“C2 completo”): vanilla-parity correction of the equation font, its fallback and its diagnostics; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Layout size and infinite stacks and grids (2026-12-17)

**What must hold.** The module `layout_size_package` asserts the size `layout()` passes on the default page, with `paper`, with an explicit width over the paper, after `margin: auto`, with one side margin, and with `auto` dimensions; it asserts the vanilla error and its position for a line from an infinite `layout()` width, a vertical stack with infinite spacing on a page of automatic height, grid and table cells in an infinite column, an infinite column gutter and an infinite row and row gutter; and it asserts that stacks with infinite spacing in a finite region, a horizontal stack, a grid with an infinite column but no rows and a single row with an infinite row gutter are accepted. Behaviour and measurement in `00_nucleo/prompts/core/compiler/eval/call_dispatch/contextual_calls.md` (section “Layout size and infinite stacks and grids”, 2026-12-17).

Approved on 2026-12-17 (“O completo”): vanilla-parity correction of the size given to `layout()` and of the errors for stacks and grids of infinite size, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Grid cell placement errors (2026-12-17)

**What must hold.** The module `grid_cells_package` asserts, with message, hint and position, the vanilla errors for a `table.cell`, `table.hline`, `table.vline`, `table.header` and `table.footer` given to a grid; for an automatic grid cell whose colspan exceeds the remaining columns, also in a grid with a header; for an automatic grid cell or rowspan that would cover an earlier explicit cell; and for explicit grid cells with an excessive colspan or an overlap, reported at the `grid.cell` call. It also asserts that grids vanilla accepts still compile: a rowspan followed by automatic cells, a full-width colspan, a cell with only `x` and a stored `grid.cell` placed through a variable. Behaviour and measurement in `00_nucleo/prompts/core/compiler/layout/grid_placement.md` and `00_nucleo/prompts/core/compiler/stdlib/layout/grid.md` (sections of 2026-12-17).

Approved on 2026-12-17 (“E2 (grid)”): vanilla-parity correction of grid cell placement errors and of table children used in a grid, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Float bound and error position of rounding calls (2026-12-17)

**Measurement.** Vanilla converts a rounded float with `convert_float_to_int`, which fails when `f <= i64::MIN as f64 - 1.0 || f >= i64::MAX as f64 + 1.0` (`lab/typst-original/crates/typst-library/src/foundations/int.rs:474-479`); both bounds round to ±2^63 in f64, so the float -2^63 is rejected like 2^63, because an f64 cannot tell it from a smaller literal. `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo` return `StrResult`, so "the result is too large" and "cannot apply this operation to a decimal and a float" are reported at the whole call (`lab/typst-original/crates/typst-library/src/foundations/calc.rs:801-863`, `:1210-1240`). At base `float_to_int` (`01_core/src/compiler/stdlib/calc/numeric.rs:126`) accepted [-2^63, 2^63), so `#calc.floor(-9223372036854775809.5)` (upstream `foundations/calc.typ:calc-floor-float-smaller-than-min-int`), `calc.ceil`, `calc.trunc` and `calc.quo` of that value returned `int.min`, and these errors were reported at the argument list. `int()` already rejects the float -2^63 (`00_nucleo/prompts/core/compiler/stdlib/foundations/cast.md`).

**What must hold.** The module `calc_bounds_package` asserts, with message and position, that `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo` fail at the whole call for the float -2^63 and beyond, for 2^63, for out-of-range decimals and, for `quo`, for a decimal with a float; that the divisor-zero error stays at the divisor; and that values just inside the bounds and `int.min` as an integer still convert.

Provenance: base commit `04099839a1` (clean tree), crystalline release product binary SHA-256 `dc48c4c1b1b3fed5f7896c52bf7abd6b3114be7ad36404a4fa6ab934d80a5a86` (built from the same code before its approval-line reseal) and the pinned vanilla `lab/typst-original/target/release/typst`; 30 probes (session scratchpad `cprobes.txt`) compiled on 2026-12-17, 7 matching vanilla.

Approved on 2026-12-17 (“Siga com o E1”): vanilla-parity correction of the float bound and the error position of `calc.floor`, `calc.ceil`, `calc.trunc` and `calc.quo`, replacing the owner statement of 2026-11-24 that the float -2^63 is accepted, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Highlight runs and strokes (2026-12-17)

**What must hold.** The module `highlight_package` asserts that a highlighted line has one rectangle per run covering the spaces between its words, that a style change inside a highlight starts an adjacent rectangle, that each line of a wrapped highlight has its own rectangle, that a highlight inside `align` (a sub-frame) has one rectangle covering its spaces, that `#show par: highlight` over figures, with and without caption, compiles and highlights both figure bodies alike, that a stroke of the wrong type names the stroke casts without `auto`, that `stroke: 2pt + blue` strokes the run with 2pt, that a sides dictionary paints each side with its colour, and that a stroke with `radius` gives a rounded stroked rectangle.

Provenance: base commit `0079234a99` (clean tree), crystalline release product binary SHA-256 `20c00c6d8d36b32d91d06bc8afc074bf8459fc8d46c70760fc8b0167059a2adf` (same product code as the base) and the pinned vanilla `lab/typst-original/target/release/typst`, rendered on 2026-12-17 at 22:45 (UTC−3); upstream section `text/deco.typ:highlight-stroke`.

Approved on 2026-12-17 (“Sim, tekt-error”, “Sim, highlight”): vanilla-parity correction of highlight geometry, of highlight strokes and of the default highlight fill, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

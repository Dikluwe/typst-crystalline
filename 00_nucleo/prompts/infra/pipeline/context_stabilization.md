# L0 — infra/pipeline/context_stabilization
Hash do Código: f2370c32

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/compilation-metric-cache.toml sha256:966b8ac90f477d71d8a442f4139239da77c75c9f3e24e2c097a1609433cd7227
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/fonts/complete-shaping-products.toml sha256:d612a88c4d14b13ea8e783dc06a984e26cc2c9978983a93dbabc6fac1277c2e3
- 00_nucleo/prompts/_nuclei/lab-legacy-physical-certificate.toml sha256:286d3ec27c85463e62b086abd2df51219197c0502164bac70a631898d7490868
- 00_nucleo/prompts/_nuclei/layout/physical-number-outline-eligibility.toml sha256:ab006ebec30a3716a79ce2f93bc1716f7ed6f09a49ed370450865897e613de56
- 00_nucleo/prompts/_nuclei/math/bare-insertion.toml sha256:c54d66589196680f0db26d0b6328d20c5d28d474458f0661275e871139d07d9b
- 00_nucleo/prompts/_nuclei/page-counter-snapshot.toml sha256:49304f0982abfe05ab825b90082a3448976340a8eacfeee2daa7c7a343013bde
- 00_nucleo/prompts/_nuclei/paragraph-product-reuse.toml sha256:69dd4f797e17336227f56e038f9d833a0c6eff81bfc8e6beef4cf268fec27430
- 00_nucleo/prompts/_nuclei/table/cell-realization.toml sha256:2b9e828f5e0d958f4328d98a35320ba2ea321997e541e6ab90520d2e8811e7bf




**Layer:** L3
**Exclusive consumer:** `03_infra/src/pipeline/context_stabilization.rs`



## Current evidence

- `03_infra/src/pipeline/context_stabilization.rs:42` — `Session`.
- `03_infra/src/pipeline/context_stabilization.rs:651` — `prepare`.
- `03_infra/src/pipeline/context_stabilization.rs:690` — `prepare_html`.
- `03_infra/src/pipeline/context_stabilization.rs:748` — `prepare_bundle`.
- `03_infra/src/pipeline/context_stabilization.rs:897` — `bundle_page_views`.
- `03_infra/src/pipeline/context_stabilization.rs:1043` — `strip_executed_html_markers`.

These are local source anchors, not a new upstream parity measurement.
Reproduce discovery with `rg -n "fn |struct |enum |mod |pub use" 03_infra/src/pipeline/context_stabilization.rs`.

## Owned contract

- Own only the private per-compilation session: causal discovery, producer contributions, attempts, sinks, retained observations, replay and terminal decisions. Use the existing evaluation/introspection/layout facades; never duplicate selector matching, counter/state folds or Value equality in L3.
- Selection requires an actually reached observation, not AST inspection, variable naming, error substrings or the mere presence of a selector. A failure before demand retains ordinary legacy treatment. Nonselected producers retain their ordinary contribution/error during additional attempts.
- Preserve producer identity, capture, Location, input style chain, target, features and Engine resources per attempt. Replace a producer/closure/chain by invalidating its descendants; numeric context id or Debug/hash of a closure cannot certify reuse. Replay uses captured input styles, not the chain left by execution.
- For selected filtered-counter generations, discard discovery execution/sink and start with empty observational views I0 while retaining origin Locations. Discovery is not an extra stabilization attempt; selection stays latched even if a later branch makes no read.
- Attempt A_k reads I_(k-1), builds current content/document and a complete I_k (runtime introspection, positions and PageStore), then validates retained actual reads against I_k. Reexecute only invalidated selected contributions and descendants; discover real newly produced blocks recursively. Reconstruct from original content/current contributions without accumulating updates or markers. Failed bodies keep only their marker, not stale successful output.
- Reuse only complete valid records with unchanged causal inputs. Equal final values, equal page counts or a lone selection flag do not prove stability. All retained contributions must describe the same candidate generation.
- Share the existing five-attempt budget with paginated invalidations. On validated convergence return the candidate or its pending original error. For proven linguistic nonconvergence without final error, return D5 calculated from I4 and diagnostic history I0 through I5; do not execute A6, substitute replay from I5 or return D4.
- Publish only warnings of retained final executions, once and in causal order; discard validation/replaced/discovery sinks. Preserve original error spans/traces and precedence. Do not reorder by HashMap or infer error classes from text.
- Inability to prove required stability is not linguistic nonconvergence. At the terminal budget, return Error `contextual stability could not be verified`, anchored at `source.root().span()`, without fabricated trace/hints or provisional export. Proven ambiguous identity/topology may terminate at discovery. Original pending errors take precedence; prior global warnings remain.
- HTML preparation preserves causal Html target/features and strips executed context markers only in the terminal serialization view. Residual contexts, unobservably paged dependencies and closure errors fail closed, never become Empty or successful output.
- Standalone HTML position stabilization is selected only by observed LocationPosition, not filtered-counter selection. Recursively discover provisional descendants; discard selected discovery contributions, retain unselected ancestors. Seed with the original HTML introspector and empty HtmlPosition store, not an empty global introspector that would erase query/state.
- Latch the HTML phase after the first observed position read. Every later generation must build and compare its full store, even when producers disappear; nonempty-to-empty requires a further empty-to-empty confirmation. Reintrospect marker-plus-result content, measure only intrinsic islands and validate both full store and observations under the same five-attempt budget.
- Bundle preparation reconstructs/reintrospects all ordered bodies against one global candidate with causal seeds, target/style/features/resources per body. Keep Page boundaries per body in pure and runtime snapshots; local Page reduction only initializes physical pagination and is not a query/validation snapshot.
- Paged bodies contribute positions and PageStore; HTML bodies contribute separate intrinsic HtmlPosition stores without page offsets. Validate the complete set before terminal HTML projection or any export; never promote a body settled under an earlier generation.
- Without selected bundle producers, realize the final paged view once before terminal HTML projection to supply PageStore. With selection, reuse the validated store without a second realization. HTML consumes no physical pages.
- Keep CounterUpdate nodes in candidate snapshots; remove executed HTML updates only in terminal projection. Preserve SpaceFromNewline origin until causal L1 normalization; only an all-whitespace terminal Sequence of Space/SpaceFromNewline collapses to Empty.
- Layout/callback/numbering and intrinsic-position helpers keep their own owners. Do not add an observation ledger, boundary hook or instrumented default.

## Verification and boundary

Verify this unit through its existing family/CLI tests when validating behavior.
Ownership is strictly prompt-to-consumer 1:1 (ADR-0129); referenced owners do not share this prompt.
Preserve existing public contracts, defaults and pipeline phases. Referenced child owners govern their own implementations; dependencies do not create shared ownership.


## Causal discovery, identity and single evaluation

Causal ordering recognizes ContextBlock at a Located root: visual traversal's suppression of a duplicate transported-root callback must not lose its producer. Legacy fallback likewise recognizes prepared ContextBlock inside Located, preserving one evaluation per id before selection requires another session. After validated HTML expansion, strip executed contextual/counter-update markers even inside Located; never silently drop an unexecuted producer.

Session::content at context_stabilization.rs:285–292 substitutes even with zero roots. Existing exhaustive discovery supplies this condition, never source syntax/introspector inference. With no roots return an origin clone preserving Arcs, without a fabricated map; otherwise keep reconstruction and every validation/contribution/error/warning/normalization rule. No new selection gate or cross-generation contribution sharing. Require carrier-preservation RED→GREEN and real-producer revalidation under continuous flow.

## Page snapshot evidence and ratified boundary

`lab/results/construction/diagnostics/contexto-page-total-2026-10-05/measurement.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, the uncommitted tree and exact binaries. Historical vanilla pin: `9f2b6e8715237cb086899a42873660fe744622e8`. `single` prints B1/0 F0 versus B1/1 F1; two pages total/final 0 versus2; initial update7 leaves total7 versus8; an intermediate update changes the earlier page (7/7 and8/7 versus1/7 and7/7); final step prints final1 versus2. Bundle prints1/7 in the first PDF versus1/1, and final7 in the second versus8. Mixed HTML returns1 versus7. `paged.rs:360–365,840–913` and `context_stabilization.rs:969–1010` use the last update as every page/body start; `compiler/stdlib/counter.rs:490–513` and `counter/display.rs:96–110` read the causal global final. Historical upstream `lab/typst-original/crates/typst-library/src/introspection/counter.rs:246–254,730–773,934–963` combines document scope, updates and physical advances. This is language parity, without requiring upstream memoization mechanics.

Apply the pinned page-counter-snapshot nucleus. The human ratified `lab/results/construction/diagnostics/contexto-page-total-2026-10-05/l0-manifest.json`, SHA-256 `1af5de11b1bbbe41cc59b907fdfafc21d98b6aab63fc1db0bfb1a028329ef66e`: its ADR-0127 gate is satisfied, superseding the earlier pending gate and historical final scope exclusion only for this package. Preserve signatures, cycles and budget; do not guess page/total before the snapshot is known. Subsequent internal clarifications use continuous flow, L0 first and RED→GREEN.

Supply the pure fold with occurrences per body and the candidate contribution's pages/positions. Prepare Page snapshots after physical positions, then reconstruct and validate under the same budget. Never use the last update as every page's start, reevaluate the entire source, borrow another document's caches or move I/O into L1. Numbering/PageStore and marginals consume their relevant realized numbering; an export-local projection must not contaminate the global snapshot. Preserve producer error/warning retention. Other owners require their own current L0; this owner does not authorize counter handlers or render logic.

Use the private L3 Engine for the ratified facade. Register bundle partition in walk by explicit occurrence membership; checkpoints are layout-only. Compare both Page views for generation stability. An observed HTML Page replay may select without changing has_filtered_counter_reads or public EvalContext. A bundle marginal's logical total comes from a final-snapshot occurrence positioned by its own document; when none exists use that document's last logical number, never an artificial Locator boundary or another body's occurrence. Include parent_locations relationships in position enumeration.

## Metrics lifetime: evidence, scope and acceptance

`lab/results/construction/diagnostics/contexto-cache-fontes-2026-10-05/before-state.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted state and baseline binary `5bc45f4ec0972c6c46450c0cab3479e2ae2ef41c286c424201c1b7fc07823eb1`. GDB `count-baseline.json.gz` measured selected_distinct2243 queries/965 shaping computations after misses/two wrapper entries, selected_repeated8 misses, ordinary_control321 misses. `context_stabilization.rs:548` calls the wrapper without metrics; `paged.rs:656–661` creates fresh metrics when absent; `font_metrics.rs:71–96` creates Arc caches per instance and Clone shares them. `grid-cache-share-ab-2026-10-03.md:17–23` explicitly restricted the earlier scope to the ordinary path, with fresh contextual/bundle wrappers. The measured extension is not a correction of an assumed accidental restriction; the older fresh wrapper's origin remains unaudited.

The selected paged session may pass its existing metrics handle to layout. Share only text/size/style/font metrics for the same World and compilation. Every attempt keeps its own content, introspector, regions, callbacks, transcripts, sinks and budget. No cache of Content, frames or contextual execution, no retention across compilations/edits, and no source-key/font algorithm copied into pipeline. HTML/bundle and other callers retain their resources. This internal ADR-0127 continuous-flow change preserves public contracts, target, mode and phase; retain it only with demonstrated work reduction, A/B measurements and unchanged language/geometry/diagnostics.

`lab/results/construction/diagnostics/contexto-cache-reconciliacao-2026-10-05/before-state.json.gz` preserves the same HEAD/uncommitted state and baseline `17201a15e36b06bb3a9ac8adba0a98c61b3dc925c4ce1f118a39d26bce26cf05`. `count-baseline.json.gz` isolates fix_line_positions_with_metrics: selected_distinct321 queries/321 computations (643 total), ordinary_control320/zero. `context_stabilization.rs:14–17,660–663` drops the Session handle; `paged.rs:337–345,563–572` leaves None and reconciles with fresh metrics. The canonical owner `00_nucleo/prompts/infra/shaper/reconciliation.md` already permits an internal borrowed-metrics helper; equations and public ABI are unchanged.

Transport a clone with the accepted complete selected paged candidate. Prepared/prepare are pipeline-private; their lifetime expresses existing World/Source borrows. Only the existing settled branch transports metrics, including the accepted terminal result under proven nonconvergence. Preserve acceptance, errors, contributions, sinks and budgets. Unsettled results, HTML and bundles transport no handle. End lifetime in the paged coordinator. No extra execution/layout, frame/snapshot cache or cross-compilation retention. Output/position/diagnostic changes or no proven work/time reduction refute the change.

The transported handle ends in paged coordination. Its later bidi borrowing is governed by `00_nucleo/prompts/infra/pipeline/paged.md`; it supersedes only the temporary reconciliation-only restriction, not the no-HTML/bundle/unsettled scope.

## Recursively produced paged descendants

`lab/results/construction/diagnostics/query-compilada-2026-10-06/green-cli-focused.log` records query_compiled_context_errors_preserve_origin_trace_and_deprecation incorrectly succeeding for #context [#context unknown]. initial-source-state freezes the uncommitted state; the interrupted debug rebuild initial-materialization.log is not evidence. Suite RED precedes repair. discover at context_stabilization.rs:257–269 realizes Html only, leaving child ContextBlocks unexecuted when no observation selects a fixpoint; historical pinned vanilla errors at <stdin>:1:19.

Paged discovery recursively realizes actual produced descendants through existing realize after root execution, unless identity is impossible. An invalid=false root is not rerun. Visit only actually produced bodies; preserve guards/styles/capture/Source/span/trace/causal allocator and selection by actual child observations. Keep legacy-id treatment and five attempts; do not fabricate a fixpoint for producers without reads or reevaluate the whole program. RED→GREEN nested context and integrated validation are required; no API/phase/instrumentation/warning-policy change.

## Bare mathematical insertion

`lab/results/construction/diagnostics/math-bare-2026-10-06/{before,additional,refuters}.json.gz` and `lab/results/construction/diagnostics/math-bare-medicao-2026-10-06.md` preserve HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted state/UTC/diff/sources/binaries at historical upstream `9f2b6e8715237cb086899a42873660fe744622e8`. Bare frac/mat/sqrt/lr/op has one Equation upstream and zero locally; math.bold([x])/ordinary text zero in both, nested/explicit one in both, reuse two upstream. block-style/local-block/number-style establish insertion scope; show/context generation exposes the same gap. Explicit Equation preserves fraction render; upstream it.body reaches `maximum show rule depth exceeded`, it is valid; later show affects only the second insertion. Refuters distinguish raw frac/original label from explicit Equation.

Upstream typst-realize/src/lib.rs:245–265, 302–334 converts Mathy before show outside math; local equation.rs:680–689 projects bare math as text, realize/mod.rs:155–199 prepares show/identity without math normalization, traversal.rs:14–108 is bottom-up into math, rules/apply.rs:564–607 handles existing locatables only. These are language semantics/morphology/render, not vtable/buffer/Rust equality/PDF byte requirements.

The human ratified `lab/history/construction/records/00_nucleo/materialization/math-bare-2026-10-06.md:3` and math-bare-aprovacao-2026-10-06.json, manifest SHA `149d6535b442a9275aa6612647ad79eac460351808ea1858175d09d1cf07e1f6`. The earlier candidate gate is satisfied only for this package. Require scoped bilateral RED→GREEN/revalidation; this supersedes prior phase restrictions only at named boundaries, without universal parity, math-label or other debt closure.

After apply_func returns Content and while the causal Engine lives, call L1 realize_math_insertions before storing, discovering children or reindexing. Pass existing ctx/styles/rules/guards/Source/sink. No L3 Mathy recognition, normalization, matching or counter fold. Preserve effects once per valid execution, observations, allocators, warning/error retention, five attempts and targets. New math contributions receive L1 identities; do not reuse producer id as Equation Location or replace insertion styles with final styles. Reused accepted contributions are not realized again; a new execution replaces the earlier result under existing policy. Public signatures remain.

## Table insertion evidence, approval and remaining scope

Historical evidence in `lab/results/construction/diagnostics/table-cell-realizacao-d08b3-2026-10-07/{before,additional,order,aliases}.json.gz` records HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted state, UTC, status/diffstat, sources/binaries, argv/results and upstream pin `9f2b6e8715237cb086899a42873660fe744622e8`; oracle SHA `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`, Tekt SHA `7c0957f45fe40290aa809e3358c9a87979aa1e28058511ad0ee978feea6713a2`. Upstream `lab/typst-original/crates/typst-library/src/layout/grid/resolve.rs:204–278` resolves fields, :1500–1530 rejects conflicts in order, :1665–1703 creates empty cells, :1945–1988 derives breakable. Tekt grid_placement.rs:91–112 prioritizes explicit cells and :262–270 knows only GridCell; realize/mod.rs:160–200 visits recipes bottom-up; table.rs:127–152 dumps wrappers without attributes. `order` measures zero cell effects when the table is replaced and zero heading effects when hidden by the cell; `aliases` measures LOCAL a, OUTER LOCAL a, NEW a. These are language observations, not mechanical/byte/Rust equality requirements. Unknown fields, hidden effects or wrong order refute the hypothesis; cache/pagination equivalence is not inferred.

The exact insertion package is ratified: `lab/history/construction/records/00_nucleo/materialization/table-cell-realizacao-d08b3-2026-10-07.md:3` records the owner's `comfirmo`; manifest SHA `5fec42835e38e9a28ee2ea2714b30135f069f111c140bb5e918a0902a06cc82b`. This satisfies its gate for five public fields, two public carriers, one facade and the logical phase before Cell show. Isolated-cell defaults and fresh show-cell-reconstruct generation are separately ratified in `lab/history/construction/records/00_nucleo/materialization/table-cell-isolada-d08b3b-2026-10-07.md:3`, owner `confirmo`, manifest SHA `3375b0a09a4d39d02c2f0bafbcaf3016c6afde27acdf632331da7a98de31e1df`. Preserve their exact scope; cell-set/style defaults remain incomplete. General Table defaults/fields (table-root-equality), rich functional styles/paint/strokes/insets, rich lines/gutters, multipage spans and PDF/UA remain uncertified. Do not change legacy extra casts from the earlier grid package, syntax, flags or the global nonlocatable policy.

Acceptance remains RED→GREEN, suites/build/lint, restricted lineage maintenance, and D08A/B2, D05/D06/D07/query collections. Judge language, effects and real geometry; PDF bytes and whitespace normalization cannot close render acceptance.

After Content production in its causal Engine, delegate realize_table_insertions and current-owner math realization before storing/discovering/indexing. Preserve Table/Cell capture without L3 type/property classification. Accepted/repeated contributions do not rerun recipes. Preserve budget/reads/sink/observations/allocators.

## Input snapshot ownership and execution retention

`lab/results/construction/diagnostics/memoria-fases3-2026-10-08/{profiles,profiles-growth}.json.gz` with full state.json.gz records context300 peak≈196MiB versus plain300≈46MiB, prepare≈62.5→138.7MiB. In context-snapshots-memoria4/before.json.gz, context_stabilization.rs:196,244 clones input into mutable ctx and again into every immutable Execution record; TagIntrospector owns cloned collections as well as Arcs. Sharing the second view per concrete generation is a private-copy-cost inference, refuted by isolation/replay failure or no paired saving; RSS alone proves no leak.

Keep ctx.introspector separately owned/mutable throughout execution, including closure/show/realization mutations. Execution.input may be private Arc<TagIntrospector>, shared only by producers/descendants consuming the same concrete generation input. Discovery creates its own snapshot; every attempt creates another snapshot of historical input. Preserve history Vec, budget and L1 diagnostic facades; no equality/hash/page-count/id deduplication. Replaced/retired records retain original input Arc, never mutated by the next generation. HTML creates its own view before Page replacement for replay. Do not share mutable ctx, remove histories/retired records or anticipate contribution reuse. Public signatures/phase/defaults remain. RED→GREEN verifies physical sharing within one input, mutable/new-generation/retired isolation; address identity is a cost witness, not language acceptance. Run full context/infra, PDF/HTML/error/replay/budget controls, build/lint and paired memory/time.

After equivalent flow, context300 measured≈95MiB locally versus31MiB upstream; phase RSS40.7→80.1MiB over300 execute calls, ≈130KiB/producer. Removing retired had median94892KiB versus94826KiB and was reverted. The memory diagnostic's item3 preserves commands/binaries/state. context_stabilization.rs:196 clones EvalContext introspector; after apply_func and insertion realization, productive Execution.ctx uses are validation/replay and target/features/errors. context_reads.rs:232–265 clones a candidate into a fresh context per replayed read; no later access uses Execution.ctx.introspector. This private-retention inference is refuted by output/replay changes or no measured gain.

Only after evaluation and before storing Execution, release ctx.introspector. Keep recorded observations/input Arc/result/sink/Location/features/replay parameters. Retired causal records remain, with only disposable introspection view released. No change to public EvalContext, I0–I5, five attempts, order, phase or defaults. Require release RED→GREEN, context/PDF/error equivalence and measured memory reduction.

`lab/results/construction/diagnostics/clippy-retencao-2026-10-16/before.json.gz` preserves HEAD/uncommitted tree/UTC/diffstat/sources/L0/global hashes. clippy-aridade-final-2026-10-16 lists17 warnings including unread parent/final_styles and Vec<Box<Execution>>. Full local inventory finds no pin/self-reference/raw pointer/address test; input/Func/StyleChain retain independent Arc identity. This is Rust mechanics, no new parity/RSS benefit.

Remove only stored Producer.parent; keep Session.add(parent), which chooses target through the parent producer. Rename Execution._retained_styles while moving identical styles at the same final point for the same duration/drop. The unread chain intentionally retains values/closures, not replay input; do not empty/remove/free it early. Use retired: Vec<Execution>, moving *previous/*old/*discovery from current's Box in all three transitions. current remains Option<Box<Execution>>. Keep every record/order/input Arc/ctx/observation/result/sink/Location through session drop; only remove retired records' outer allocation. Never introduce container-address identity, reexecute closures to rebuild history or erase generations.

A real Session.execute retention test uses Value::Version Arc/Weak lifetime: after removing the other owning chain, retain the value in current, retired and after real Vec growth, then release on session drop. Keep identical input identity and replay/generation tests. Arc counts are mechanical retention evidence, not language parity. Keep target/capture/HTML/bundle/PDF controls; no syntax-mirror container test. Continuous flow is limited to private representation. Require dead_code/vec_box RED and all three selected spans GREEN, no new allow/expect/threshold; subset_font belongs to its own separate owner. Build, Clippy all-targets/expectations, full workspace, Rustdoc/fmt/strict reverse lineage, no new Tekt warning, 12GiB/swap0/jobs1. No memory/time claim without paired measurement.

## Empty ordering proof and private result structure

The empty ordering proof moved with `ordered_blocks` to `00_nucleo/prompts/core/compiler/realize/context_order.md`.

context_stabilization.rs:926 (C096), `lab/results/construction/diagnostics/type-complexity-2026-10-15/before.json.gz` and red-clippy.log preserve source/owner hashes/HEAD/tree/UTC/diffstat and lint RED. Internal prepare_bundle success uses pipeline-private PreparedBundle fields bodies/introspector/document_starts, moving identical Vec/TagIntrospector/LocatorSeed in the same validated order/generation. SourceResult/warnings, errors/early paths/budget/replay/snapshots/external APIs remain unchanged. This is Rust representation, no AI benefit/functional bug/new parity. An alias requires proven identical expansion; incompatibility/new public type needs another gate. Nominal type_complexity exceptions cover only the three justified batch items, superseding generic bans only there, with no module/impl/crate suppression, raised threshold or suppression for other repair cases. Continuous flow, L0 first/restricted lineage. Keep existing expectations; selected lint/denied unfulfilled_lint_expectations RED→GREEN, full build/Clippy/workspace/fmt/Rustdoc/lineage. No tests mirroring aliases/field names.

## Heading setup and occurrence arena

`lab/results/construction/diagnostics/lote-a1-callbacks-reflexao-seletores-2026-10-17/{final-freeze,target-controls}.json.gz` records HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted tree/UTC/diffstat/source/argv, upstream `bd5ebec285505889e8ff1d4f68804ab147a699f3`. heading-raw-constructor-func passes baseline/upstream but fails candidate because transport Styled changes func; query sees a temporary causal wrapper and HTML ignores callback panic. walk.rs:930–945/paged.rs:419–427/html.rs:101–106 use pure setup. These are language values/errors, not upstream algorithm requirements. Ratified `lab/history/construction/records/00_nucleo/materialization/heading-supplement-runtime-2026-10-17/review.md` SHA `66739b13596013f4343bdc3ffacbdb9081151e3d9863e5d962e8ff13fd68775c` satisfies the Heading-only gate.

The nonbundle candidate runtime branch passes self.target/self.features to the private introspection helper instead of Paged/empty defaults. Preserve bundle behavior, selection/five attempts/producer order/snapshots/metrics cache. No L3 Heading callback/fold logic. Require ratified H1–H8/bilateral RED; five State helpers are separately authorized, no additional public fields/contracts. Ordinary Styled/other callbacks retain boundaries. Validate workspace/doctests/build/Clippy/Rustdoc/fmt/V1/V5/V15/V26/reverse/no V16 increase, 12GiB/High8GiB/swap0/jobs1, sequential heavy commands; RAM gain requires measurement.

`lab/results/construction/diagnostics/context-paridade-2026-10-18/before.json.gz` preserves HEAD `b7e7c83223e5daa67bbdf124c36b5b7f93200731`, source/UTC/diffstat/argv/binary SHA; baseline-build-resources.json contains the new recipe. Upstream `bd5ebec285505889e8ff1d4f68804ab147a699f3`: two equations yield EQ EQ Q1/Q2, Heading prefix H EQ Q0/Q1, query it.location00/01. context_stabilization.rs:257 resets EvalContext, eval/mod.rs:438 Locator, realize/mod.rs:41 allocates without a common domain; introspect/walk.rs:375–390 deduplicates by Location. This language-identity collision hypothesis is refuted by count/alias/callback/replay failure. Upstream typst-realize/src/lib.rs:353–418 prepares identity before recipes, without requiring copied representation/vtables/algorithm.

The owner approved `lab/history/construction/records/00_nucleo/materialization/context-occurrences-2026-10-18/review.md`, SHA `500e01cf0754a166deb7f493ff734f040ef38e0374cbf5aa0ba879a37d19f388`, approval-receipt.json alongside. ADR-0127§2.1 is satisfied only for its additive API, no phase/unrelated API change. Session owns the L1 facade arena; each Producer owns its exclusive emitted frame. Initialize from real origin; no producers may use None, avoiding redundant traversal. New Producer gets a fresh frame; reexecution retains its frame; discarded descendant slots are never recycled. Wrap the existing apply_func→realize_math_insertions→realize_table_insertions operation in arena.evaluate without order/extra-execution changes. L3 never chooses/manipulates numeric Locations. A new legacy Session reconstructs arena/frame deterministically from the same origin/causal order, never from prior results. Keep retention/selection/errors/budgets/styles/targets/effects/callbacks.

workspace-rest-occurrences-final.log, validation-occurrences-final and occurrences-final-sources.json.gz preserve existing execution_retains_style_values_through_retirement_and_vector_growth failure: Session::add:235–242 assumes arena, while test:1485–1506 creates empty then adds. Initialize arena lazily in add using session origin/get_or_insert_with; Session::new may always start None. Zero producers retain no arena; do not change that test, selection or phase. This private correction stays within the approved API; recorded RED requires GREEN/full revalidation.


## Approved Figure/Grid occurrence counter correction

### Evidence before decision

Baseline HEAD `731f0ffdf4c7c152f590551e72ff63f7bd85ef85`; the reviewed current-pin measurements and exact source anchors are retained in `lab/results/v16-corrections-2026-10-19/figure-kind/review.md`, `agents/counter/design.md` and `agents/counter/counter-probes.json`. In that evidence, captionless/numbered Figures count; manual Set/Func actions make caption ordinal indexing incorrect; typed element kinds and custom names require distinct keys. These are language values/errors, not Rust or rendering-byte equality. The human explicitly approved the complete Figure/Grid contracts, phases and compatibility changes in the current implementation session. This approval satisfies ADR-0127 for this exact scope. Historical conflicting caption-only or productive string-projection clauses are superseded only as described here; unrelated contracts remain.

### Exclusive responsibility

Both bundle runtime helper call sites pass existing actual html_targets and invocation Features. Preserve five attempts, phase_warnings candidate locality and accepted-only publication, producer contribution rules and validation replay isolated sinks. No cross-generation result/effect cache or new transaction API.

### Acceptance and limits

L0 precedes functional RED and implementation. Require independent fixed expectations for complete demanded histories, captionless/hidden/None demand controls, manual actions before/after requested Locations, empty Set state, typed aliases/homonyms/custom names, actual Paged caption/reference text, both-target explicit reads, bundle metadata rejection before effects and candidate diagnostic retention. No callback count as parity oracle. Preserve the independent filtered-read/replay/Sink algorithms and HTML implicit-rendering debt. Require exhaustive real-enum extension probes at new owned decisions, all twelve established gates, full differential lint, canonical owner paths, V1/V5/V15/V26 and reverse lineage with scoped resealing. No lint suppression, contract weakening, new defaults, memoization or public changes beyond the reviewed approval. Record HEAD/dirty file list, UTC, argv and executable identity for measurements.


## Figure retained diagnostics and explicit HTML read integration regressions

The frozen `candidate-target-controls-2/receipt.json` under the current Figure implementation evidence binds the actual product/source state: warning-demanded and warning-explicit-plus-caption each publish the same sourced Hebrew-zero warning twice; html-explicit-filtered-read terminates with `contextual stability could not be verified`. These are required language diagnostics/explicit reads in the approved Figure package, not callback-count claims. Add end-to-end regression controls to this owning file before the integration correction. Require one retained warning for the exact sourced update, no warning without a demand, independent recompilations each retaining their own sourced warning, and successful HTML explicit Figure selector read without implicit paged caption demand. This regression paragraph authorizes tests, not blanket removal of existing HTML fail-closed contracts or a new public classifier. Productive corrections must first specify their exact transaction/admission boundaries in the corresponding owner.


### Approved explicit filtered reads under HTML

The already approved Figure package requires explicit typed filtered reads under both targets. The orchestrator classified the frozen HTML failure as the existing blanket filtered-counter veto, not a new producer channel or phase: `prepare_html` rejects selected_filtered_counter and `Session::stabilize` repeats that rejection despite already accepting Html with module=None. Supersede the earlier position-only/blanket-veto clause only for actual observed filtered-counter demands using this existing shared protocol. Select and latch actual filtered reads alongside existing position/page observations; retain Html target/features, the original HTML introspector seed, shared five-attempt budget, full recorded reads/replay and candidate-local diagnostics. With module=None never enter Paged layout; implicit Figure finalization still skips Html, and no Figure/type matching logic belongs in L3. Preserve ordinary unselected producers and errors, page/position-specific comparisons and terminal marker stripping. Require HTML Figure typed read, non-Figure filtered update/read, and unconsumed paged-caption panic controls. No new public helper, phase, classifier, syntax test or weakening of fail-closed observation proof is authorized.


### Accepted candidate publication Sink

`integration-tests-8` observed both intended warning regressions and the HTML explicit-read failure. The pinned `agents/counters/warning-origin-oracle/receipt.json` under Figure implementation evidence measures identical Hebrew-zero messages at distinct source lines1 and2, both retained. Preserve each independently executed retained producer/finalizer transaction and its original Sink; replay, discovery and replaced transactions remain discarded. At accepted candidate publication, pass all retained producer contributions in existing causal order followed by the retained phase contribution through one fresh existing TypstSink using its existing warn policy. This restores existing span/message Sink semantics at the publication boundary; it is not a new dedup predicate or a global/cache publication flag. Different source spans/messages remain distinct, first diagnostic metadata and order remain intact, and independent compilations own independent publication sinks. Preserve pending errors/nonconvergence diagnostics and all existing transaction execution. The ordinary paged generation buffer has its own exclusive owner.


### Terminal failed demanded transaction

Frozen exact-source controls in `agents/counters/warning-error-oracle/{receipt,selected-receipt,candidate-selected-receipt}.json` under Figure implementation evidence show that the pinned oracle retains the Hebrew-zero warning emitted before panic(AFTER_WARNING). The isolating source selects an unrelated Heading filtered read while a Figure caption demands the failing Figure fold. Verified frozen candidate-two SHA12265c0a05442725b28274a3d11f89ee8c93578d4dc308bcd224178249e0396a returns the original panic but zero warnings, whereas pinned oracle returns that panic plus one sourced warning. This is an actual diagnostic-loss RED, distinct from earlier warning duplication.

At the terminal runtime-introspection Err boundary, publish retained current producer diagnostics and that failed current runtime transaction's returned phase warnings through the same existing fresh candidate Sink. Preserve self.fail's pending-source-error precedence, no retry/convergence/budget changes, and all warning metadata/source order. Discarded iterations and validation replay still do not publish. Do not infer successful result from warning presence or alter unrelated fail-closed proof boundaries. Regression covers implicit ordinary failure, selected implicit failure and explicit Figure read failure, always retaining the original sourced panic plus prior warning.


## Approved emitted Figure reference supplement phase

The human approved `reference-phase-approval.json` under the Figure implementation evidence on 2026-10-20, binding frozen proposal SHA1578cbea7378b739a7c1b0809d3437c0165c2de6d288e40b2db75c9ce7e38ff2 and its separate no-child refinement. ADR-0127 items1 and3 are satisfied for precisely those three public transport functions and the described contextual Ref supplement contribution. This owner coordinates actual generated producers with the existing Session; it owns no selector matching or Figure preparation.

First restore the exact archived explicit/callback INNER_PREPARATION sources as real Paged pipeline regressions. An eval-only assertion is no longer the correct phase after this approval; preserve the archive and expected language panic, and prove it at the actual retained contribution boundary. Generated reference producers use the same immutable candidate, shared occurrence arena, exclusive retained frame, five-attempt budget and diagnostic publication as existing producers. Select their separate private admission bit through the exact approved L1 classifier when they actually execute; ordinary Query/filtered-read getters retain their contracts. Collect/order/substitute recognized prepared-reference actual children through the approved borrowed/map facades while generic Ref entity traversal stays terminal. Source, lexical styles/rules, original Ref morphology, target/features, aliases and stable nested producer IDs remain causal inputs; do not use a new arena, fake counter observation, hash identity, result cache or semantic Context query element. Complete walk/action indexing and demanded histories follow actual expanded content, and every retained error/warning remains in its current transaction. L0-first regression/proof gates precede productive edits.


### Actual generated-reference call ancestry

Source measurement before decision: Session::realize at `03_infra/src/pipeline/context_stabilization.rs:440` recursively executes newly emitted child producers before the attempt loop; duplicate-ID detection does not bound a self-reference producing fresh IDs. The existing language call-depth owner provides Route::increase at `01_core/src/entities/world_types.rs:348`, MAX_CALL_DEPTH80 at :372 and check_call_depth at :419. The orchestrator classified reuse of that existing protocol as within the approved cycle/depth requirement, not a new limit or phase.

Retain a private reference_depth on each Producer, inherited from its actual parent plus one only for an exactly classified generated reference producer. Ordinary unrelated producers preserve depth0; ordinary descendants preserve their real generated-reference ancestry without adding fictitious calls. Execution and validation replay build the existing Route with that ancestry through Route::increase. The existing Route::within implementation at `01_core/src/entities/world_types.rs:439–465` accepts an exhausted root segment with outer=None; therefore incrementing a root alone does not represent nested calls and cannot bound this ancestry. The frozen reference-tests-2 integration run observed a host stack overflow in the linear/branching cycle control, while the unchanged current-product CLI inputs and hashes are recorded in reference-build-2/receipt.json and the adjacent frozen replay receipts. Construct a real child segment with Route::extend(base.track()) for positive reference depth and increase it depth-minus-one times; preserve the original root route unchanged for ordinary depth0 producers. Execution and validation replay must use the same actual child-segment protocol, including the existing sourced terminal depth-error publication and sibling-discovery stop. The L1 native reference owner invokes the existing check_call_depth and anchors its ordinary detached error at the captured Ref source. Do not impose a second arbitrary depth cap, compare language targets in L3, cache cycles or count discarded frames as active ancestors. Require real self/mutual cycle termination and a finite-chain positive control, preserving errors and diagnostic transactions.

When actual generated-reference ancestry exceeds the existing Route call-depth limit, retain that producer's original depth error and stop further DFS discovery through the existing terminal/impossible path. The decision is the Route protocol plus exact producer identity, never error text or an arbitrary count. Missing-label/numbering/other provisional errors retain normal invalidation/retry and must not globally abort sibling discovery. Branching recursive-reference controls require bounded termination without enumerating exponential siblings.

Rust integration controls additionally require a labeled raw Ref query entry at its real execution Location, no generated Context query membership (ordinary source Context remains), explicit/callback sourced preparation panic, HTML implicit nested-panic exclusion, linear/branching depth failure and a finite nested-reference positive chain. These are the approved language/target/termination obligations, not callback-count equivalence.


### Emitted Figure context topology

Source measurement before decision: pipeline.rs:402–500 collects through generic bottom-up map_content without an explicit Figure arm; that mapper visits resolved_supplement even when caption=None. The frozen reference-build-2 raw-context-two-references replay records contextual instability from a template Context ID absent from canonical context_block_locations; the caption-plus-references control succeeds. Only emitted Figure children are producers: body, then resolved supplement when caption exists and numbering is default/Str, then caption. A raw unused selected template is not an execution root or a substitution site. Preserve source and semantic snapshots, normal ancestor styles and exact prepared-Ref facade boundaries.

Use explicit actual Figure descent in collection and substitution, including ordinary visual wrappers, and preserve Realized.original without traversal as the existing L1 mapper already does. Ordering must mark duplicate IDs only for collected actual members; raw template metadata does not poison uniqueness, while two actual occurrences of the same ID still fail. Do not add phantom index entries, relax active topology or change generic L1 mapping/public contracts. Add a direct unused-template control, a rendered-caption positive control and distinct-actual duplicate preservation before implementation; real language repeated-reference acceptance remains mandatory.

The separate nested-grid-dormant-template-receipt.json under agents/counters/reference-extra-controls records an actual generic Grid wrapper: pinned oracle succeeds without executing the dormant context panic; frozen reference-build-2 product returns contextual stability failure. Add that exact actual Paged regression. B's Figure owner must prune dormant templates from the visual occurrence while retaining the raw original snapshot, making generic traversal safe for all containers; this owner's explicit wrapper branches are guards, not a replacement for P1037's exhaustive generic fallback or a claim of complete wrapper enumeration.




### Captionless Block actual pipeline regressions

The measured existing hidden-reference-parent rendered mismatch predates the Ref extension; the orchestrator classified its narrow captionless Paged default Block product correction as continuous parity in the same recipe phase. Add actual source controls before implementation under figure_captionless_default_block_: prune raw body Context/nested Figure panic through ordinary Block None replacement; prove Block body is actual Strong plus Parbreak rather than a Figure wrapper; preserve one typed automatic action, canonical label/query Location and position/page capture; retain reference output; and ensure an own Figure replacement does not gain an artificial Block. No pipeline business logic, public API, HTML implicit path or caption-number calculation changes belong to these tests. Default breakability reflection/show-set and full caption synthesis remain separate debts; do not turn a narrow GREEN into complete parity.

The first captionless RED observed two genuine causes (Block callback never reached; hidden body panic executes) and two confounded preservation controls (underscore text shaping and nonbreaking-space reference text). Preserve original evidence. Use plain-word fixed markers, normalize Unicode whitespace before exact reference number-token comparison, and retain all typed Location/history/page assertions. Add a normally reached Context+nested Figure body with original label positions and both typed histories, proving the actual product is not skipped by alias deduplication. These source-control refinements do not authorize implementation before the orchestrator's second RED run.

The second RED's reached-body control also asserted an unpromised final counter-history cache. Source evidence queries.rs:305–314 reads an already demanded Figure history or registry fallback; figure_counters.rs:55–81 materializes only actual caption/reference demands. Explicit filtered .final reads independently fold and record their real dependency, without publishing a shared snapshot cache. Therefore captionless metadata-only controls assert exact actual <count> Metadata Values [1] or [[1],[1]], and explicitly require absent undemanded intr.counter_final_values history. Retain all canonical Figure/label/Context/position assertions. The separate actual Ref control retains Some([1]) because that Ref is an actual demand. Never manufacture a cache or weaken language values to repair this fixture. Root's RED3 precedes implementation.

Atomic Strong, Empty, source-bound Empty, immediate multi-child Sequence and strong(empty) default Block morphology are fixed by the two pinned oracle receipt sets. Add actual callback assertions for one-child Parbreak Sequence, flat six-child text/Strong Sequence, and retained Strong(empty), not only the original Strong atomic case. Source wrappers remain transparent to language fields. These are fixed independent language expectations, not an implementation mirror.

Add fixed actual language controls for Block None child Heading count0 and identity/labeled-identity child count1, bound by ordinary-block-hidden-heading and ordinary-block-labelled receipts. Preserve the separate open Block-label membership gap; do not assert that a missing label projection is correct. Require Heading/Page reference layout errors at their measured lexical Source columns, retaining exact messages/hints and all earlier actual Context/typed Figure controls.


## Closed producer recognition and transparent Source roots

Measurement before decision: clean baseline4382891f0d5f0839669597cb5c90a98f24cfb8bd context_stabilization.rs:263–269,390–396 recognizes a bare ContextBlock or the immediate ContextBlock body of Located. entities/content.rs:233–1309 contains120 alternatives. pipeline.rs:429–430 overwrites duplicate map entries, while Session::new:381–407 keeps first encounter order and retrieves each Arc/chain from the completed map. The immutable source catalogue, actual enum-growth diagnostics and two actual Source-root failures are retained in lab/results/v16-corrections-2026-10-19/batch-g/{structural-baseline-2,focused-source-red}/.

The Source failures expose Located(Source(ContextBlock)) below generic Underline/MathFrac: collection includes the producer, but L1's suppressed Located-body root callback propagates through Source, and immediate-body recognition loses it. Direct ordered Located→Source descent and Source→Located work. The Source nucleus permits no orientation restriction. Current ordinary/Ref constructor paths traced generally produce Source(Located(bareContextBlock)); frontend generation of the reverse orientation remains unproven. This is an existing domain-contract correction, not a measured frontend parity improvement.

One recognition site, `ordered_blocks`, now belongs to `00_nucleo/prompts/core/compiler/realize/context_order.md`; the legacy fallback in `Session::new` stays here. At each of the two recognition sites, retain bare ContextBlock recognition and consume only transparent Source layers at a Located producer root before its ContextBlock/nonproducer decision. Retain the exact producer Arc, Location, origin and effective chain. Both outer and inner decisions must enumerate the complete closed Content complement. A Source alternative in the inner nonproducer catalogue is unreachable after Source-root consumption; it must not bypass that consumption. Do not peel Styled/Realized, change generic mapping or add another producer-admission channel. None means no producer at that callback, never an empty subtree.

Actual duplicate IDs still make ordered topology impossible. The unselected legacy fallback retains first-ID order plus last-collected Arc/chain, one initial execution per ID, and its existing error/warning policy. It gains no retry or retained-cycle budget. No equality, hashing, Debug fingerprint or pointer-based producer deduplication is permitted. Preserve captured ShowRecipe snapshots, inner Styled overrides, Figure actual-child order, hidden-original exclusion, occurrence frames, reference Route ancestry, descendant invalidation, five attempts and retained diagnostics.

Acceptance includes generic bare/Located/source ordering in both orientations, duplicate rejection, first-order/last-payload+chain and one legacy initial execution, current generated Ref plus ordinary Context capture, and all forty approved Ref controls. Each original recognition decision requires attributable enum-growth evidence. Any new wrapper admission or public/phase/default/compatibility change requires separate classification; the bounded Source correction and nominal closure are continuous internal flow under ADR-0127.


## Approved physical running-content candidate integration

Evidence before this decision is the immutable source-qualified current-pin
SetPage baseline and ambient20/30 measurements under
lab/results/set-page-header-2026-10-21. Header-only/repeated/footer/context/style
and duplicate-label failures are language observations; the twelve existing gates
passing is structural preservation only. Actual seven semantic REDs and one inert
template control are recorded in
lab/results/set-page-header-implementation-2026-10-21/initial-red/receipt.json.
Human approval of review SHA256
cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039
is recorded in that implementation directory's approval.json. ADR-0127 items1/3
are satisfied for exactly the frozen five L1 facades/types and their phase/order.
This section supersedes earlier preserve-phase/default boilerplate only for the
approved physical channel. It adds no public L3 API, source reevaluation, new
solver/budget, generic observation/equality rule, or unrelated behavior change.

Use the approved owned Content/source plan and immutable request/resolution/trace
facades as opaque L1 transports. L3 coordinates the actual World, Engine, retained
arena frames, existing Context Session and candidate diagnostic sinks; no selector,
Figure-kind, semantic child-edge, temporal action, style-rebase or render business
logic moves to L3. The pure layout renderer executes no language closures. The
initial canonical body identity comes from the existing reached realization and
its protected operational templates; preparation publishes no invented body index
or PageStore. Only a matching actual trace/store pair builds the complete Paged
source-derived index. Global Bundle input uses actual ordered target metadata,
features and document seeds; HTML has no physical requests.

Keep the Session alive through physical discovery, including initially unselected
body producers. Actual Pending requests select the approved physical contribution
channel, without fabricating filtered/position reads or running unselected source
producers a second time. Raw operational SetPage/PageRun templates are excluded
from body discovery/substitution; realize only requested actual insertions in one
retained frame per actual request lineage/key. Inspecting a dormant template for
allocator reservation is not execution, query/counter admission or a new producer.
Register actual generated Context descendants in the same Session, preserve their
source/style/target/features, and rebind expanded Content through the approved L1
function under the shared frame. No synthetic operational Located wrapper/Context
query element or page-derived numeric Location is allowed.

Reuse a body plan only with unchanged actual retained contribution versions and
immutable source provenance. Content Eq/hash/Debug, equal counters/page counts or
freshly reconstructed closure equality are not evidence. New source generations
invalidate prior plan/request authority; pure layout reflow of the same retained
plan keeps its authority. Candidate-local stores/transcripts must be complete and
agree with current geometry/effective page environment; no partial candidate may
reach shaping/export. Maintain the existing five contextual/page attempts and
separate eight math/par.line request attempts, no hidden sixth execution or second
context solver. Discovery/replay/replaced sinks remain discarded; publish only the
retained final transactions through existing Sink policy, preserving source error
precedence and independently sourced identical warnings.

Own only this consumer's integration. Its existing private helpers and a private
descendant page_running module may coordinate the protocol; each new productive
file has its own canonical owner. Other owner's clauses do not authorize bodies
here. Preserve legacy facade contracts, non-running paths, PageRun lexical restore,
page snapshots and numbering, source parents/original morphology, HTML semantics,
Bundle validation/resource/write policy and all unrelated F/G debts. Require actual
focused GREEN and frozen CLI/counter/query/style/error/alias/dormant/template and
rollback controls, followed by full twelve-gate validation, canonical paths,
strict forward/reverse lineage, ownership/Nucleus pins/DAG and complete diagnostic
comparison. No suppression, test relaxation, opaque catchall or convenience global
hash reseal is authorized.

### Actual physical-channel selection and retained ordinary Context reads

Static evidence: the current Session selection originally targeted filtered
counter/reference/HTML reads; the validation loop skips unselected producers.
An initial source Context can fail its query-cardinality assertion before reaching
a later filtered counter read (initial physical-page RED programs at
`lab/results/set-page-header-implementation-2026-10-21/initial-red/tests.log`).
Once L1 issues actual running requests, retaining that query failure forever
would prevent the new complete candidate from correcting it. This is internal
selection/transaction orchestration, within the already approved physical phase.

Actual Pending running requests select retained active body producers for the
existing recorded-read validation, without creating any fake filtered read and
without discarding/reexecuting discovery transactions merely to select them.
A retained producer with unchanged actual reads/location remains retained; a
query-only producer with changed reads is invalidated for the next existing
attempt. Physical and body descendants use the same Session/arena/history.
Preparation of the approved physical route retains requested features/full-error
options from discovery; do not evaluate the selected route with an unrelated
legacy feature set. Preserve the five-attempt limit and original error precedence.


### Outline phase read transactions in the existing candidate

Source measurement and the omitted-phase evidence are owned by
`00_nucleo/prompts/infra/pipeline/context_stabilization/page_running.md`, with the
unchanged L1 algorithm specified in
`00_nucleo/prompts/core/compiler/eval/rules/outline.md`. A physical candidate may
introduce real Context descendants and execute Outline own-show reads before
planning. Validating only ordinary producer nodes would omit those actual phase
reads and could accept stale output.

Compose the private physical child's active Outline transaction read proof into
this owner's existing valid/closed decision. Require every actual first/focal run's reflexive proof against
its recorded input and validation against the same complete candidate used
for all ordinary producers. Preserve captured per-read styles/rules/guards/file,
source errors, original precedence and the current five-attempt history. The child
retains the transaction and diagnostics; generated actual Context descendants are
normal Session producers included in its existing topology/order. No synthetic
queryable producer, new Session, budget, public API or observation rule is allowed.
A failed proof invalidates the same next outer candidate; an opaque/unproven
reflexive result must not become a cache authorization. Keep the ordinary
nonphysical route and its diagnostics unchanged.

## Approved ordinary Repeat physical candidate eligibility

Measurement before decision: the source-bound paired source receipt `lab/results/nested-fractions-repeat-2026-10-21/prototype-2/zero-source-phase-pair/measurement.json.gz` records no-header STATE1/COUNTER1/LABELS1 versus oracle0/0/0 and the empty-header stability rejection with immutable source/binary/state/UTC. The human approved exact review SHA-256 `2609d1a9231b1b8a665f2d8284b7343366a1bc44b0471fdd6008b0f180a52bb2` with “Aprovar a integração física de repeat”; `lab/results/nested-fractions-repeat-2026-10-21/phase-approval.json` records that authorization.

For actual source-owned Repeat contributions in paginated preparation, retain the existing Session through physical discovery and derive the semantic candidate from the matching actual source plan/trace/store even without a running marginal. Reuse the existing facade/channel; no public signature or new solver. Layout-only reflow preserves source authority; actual accepted contribution replacement invalidates/rebinds it under existing rules. Do not select by an unexecuted template, fabricated observation or source reevaluation. A reached contextual Repeat contribution joins the same authority. Keep five attempts and independent callback budgets, sinks/errors/warnings, target separation and all prior noneligible paths.

Require causal integrated RED→GREEN for actual no-header and empty-header sources, positive/zero/nested effects and produced Repeat, with HTML/Bundle/legacy controls and full immutable corpus/lineage validation. This approved section supersedes prior preserve-phase/default restrictions only for the named Repeat eligibility extension.

The corrected real-source pipeline RED is recorded in
`lab/results/nested-fractions-repeat-2026-10-21/real-repeat-pipeline-phase-corrected-red/receipt.json.gz`:
with the declared DejaVu fixture installed, no-header returns effects1/1/1
instead of0/0/0 and empty-header rejects contextual stability. This source has
its reporting Context OUTSIDE the zero-copy Repeat. Preserve that active
Context and its strict location/read checks; do not call it an inactive body
producer or infer a missing-location exemption. Source-qualified diagnostics
must establish any further stability cause before changing that decision.


## Preserve physical position projection and actual transaction selection

Measurement before decision: `phase-coverage-diagnostic/test.log` under
`lab/results/nested-fractions-repeat-2026-10-21` reports for each actual paired
source that the strict physical source index carries one active position,
whereas the document carries four raw positions. Both unconditional parent
position injections replace the former with the latter. Existing pagination
coverage then remains false through all five attempts. The empty-header source
retains its outside Context Location and strict read proof after attempt one.
The no-header source reports its actual outside producer selected=false.
The exact code state, UTC and diagnostic hashes precede this decision in
`agents/acceptance/zero-source-phase-proposal/before-position-selection-correction.json`
under the same evidence root.

These measurements classify language source-membership/state/query results as
parity; internal raw-position transport and selection are causal mechanics.
They do not prove all remaining contextual stability causes closed. In
particular, no-header candidate Context Location differs from discovery
topology and may expose another failure under unchanged identity validation.

### Exclusive internal correction

When the existing physical facade supplies a matching source-derived candidate,
retain that candidate's already projected position store through page snapshot
and numbering realization. Raw document positions include computational source
preparation that contributes no actual Repeat copy; they cannot overwrite the
validated semantic projection. Keep raw document geometry unchanged and preserve
the nonphysical route's existing document-position injection. Retain strict
coverage, page stability, source/arena/trace/store validation and read replay.

Every actual physical candidate, including a completed no-request Repeat body,
selects retained active Context transactions for the same recorded-read
validation already used by Pending running discovery. Selecting the transaction
does not discard or execute it. Existing reflexive/current replay and exact
Location equality alone decide invalidation; the next existing attempt may
reexecute only invalidated transactions. No synthetic observation, missing
Location exemption, new budget, source reevaluation or public API is authorized.

The actual paired pipeline tests remain the causal acceptance gate. A remaining
strict identity failure requires a separate measured source-transport correction;
never turn the present Location mismatch into accepted equivalence.


## Reexecute a retained producer at its actual physical input Location

Measurement before decision: the corrected source-qualified phase receipt
`lab/results/nested-fractions-repeat-2026-10-21/prototype-3/approved-phase-controls-corrected/receipt.json.gz`
ran 2026-10-22T10:38:58.955518+00:00 through
2026-10-22T10:39:18.604479+00:00 with unchanged frozen inputs. The actual
no-header source returns position x=0pt/y=0pt while pinned oracle returns
x=158.33pt/y=16.36pt; both retain page1 and effects0/0/0. The otherwise identical
empty-header source returns the actual oracle position. These are language
Location observations; its separate geometry mismatch remains a separate debt.
The earlier source-qualified trace mapped no-header Context0 to actual physical
Location8 while discovery used its legacy topology. `realize` reconstructs that
legacy topology for every invalidated execution instead of transporting the
actual prior physical input's established Context Location. The existing terminal
policy can return D5 with stable reads, so final-state success alone did not
refute this position failure. Exact pre-change state and receipt hashes are in
`agents/acceptance/zero-source-phase-proposal/before-physical-location-tests.json`
under the same evidence root.

Stage actual-source position and private retained-transaction proof regressions
RED before implementation. For a retained current producer in the selected
physical route, use its Location already established by the actual current input
context map when present. New actual producers without an input occurrence
continue to obtain their real provisional topology Location. This transport does
not allocate a Location, infer producer continuity from an integer, replace a
closure or alter execution identity. The actual retained Producer/occurrence
frame remains its owner; a later source-generation change remains subject to the
strict current candidate Location equality and recorded-read replay. Keep the
nonphysical route's topology policy, both unconditional replay transactions,
error precedence, missing-location failure and five-attempt terminal policy.
No missing/mismatching Location exemption, body reevaluation, additional pass,
API, or changed diagnostic policy is authorized.

Acceptance requires both actual paired source position observations, original
effects0/0/0 and source markers, plus exact final execution/candidate Location
agreement with reflexive and current read validity. A newly generated producer
still requires actual source discovery; dormant templates stay dormant. Existing
header, changed-generation, Bundle and callback-budget controls remain required.


### Actual retained Location transport RED

`lab/results/nested-fractions-repeat-2026-10-21/physical-location-red/test.log`
records the staged actual-source RED: private final physical return maps its
Context to Location8 while its retained execution remains Location3; the actual
no-header pipeline reports POSX0pt/POSY0pt. The empty-header position source and
both original effects0/0/0 controls pass.
`agents/acceptance/zero-source-phase-proposal/before-physical-location-transport.json`
binds exact code state, dirty-file list, UTC and RED log hash before this change.
This runtime proof confirms the transport cause and refutes final-state success
as evidence of matching execution identity.

Limit actual-input Location transport to an already retained current Execution
of the same active Producer in the enabled physical route with actual Paged
target. Its exact producer object/occurrence frame remains retained. New nodes
without a current Execution, absent input occurrences and HTML target producers
keep existing real provisional topology lookup. Do not synthesize, allocate,
compare producer payloads, accept a present mismatch or transfer an old integer
id's execution into a replacement Producer. Existing current candidate equality
and unconditional reflexive/current observation replay remain strict after the
transport; the five-attempt terminal policy is unchanged.


## Local Repeat allocation observation and source control — 2026-10-22

`lab/results/remaining-parity-2026-10-22/baseline-nine/measurement.json.gz`
records source-effects-local-repeat with exact HEAD/dirty state, immutable
source/font, source-bound product and pinned oracle provenance. Its prepared
source allocation remains RED: the local Repeat has 23 X visuals instead of
6, while the outside Context is active. The eval-only dump in
`eval-content-before-fixed/receipt.json.gz` retains the initial Context node
and cannot prove the final layout certificate's refusal cause.

Keep an owner-local source-derived control that evaluates the exact bounded
state/counter/label Repeat program using only its injected portable font,
then calls the existing contextual preparation and inspects its actual final
Content plus settled document. This is evidence before selecting a width
correction, not permission to treat unknown Context output as zero or execute
closures during preflight. Preserve strict source authority, actual Context
reads, callback budgets, phase/target boundaries and warnings. Diagnostic
printing may accompany a local failing investigation but must not remain in
final productive or test output; archive that raw measurement in the lab.
No public API or new preparation phase follows from this observer.


The retained final prepared-content observation reveals only the positively
known inline classes after Context substitution, while the settled document
still paints 23 X text leaves and TAIL at x52.0751953125pt. Preserve this
actual count and location with its source-bound stage-2 receipt; it does not
prove state duplication. Before changing arithmetic, record the actual
injected provider's source-token widths and the existing ordered sum/cursor
calculation. A floating-point refusal is only a hypothesis until those
measurements and a meaningful private allocation RED reproduce it. The
withdrawn earlier Python rounding model remains refuted historical evidence.


The actual-source control must assert the pinned oracle's five X visuals and
STATE1/COUNTER1/LABELS1 together, rather than stopping at successful preparation.
Preserve all font/source/preparation preconditions. This is a genuine source
RED if the unchanged source still emits 23 X after the statement-whitespace
repair; derive its cause from the separately printed actual width budget,
never by special-casing these source names or expected counts in production.


### Refuted source-count and rounding hypotheses

The stage-3 source observer's expected six X was a counting error, not an
upstream requirement. Fresh `baseline-nine/measurement.json.gz` shows five
native X glyphs: BEFOREX plus four standalone X. Preserve the erroneous
six-count receipt historically; the control now requires exactly five with
STATE1/COUNTER1/LABELS1, without changing the source.

`red3-infra-local-repeat/test.log` records actual injected fixed width
226.95556640625pt in a224pt region, free -2.95556640625pt and final cursor
232pt exactly. This refutes floating-point overshoot. Native breaks before
LABELS1: first-line fixed occupancy174.947265625pt leaves a49.052734375pt
Box, which produces five actual X copies with gap2pt. Full source tree
substitution and callback/authority checks remain untouched. The allocation
owner must choose complete known word boundaries before regional shares;
unknown output cannot be assigned zero and no arithmetic epsilon is allowed.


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
Handle Symbol explicitly as a native childless textual leaf in exhaustive complements and existing projections. Preserve the complete Unicode payload and reconstruct the same variant when mapping. Do not silently classify Symbol as a bare equation outside math.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Approved readiness physical eligibility — plain numbering and heading Outline

### Measurement and human decision before code

readiness-fixes-2026-10-28/{number2-build.json,number2-build-source.json.gz,
number2-extras/comparison.json,article-route-before/receipt.json,
outline-route-debugger/receipt.json} bind exact binary/source/fixture hashes,
HEAD212aed0449150dd296ceea13fc2be665cc5db01a dirty stat and UTC. Product
92c6346f8562438618e2cd7ba57166423316ee26fc08aa597ac357c482859fd7;
oracle64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17,
executable22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34.
The terminal17pt/DejaVu page loses lexical style after restoration; the selected
Ref source bypasses ordinary Outline realization and paints an incorrectly
numbered title without fill. Actual debugger function entries/piles distinguish
both routes and full compiles, rather than inferring them from appearance.
Readiness review documents exact source anchors and independent remaining debts.
These are language/style/source observations, not upstream Rust-mechanics parity.

The human directly approved “Aprovar a ampliação proposta” in this chat;
physical-number-outline-approval.json records authority, UTC and frozen review
SHA-2569d52d041904a94221cae76e4d9d394afd3a758be31e0e4b8845c6839a0dcdc87
with its owner/receipt manifest. ADR-0127 phase gate is satisfied ONLY for that
reviewed extension. This section supersedes earlier preserve-phase/noneligible
clauses only for its named heading-Outline/plain-number eligibility; prior
Repeat approval is not used as authorization. Existing APIs and other phases
remain unchanged. The approval does not certify tests, rendering or readiness.

### Exclusive implementation and acceptance

Initialize the same existing physical-channel latch for the approved reached members, and apply its widened reached predicate through the existing post-discovery/post-replacement hook. Use the current actual Bundle paginated-target partition; retain standalone HTML's target barrier. Keep the existing Session/arena, retained producers, Outline read proof, five/eight budgets, diagnostic/error/source policy and current terminal result. Own source-derived pipeline REDs for terminal17pt/bold, unary/total/top/bottom numbers, actual Outline with/without Ref and one canonical query result; preserve hidden/dormant/None/Content and previous physical tests. No syntax/name/error-text heuristic, public facade or new solver.

Stage real current-API REDs before code. Revalidate the approved exact source
variants, source words/pages/0.001pt and separate PDF/SVG, actual styles/query/
Location/effects once, causal errors/warnings, aliases/dormant/hidden producers,
None/Content, all old marginals/Repeat/rollback/notes/callback/Bundle/HTML gates.
Retain strict authority, coverage, Location and reflexive/current observation
proof; no extra attempt, normalization, suppression or weakened expectation.
V15/V26 before resealing, forward/reverse lineage, twelve technical gates,
full original historic corpus and JPEG time/RSS preservation remain mandatory.
Unresolved numbered-fill, justification, explicit-footer/bold-PDF and all other
readiness debts keep their separate receipts and acceptance; no general claim.

## Readiness: preserve total for a source with no final-map location

Measurement before decision: readiness-fixes-2026-10-28/physical-candidate-source.json.gz,
physical-candidate-execution.json and physical-candidate-physical-preservation.log
bind exact frozen source/L0, HEAD212aed0449150dd296ceea13fc2be665cc5db01a dirty
stat/UTC and commands. The unchanged p1160 PageRun source now paints X1/0,X2/0,III
instead of X1/3,X2/3,III. All35 readiness controls passed before the full L3
suite found this distinct regression. Source counter_updates.rs:249-385 stores
final values per actual location; a document without a corresponding location
can therefore have an empty final map while its realized logical page vector
is present. This parent's logical_final fallback is0, whereas the existing
ordinary paged coordinator already falls back to the actual last logical page.

Within this existing numbering realization only, when the final-map projection
is absent use the existing current document's last realized logical page number,
or0 only if that vector is empty. Preserve a PRESENT zero final exactly, all
counter actions, Source PageRun restoration, arity, source once, warnings and
five/eight budgets. No synthetic location, final map entry, source replay or
public contract/phase. The unchanged p1160 language expectation is a real RED;
require it GREEN and the full page/zero/update/Bundle/Func/shape suites. This
continuous internal fallback correction does not close the separate Bundle
input-view API or OutlineEntry original-source failures.


## Approved issue8890 Figure placement — 2026-10-31

### Measurement before decision

`lab/results/construction/diagnostics/issue-8890-2026-10-31/{analysis.json,svg-geometry.json,report.md}` preserves the exact HEAD3c6b0ce7, UTC, clean/dirty state, pinned vanilla64c5e8c0 executable/source/inputs and PDF/SVG measurements. Original Figure placement is rejected in Tekt at stdlib/figure_image.rs:342-360; vanilla loses D after deferring the float. The supported Place control preserves A–E but puts its float on page3 after continuation text, so it does not certify the original trigger. Current source/owner bytes and concurrent dirty state before this amendment are preserved under `lab/results/construction/diagnostics/issue-8890-placement-2026-10-31/before/` and before.json. Geometry/presence/positions are language; queue/carrier mechanics need not copy vanilla.

The user explicitly approved the concrete public-contract proposal with “Aprovo” in this chat; approval.json binds its exact scope. This satisfies ADR-0127 for FigurePlacement and the two public fields only, with existing layout phase/default in-flow behavior retained. The prior placement scope-out is superseded only for this approved subset.

### Exclusive responsibility

Migrate only existing Figure fixture literals/destructures for the approved two-field addition: absent placement/resolved_placement for all legacy in-flow inputs. Preserve every prior expected language result and all unrelated implementation. No behavior redesign is authorized in this owner.

### Gates and limits

L0 and scoped reseal precede real RED, code and GREEN; valid V15/V26 precede repairs. Preserve all other ownership, previous clauses/ratifications and concurrent changes. Use only /dev/shm/typst-crystalline-8890-materialization-target for this amendment's compilation/test temporaries, one job, 12GiB virtual ceiling and zero swap. This target supersedes older task-specific target paths only for the present amendment. Record state/hash/UTC around every measurement. Revalidate original and link PDF/SVG, controls and finite progress with all A–E once; page count itself is not an oracle for a known vanilla defect. No new phase/default/compatibility change beyond the approved fields. Do not suppress lint, weaken tests, copy upstream defects, commit or claim global qualification from scoped checks.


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

Add a private prepare_with_paragraph_session companion that accepts an optional
borrowed pure ParagraphSession. Existing prepare delegates with None. Initialize
the same fresh Session and replace only its newly constructed metrics with
with_paragraph_session before discovery. Retain the existing compilation-local
World-bound handle only as already authorized by compilation-metric-cache.
No Context execution, observation, snapshot, source plan, frame, budget or
warning retention crosses compilations. HTML and bundle entry points keep
their current path. All discovery/replay/terminal/physical proof remains.


## Laboratory complete shaping product connection — 2026-11-13

Evidence before decision: the complete frozen fraction-demand census repeats64
backend computations peroutline compilation. context_stabilization.rs:1694-1696
attaches only paragraph products before discovery. shaping-products-validation/
pipeline-red-source.json and pipeline-red.log now show BOTH ordinary and outline
full-compilation tests fail at runtime because no shaping product is published,
although the six isolated product tests pass. User authorizes laboratory changes
without approval stops; integration remains excluded.

Extend only this private prepare_with_paragraph_session companion's retained
argument to accept a pair of ParagraphSession and ShapeSession. Existing prepare
passes None. Attach both using fresh FallbackFontMetrics before discovery, then
preserve all context execution, observation, convergence, source/event identity,
selected metrics handoff, errors and warning budgets. No retained Context,
World-bound metric maps or physical snapshot crosses compilations. Complete
shaping products follow their pinned nucleus; existing raw stores remain local.
HTML and bundle paths keep their existing preparation. This supersedes the older
no-cross-compilation-shaping exclusion solely for the explicit product handle.

## Laboratory: legacy complete-candidate certificate — 2026-11-15

Evidence before decision: reuse-proof-cost-2026-11-15/profiles.json records Align-context three ordinary physical compositions and about13.6ms inclusive layout vs5.47us proof in tail; final introspective snapshot changes then stabilizes (reuse-align/fallback-route-probe.json). paged.rs:943-1098 always rebuilds after the newly realized snapshot unless initial syntax-only proof passes. context_stabilization.rs:2237 creates a new legacy Session and discards its actual executions immediately after expansion; Execution already contains original ctx/read transcript/input/sink/Location and with_replay_engine validates in isolated sinks. World source contract allows external reads and SystemWorld.today reads a live date; context-read validation alone is insufficient. ContextBlock PartialEq only compares id and MUST NOT be used as a cache key. All evidence has HEAD/dirty/ELF/UTC in prior receipts and this initial.json.

Internal-only classification ADR-0127: add private per-compilation proof/World forwarding records; no exported signature/trait/entity changes, no eval/layout movement or target/default/compatibility changes. Keep existing expand_legacy facade and behavior for all other callers. Only its new private companion may retain a successful Session to certify the document composed from that exact expansion. Do not change Session selection, actual closure evaluation order, budgets, occurrence arena or existing warning/error publication. New World guard is used only in the companion, delegates ALL World methods unchanged, permits the established immutable library/book/main/font/candidate resources and rejects any observed other World operation. Source accesses require the immutable-source authority defined below; file/path/include/package/inputs/today/plugin accesses poison certificate even on error. No guarded value caching. Captured plugin calls remain governed by existing PluginFunc.call memoization; new plugin-host access rejects.

Paged owner generalizes the existing positive predicate internally to a borrowed ContextBlock authorization callback, preserving the old strict facade with callback always false. Only the retained session may authorize exact active producer Arc membership (a provenance check, never standalone validity/deduplication); ambiguous topology and unknown carriers reject. Verify original session content, substituted output and actual final realized content with this predicate. Every active producer must have successful retained execution, no poisoned World guard, matching candidate Location, reflexive actual-read validation and validation against candidate, using existing L1 facilities. Require full conservative pagination_stability(input,candidate) coverage/equality for each execution. Validation errors return false and publish nothing; ordinary path then proceeds unchanged.

No certificate for the initial untracked prepare result. After the ordinary snapshot/PageStore/numbering/position injection, require final pages have no numbering and a prior certificate for the CURRENT complete doc. If valid, preserve doc, intr/format data and existing finalization; skip only the next legacy expansion/introspection/outline/layout cycle. If not valid, drop old certificate BEFORE new expansion. The new companion returns content + opaque private certificate; attach it only after successful physical composition from that content and retain at most one Session. Never use snapshot_same alone, compare newly executed closures or remove Pending loops. Context/state/query outputs with effectful/unknown carriers reject. HTML/Bundle and selected physical discovery/replay remain untouched.

Tests before code: actual final page output correct and ordinary layouts3→2 for plain and Align/Page-final contexts, invalid first snapshot forces recomposition, known initial0 must never survive; negative World date/read bodies retain3 layouts and diagnostics, unknown math/numbering/Place/effect bodies retain fallback, nested/position/location changes do not borrow stale candidates. Full pipeline:: suite, nine permanent regressions, warm/cold edits and source/World invalidation, PDF/SVG/diagnostic guards and paired baseline/candidate/original/A-A nominal with memory. Reject candidate if no gain, output/effect divergence or disproportionate resource cost. No integration/commits.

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

Sentinel metadata tests own a synthetic FontInfo and assert reference identity; do not rely on the transient World having an installed catalog entry.

## Session-local owned substituted capture (laboratory, 2026-11-17)

Evidence before decision: `context_stabilization.rs:1117–1139` recursively substitutes
current contributions and always rebuilds outer carriers when roots exist.
`lab/results/construction/diagnostics/sourceplan-transitions-2026-11-17/capture-trace.json`
records eight reference physical calls, four plan owners and distinct captures;
its report distinguishes actual execution changes from outline regeneration.
These are mechanics, not new language requirements (ADR-0107/0108).

Permit one private, compilation-local retained substitution in Session::content.
The immutable origin, World, Source, features and resource scope belong to that
same Session. Retain actual immutable Execution owners with shared local ownership,
including their original inputs/styles/location/result/sink; retirement must keep
those same objects alive. A certificate owns the actual producer Arcs and Execution
owners and snapshots ordered roots, every node's children/order, active state and
target. Compare owner identity while both owners live, never integer versions,
ids, closure Debug/hash, result equality or allocator addresses after release.
Inactive nodes and missing executions remain distinct. Refuse retention whenever
an active node is invalid, absent, failed or the session is impossible; clear the
previous entry and reconstruct through the original substitution in those cases.
On any certificate mismatch replace the single entry with the actual reconstructed
capture. Empty roots keep the existing origin.clone fast path. No lookup may
execute a callback, validate a read, publish a sink or change any attempt budget.

The producer chain is immutable after creation in productive Session paths; its
executed retained styles belong to the owned Execution. Replacing a producer,
closure, chain, target or child graph requires the existing causal invalidation
and descendant realization before a valid certificate can be formed. The capture
is only a pure projection of current contributions, never an authority to retain
an execution or bypass invalid flags. No cross-session or cross-edit sharing.
This narrow permission supersedes the earlier unconditional-reconstruction and
no-Content-retention clauses only for this pure session projection, not metrics,
frames, layout, errors, legacy-world proofs or any other cache.

Do not modify same_running_capture, outline observation/reflexivity/focal guards,
SourcePlan execution-version/outline-generation guards, PhysicalMemo epochs,
PageStore, callback journals, origin/Location provenance, effect publication or
validation ordering. HTML and bundle behavior and language surfaces must remain.
Internal ADR-0127 continuous flow: L0 first, lineage resealed, genuine identity
RED→GREEN, invalid/missing/error and topology/target/owner replacement controls,
full suites and lint, release A/B complete cycles plus identical-ELF A/A,
source/style/include/effect/error/HTML/bundle controls and bounded memory.
Any stale capture, changed language/diagnostics/effects, guard relaxation or
unproven runtime improvement refutes promotion; preserve all lab evidence.

### Exact projection frontier, before final implementation

Source evidence: page_running.rs:970,973 and1212 adds physical/outline nodes to
Session.nodes but to separate running/contribution roots, not Session.roots.
Session::body traverses only active children of the ordered ordinary roots.
Therefore the earlier phrase "every node" means every contributing node reachable
from those roots, not the entire arena. Nodes outside this pure projection are
not causal inputs to content and must not defeat its ownership certificate.
Snapshot each contributing index, producer/Execution owners, target and ordered
active-child edges; root order is exact. New/removed/reordered/activated edges
must miss. Every visited contribution must be active, valid and successful.
An unrelated arena node may remain invalid or absent without affecting content.
Actual running/outline certificates still validate those separate producers.
Refute with a new unrelated-node RED before narrowing the certificate, alongside
nested/child activation and execution replacement regressions. Keep all guards.


## Preserved project scope and prior obligations


## Contract categories — review 2026-11-13

This review changes documentation scope, not executable behavior. Existing public
signatures, phases, cache lifetimes and fallback behavior remain the current
implementation contract. Restrictions attached to a named correction delimit
that correction; they are not universal prohibitions on a separately specified
future design. Reuse requires complete relevant dependency validation, immutable
or independently owned results, and preservation of geometry, causal identity,
effects, warnings and errors. A storage pointer, equal output, or matching page
count is not sufficient. No laboratory candidate is integrated by this review.

The current Session and RunningState are compilation-local. Generation isolation,
causal order, actual-read validation and diagnostic publication are requirements;
reconstructing every immutable representation is not independently a language rule.
No current checkpoint or partial dependency journal is certified for cross-edit
replay. Future retention needs a complete boundary contract, not a global lifetime
extension or removal of the existing validation guards.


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

## Ownership transfer at paged stabilization

The approved shared replay uses a borrowed physical document through the
existing count, position and numbering reads. Continue to drop rejected
candidates. Convert the accepted replay to an owned PagedDocument at the
existing Prepared boundary through the session that produced it. Preserve
terminal acceptance, warnings, export and owned material in other paths.

## Batch-local provisional producer locations — 2026-11-21

The laboratory census in
`lab/results/construction/diagnostics/references-500-after-suffix-2026-11-21/topology-control.json`
counts 20 provisional introspections from realization in the visible edit. In
the candidate, one map was built and 19 uses matched a full reconstruction.
Both paired timing series favored reuse in the measured fixture. This evidence
concerns implementation work and does not change the language semantics.

In each ordinary paged stabilization attempt, the root batch may retain only
the provisional producer-to-location map. Actual physical locations retain
precedence. Reuse across executions only while the effective substitution is
plain empty both before and after. Discard the map before removing descendants,
after discovering descendants, and before leaving the root batch. HTML, mixed
bundles and isolated discovery or overlay realizations keep the fresh lookup.
Every producer continues to execute and validate its reads against its
current input. The cache is private to the batch, with no public contract,
environment switch, persistent state, or fixture-specific admission.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the tests of this owner read the migrated diagnostics (`panic`, the Hebrew-zero warning, `format.svg()`) through a local `diag_text` helper that renders a keyed message as `Key(args)`, instead of reading the empty `message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch8` (ADR-0133): the tests of this owner assert the keys and arguments of the layout, realize, introspection and entity diagnostics instead of their former text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

The test helpers that render a keyed message as `Key(args)` cover the new `MessageArg::QuotedAnd` argument, and the tests that asserted syntax errors as text (`External(duplicate argument: x)`, `no text within stars`) assert their keys (`DuplicateArgument(x)`, `NoTextWithinStars`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `finalC`: The convergence warning is the keyed message `DocumentDidNotConverge` with the hints `SeeAdditionalWarning` or `SeeAdditionalWarnings` (singular or plural, as the vanilla) and `SeeConvergenceHelp`. The stabilization errors (`ContextualStabilityUnverified`, `LegacyCertificateUsedExternalWorld`, `HtmlContextualExpansionUnresolved`) are Crystalline-only keys. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Removal of unused production code (L3 package A)

The four tests that called `html::compile_to_html_string_with_features` now call `html::compile_to_html_string_with_features_and_serialization` with `HtmlSerializationMode::Crystalline` (owner `infra/pipeline/html.md`); assertions are unchanged. `html_frame_positions` and `introspect_bundle_with_runtime_for_pipeline` are called by this unit's production code and stay.

Approved on 2026-12-03 (“Aprovo A”).

## L3 package B (2026-12-04)

`ordered_blocks` (`03_infra/src/pipeline/context_stabilization.rs:210`) and
`ordered_body_blocks` (`:217–649`) moved without logic changes to
`00_nucleo/prompts/core/compiler/realize/context_order.md`, with the
`ordered_blocks_tests` module (`:652–738`) and
`batch_g_generic_order_recognizes_bare_and_located_source_producers` (`:3493`).
`readiness_physical_eligibility_is_reached_nominal_content` (`:4161`) moved to
`00_nucleo/prompts/core/compiler/realize/physical_content.md`. Line numbers refer
to commit `43856f275`. This unit imports `collect_context_blocks`,
`ordered_blocks`, `substitute_context_blocks` and `physical_content` from L1;
tests that need `SystemWorld`, Source loading or the Session stay here.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package B, moving content-tree interpretation to L1 owners.

## Provisional context execution parity (2026-12-07)

Measured at base `1417721e0` (clean tree) with the release binary built from
it and the pinned vanilla oracle, using the upstream test preamble
(`#set page(width: 120pt, height: auto, margin: 10pt)`):
`#context { let y = here().position().y; if y != 10pt { panic(repr(y)) } }`
and a `counter("x")` updated by `2` and `n => n + 2` then checked for `(4,)`
compile in vanilla; Crystalline failed with `panicked with: 0pt` and
`panicked with: (2,)`. The non-failing forms (`#context here().position().y`,
`#context c.get()`) already gave the final values.

Vanilla mechanism (language-level): a show-rule failure, including a context
block, is delayed and replaced by empty content
(`lab/typst-original/crates/typst-realize/src/lib.rs:396–402`,
`typst-library/src/engine.rs:39–49`). Each introspection iteration writes into
its own subsink, merged only for the iteration that stabilizes or exhausts the
budget (`crates/typst/src/lib.rs:147–184`); only then are delayed errors
promoted (`lib.rs:188–192`). An error of a non-final iteration is discarded.

Crystalline mechanism before this change: discovery executes each root once
against the pre-layout introspector (`03_infra/src/pipeline/context_stabilization.rs:689`).
Without filtered-counter, reference-supplement, HTML-position or physical
selection, `prepare_with_paragraph_session` returned the discovery errors
directly (`:1378–1394`), so a failure computed from provisional values (no
positions, unfolded function updates) became final; the legacy relayout loop
that reexecutes successful bodies with positions was never reached.

What must hold:

- A paginated producer (session and producer target Paged, not a bundle, not a
  legacy certificate execution) whose execution fails after it reached at
  least one recorded context read is selected (`:654–679`). Selection then
  follows the existing protocol: discovery is discarded, attempts start from
  I0, failed bodies contribute only their marker, and the recorded reads up to
  the failure are validated against each complete candidate.
- A failure that persists in the validated (or terminal) candidate is returned
  with its original message, span and trace; the five-attempt budget, error
  precedence and `contextual stability could not be verified` stay unchanged.
- A failure reached before any read keeps the ordinary legacy treatment: the
  sentence "A failure before demand retains ordinary legacy treatment." of the
  Owned contract is unchanged; this section adds that a failure after demand
  is a selection, not legacy treatment.
- HTML, bundle and legacy-certificate sessions keep their current selection.

Approved on 2026-12-07 (“Aprovar e seguir”): vanilla-parity correction of context re-execution without a pipeline phase change.

## Implicit show-rule context (2026-12-07)

Measurement and decision are recorded in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (same section): vanilla applies a show function with its element's location and styles (`lab/typst-original/crates/typst-realize/src/lib.rs:380`); at base `70774bc1b` Tekt failed with `can only be used when context is known` (`01_core/src/compiler/eval/rules/apply.rs:748`).

This session receives a located show function that demands introspection as an ordinary `ContextBlock` producer, captured like an explicit `context` block. Its closure sets the element's Location as current location. Selection, discovery, replay, the five-attempt budget, warning publication and the terminal error rules stay unchanged; no session code changes. Measured at base: discovery executes every root (`03_infra/src/pipeline/context_stabilization.rs:689`), and a failure after a recorded read is selected (`:654`). A persisting failure therefore keeps its message and span.

Tests (RED at base, GREEN after): `show_rule_demanding_introspection_runs_with_its_element_context` (counter, `here`, `query`, `locate`, a returned `it`, a label field), `show_rule_failure_after_implicit_demand_keeps_its_error` and `show_rule_counter_without_context_displays_each_heading_number` (probe text `A 1. B 2.`).

Provenance: base commit `70774bc1b5479bc71d4e7083cd8120093789c2b1` (clean tree), release product binary SHA-256 `4c9f4eef61c449fc93b4140ad2dbb2a7c29ef12b64949c2610d65757c9e10197`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary SHA-256 `6166f5e60f0be04dbe9f4b66b746eaa5cb6b2a70ff6504a520512922236feb93`; pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Aprovar e seguir”): pipeline phase change approved under ADR-0127 — show-rule functions that demand introspection run as context producers.

## Context reuse convergence parity (2026-12-09)

Measurement at base `b2727bb0e` (release binary SHA-256 `09e4cfc3966b082884b48a55b0aa604431ec6d9e453579f622d4bc80b7ec7b27`) against the pinned vanilla:

- A `context` value placed several times shares one producer id. `Session::new` (`03_infra/src/pipeline/context_stabilization.rs:222`) received `None` from `ordered_blocks` and marked the session impossible, so `layout/flow/place.typ:place-float-counter` and `model/figure.typ:issue-4966-figure-float-counter` failed with “contextual stability could not be verified”, and the legacy path printed `7 7 7` for `#cd #c.update(5) #cd #c.update(7) #cd` (vanilla `0 5 7`). A producer that returns a reused context value repeats the same id inside its result (`:638`).
- The validation loop skipped every unselected producer (`:1220`). In `layout/measure.typ:measure-counter` the outer context reads `measure(it)` of an inner context whose counter only changes after the selected producer runs; the outer producer, unselected, kept its first result and the test failed with `Assertion failed: 0pt != 42pt`.
- Vanilla lays out the whole document again until the introspection constraint validates, up to five iterations (`lab/typst-original/crates/typst/src/lib.rs:140–182`); every context is evaluated again in each iteration, and each placement is its own element (`crates/typst-realize/src/lib.rs:353–418`).

What must hold:

- When `ordered_blocks` rejects the origin, `Session::new` asks `context_order::distinguish_repeated_blocks` for a rewrite with ids above every carried id. If the rewritten origin orders and `repeated_block_locations` finds a location for every placement, the session uses it, and the introspector it was given is copied once with `context_block_locations` extended by those locations. A placement without a recorded location (measured: a context value reused in a math attachment, `math/interactions.typ:math-text-size`, lost its attachment content) keeps the original origin. Otherwise the origin, the introspector and the impossible result are unchanged. The legacy fallback keeps its behaviour for every id that is still repeated.
- Every producer result passes through `distinguish_repeated_blocks_in` inside the occurrence-arena evaluation, after `realize_table_insertions`, so repeated placements in a result receive ids from its own occurrence slots.
- In a paged, non-bundle session, the validation loop checks each unselected paged producer that has an execution. When its recorded Location differs from the candidate's `context_block_locations` entry, or `context_reads_valid_for` reports its recorded reads invalid on the candidate, the producer becomes selected and invalidated and the candidate is not valid. HTML and bundle sessions keep the existing skip.

This refines three existing sentences. “Actual duplicate IDs still make ordered topology impossible. The unselected legacy fallback retains first-ID order plus last-collected Arc/chain, one initial execution per ID, and its existing error/warning policy.” now applies only after the rewrite has failed, which includes every collision of distinct producers on one id (the existing `batch_g_legacy_duplicate_keeps_first_id_order_last_payload_chain_and_single_execution` and `batch_g_source_root_legacy_fallback_keeps_reverse_member_and_last_payload` pass unchanged). “Static evidence: the current Session selection originally targeted filtered counter/reference/HTML reads; the validation loop skips unselected producers.” no longer holds for paged sessions. “Select by an actually reached observation.” (ADR-0072) still holds: the new selections come from reads that the unselected execution actually recorded. The five-attempt budget, the terminal error for an unproven stability, error precedence and warning publication are unchanged.

Tests (RED at base, GREEN after; the base CLI gives `7 7 7`, the stability error, the stability error and `0pt` for the first three programs): `reused_context_value_runs_at_each_placement`, `reused_context_value_in_selected_figure_counter_generation`, `measured_context_reads_its_first_placement_after_the_producer_is_revalidated`. `aligned_running_footer_displays_the_page_numbering_of_its_page` covers `introspection/counter.typ:counter-display-matching-numbering-page`, whose causes belong to `00_nucleo/prompts/core/compiler/layout/placement.md` and `00_nucleo/prompts/core/compiler/stdlib/counter/display.md` (same section); at base it fails with “page running source plan could not be verified”.

Not closed: `layout/measure.typ:measure-counter-multiple-times` still fails with “array is empty”. Its contexts produce grid cells. The grid layout records positions for locatables inside those cells (five in the measured run) that the pagination-stability coverage check cannot match, so the session cannot prove stability. Those positions are recorded by the grid layout owners, outside this package.

Provenance: base commit `b2727bb0e4b0e361c6a147f2f7d7a7c0d5dae7ec` (only the files of this package changed, listed by `git diff HEAD --stat`); after: release binary SHA-256 `45247bb62c1748d2f82d3ec43e9a406b25b4efc250b693ebc3c1fe1c8ecb57ac` built from the uncommitted working tree of this package; pinned vanilla `lab/typst-original/target/release/typst`. Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-09 (“Contexto ADR-0072”): vanilla-parity correction of context convergence without a pipeline phase change; reviewed and approved by the user on 2026-12-09 (“Aprovar e commitar”).

## Codex numeral systems in numbering (2026-12-09)

**Measurement.** Base `d2d55ce89` against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), 2026-12-10 UTC; after: the uncommitted working tree of this package. The Hebrew-zero warning these tests retain is now the keyed `NumeralSystemCannotRepresentZero` with the system name, with the same vanilla text.

**What must hold.** The tests compare the retained warning with `NumeralSystemCannotRepresentZero(hebrew)`; the warning-retention contracts are unchanged.

Approved on 2026-12-09 (“Liberar numbering”): numbering uses the codex numeral systems through the existing codex dependency; reviewed and approved by the user on 2026-12-10 (“Aprovar e commitar”).

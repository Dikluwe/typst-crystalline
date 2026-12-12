# L0 — compiler/layout/realized
Hash do Código: 2687ed07


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/realized.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42
- 00_nucleo/prompts/_nuclei/layout/position-frame-carriers.toml sha256:1f0c020521a9654478f7ba3325005ba621fe5f26b307b56dc49e8c526fceb59f


## Evidence before specification

The memoization binary backtrace (SHA-256 `70bb22e90f7b0fa1a660de1c8f0df0a89f8ebb6ddd82a77fd4794f753ebb07f5`) showed two initial-introspection calls from layout_content_once while emitting a transformed Heading. `01_core/src/compiler/layout/mod.rs:1163–1179` rebuilt each Realized origin's index to extract Locations, although approved realization often already supplies Located origins. Probe/RED state: `lab/results/construction/diagnostics/reuso-sem-transformacao-2026-10-05/`; preserve raw backtrace in receipt. This supports investigating redundant work, not an unmeasured gain.

`Equation-where-2026-10-06/delivered.json.gz`, historical pin 9f2b6e871 with binaries/HEAD/diff/UTC, shows show-block emitting 𝑎 DISPLAY on one Tekt line versus DISPLAY on its own vanilla line. Filter/product match but block boundary is lost. `layout/mod.rs:1172–1175` emits Realized visual without origin; `paragraph.rs:114–130` already gives a text segment its own boundary.

`lab/results/construction/diagnostics/table-origens-d08b3c2-2026-10-07/baseline.json.gz` records HEAD/working tree/UTC/sources/argv/binaries at historical pin `9f2b6e8715237cb086899a42873660fe744622e8`. This unit has transparent ShowRecipe/Located/Realized operations; Source must not leak as an observable element. Human approval `confirmo` was received 2026-10-07; contract: `lab/history/construction/records/00_nucleo/materialization/table-origens-d08b3c2-2026-10-07/contract.md`. regressions/equation show-block refutes treating Source as an unknown textual product.

`box-contexto-2026-10-14/probe.json.gz`preserves sources/binaries/HEAD/working tree/UTC: Box, inset2pt, prefix and nesting publish (0,0) despite displaced paint. The direct-context baseline difference is separate; do not copy vanilla merely because it differs. `mod.rs:1131-1148/1180-1200` writes local points to runtime.positions; Box groups its body in another coordinate system; `finish.rs:295-302` seals the map without recomposing those points. Realized writes through or_insert; labels have a parallel map. HTML already carries private markers through the frame at `html_frame.rs:30-199`. Preserve single-pass registration and per-sub-store sealing under ADR-0073/0074 position/hybrid-model sections; do not adopt vanilla global introspection. Inspection of coordinates and its owners found absolute uses in Grid and explicitly local uses in Place/Box; nucleus qualification preserves both and requires page transformation without doubled origin. Earlier snapshot: `posicoes-compostas-2026-10-14/before.json.gz`. Geometry/identity are observables; carrier/index are mechanics.

V17 T159 is at `01_core/src/compiler/layout/realized.rs:41`. Sources/L0 were read first; SHA-256, HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC/status/git diff HEAD --stat are in `lab/results/construction/diagnostics/tekt-guards-2026-10-16/before.json.gz`. Hash-reconfirmed inventory has 28 guards across 21 owners; pinned CI requires splitting or moving conditions into bodies. This is Rust structure, proving neither functional defect, AI readability nor upstream intent.

`lab/results/construction/diagnostics/tekt-v16-introspect-origins-2026-10-16/before.json.gz` preserves that HEAD, uncommitted tree/UTC/status/diffstat/full sources/hashes. Value has 39 variants, Content 120. `eval/mod.rs:956` has latent None fallback T027; `layout/realized.rs:14–45` implicit predicate/other binding T158/T160, and`:77–130` if-let chains with implicit false. `extract_payload.rs:18–98` dispatches without Source normalization; `locatable.rs:21` classifies Source by body. Pinned content/source-origin requires transparency/single occurrence; Source(Heading)→None and Located(Source(Heading)) losing preparedness are inferences requiring preimplementation RED. `entities/content/traversal.rs:79` map_content already treats Source transparently. These facts establish no upstream intent/new vanilla parity.

Pretest complement: needs_fresh_index must normalize Source through existing source_body. Corrected extraction must not fast-path Located(Source(Outline/Bibliography/Ref/Dynamic/Document/Asset)); missing Source payload had masked absent normalization. The special-class-with-Source test must be RED first.

preview-architecture.log and flattening-before.json.gz preserve initial state/HEAD/tree/UTC and sole new V20 at realized.rs:155, depth 3 in other @ (nominal group). This refutes extra capture syntax while retaining the evolution barrier.

`lab/results/construction/diagnostics/tekt-v16-introspect-walk-2026-10-16/before.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/UTC/exact diffstat/sources/hashes/binaries. Earlier CLI measurement-before.json/measurement-fields-before.json against historical pin `9f2b6e8715237cb086899a42873660fe744622e8`: direct entry once, synthesized once, mixed twice; Tekt direct query 0 versus 1, mixed 1 versus 2, direct body() fails `cannot outline heading`. `entities/elements/outline_entry.rs:61` body accepts only bare Heading;`:99` supplies NativeElement; `introspect/extract_payload.rs:148` drops OutlineEntry; `walk.rs:805` treats entry terminal; `outline_entries.rs:38–61` synthesizes after walk. Generic map_content visits semantic element/fill (`traversal.rs:221`); `realized.rs:139–281` uses it to certify origins, motivating a referenced Located Heading test distinct from rendered descent. Pinned upstream `outline.rs:472–481` declares OutlineEntry Locatable. These measure language semantics/morphology/errors, not Rust/bytes/PDF/mechanics equality. Wrong query/fields/body, phantom headings, duplication or synthesis/order/label regression refute correction.

## Exclusive ownership and current contract

Own static descendant free-function logic for registering consumed Realized origin anchors and emitting their visual. The hub delegates; state remains in Layouter and Location/Locator/Content identity in existing owners. No trait/vtable/new public field/external API, global cache, I/O, clock or unsafe.

Collect explicit Locations through existing traversal, including nested Realized origins. Certify collection only when every locatable is prepared, delegating classification to extract_payload rather than duplicating it. Located without payload retains fallback; traversal error invalidates proof and requires prior path. No visual equality/hash or raw address keys. Without completeness proof, rebuild origin through introspect_with_introspector and read elements keys as before; with proof, use collected Locations without store reconstruction. Register at visual-product entry with same page/cursor, Locator observe and positions.entry.or_insert. Preserve prior anchors/descendants/aliases/IDs; emit no origin and allocate no new ID.

Normalize Source through source_body before needs_fresh_index. The current true classes are Outline/Bibliography/Ref/Dynamic/Document/Asset and OutlineEntry; every other variant is an explicit nominal false group. OutlineEntry's later correction supersedes only this owner's prior pending qualification: walk is terminal for entry while map_content visits semantic element. A referenced Heading Location must not count as rendered origin, nor a bare entry as prepared. Preserve all six original special classes and Source normalization. Special/unprepared input retains fresh-index fallback, including immediate Located bodies.

prepared_locations retains Located/Realized arms, order/effects; the nominal complement uses existing node without additional capture. Delegate extract_payload. Merge visitor catchall and decide needs_fresh_index || extract_payload.is_some in the body, retaining short-circuit, complete=false and no improper collection. The later flat refinement supersedes other @ capture: enumerate nominal alternatives flat and alpha-rename needs_fresh_index(other)/extract_payload(other) to node; no helper, discarded variant or changed short-circuit. V19 may remain informative; V20 must not increase.

block_equation_origin/textual_product use complete nominal matches instead of implicit-false if-let/matches, preserving exact classes/recursion: Source normalized by source_body; Realized unwrapped only for equation origin, never within textual certificate; Sequence uses all. Empty/spaces are textual but emission still requires nonempty plain_text. No new Source callback: map_content already handles it. With corrected extractor, Located(Source(Heading)) qualifies with the same Location; exterior Source and Realized original create no duplicate visits/Locations. Do not change registration/point/page/order/IDs/pipeline/carriers.

If origin is Equation block:true and visual is certified nonempty textual content (Text, Empty, spaces, Linebreak, Sequence, Styled, Strong/Emph and Located/ShowRecipe wrappers, transparently through Source), maintain paragraph boundaries before/after visual via `00_nucleo/prompts/core/compiler/layout/paragraph.md`. Register anchor after closing preceding line. No new Content/Location, original emission or recipe replay; intact Equation is not reinterpreted as text. Other origins/uncertified visuals retain fallback. Nested Realized visual, isolated Empty and space-only content do not qualify, avoiding certified removal/double boundaries. Preserve target/equation phase.

For every origin, use position registration only-if-absent: do not create a new capture or overwrite existing registration. Position helper transports captured point without replaying origin. Preserve collection/observe algorithm and causal effects.

## Acceptance and limits

Internal extraction/optimization/parity/maintenance follows continuous flow under ADR-0127 in the same phase/facade signature, with no new public API/field/trait/default/compatibility. L0 precedes code and restricted resealing. Nominal identical consequences share bodies with informative V19, not global suppression or duplicated bodies; structural barriers imply neither every fallback defective nor every alternative executed.

RED→GREEN proves prepared-origin anchoring without an introspection walk. Cover prepared descendants and non-Located fallback; revalidate labels/counters/context/outlines/bibliography/targets/geometry. Timings/call counts require HEAD/working tree/binaries/sources/timestamps, and absent gain must be reported. Textual block-Equation correction needs RED→GREEN, retained out-of-scope fallback, build/lint and new bilateral measurement. Source-origin tests/C2/C/macro collections/builds/lineage are required before certification.

Position controls require RED→GREEN for coordinates/no fictitious paint/height/identity/order/visual clones/rollback; revalidate HTML/geometry/context/queries/full suite. V17 controls run existing functional expectations before code; actual RED 28 warnings, GREEN zero V17. No helper hiding conjunction, suppression or linter change; check success/fallback/error/short-circuit/effects. Revalidate full build/workspace suite, Clippy all-targets warnings/unfulfilled expectations as errors, fmt, strict Rustdoc, strict/reverse V1/V5/V15/V26 lineage and SARIF without new warnings, under 12GiB/zero swap/one job. Claim no global gain/parity without separate measurement.

Write colocated Source producer/nonproducer, Located/Source, no-duplicate collection, fallback and predicate tests; establish Source transparency RED first. Existing preservation/single_evaluation_ controls pass before/after. Separate real-workspace Value/Content sentinel copies require E0004 at six selected points after correction, preserving prior absence/other errors/sources. Reseal edited pairs only; SARIF removes only selected V16, preserves other diagnostics and allows only prescribed equivalent V19. Heavy commands sequential under 12GiB/zero swap/one Cargo job. Origin cleanup alone does not close the overall objective.

OutlineEntry tests cover bare entry with Located element, Located entry, Source and Realized: no fast-path certification; fallback retains causal index without new product IDs. Preserve previous CLI measurements and expectations; repeat direct/synthesized/mixed fixtures with body() and field access at language level, never PDF bytes. Separate Content sentinel real-workspace copy adds E0004 at six W1–W6 points after, not before, without other errors; preserve logs/inputs. Reseal only five affected pairs after valid V15/V26. Require workspace build/fmt/Clippy all-targets -D warnings/-D unfulfilled_lint_expectations, Rustdoc -D warnings, full suite, strict/reverse lineage, diff-check and differential SARIF: six V16 removed 239→233, six new informative V19; extractor complement loses one alternative and both needs_fresh_index groups move OutlineEntry false→true. No new V20 or unrelated diagnostic change after line-shift mapping. V19 records uniform consequences, not per-alternative execution. No suppression/global configuration, publish/commit/push; record state/UTC/hashes. Other V16 leave the overall objective open.


## Approved physical page occurrence protocol

### Evidence before decision

At baseline HEAD `63b7b96b99109b61655b373dc0d248beb7838f86`, the complete source/owner snapshot and applicable ADRs are retained in `lab/results/set-page-header-2026-10-21/agents/core/source-evidence.json.gz` and its supplement. `baseline-parity/receipt.json` there binds current-pin physical query/state/counter/page observations and inert overwritten templates. `ambient-baseline/receipt.json` refutes freezing creation10pt styles: insertion uses actual page20/30pt ambient style. These are language observations; the source plan, packet transcript and rollback representation are mechanics. The exact five facades, opaque types and Paged discovery/realization/source-construction phase were explicitly approved in `lab/results/set-page-header-2026-10-21/review.md` (SHA-256 `cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039`), recorded in `lab/results/set-page-header-implementation-2026-10-21/approval.json`. Only conflicting no-new-phase clauses for this exact protocol are superseded; legacy signatures/defaults and unrelated limits remain.

### Exclusive protocol responsibility

For a planned source, register original anchors and original semantic packet phases from the exact RealizedOriginal source subtree without emitting or executing it, preserving actual Locations and source ownership. Emit the visual through RealizedVisual typed route and retain block-equation paragraph boundaries. Do not reconstruct an unprepared original through a second semantic index in this planned path; legacy unplanned fallback remains unchanged. The source plan and accepted trace own semantic membership independently of the original-anchor position registration.

## Approved batch E integration

Measurement: pre-E inputs and bilateral reflection in
`lab/results/symbol-identity-2026-10-23/{baseline.json,before/receipt.json,additional/receipt.json}`.
The owner approved the native Symbol declaration on 2026-10-23.
Apply the pinned Symbol claims in this consumer’s existing exhaustive projections and match arms.
Preserve the existing unit responsibility and all other variants/effects; no public contract beyond the approved Content addition or phase move.

## Stack child origin transport (2026-10-27)

Measurement before decision: `lab/results/construction/diagnostics/stack-image-flow-fix-2026-10-27/effects-candidate/context-binding.json` records the twentieth child with metadata location page 2, but both captured `here().page()` and the retained Here Location page 1; vanilla reports page 2 for all three. `page_running_requests.rs:990-1003` and `realized.rs:285-307` register descendant original identities only when absent. Ancestor registration can therefore prevent a local child carrier from being captured. This is observable location semantics, not a requirement to imitate vanilla mechanics.

Decision (ADR-0127 continuous flow): while entering the existing private Stack subframe, recapture the child's already-authorized original identities at the local origin, before dispatch. Reuse the selected source-plan traversal, operational/pruned/ref predicates and existing marker protocol; this anchoring mode must not admit source events a second time or execute callbacks. Without a plan, reuse the existing original-location collection, without introducing a new allocator/identity rule. Ordinary original registration remains only-if-absent. Later explicit placements remain authoritative and nested Stack frames repeat the same local transport. Geometry and semantic event ordering remain separate. No public contract, phase, global dispatcher or Context solver changes.

Acceptance: an ancestor-pre-registered realized child origin must follow that child's transported frame onto page 2; source-level stored Here Location, captured page integer and metadata Location must all match vanilla. Counter/footer source ordering and all current context stability gates remain mandatory.

The second candidate refutes eager observation of every descendant: `effects-candidate2/binding.json` in the same diagnostic records rotated Metadata/Here positions after the preliminary reanchor advanced the Locator for unvisited visual nodes. Local recapture must neither observe/allocate locations nor create an absent runtime position. It only attaches a local carrier to identities already admitted by an ancestor. Existing normal traversal remains the sole first admission/allocator authority. Preserve the failing candidate and add a RED test asserting that recapture leaves the Locator seed and unvisited membership unchanged.

Integrated `pipeline-red.log` proves the fallback's fresh child-local index wrongly relocates global identities0/1 to the final child. In recapture policy only, retain explicit prepared identities and never synthesize a fresh local introspector when preparation is incomplete; ordinary only-if-absent registration keeps its original fallback. Bare contextual markers retain their existing normal first-admission traversal. This removes the demonstrated alias collision without a new identity lookup/allocator.

## Locatable elements parity (2026-12-04)

See the measurement and evidence in
`00_nucleo/prompts/core/compiler/introspect/locatable.md` (same section).

Evidence: `register_origins` observes every key of a fresh introspection of
an original (`realized.rs:319`); a derived Location from `1 << 63` would move
the layout Locator into that band.

Decided behavior: the fallback collection skips derived occurrences
(`introspect::walk::is_derived_occurrence`). Ordinary origins are unchanged.

Approved on 2026-12-04 (“Sim, corrija”): vanilla-parity correction of locatable elements.

## Introspection locate/query/tags parity (2026-12-08)

Provenance: base binary from clean HEAD `a2449c152` (SHA-256 prefix `d701621ae4ddfc3d`), candidate from the uncommitted working tree (`01_core/src/compiler/introspect/{parent_index,walk}.rs`, `01_core/src/compiler/layout/{block,cursor,finish,mod,pagebreak,position_marker,realized,references}.rs`), pinned vanilla `lab/typst-original/target/release/typst` (prefix `e36333ee02be2066`), measured 2026-12-08 with the suite preamble (120pt page, 10pt margin, 10pt text). Vanilla keeps flow-level tags pending and flushes them before the next frame, after the spacing that precedes it (`lab/typst-original/crates/typst-layout/src/flow/distribute.rs:199-209`, `:663-667`); at the end of the flow it flushes them after trailing weak spacing has been trimmed (`distribute.rs:590-594`, `:298-313`). Tags inside a line sit at its baseline (`typst-layout/src/inline/line.rs:633-636`, `:696`). Measured: a context between paragraphs (`A`, parbreak, `#context here()`, `B`) was registered by `realized.rs:316-320` at the next baseline (base 35.16pt, vanilla 28.58pt).

What must hold: `register_origins_with_policy` takes its point from the private `flow_tag_point`, which equals the raw cursor inside lines and sub-frames.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of introspection without a pipeline phase change.

## Origins continue the document's locations (2026-12-11)

Approved on 2026-12-11 (“Aprovo”): vanilla-parity correction of introspection under show rules.

Approved on 2026-12-11 (“Sim, commitar”): the bibliography case below.

**Measurement.** In `00_nucleo/prompts/core/compiler/introspect/walk.md` (sections “Shown elements introspect only their product” and “Shown bibliography counts once”). The fallback of `register_origins_with_policy` introspected an unprepared original with a new locator, children included, numbering them from the highest fixed location of the original. The index of the document holds only the root of that original, so the fallback recorded positions for occurrences that the document does not have, at locations that belong to other elements. With `@bb` and `#show bibliography: it => it` it recorded a title position at location 2, while the introspection of the document had already used that step.

**What must hold.** The fallback walks a `Realized` with the original and an empty visual, starting at the checkpoint of the layouter's locator and with its style chain. The registered origins are then the ones that the introspection of the document registers for the same original. A footnote whose product holds a copy of the note registers only its own location, because the copy brings the body: with `#show footnote: it => it`, a heading reference and `a#footnote[*x*]` the base failed with `contextual stability could not be verified`. Prepared origins and the exclusion of derived occurrences are unchanged. This supersedes the use of `introspect_with_introspector` in this unit.

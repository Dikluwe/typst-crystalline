# L0 — Page configuration adapter
Hash do Código: 798abef8

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/footnote-entry-settings.toml sha256:69e358bd5dd06f821f96981bef9ab5c6b6d35b3bc592d2ee41d9f7ecf767698a
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/set_page.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130, ADR-0131.

## Evidence before specification

The historical construction specification measured `01_core/src/compiler/eval/rules.rs:743-779`: page read width/height/margin/numbering but ignored columns; `layout/mod.rs:858-860` delegated SetPage to an adapter updating those fields; `entities/layout_types.rs:433-449` had no PageConfig.columns; `layout/columns.rs:59-161` rendered real side-by-side columns split by Colbreak; `eval/mod.rs:407-566` built Sequence with SetPage followed by sibling content. The original construction interface examples and test scaffolding are preserved in `lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/compiler/layout/set_page.md`.

The historical footnote correction distinguishes explicit columns() from page(columns:). Source documentation at historical ratified snapshot `e0e8ca4d`, `crates/typst-library/src/layout/columns.rs:28-35`, also published at `typst.app/docs/reference/layout/columns/#page-level`, says page-level columns avoid an enclosing layout container and therefore keep pagebreaks, footnotes and line numbers working as expected. This supports the distinction and rationale for page_columns, but does not specify exact explicit-container footnote geometry. The claim that explicit columns() stacks notes at the container end in the left column remains an inference without a recorded direct bilateral measurement; direct measurement of both forms against the ratified reference could refute it. See `00_nucleo/prompts/core/entities/elements/columns.md` for the same qualification. These historical snapshots do not certify the current pinned reference without new measurement.

Consolidation source inspection found the current exclusive consumer at `01_core/src/compiler/layout/set_page.rs:17-139` accepts `&SetPageDelta`, not the historical independent parameter list. It folds paper/flip/binding/dimensions/margins through page_geometry, plus numbering/alignment/marginals/supplement/columns/bleed/fill/canvas. On changed configuration it flushes and opens a page if material exists, then installs configuration/region dimensions and margins. Initial-baseline-pending uses margin.top only; otherwise current text_edges supplies top. `entities/content.rs:169-183,684` has SetPageDelta.columns: Option<usize> and SetPage(Arc<SetPageDelta>); `entities/layout_types.rs:803` has PageConfig.columns; `eval/mod.rs:934` applies wrap_page_columns. This inspection establishes observed current code, not upstream intent, new parity or authorization to discard conflicting historical requirements.

## Exclusive ownership and adapter contract

This prompt owns only `01_core/src/compiler/layout/set_page.rs`, layer L1. Architecture: ADR-0107/0108/0109/0127/0129/0130/0131 and the graded-scope principle cited historically as ADR-0054. Shared public entities, eval and tests have their own owners; this contract does not authorize their reimplementation under a shared prompt.

Apply supplied typed page-configuration deltas through the existing static adapter. Propagate columns to PageConfig and mark change when it differs. Reuse the existing real-column consumer rather than recreating column mechanics. Preserve the page-level versus explicit-container distinction: the synthetic ColumnsElem emitted by wrap_page_columns carries page_columns:true. The original broad equivalence claim applies only to real N-column content/colbreak behavior, not to identical footnote placement.

The observed current adapter also preserves existing geometry-helper delegation, lexical direction resolution, independent optional marginal/numbering/supplement/bleed/fill/canvas updates and auto-margin refresh. State synchronization follows the existing region width/height/cursor/line-start boundary. Do not add I/O, callbacks or a new column algorithm.

## Cross-owner boundary requirements retained from construction

`00_nucleo/prompts/core/entities/content.md` owns the public content/delta representation; `00_nucleo/prompts/core/entities/layout_types.md` owns PageConfig. Historical columns:Option<usize> requirements remain: None represents absence/clear behavior, default None, and Some(0) must not be produced by validated eval. Historical struct-shaped SetPage and PageConfig snippets are archival examples, not instructions to regress the current delta/Arc or other existing fields.

`00_nucleo/prompts/core/compiler/eval/rules.md` owns page argument handling: the historical specification requires Int(n>=1)→Some(n as usize), Int(n<1)→`columns must be at least 1`, None→None, and other types ignored under the existing inherited/ignore behavior. Preserve that requirement as a boundary criterion rather than silently inventing a new validation policy here.

`00_nucleo/prompts/core/entities/content.md` and `00_nucleo/prompts/core/compiler/eval/mod.md` own the pure wrap_page_columns transformation and its invocation. Recursively traverse Content. In a Sequence at any level, each SetPage with columns:Some(n) groups subsequent siblings until another SetPage (with/without columns), Pagebreak or Sequence end into Columns with count n and Sequence body. Keep original SetPage immediately before Columns so configuration is installed before consumption. Recurse into produced body for nested set-pages and ordinary containers. A single body bridges bodyless set-rule to the existing column consumer with limited scope; the transformation remains pure L1. It wraps the remainder of lexical scope, not each physical page.

The eval invocation is after run_pass(true), before module.set_content(rendered_content), and affects rendered_content only. Historical rationale: original_content serves TagIntrospector locatable elements; SetPage is not locatable and Columns is not expected to change heading/label location observables. This is an explicit inference/limit: revise the alignment decision if discrepant introspection is measured, rather than assuming a second transformation already occurs.

## Explicit unresolved conflicts and scope

The original adapter requirement said not to force a fresh page solely for columns changes; its certified case was a top-of-document set on an already-empty page. Current source marks differing columns changed and takes the same nonempty-page transition path as other changed configuration. No explicit superseding decision was found in this owner. Preserve this as an unresolved columns-only transition contract conflict; inspection alone does not settle it or authorize a behavior change.

The historical cursor requirement used margin + FontMetrics::cap_height(style.size), explicitly excluding ascender. Current source instead defers pending baseline to later effective-font admission and otherwise uses active text_edges. This is another explicit unresolved historical-versus-current contract conflict; do not reinstate cap-height, add top twice or certify one formula solely from source. General baseline ownership remains `00_nucleo/prompts/core/compiler/layout/mod.md` and relevant text-baseline owners; a substantive resolution needs evidence before decision.

Mid-document real pagination when page columns change remains outside the original certified scope; another SetPage/Pagebreak terminates lexical grouping. page(gutter:...) is out of scope. Explicit columns:none clearing was declared supported, not future work. The inferred exact explicit-container footnote layout and rendered/original-content location alignment remain qualified as above.

## Acceptance and provenance

`00_nucleo/prompts/core/compiler/layout/tests.md` owns integration tests. Preserve an eval→layout source case `#set page(columns: 2)` followed by A, colbreak(), B: A/B must have distinct x positions, or use equivalent direct Content construction if E2E is too costly. Preserve the source test identifier p537b_set_page_columns_produz_colunas_reais and its archival scaffold without treating it as this owner's test-file ownership.

For page-level per-column footnotes, construct SetPage(columns:Some(2)), Hello/Nota A/world., colbreak(false), Goodbye/Nota B/moon., transform/evaluate, and check distinct note x positions and y near each column bottom under the established p537_footnotes_columns_colbreak_posicionam_por_coluna criterion. Keep regression controls p537_footnotes_columns_colbreak_posicionam_por_coluna and p220_colbreak_dentro_columns_separa_colunas_reais unchanged. Reject page(columns:0) with exact `columns must be at least 1`; page(columns:-1) errors.

Require clean cargo test --workspace and crystalline-lint, valid @prompt/@prompt-hash lineage in every affected owner and retained report `lab/results/construction/diagnostics/paridade-producao-p537b.md`. Historical tests/report paths and identifiers are provenance, not execution-step organization in the active owner. These acceptance obligations do not close the explicit conflicts or scope exclusions above.


## Approved physical page occurrence protocol

### Evidence before decision

At baseline HEAD `63b7b96b99109b61655b373dc0d248beb7838f86`, the complete source/owner snapshot and applicable ADRs are retained in `lab/results/set-page-header-2026-10-21/agents/core/source-evidence.json.gz` and its supplement. `baseline-parity/receipt.json` there binds current-pin physical query/state/counter/page observations and inert overwritten templates. `ambient-baseline/receipt.json` refutes freezing creation10pt styles: insertion uses actual page20/30pt ambient style. These are language observations; the source plan, packet transcript and rollback representation are mechanics. The exact five facades, opaque types and Paged discovery/realization/source-construction phase were explicitly approved in `lab/results/set-page-header-2026-10-21/review.md` (SHA-256 `cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039`), recorded in `lab/results/set-page-header-implementation-2026-10-21/approval.json`. Only conflicting no-new-phase clauses for this exact protocol are superseded; legacy signatures/defaults and unrelated limits remain.

### Exclusive protocol responsibility

Update private selected-slot source bindings in parallel with actual supplied Header/Footer/Background/Foreground deltas. A changed configuration commits preceding material using the previous bindings before installing the new bindings. Clearing/Auto/None replaces the slot without admitting its earlier template; repeated inherited physical insertions obtain separate requests. Preserve actual page-effective ambient frontier provenance rather than creation-time styles. Do not alter the existing columns-only transition or baseline escrow conflicts. No PageConfig/entity public field is added.

### Acceptance and preserved boundaries

Require semantic RED→GREEN for repeated physical header/footer/four-slot order, zero-paint updates, source-derived parents, overwritten inert templates, aliases and physical pages, effective20/30pt ambient plus explicit inner styles, nested PageRun restoration, Context reads, and exact duplicate-label/source diagnostics. Cover speculative suffix rollback, deferred floats/notes, subframes, measurement isolation, complete body/slot coverage, stale/mixed authority and math/par.line coexistence. Do not weaken existing tests, callback budgets, per-store sealing, source morphology, HTML isolation or old public compatibility. No generic painted-frame semantic reconstruction, source re-evaluation, second arena/Context solver, direct Func marginal mode, new default/flag or extra public API is authorized. Every changed descendant retains its own current 1:1 owner and explicit typed route; finite source inventories are not blanket traversal permission. Exhaustive new decisions need actual future-variant barriers, and the complete lineage/Nucleus, build/test/lint/Rustdoc/fmt/Clippy gates remain required without suppressions.


## R12 — genuine SetPage flow boundary

Measurement before decision: `lab/results/construction/diagnostics/footnote-entries-r12-2026-10-24/further-scope/receipt.json` records exact final-first-source inputs, current debug binary, HEAD212 dirty stat and UTC against pinned bd5ebec2 oracle. After a material FIRST note, changing height180→200pt and then entry indent to2em leaves SECOND atx33.97989 in Tekt versus43.329887pt in vanilla. With an inherited2em indent reset to0pt after SetPage, SECOND stays43.32989 rather than24.629885pt. The earlier56 positive controls and complete first workspace validation do not certify this actual boundary. They were preserved under first-scope-attempt before any source mutation. The current consumer:113–117 already owns the genuine new_page transition after material when configuration changes. This is observable shared-flow style scope, not permission to copy upstream mechanics.

Classification: private parity correction under ADR-0127 continuous flow; no public entity/trait/signature/default mode or phase changes. Own only invalidating the existing private shared footnote-entry snapshot after that genuine source-triggered page transition, outside subframes. Initial page configuration transport must retain the already measured common root prefix; automatic pagination and unchanged page configuration do not acquire new behavior. Pending frames keep their original captured settings while the old page is flushed. Never reset counters, source cursors, original note bodies or page-running plans.

Require two new source-bound assertional module RED witnesses for new and inherited entry configurations across this SetPage transition before implementation. Then58 positive PDF/SVG documents per build at unchanged0.001pt, original32 refuters with unrelated outcomes preserved, all R8–R11 and A–H/R1–R7 controls, a new complete workspace/lint/lineage validation on final inputs, resource/stress gates and received evidence preservation. Retain the earlier passing first validation as historical evidence of its own input state only.

## Ratified A/B direction defaults — 2026-11-01

### Measurement and approval before code

Source anchors and runtime counterexamples are preserved in
`lab/results/construction/diagnostics/issue-8990-residuals-2026-10-31/`
before receipts, pinned-documentation.json and gate-default-direction-proposal.md.
Current source/owner bytes, exact concurrent diffstat and UTC are fixed in
`lab/results/construction/diagnostics/issue-8990-ab-2026-11-01/before-state.json`.
The same causal paths still read only explicit text.dir or discard Auto; the
operator delegate does not establish a local mathematical base. Those are
language defaults/semantic bidi inputs; font IDs/IR/byte equality are mechanics.
The human explicitly approved A and B on 2026-11-01, preserved in approval.json,
for proposal SHA-256 a2a9737c7960cb400b2899ac60c3b02e04f0823f6a9cc388ceee385663f214ca.
ADR-0127 default gate is satisfied for this bounded package only.

### Exclusive responsibility

Delegate only the direction input to page_geometry::apply to the paragraph-owned lexical resolver. Preserve all existing geometry formulas, binding/margin field precedence and page effects.

### Acceptance and limits

Require tests first and functional RED before implementation, then GREEN;
measure he/ar/en/absent language, explicit LTR/RTL, Auto reset, inherited
language and scope restoration, geometry/paint and existing RTL #8990 controls.
Keep the six prior physical RTL-Hebrew punctuation negatives separate; this
package does not ratify a new fallback-font policy or general RTL mathematics.
Revalidate core/math/shaper tests, RAM-only build, lint and paired lineage,
with exact source/UTC/diffstat provenance and restricted resealing after a
valid V15/V26 graph. Preserve all concurrent changes and every other owner
responsibility; no commit/push, new public API, Nucleus or phase is authorized.

## Page rules and page breaks inside containers (2026-12-14)

**What must hold.** Inside a container (`Layouter::in_container`), the page set rule reports `PageConfigInContainer` at its source span and changes no page configuration. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/mod.md` (section “Page rules and page breaks inside containers”).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of page rules and page breaks inside containers; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

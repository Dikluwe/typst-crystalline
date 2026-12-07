# L0 — compiler/layout/columns/flow
Hash do Código: 9ab80fd6

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/column-note-regions.toml sha256:ce40781bf12cee5ae49390769448b1ca10968af4eaa5a109399374beab99e619
- 00_nucleo/prompts/_nuclei/layout/link-frame-scopes.toml sha256:91cb1c097fc694c138acf2d044a3fc46dc7c41ec608ac557f086e1dc41ec0f57
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42

## Evidence before specification

At HEAD `f7195cdf6` (clean tree, 2026-09-30), the block is at `01_core/src/compiler/layout/columns.rs:125-191,640-704`. This observation establishes extraction boundaries, not performance or new bilateral parity.

`lab/results/construction/diagnostics/links-paginacao-2026-10-14.md` and receipts under `posicoes-compostas-2026-10-14/automatic-boundary-probes` record source, HEAD/dirty tree/UTC, binaries and vanilla pin. On a 160×40pt page with 10pt margins, ordinary text crosses the break; Link URL, Ref and Ref Page abort with a stale index after buffers are emptied. `references.rs:270` appears in the stack; `link.rs:22-32` uses the same mechanism. `outline.rs:28-50` also saves indices before the body. Clamping an index proves neither prefix/order/fragment/destination preservation nor geometry. The pre-repair snapshot is `lab/results/construction/diagnostics/links-captura-2026-10-14/before.json.gz`. Content, destination, regions and bounds are observables; private boundaries are mechanics.

## Ownership and contract

Layer L1. Sole productive consumer: `01_core/src/compiler/layout/columns/flow.rs`. Own continuous flow and block boundaries between columns, preserving collapse, cursor and pagination coordination. Preserve lexical capture through column transitions performed by `00_nucleo/prompts/core/compiler/layout/columns/transitions.md`; no scope belongs to indices from the previous column.

Preserve public contract, default behavior, pipeline phase, compatibility, purity and static dispatch. Link capture is an internal correction under ADR-0127 with no new API, default or phase.

## Acceptance and limits

The L1 suite, build and crystalline-lint must pass. Separation does not prove a performance gain.

Require RED→GREEN for breaks before/within the body; preserve prefix/suffix, regions, destinations/bounds, rich body/nesting/columns, deferred content and context/rollback, with no private boundaries in output. Revalidate no-break controls, suite, build and lineage.


## Approved physical page occurrence protocol

### Evidence before decision

At baseline HEAD `63b7b96b99109b61655b373dc0d248beb7838f86`, the complete source/owner snapshot and applicable ADRs are retained in `lab/results/set-page-header-2026-10-21/agents/core/source-evidence.json.gz` and its supplement. `baseline-parity/receipt.json` there binds current-pin physical query/state/counter/page observations and inert overwritten templates. `ambient-baseline/receipt.json` refutes freezing creation10pt styles: insertion uses actual page20/30pt ambient style. These are language observations; the source plan, packet transcript and rollback representation are mechanics. The exact five facades, opaque types and Paged discovery/realization/source-construction phase were explicitly approved in `lab/results/set-page-header-2026-10-21/review.md` (SHA-256 `cb4a684b483e7f9f6ac3f7eef52277f7ada405033a24e4e66e55811e93c12039`), recorded in `lab/results/set-page-header-implementation-2026-10-21/approval.json`. Only conflicting no-new-phase clauses for this exact protocol are superseded; legacy signatures/defaults and unrelated limits remain.

### Exclusive protocol responsibility

Continuous planned flow uses the original ColumnsBody source child, while unplanned legacy callers retain their current constructed segment. Explicit colbreak segmentation records original child indices in the same construction pass that clones/pads/merges segments. Generated padding has no source packet. Preserve the original Source/at-most-one-Styled/Sequence spine and emit its source Root/PostChildren phases once around the sibling-region composition. Each actual segment child routes through its original source packet address, not through the index of a generated Sequence. Generated style wrappers keep existing geometry and do not duplicate source facts. The sequence owner supplies an optional exact per-part cursor route without changing grouping, fraction, direction, spacing or strategy.

Retain parallel footnote cursor queues together with the existing body queues at sibling-region entry/exit. Existing packet geometry carriers carry deferred child events to their accepted physical page in the same final projection pass. Do not infer source identity from copies, values, hashes, pointers or Locations, reconstruct global semantics from paint, activate new callback phases or alter any existing column/footnote geometry policy.


## R9 — source page-column admission and drain

Evidence before decision: candidate2 and candidate3 receipts under lab/results/construction/diagnostics/long-footnotes-r9-2026-10-24 preserve exact inputs, dirty stat, UTC and binaries. The first passes40/41; the wider68-case matrix refutes retaining context only at segmented exit: page-columns follows columns/flow.rs:119–126, which closes active columns before terminal draining. cols2-h80-n2 also measures Alpha atx20 versus155.2pt; cols2-h100-n3 unnecessarily defers a fitting whole-three entry. Pinned flow/compose.rs:650–777 measures admission at the source carrier and retains future column regions. These physical positions/pages are language, private state/dispatch is mechanics. This supersedes the refuted column follow-up saved in l0-column-followup.json, whose source changes were withdrawn without changing received code.

Classification: private parity/correctness, ADR-0127 continuous flow; no public field/signature/default/phase/compatibility change.

Exclusive owning obligation: Save/install/restore page_column_notes from the actual ColumnsElem page_columns argument. Only for that scope with a certified pending first note, restore the actual final causal carrier baseline after flush_line (as terminal finish does), flush pending notes and invoke the feature drain while column offsets/widths and original source scope remain active. Close/merge columns only after this finite certified drain; opaque/container paths remain unchanged. Do not materialize source content twice.

Require actual carrier-column RED→GREEN before implementation, the wider68-case PDF/SVG contract at unchanged0.001pt, original R8 and A–H/R1–R7 controls, unchanged effects, resources, full workspace validation, both lineage gates and preservation audits.


## Footnote column and lexical-numbering correction — 2026-11-01

### Measurement before decision

`lab/results/construction/diagnostics/footnote-columns-numbering-2026-11-01/{before.json.gz,baseline-build.json.gz,baseline-tekt.json.gz,baseline-vanilla.json.gz,general-before.json.gz}` binds HEAD3c6b0ce7, uncommitted tree/exact diffstat and source/L0 bytes, UTC, argv and executable SHA. Oracle commit64c5e8c02fe0394d913ead36e42ef8c1334d2107/tree483bd6f1d8ac8810db47b65336d402647955fd17, binary22897f93c7c2c8589cf5913b0ce735f1c01ba711c70f55c7a350f7c4b96c0b34. Global/alias/local set is ignored at the call (H1/ref1 instead of Ha/refa); query numbering field is missing. Short standalone columns already match; long explicit columns use three product pages versus two oracle pages, and Box notes occupy the wrong column while main rows ignore note area. Existing pending queues and page_column_notes distinguish ownership, but refresh refuses columns, flow selects fixed segments on any colbreak and final flow guesses page bottom. Native physical text/coordinates and lexical values govern acceptance; buffer/match shape is mechanics. No intent is inferred from source inspection alone.

### Exclusive obligation

Accept a private note-flow intent from this owner. Track actual source flow ends for that scope, preserve page-wide queues through sibling closes, and return the actual deepest final-page end for following flow and note fitting. Keep existing page-column certified drain and non-note output behavior. Save/restore private tracking intent; no phase, callback or public method is introduced.

This is internal convergence/restoration of existing language behavior under ADR-0127 continuous flow: no public entity/trait/signature, user mode/default, compatibility break or eval/layout phase change. Preserve the constructor's raw morphology and all #8935 identity, measurement and header replay corrections. Nucleus obligations are shared only through these full pins; each source retains its canonical sole owner. Require minimal real RED before production code, GREEN, prior14 #8935, footnote/subframe/column suites, bilingual source controls, full PDF extraction and SVG paint checks. Use only the task's exclusive /dev/shm target, one compilation job, 12GiB process limit, preserve concurrent work and do not commit/push. Global combined qualification remains separate. Any new public carrier or phase need stops at a concrete proposal for human approval.

Clippy refinement measured in clippy-libs.json.gz: the added eighth flow argument exceeds the existing seven-argument limit. Carry the same private note-flow intent through the already owned optional flow-end accumulator: the Columns caller installs/restores it, and flow derives the intent from presence. Remove the extra boolean argument without changing behavior or suppressing the warning.

## Balanced columns parity (2026-12-07)

Measured from base `fc94ba378` (clean tree) against the pinned oracle `lab/typst-original/target/release/typst`, with the uncommitted working tree of this package (changed files listed in the package report) on 2026-12-07. Vanilla evidence: `crates/typst-library/src/layout/columns.rs:86` (`balanced`, default `false`) and `:132` (`separator`, default `none`); `crates/typst-layout/src/flow/compose.rs:322-329` (after a region whose work is done, relayout with height `total_used / count` while it grows), `:362-367` (only columns before the last receive the target), `crates/typst-layout/src/flow/distribute.rs:333-341` (an item is admitted while the used height before it fits the target, so a protruding item stays in its column), `:212-216` (spacing counts as used height), `compose.rs:273-297` and `:838-851` (a separator between two non-empty columns, as tall as the taller, centered in the gutter) and `flow/mod.rs:266-272` (a line separator defaults to length `100%` and angle `90deg`, centered).

Classification: language parity of the column distribution; mechanics diverge (ADR-0107).

What must hold (`01_core/src/compiler/layout/columns/flow.rs:174-422`): items of the single tall column are
grouped into rows by vertical extent (text by its top/bottom edges, frames by their boxes; markers follow
the next row). `distribute_rows` admits a row into a column while the row fits the region and, for every
column but the last, while its top relative to the column top is within the target; the first row of a
column is always admitted; content left after the last column means the region is not done.
`balanced_rows` first distributes without target, then repeatedly with target `sum(used) / count` while
that value grows. Rows move to their column by the column offset and to the column top; a separator is
placed between two columns that both have rows, from the block top with the taller used height, at the
gutter center (a `line()` separator becomes a vertical line of that height with its stroke, other content is
laid out in a gutter-wide frame and centered). The block ends at top plus the greatest used height and
publishes that end like other blocks (cursor, baseline, last block bottom, pending block spacing).

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity feature — balanced columns.

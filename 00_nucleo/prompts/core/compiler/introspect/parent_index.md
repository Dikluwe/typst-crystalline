# L0 — introspect/parent_index
Hash do Código: b0f254f5

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/introspect/parent_index.rs`.
At clean-tree state `df72a6c4a701917ab56a7c6169764a92ea775693`, `01_core/src/compiler/introspect.rs:1693-1746` contains the behavior assigned to this unit. Source and state are recorded in `lab/results/construction/diagnostics/atomizacao-introspect-2026-09-30-before.json.gz`. Separation is by behavior, preserving the API and without a performance claim.

## Contract

Build parent relationships by pushing real Starts and popping Ends; derived records must neither invent ancestors nor overwrite occurrence relationships.

Language invariants, causal order and parity limits remain defined in `00_nucleo/prompts/core/compiler/introspect.md`; this owner must not create a second interpretation. Code uses static L1 calls without vtables, I/O or mutable global state.

## Acceptance

Preserve introspection tests and the L1 suite, build, and pass `crystalline-lint .` with consistent hashes. Future semantic changes require language measurement and an L0 update before code.


## Approved physical-page source construction

### Evidence before decision

Clean baseline HEAD `63b7b96b99109b61655b373dc0d248beb7838f86`; exact source/owner bytes, hashes, UTC and working-tree state are archived in `lab/results/set-page-header-implementation-2026-10-21/agents/index/before-l0.json.gz`. Current-pin bilateral source/query evidence and independent source-driver anchors are in `lab/results/set-page-header-2026-10-21/baseline-parity/receipt.json` (SHA-256 `38520d31351eb01fe7a191243a6a36318aba0c60473e0a2cc54103b36d8866bf`) and `lab/results/set-page-header-2026-10-21/agents/parity/index-driver.md`. Repeated physical raw marginals contribute distinct located semantic occurrences; counter/query order is background/header/body/footer/foreground. Dormant overwritten templates remain inert. These are language semantics/refusals, not frame scanning, Rust equality or execution-count parity. The human ratified the exact additive API/phase package in the frozen `lab/results/set-page-header-2026-10-21/agents/core/proposal.md` (SHA-256 `f509e593d67ec2c2ca19f9c32f2d561a9149d4db903e5b12f11d76dbf9cbdaa2`).

### Exclusive responsibility

Keep the legacy balanced-source-tag parent builder. Planned physical construction supplies equivalent independently captured source parent relations rather than deriving parents from the flattened physical worklist. Filter membership only by existing original/visual rules; a running root cannot inherit the body parent that happens to span its physical page. Retain no-parent semantics and derived tags sharing a Location.

### Acceptance and preserved boundaries

Require owning L0 before productive code and actual functional RED→GREEN, complete source-packet/parent/authority proofs, fresh raw versus Located-alias controls, retained retries and no phantom dormant/measurement effects. Reuse the shared arena and existing strict read/Sink transactions. No additional public surface, default, field, phase or compatibility change beyond the frozen approved package; no global Frame introspection, copied histories, invented Location, I/O or observer weakening. Preserve old tests and immutable F/G receipts; maintain exhaustive closed decisions and validate full suites/build/strict lint/Clippy/Rustdoc/fmt/paths/forward and reverse lineage/Nucleus DAG. Unrelated bounded debts remain explicit.

## Introspection locate/query/tags parity (2026-12-08)

Provenance: base binary from clean HEAD `a2449c152` (SHA-256 prefix `d701621ae4ddfc3d`), candidate from the uncommitted working tree (`01_core/src/compiler/introspect/{parent_index,walk}.rs`, `01_core/src/compiler/layout/{block,cursor,finish,mod,pagebreak,position_marker,realized,references}.rs`), pinned vanilla `lab/typst-original/target/release/typst` (prefix `e36333ee02be2066`), measured 2026-12-08 with the suite preamble (120pt page, 10pt margin, 10pt text). Vanilla `within` covers every element inside the ancestor's tag range (`lab/typst-original/crates/typst-library/src/introspection/introspector.rs:274-300`). Measured `#quote(footnote[_Hello_])`: `selector.within(footnote, quote)` gives (emph(body: [Hello]),) in vanilla and () in the base, because `parent_index.rs:26-40` records no parent for Footnote starts.

What must hold: Footnote starts record their enclosing Start like the other occurrence payloads; derived records sharing a Location remain excluded.

RED→GREEN: `tests::a_footnote_records_its_enclosing_element`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of introspection without a pipeline phase change.

## Locatable paragraphs (2026-12-10)

The measurement and provenance are in `00_nucleo/prompts/core/compiler/introspect/walk.md` (same section). Vanilla can close a paragraph's tags while an element that began inside it is still open: tags at a paragraph's start are included when they close within or after it (`lab/typst-original/crates/typst-realize/src/lib.rs:944–967`), so a `strong[S1\n\nS2]` or a context whose output holds a paragraph break spans the boundary. At base an End whose Location is not on top of the stack pops nothing (`01_core/src/compiler/introspect/parent_index.rs:43–47`), so every later Start would be recorded under the stale entry.

What must hold: an End removes its Location from the stack wherever it is (the nearest entry from the top); a balanced sequence is unchanged. “Build parent relationships by pushing real Starts and popping Ends” keeps this meaning for overlapping ranges.

RED→GREEN: `tests::an_end_below_the_top_leaves_the_stack`.

Approved on 2026-12-10 (“Liberar query-within”): paragraphs become locatable occurrences for introspection as in vanilla; reviewed and approved by the user on 2026-12-10 (“Aprovar e commitar”).

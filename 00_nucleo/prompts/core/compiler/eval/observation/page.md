# L0 — compiler/eval/observation/page
Hash do Código: 3b20a149

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/eval/observation-relation.toml sha256:6f6d86b0ee72d314a84d86b12f9524b2959e075b29f99fcf6d2de9f30a4b338a

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/eval/observation/page.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Source evidence

The current exclusive consumer defines the following owned boundaries:

- `01_core/src/compiler/eval/observation/page.rs:11` — `impl ObservationEq for crate::entities::elements::page_run::PageRunElem {`.
- `01_core/src/compiler/eval/observation/page.rs:56` — `impl ObservationEq for crate::entities::page_canvas::PageBleedSpec {`.
- `01_core/src/compiler/eval/observation/page.rs:67` — `impl ObservationEq for crate::entities::page_running::PageNumberAlign {`.
- `01_core/src/compiler/eval/observation/page.rs:75` — `impl ObservationEq for crate::entities::page_running::PageNumberVAlign {`.

## Contract

Own observation of paper, dimensions, margins, binding, bleed, fill, supplement,
numbering, alignment, marginals, page runs, columns and break/parity carriers
by variant and causal fields. Do not paginate, realize headers/footers or
serialize output. Content's SetPage match is outside this owner and delegates
to the types covered here. Equal configurations are Same; covered differences
in presence, order or payload are Different.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Balanced columns parity (2026-12-07)

Measured from base `fc94ba378` (clean tree) against the pinned oracle `lab/typst-original/target/release/typst`, with the uncommitted working tree of this package (changed files listed in the package report) on 2026-12-07. `ColumnsElem` gained `balanced: bool` and `separator: Option<Content>` (`01_core/src/entities/elements/columns.rs:27-28`). This owner constructs or matches `ColumnsElem`; its observation relation also compares `balanced` and `separator`, so two column elements differing only in those fields are observably different.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity feature — balanced columns.

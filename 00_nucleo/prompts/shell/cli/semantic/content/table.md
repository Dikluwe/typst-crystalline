# L0 — Shell CLI semantic content projection: table cell
Hash do Código: cef3db27

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/semantic/content/table.rs`


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/table/cell-presence.toml sha256:f7d3050154813e1ea46c26e235383ae337781a4b28d10ef3248f6eaec96ce221
- 00_nucleo/prompts/_nuclei/table/cell-realization.toml sha256:2b9e828f5e0d958f4328d98a35320ba2ea321997e541e6ab90520d2e8811e7bf

## Ownership and boundary

This owner holds the field projection of the table cell arm, `cell`, and the realization and transparent-carrier clauses that bound it. The dispatch (`content_to_semantic`'s exhaustive `match`) stays with `00_nucleo/prompts/shell/cli/semantic/content.md`; this unit receives each arm as a free function with the `Fields` accumulator and keeps every clause below with its original wording and evidence. No behavior change.

## Table-cell public morphology

### Evidence

`table-cell-realizacao-2026-10-07/{before.json.gz,presence-refuters.json}` retains
the same HEAD, working tree/diffstat/UTC, binaries/arguments and pin. Upstream
`model/table.rs:734–778` has Smart/Option; Tekt `table_cell.rs:40–51` retained
only Option values, collapsing x:auto/omission and fill:none/stroke:none presence.
Refuters allow auto in x/y/fill/align/inset/breakable, reject it in colspan/
rowspan/stroke, and permit none only in fill/stroke. These are language
semantics/morphology; no Rust structure, PDF-byte or inferred-intent obligation
follows. Human approval on 2026-10-07 covers public per-field/new-type changes;
receipt: `table-cell-presenca-aprovacao-2026-10-07.json` in historical records.

### Contracts and acceptance

TableCell JSON/YAML projects the ten known fields in order
`body,x,y,colspan,rowspan,inset,align,fill,stroke,breakable`, using Content.get_field
and recursive value_to_semantic; func is `cell`. Omitted is absent, auto uses
canonical repr, explicit none is null. Some snapshots remain authoritative;
never invent resolved properties. Require RED→GREEN for body/presence/methods/
JSON, clone/map/observation, spanned rejections, build/suites/lint, exact provenance,
new refuters and existing table/raw/matrix regression collections named in the
archive. This lexical contract changes no render phase/default; positional/style/
padding/show realization is separately scoped below.

## Table realization and transparent source carriers

### Evidence

`table-cell-realizacao-d08b3-2026-10-07/{before,additional,order,aliases}.json.gz`
records HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree, UTC,
diffstat/status, sources/argv/results and historical pin `9f2b6e8715237cb086899a42873660fe744622e8`;
oracle SHA `7fa91e57df43593beef70967898d776d69c8f593b1f324ccb552290821c171ea`,
Tekt SHA `7c0957f45fe40290aa809e3358c9a87979aa1e28058511ad0ee978feea6713a2`.
Upstream `layout/grid/resolve.rs:204–278` resolves fields, `:1500–1530` rejects
ordered conflicts, `:1665–1703` creates empties and `:1945–1988` derives breakable.
Tekt `grid_placement.rs:91–112` prioritizes explicit cells and `:262–270` knows
only GridCell; `realize/mod.rs:160–200` visits recipes bottom-up; `table.rs:127–152`
unwraps without attributes. Order controls observe no cell effects when a table
is replaced and no heading effects when hidden by a cell; aliases observe
`LOCAL a`, `OUTER LOCAL a`, `NEW a`. Unknown fields, hidden effects or wrong order
would refute the language hypothesis; cache/pagination equivalence is not inferred.

`{after-second,refuters-second}.json.gz` in the same diagnostic retain full
provenance. after-second/resolved emitted body func:text without text:
`content_to_semantic:1153–1182` did not unwrap ShowRecipe although
`entities/content/fields.rs:21` already delegated fields.
`table-origens-d08b3c2-2026-10-07/baseline.json.gz` retains source/HEAD/tree/UTC/
argv/binaries/pin for Source transparency. Human `confirmo` on 2026-10-07 is
recorded at `lab/history/construction/records/00_nucleo/materialization/table-origens-d08b3c2-2026-10-07/contract.md`.

### Ratified realization boundary and transparency

Historical ratification receipts resolve the old candidate-status wording:
`lab/history/construction/records/00_nucleo/materialization/table-cell-realizacao-d08b3-2026-10-07.md:3`
records owner `comfirmo` on 2026-10-07, manifesto
`5fec42835e38e9a28ee2ea2714b30135f069f111c140bb5e918a0902a06cc82b`;
`lab/history/construction/records/00_nucleo/materialization/table-cell-isolada-d08b3b-2026-10-07.md:3`
records owner `confirmo`, materialized status and manifesto
`3375b0a09a4d39d02c2f0bafbcaf3016c6afde27acdf632331da7a98de31e1df`.
These approvals supersede only the corresponding pre-approval candidate gates.
The insertion package excludes isolated defaults until that separate approval;
the isolated-default package still excludes cell-set/style defaults and all other
uncompleted scope listed below. Historical candidates are receipts, never a
replacement for current canonical owning L0.

The insertion package covers five public fields, two carriers, a public facade and
a logical phase before Cell show. This owner only projects known public fields;
plan/source/stage never leak as new properties. Some snapshots and func cell stay
exact. Require RED→GREEN, suites/build/lint/restricted preservation and the table
lexical, smartquote, matrix and query collections named in the archived contract.
Acceptance observes language/effects/real geometry, never byte equality or whitespace
normalization to close render.

The insertion package alone is incomplete for Cell; isolated-Cell defaults
(raw-cell-no-placement/outside-fields) and fresh show-cell-reconstruct generation
are covered only by the separately ratified isolated-default package, whose
cell-set/style-default scope remains open. Generic Table defaults/fields
(table-root-equality), rich style functions/paints/strokes/insets, rich lines/
gutters, multipage spans and PDF/UA conformance are not certified. Do not change
extra legacy lexical casts, syntax, flags or global non-locatable policy.

The measured transparency refinement projects JSON/YAML bodies through mechanical
ShowRecipe/Located/Realized wrappers without executing recipes or changing the
lexical body. Bilateral observations, effects exactly once and geometry remain
required; neither whitespace normalization nor ratified contract changes are
allowed. Ratified Source semantic serialization publishes only body, no carrier/
span or execution. Preserve exclusive ownership/static dispatch; no I/O, new
signature/trait/flag or eval↔layout phase. Source/table/macro tests and collections,
builds and lineage are required before certification.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/semantic/content/table.rs`, split from `00_nucleo/prompts/shell/cli/semantic/content.md`. Grid, table, headers, footers and lines expose no legacy field projection and stay func-only in the dispatch.

Approved on 2026-12-03 (“Faça os itens 1 e 2”): ADR-0109 atomization of the content projection.

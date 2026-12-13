# L0 — compiler/realize/context_blocks
Hash do Código: 38d84efc

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/realize/context_blocks.rs`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9

## Purpose

Collect every `ContextBlock` producer that the realized content tree actually
reaches, each with the `StyleChain` of its position. This is pure interpretation
of the content tree: no World, Source loading, evaluation, layout or I/O.
`compiler/realize/context_order.md` orders the same producers and
`compiler/realize/context_substitution.md` replaces them; the L3 context session
(`00_nucleo/prompts/infra/pipeline/context_stabilization.md`) consumes all three.

## Public functions

- `pub fn body_context_view(content: &Content) -> Content` — an inspection clone in
  which every `PageRun` loses its header, footer, background and foreground, at
  any depth, including inside `Located`. Operational page templates are not body
  producers. The clone is never published, indexed or laid out. The L3 paged
  owner uses it to visit body context blocks.
- `pub fn collect_context_blocks(content: &Content, chain: &StyleChain) ->
  HashMap<u64, (Arc<ContextBlockElem>, StyleChain)>` — collect over
  `body_context_view(content)`, keyed by producer id.
- `pub(super) fn source_content_root(content: &Content) -> &Content` — peel
  transparent `Source` layers. The generic bottom-up traversal suppresses the
  root callback of `Located.body`; substitution accounts for that at this boundary.
- `pub(super) fn figure_context_supplement(figure, chain) -> Option<&Content>` —
  the resolved supplement is an emitted Figure child only when the Figure has a
  caption and `figure.numbering` is absent or a string. Shared by ordering and
  substitution.

The recursive collector `collect_context_blocks_into` is private.

## Collection invariants

- Descend explicitly through the carriers: `Located` body, `Realized` visual only
  (never the original), `Source` body, `ShowRecipe` body with its captured chain,
  and `Styled`, whose delta is pushed onto the chain before descending. The chain
  collected for a block is the one the context session uses as `engine.styles`.
- Selected children of prepared reference carriers are collected through the
  approved `reference_supplements::prepared_reference_supplement` facade before
  any variant decision. Never decode private reference markers or infer Figure
  kinds here.
- Figure collects its emitted children in order: body, the resolved supplement
  when `figure_context_supplement` admits it, then caption. A raw unused selected
  template is neither an execution root nor a substitution site.
- Sequence in order. Table: resolved cells then caption when resolved; otherwise
  `items` when present; otherwise raw children, header, footer; caption always
  last. TableCell: resolved visual, else standalone visual, else raw body. This is
  exactly `map_content`'s visual projection and order, borrowed without copies.
- Every other variant uses the exhaustive L1 `Content::map_content` traversal as a
  visitor whose transform always returns `None`; its product is discarded. The
  callback explicitly enumerates the alternatives other than `Located`,
  `Realized`, `ShowRecipe`, `ContextBlock` and `Styled` as needing no local
  action: their descendants are still traversed by the enclosing L1 map, so local
  no-action never establishes an empty subtree. No `_ =>` arm (V16).
- `map_content` is bottom-up, so a `Styled` deeper in the tree is seen after its
  descendants. Those blocks are first inserted with the outer chain; reentering
  the collector reinserts them with the correct chain, and the later insert wins.
- Repeated numeric ids keep the last collected `Arc` and chain. No equality,
  closure hash, Debug fingerprint or pointer-based deduplication.
- `Source` and `Located` are transparent in both orientations; `Source` inside
  `Located` does not justify an empty producer decision.

## Tests

The `tests` module covers: ancestor `set` size reaches the collected chain;
default chain without a set; innermost nested set wins; independent chains for
sibling blocks; table cell, header, footer and caption keep their visual styles;
a reused id in a table keeps the later visual occurrence; generic math/decoration
descendants collect bare, `Located`/`Source` and `Realized` visual producers but
not the hidden original, and substitution of the same tree yields
`(BARELOCATED)/(VISUAL)`.

## Retained evidence

- Borrowed visual collection:
  `lab/results/construction/diagnostics/table-local-scaling-followup-2026-10-09/stacks.json.gz`
  (HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`) measured 4304 contextual
  collection allocation samples for 1600 local-set cells versus 952 without set.
  Borrowed descent saving copies is a mechanical inference, not a language property.
- Closed collector decisions: clean baseline
  `4382891f0d5f0839669597cb5c90a98f24cfb8bd`; the enum catalogue and enum-growth
  diagnostics are in `lab/results/v16-corrections-2026-10-19/batch-g/structural-baseline-2/`.
- Emitted Figure topology: the reference-build-2 raw-context-two-references replay
  recorded instability from a template Context id absent from canonical
  `context_block_locations`; the caption-plus-references control succeeds.

## L3 package B (2026-12-04)

Moved from `03_infra/src/pipeline.rs` at `43856f275`: `body_context_view`
(`pipeline.rs:434`), `source_content_root` (`pipeline.rs:457`),
`collect_context_blocks` (`pipeline.rs:505`), `figure_context_supplement`
(`pipeline.rs:514`) and `collect_context_blocks_into` (`pipeline.rs:527`), without
logic changes. Tests moved: the six `collect_context_blocks_*` tests from
`03_infra/src/pipeline/tests.rs:1648–1771` and
`batch_g_generic_collection_preserves_located_source_and_visual_projection` from
`03_infra/src/pipeline.rs:1435`. The collection rules above were moved from
`00_nucleo/prompts/infra/pipeline.md` (§Borrowed visual context collection,
§Emitted Figure context topology, §Closed context collector decisions).

Approved on 2026-12-04 (“Sim, confirmo”): L3 package B, moving content-tree interpretation to L1 owners.

## Spacing, smallcaps and bibliography parity (2026-12-08)

This owner only follows the new `all: Option<bool>` field of `Content::SmallCaps`: read-only matches bind the body and ignore the field; any reconstruction keeps the same `all`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## One visual for a prepared table cell (2026-12-11)

The measurement and the rule are in `00_nucleo/prompts/core/entities/elements/table_cell.md` (section “One visual for a prepared table cell”). Context blocks of a `TableCell` are collected from its active visual, `TableCellElem::visual()`, which is the one the mapper substitutes.

Vanilla-parity correction under ADR-0127 continuous flow: no contract, default or phase changes.

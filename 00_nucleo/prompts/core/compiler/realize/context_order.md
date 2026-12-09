# L0 — compiler/realize/context_order
Hash do Código: 6bc62209

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/realize/context_order.rs`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9

## Purpose

Order the `ContextBlock` producers of a content tree in actual content order and
detect repeated ids. Pure content-tree interpretation: no World, evaluation,
layout or I/O. The L3 context session
(`00_nucleo/prompts/infra/pipeline/context_stabilization.md`) uses the result to
build its producer roots; `None` selects its legacy fallback.

## Public function

- `pub fn ordered_blocks(content: &Content, chain: &StyleChain) ->
  Option<Vec<(Arc<ContextBlockElem>, StyleChain)>>` — order the producers of
  `body_context_view(content)` (`compiler/realize/context_blocks.md`). Returns
  `None` when one actual id occurs twice.

The recursive `ordered_body_blocks` is private.

## Ordering invariants

- Collect in actual content order. The collected map supplies the exhaustive
  style traversal, but never chooses order and never drops an occurrence.
- Explicit actual children, in order: a prepared reference carrier's selected
  child (through `reference_supplements::prepared_reference_supplement`); Figure
  body, the admitted resolved supplement (`figure_context_supplement`), caption;
  `Realized` visual; `Source`, `Located` and the body wrappers (Strong, Emph,
  Block, Boxed, Heading, Title, ListItem, EnumItem, Link, Columns, Align, Place,
  Repeat, Transform, Label, Par, SmallCaps); Sequence and MathSequence parts.
  `ShowRecipe` continues with its captured chain and `Styled` pushes its delta.
- Every other variant is spelled out in the closed complement and delegates to the
  generic traversal: `collect_context_blocks` builds the id map, and when it is
  empty the result is `Some(Vec::new())` without reconstructing content. This is
  valid only because collection covers every visual carrier the ordering walk
  sees. Otherwise a `map_content` visit pushes producers in order. Delegation is
  not a classification as an empty leaf. No `_ =>` arm (V16).
- A producer is a bare `ContextBlock`, or the root of a `Located` body after
  peeling only transparent `Source` layers. Never peel `Styled` or `Realized`.
  The inner non-producer catalogue is closed as well.
- Duplicate policy: an id seen twice among actual members makes the topology
  impossible (`None`). Raw template metadata does not poison uniqueness; two actual
  occurrences of the same id still fail. Distinct ids keep their order.

## Tests

`ordered_blocks_tests`: a Figure context template without caption is neither an
ordered producer nor substituted; with caption the order is body, supplement,
caption and a repeated actual id yields `None`; an empty table and a hidden
`Realized` original have no producers; duplicate ids are impossible and distinct
ids keep order. `source_order_tests`: bare and `Source`/`Located` producers below
generic math are ordered, and a repeated id is rejected.

## Retained evidence

- Empty ordering proof:
  `lab/results/construction/diagnostics/table-local-scaling-followup-2026-10-09/cpu-style-current.json.gz`
  (HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`) and
  `ordered-blocks-empty-red-gate.json.gz`.
- Closed actual-child delegation and Source roots: clean baseline
  `4382891f0d5f0839669597cb5c90a98f24cfb8bd`, with evidence in
  `lab/results/v16-corrections-2026-10-19/batch-g/{structural-baseline-2,focused-source-red}/`.

## L3 package B (2026-12-04)

Moved from `03_infra/src/pipeline/context_stabilization.rs` at `43856f275`:
`ordered_blocks` (`context_stabilization.rs:210`) and `ordered_body_blocks`
(`context_stabilization.rs:217–649`), without logic changes. Tests moved: the
`ordered_blocks_tests` module (`context_stabilization.rs:652–738`) and
`batch_g_generic_order_recognizes_bare_and_located_source_producers`
(`context_stabilization.rs:3493`). The ordering rules above were moved from
`00_nucleo/prompts/infra/pipeline/context_stabilization.md` (§Empty ordering
proof, §Closed actual-child ordering delegation, and the ordering part of
§Closed producer recognition and transparent Source roots).

Approved on 2026-12-04 (“Sim, confirmo”): L3 package B, moving content-tree interpretation to L1 owners.

## Spacing, smallcaps and bibliography parity (2026-12-08)

This owner only follows the new `all: Option<bool>` field of `Content::SmallCaps`: read-only matches bind the body and ignore the field; any reconstruction keeps the same `all`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

# L0 — compiler/realize/context_substitution
Hash do Código: 60d745b0

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/realize/context_substitution.rs`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132.

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/content/source-origin.toml sha256:059eb35863a413593c98fb7195a521e3d019dadf461433e9c42422218be89065
- 00_nucleo/prompts/_nuclei/content/symbol-identity.toml sha256:5060f0989415e92d54eab2a82afd84ba11472aef635d15830f9fb6ee3469aea9

## Purpose

Replace each `ContextBlock` of a content tree with its resolved content, over the
same topology that `compiler/realize/context_blocks.md` collects. Pure
content-tree transformation: no World, evaluation, layout or I/O. The L3 context
session (`00_nucleo/prompts/infra/pipeline/context_stabilization.md`) supplies the
resolutions.

## Public function

- `pub fn substitute_context_blocks(content: Content, resolved: &HashMap<u64,
  Content>) -> Content` — substitute starting from the default style chain.

Private helpers: `substitute_context_blocks_in_chain`,
`substitute_context_blocks_if_changed` (returns `None` when nothing changed),
`stable_heading_substitution_body`, `page_run_at_callback` and
`restore_page_run_templates`.

## Substitution invariants

- A resolved producer becomes `Sequence[marker, result]`: the `ContextBlock` (or
  the `Located` holding it) stays as a locatable, zero-size marker before the
  result, so the same Location receives a Position in layout and can read the
  PageStore in the next pass. Never replace a locatable root by a Sequence inside
  the same `Located`. An id absent from `resolved` yields `Content::Empty` after
  the marker.
- Directly handled wrappers keep their original owner when the selected child has
  no replacement: `Source`, `Located` (unless its body is a `ContextBlock`),
  `Realized` (visual only), `ShowRecipe` (with its captured chain), `Styled`
  (pushes its delta), Strong, Emph, Block, Boxed, Title, ListItem, EnumItem, Link,
  Columns, Align, Place, Repeat, Transform, Label, Par and SmallCaps. A Sequence or
  MathSequence keeps its allocation when nothing changes and builds a new vector
  only from the first replaced child. Empty, Text, the spaces, Parbreak and Ref are
  terminal.
- A prepared reference carrier rebuilds only its selected child through
  `reference_supplements::{prepared_reference_supplement,
  map_prepared_reference_supplement}`, preserving token, Ref morphology, original
  snapshots and numeric placeholder; generic Ref traversal stays terminal.
- Figure substitutes body and caption, and its resolved supplement only when
  `figure_context_supplement` admits it; a dormant template is not substituted.
- Heading: a bounded closed-body certificate keeps the original Heading `Arc` and
  every field. The body must be Empty, Text, Space, SpaceFromNewline, Parbreak,
  Sequence, Strong or Emph recursively, depth at most 8, at most 128 nodes and at
  most 16 KiB of logical `Content` plus text payload. Every other variant refuses.
  Such a body has no substitution operand, so the input owner is returned without
  value equality, hashing, Debug, interning or matching unrelated origins. A
  refusal rebuilds the Heading even when the body keeps its owner. Two equal
  origins are never coalesced.
- Every other variant is spelled out in the closed complement and delegates to
  the exhaustive generic L1 `map_content`. Its node callback replaces only
  `ContextBlock` and `Located(ContextBlock)`; every other node keeps its mapped
  form. Before that map, operational `PageRun` templates (header, footer,
  background, foreground) are captured in traversal order and restored on the
  mapped `PageRun`, seen through transparent `Source`/`Located` wrappers. A
  mapping error keeps the original content. No `_ =>` arm (V16).

## Tests

`tests`: an unchanged Sequence and its Source keep their allocations, and a
changed one replaces only the changed child; a certified Heading keeps its owner
and fields over repeated substitutions and equal origins stay distinct; context
resolutions A/B change the Heading body without mutating the source; oversized,
deep, wide and unsupported bodies decline the certificate.

## Retained evidence

- Closed substitution catalogue: entities/content.rs closed catalogue and the
  reference-three lint records in `lab/results/v16-corrections-2026-10-19/`.
- Stable heading origin: `element-origin-stability-2026-11-16/origin-trace.json`.
- Unchanged substitution owners:
  `lab/results/construction/diagnostics/references-500-context-substitution-2026-11-21/report.md`
  (23.01 ms of paired CPU saved over extraction alone).

## L3 package B (2026-12-04)

Moved from `03_infra/src/pipeline.rs` at `43856f275`: `page_run_at_callback`
(`pipeline.rs:464`), `restore_page_run_templates` (`pipeline.rs:478`),
`stable_heading_substitution_body` (`pipeline.rs:782`), `substitute_context_blocks`
(`pipeline.rs:939`), `substitute_context_blocks_in_chain` (`pipeline.rs:946`) and
`substitute_context_blocks_if_changed` (`pipeline.rs:954–1330`), without logic
changes. Tests moved: `substitution_retains_unchanged_sequence_and_source_owners`
(`pipeline.rs:1386`) and the three `origin_certificate_*` tests
(`03_infra/src/pipeline/tests.rs:6329`, `:6368`, `:6383`). The rules above were
moved from `00_nucleo/prompts/infra/pipeline.md` (§Closed substitution decision
catalogue, §Laboratory stable heading origin across indices, §Preserve unchanged
substitution owners).

Approved on 2026-12-04 (“Sim, confirmo”): L3 package B, moving content-tree interpretation to L1 owners.

## Spacing, smallcaps and bibliography parity (2026-12-08)

This owner only follows the new `all: Option<bool>` field of `Content::SmallCaps`: read-only matches bind the body and ignore the field; any reconstruction keeps the same `all`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

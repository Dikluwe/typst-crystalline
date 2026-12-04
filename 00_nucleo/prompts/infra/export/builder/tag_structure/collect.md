# L0 — builder/tag_structure/collect
Hash do Código: 3a5279b5

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/layout/text-separators.toml sha256:88391e330334a2221170109c82b5dbf1fb60c4d2f6e2660e732df24b67554d9f

**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/builder/tag_structure/collect.rs`
**Parent:** `00_nucleo/prompts/infra/export/builder/tag_structure.md`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132

## Purpose

Build the tag tree from the page frames: `page_tags` (the page loop and
table merging) and `group_ua1_blocks`, with the private walkers
`semantic_node`, `ua1_leaf_node`, `collect_top`, `merge_table`, `as_span` and
`flush`.

## Numbering

MCIDs are page-local, start at 0 on every page and are assigned in paint
order, matching the numbering supplied by the stream façade to the draw
dispatch. Do not assign a second numbering algorithm. Formula, Lbl, TH, TD and
UA1 leaves each consume one MCID; containers and boundaries consume none.

## Semantic nodes

`semantic_node` maps Formula (with nonvisual alt, preserving absent versus
present-empty), Label → Lbl, Table (summary from alt), TableHead → THead,
TableBody → TBody, TableRow → TR, TableHeaderCell → TH with header attributes
and TableDataCell → TD with data attributes. Containers collect their semantic
descendants. Artifact and the two boundary kinds produce no node.

## Page walk

`collect_top` walks a page item:

- Semantic: under UA1 and outside an artifact, ParbreakBoundary appends a
  Boundary marker and ExplicitLinebreakBoundary appends nothing; the other nine
  kinds continue (explicit, exhaustive list). Outside an artifact a semantic
  node is emitted and its subtree is not walked again; otherwise children are
  walked, and an Artifact marks its descendants as inside an artifact.
- Link: under UA1 and outside an artifact, the children are collected into a
  Link node, omitted when empty; otherwise the walk recurses into the same
  output.
- TextReplacement and Group: walk the children without their own node or MCID.
- Leaves: under UA1 and outside an artifact, `ua1_leaf_node` emits H1–H6 from
  the heading level, Strong/Em from the semantic style, otherwise P, with the
  leaf language (English when absent); images emit Figure with alt. Line and
  Shape produce no node. TextSeparator belongs to the same textual leaf style
  and language; no separate heading or paragraph is created for it.

Artifacts and their descendants never become StructElem or MCID content.

`page_tags` merges a Table root with an earlier Table of the same logical
table ID: the summary is kept if present, THead and TBody children join the
existing groups, other children are appended. Repeated headers across pages
reuse the logical TH.

## UA1 blocks

`group_ua1_blocks` groups consecutive leaves into one H1–H6 block per heading
level or one P block for P/Strong/Em/Link, split by Boundary markers, page
changes and role changes. Grouped heading and paragraph leaves become Span;
Strong/Em stay for the RoleMap. Other nodes pass through. No empty blocks are
produced; layout runs are not separate headings or paragraphs.

## Moved obligations

From `00_nucleo/prompts/infra/export/builder/metadata.md`:

- Causal text carriers in structure:
  `lab/results/construction/diagnostics/fatia-funcional-tekt-2026-09-28` and
  `identidade-hifen-discricionario-2026-09-28`.
- Explicit structural guards:
  `lab/results/construction/diagnostics/tekt-guards-2026-10-16/before.json.gz`;
  the eligibility test `ua1 && !inside_artifact` is decided in the arm body.
- Explicit FrameItem complements: `tekt-frame-items-2026-10-16/before.json.gz`;
  `ua1_leaf_node` and `collect_top` list every FrameItem.
- Exhaustive semantic-boundary classification:
  `lab/results/v16-cause-analysis-2026-10-19/entities-boundaries-inventory.json`.

## Tests

Covered by `v16_semantic_continuation_tests` in
`03_infra/src/export/builder/tag_structure.rs` and the tagged/PDF-UA export
suites.

## L3 package C (2026-12-04)

Moved from the nested functions of `emit_tag_structure` in
`03_infra/src/export/builder/metadata.rs` at `39c2785aa`: `semantic_node`
`:575–704`, `ua1_leaf_node` `:706–765`, `collect_top` `:767–881`,
`merge_table` `:883–908`, page loop `:910–938`, `group_ua1_blocks` `:942–1004`.
PDF output is byte-identical.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package C, ADR-0109 atomization of the PDF draw dispatch and tag structure.

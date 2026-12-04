# L0 — builder/tag_structure
Hash do Código: 97f60c9f

**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/builder/tag_structure.rs`
**Governance:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0132

## Purpose

Own `PdfBuilder::emit_tag_structure`, the tagged-PDF structure tree, and the
private tree types `TagAttrs` and `TagNode` shared by its two units. The
method is a lean sequence of steps; the steps live in:

- `00_nucleo/prompts/infra/export/builder/tag_structure/collect.md` owns `03_infra/src/export/builder/tag_structure/collect.rs` (building the tree from the pages).
- `00_nucleo/prompts/infra/export/builder/tag_structure/objects.md` owns `03_infra/src/export/builder/tag_structure/objects.rs` (writing the PDF objects).

## Contract

Build structure only when PdfTags is Enabled; disabled tags omit the whole
structure. The steps run in this order:

1. Collect the tag tree of every page (`collect::page_tags`), with page-local
   MCIDs and table continuations merged.
2. Under UA1, group leaves into heading and paragraph blocks
   (`collect::group_ua1_blocks`).
3. Allocate the StructTreeRoot, Document and ParentTree object IDs after the
   highest existing object ID, in that order, then assign node IDs depth-first.
4. Resolve link annotation references and table header IDs.
5. Write StructTreeRoot and Document, then every StructElem in tree order,
   then the ParentTree with page StructParents, then the catalog
   StructTreeRoot and MarkInfo entries.

The structure does not declare PDF/UA conformance; UA identification and
viewer preferences remain in `00_nucleo/prompts/infra/export/builder/metadata.md`.

## Types

`TagNode` holds role, object ID, optional table ID, page, MCID, alternative
text, language, table summary, header/data attributes and children.
`TagAttrs` is `None`, `Header` (table, row, column, level, scope, spans) or
`Data` (table, row, column, spans). Both are private to this module and its
units; no new `pub` API.

## Tests

`v16_semantic_continuation_tests` in this file exercises the whole step
sequence through the PDF exporter: UA1 paragraph boundaries and artifact
exclusion, Formula/Lbl/table continuations with their MCIDs and headers, and
every Semantic continuation reaching top-level processing. Existing integration
controls in `03_infra/src/export/tests/` remain unchanged.

## L3 package C (2026-12-04)

Moved from `03_infra/src/export/builder/metadata.rs` at `39c2785aa`:
`emit_tag_structure` `:534–1304` (types `:541–573`, ID allocation
`:1009–1024`, root emission `:1232–1261`, catalog `:1298–1303`) and the test
module `:1326–1620`. The nested functions became module-level functions in the
two units. PDF output is byte-identical.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package C, ADR-0109 atomization of the PDF draw dispatch and tag structure.

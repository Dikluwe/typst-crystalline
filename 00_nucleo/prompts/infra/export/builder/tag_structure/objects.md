# L0 — builder/tag_structure/objects
Hash do Código: 12a5f6bb

**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/builder/tag_structure/objects.rs`
**Parent:** `00_nucleo/prompts/infra/export/builder/tag_structure.md`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132

## Purpose

Write the PDF objects of the tag tree: `assign_ids`, `link_refs` (with
`collect_link_refs`), `HeaderInfo`/`headers` (with `gather_headers`),
`header_refs`, `emit_node`, `emit_roots`, `emit_parent_tree` (with
`collect_parent_refs`) and `mark_catalog`.

## Contracts

- `assign_ids` numbers nodes depth-first in tree order, continuing after the
  three root IDs.
- `link_refs` pairs Link nodes, in tree order, with the per-page annotation
  object and ParentTree key prepared by navigation. A page with fewer
  annotations than Link nodes leaves the extra nodes without OBJR.
- `headers` records every TH with ID `U1x{column}y{row}`. `header_refs`
  selects, for a TH, same-table headers of lower level in the same column with
  Column/Both scope; for a TD, same-column Column/Both or same-row Row/Both
  headers; then keeps only the highest level among the candidates.
- `emit_node` writes `/Type /StructElem /S /{role} /P {parent}`; `/K` is the
  children (and an OBJR for a Link annotation with its page), or the page and
  MCID of a leaf. It adds `/Alt` as UTF-16BE hex, `/Lang`, a Table layout
  attribute with optional escaped Summary, TH `/ID`, Scope and Headers, TD
  Headers, and ColSpan/RowSpan only above one. Children follow their parent.
- `emit_roots` writes StructTreeRoot with ParentTree, ParentTreeNextKey (pages
  plus link annotations), IDTree of header IDs and, under UA1, the RoleMap
  Strong/Em → Span; then the Document element listing the top nodes.
- `emit_parent_tree` writes one `/Nums` entry per page, keyed by page index,
  with the page's structure elements ordered by MCID, then one entry per link
  annotation key. It inserts `/StructParents {page}` into each page object.
- `mark_catalog` inserts the StructTreeRoot reference and
  `/MarkInfo << /Marked true /Suspects false >>` into the catalog.

## Invariants

- The ParentTree array index of an element equals its MCID on that page; no
  orphan keys.
- Object writing order is root, Document, elements in tree order, ParentTree.
- Page objects are `3 + page`; the catalog is object 1.

## Moved obligations

From `00_nucleo/prompts/infra/export/builder/metadata.md`: tables preserve
Table/THead/TBody/TR/TH/TD, Summary only on Table, TH Scope Row/Column/Both,
IDs and header associations from logical header carriers, span attributes only
above one; Link annotation OBJR and ParentTree relationships bind the
references prepared by navigation.

## Tests

Covered by `v16_semantic_continuation_tests` in
`03_infra/src/export/builder/tag_structure.rs` and the tagged/PDF-UA export
suites.

## L3 package C (2026-12-04)

Moved from the nested functions of `emit_tag_structure` in
`03_infra/src/export/builder/metadata.rs` at `39c2785aa`: `assign_ids`
`:1017–1024`, `collect_link_refs` `:1026–1050`, `HeaderInfo`/`gather_headers`
`:1052–1082`, `header_refs` `:1084–1126`, `emit_node` `:1128–1230`, roots
`:1232–1257`, `collect_parent_refs`/ParentTree `:1263–1296`, catalog
`:1298–1303`. PDF output is byte-identical.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package C, ADR-0109 atomization of the PDF draw dispatch and tag structure.

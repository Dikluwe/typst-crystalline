# L0 — builder/metadata
Hash do Código: 0a20f322

**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/builder/metadata.rs`
**Governance:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130

## Consumer evidence

`03_infra/src/export/builder/metadata.rs:19` identifies the current exclusive consumer. The clauses below
are checked against that source and its delegated calls. They specify current
export observables and ownership, not full upstream byte or algorithm equality.

## Metadata and identification

Own Info, XMP, timestamps and document/instance ID generation, archival output
intents and PDF/UA viewer preferences. Do not serialize
xref/trailer or attachments; publish the existing stored references for those owners.

Emit Info except in A4/A4f/A4e. Encode Title/Author/Keywords as UTF-16BE hex with BOM
and retain the Typst Crystalline Creator branding. Select the present
CRYSTALLINE_PDF_FIXED_EPOCH value, otherwise SOURCE_DATE_EPOCH, before parsing.
A missing or invalid selected value falls back to current UTC; an invalid primary
value does not retry the secondary variable. Info PDF dates and XMP ISO-8601 dates use that policy.
Always emit a Type Metadata/Subtype XML stream and catalog reference. Escape XML
metacharacters, preserve user metadata presence, application/pdf format, proof
rendition class and selected page count. Generate separate standard-base64 instance
and document identifiers from 16 bytes; tests/fixed-epoch use the existing distinct
constants. An external document ID overrides only the document identifier. Persist
the pair for serialization; do not claim production bytes are globally deterministic.

Use archival identification exactly for the selected mode: A1/A2/A3 have part and
their A/B/U conformance as applicable; A4 has part 4 and rev 2020 without conformance;
A4f/A4e additionally use F/E. Emit the archival namespace only when applicable.
All archival modes receive the output intent and version-selected profile supplied
by the images ICC owner; preserve the GTS_PDFA1 subtype, profile reference and
existing descriptive fields. Do not infer full archival compliance from these fields.

For UA1, emit pdfuaid part 1 before the NPages field and DisplayDocTitle. With archival plus UA1 include
the minimal PDFUAIdentification extension schema, pdfuaid namespace/prefix and
internal Integer part property. Preserve document language in catalog and XMP;
use en only when the document language carrier is absent. Local styled language
does not retroactively replace the document language. Do not add viewer Direction.

## Tagged structure

The tagged structure tree (StructTreeRoot, StructElem, ParentTree, IDTree,
RoleMap, MarkInfo) is owned by
`00_nucleo/prompts/infra/export/builder/tag_structure.md`, with tree
collection in `00_nucleo/prompts/infra/export/builder/tag_structure/collect.md`
and object writing in
`00_nucleo/prompts/infra/export/builder/tag_structure/objects.md`. The former
clauses of this owner on tagged structure, causal text carriers in structure,
explicit structural guards, explicit FrameItem complements and the exhaustive
semantic-boundary classification moved there with their evidence. This owner
keeps the UA identification in XMP, the document language and the
DisplayDocTitle viewer preference.

## Verification

Exercise metadata presence, fixed/external IDs, selected page counts, all archival
variants, UA-only/archival+UA, language and DisplayDocTitle.

## L3 package C (2026-12-04)

At `39c2785aa`, `03_infra/src/export/builder/metadata.rs` had 1620 lines, of
which `emit_tag_structure` occupied `:534–1304` with 13 nested functions and
its tests `:1326–1620`. Both left this file for the tag_structure owners above;
`emit_info`, `emit_pdfa_output_intent`, `emit_xmp_metadata` and
`emit_pdfua_viewer_preferences` remain unchanged. PDF output is byte-identical.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package C, ADR-0109 atomization of the PDF draw dispatch and tag structure.

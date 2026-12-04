# L0 — stream/draw/marked
Hash do Código: d9210e98

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/pdf-group-local-space.toml sha256:94c2f27db514ce909100e929a459524e08ebeb09583f4a39173f53f457c770cd
- 00_nucleo/prompts/_nuclei/pdf-solid-opacity.toml sha256:afd5a809b6e3f2ac1f9a752fb1f6c6d704139eb1f71b085d430d9417f826b04e
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d

**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/stream/draw/marked.rs`
**Parent dispatch:** `00_nucleo/prompts/infra/export/stream/draw.md`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132

## Purpose

Own the marked-content arms `TextReplacement` and `Semantic` in page
coordinates (`top_replacement`, `top_semantic`) and group-local coordinates
(`local_replacement`, `local_semantic`), with the private helpers
`semantic_opening` and `glyph_replacement_can_mark` and the boundary test
`is_ua1_boundary`. ActualText UTF-16 encoding and its BDC/EMC belong to
`00_nucleo/prompts/infra/export/stream/text_replacement.md`; the UA1 leaf
opening stays in the dispatch; MCID numbering belongs to the stream façade;
StructElem, ParentTree and resource IDs belong outside this owner.

## TextReplacement

- When every child is a positioned `Glyph`, the font is not Type1 and no
  child carries a UA1 leaf MCID, paint the glyphs with one marked scope: the
  causal text opens after the first glyph's BT and closes before the last
  glyph's ET. Each glyph keeps its own solid-opacity and text-paint isolation
  (`q … Q`), its GID, position and style; local glyphs use the text reflection
  envelope.
- Otherwise open the ActualText scope, paint the children through the
  dispatch with the replacement scope set and the deferred-restoration request
  on the last child, close the scope, then emit the returned pending `Q`s.
  EMC always precedes those restorations.
- Nested replacements inside an authored replacement are handled by the
  dispatch prelude, which paints their children without another ActualText.

## Semantic

- With tags disabled, a Semantic container is visually transparent.
- With tags enabled, `semantic_opening` opens `/Formula`, `/Lbl`, `/TH` or `/TD`
  with the MCID supplied by the page context. Artifact Header opens
  `/Artifact << /Attached [/Top] /Subtype /Header /Type /Pagination >> BDC`,
  Background opens `/Artifact << /Type /Background >> BDC`, other artifacts use
  `/Artifact BMC`; artifacts consume no MCID. Table, TableHead, TableBody,
  TableRow and the boundary kinds open nothing. A missing MCID opens nothing.
- Children are painted once through the dispatch child loop, then `EMC` closes
  any opened scope. The container returns the children's pending count.
- Under UA1, ParbreakBoundary and ExplicitLinebreakBoundary paint nothing; the
  dispatch returns before its postlude when `is_ua1_boundary` holds.

## Invariants

- BDC/BMC and EMC are balanced per container; q/Q are balanced per glyph.
- Alt text is never painted. No StructElem is manufactured here.
- Unsupported artifact-version and assistive-technology behavior remains
  unproven.

## Moved obligations

- Discretionary hyphen identity:
  `lab/results/construction/diagnostics/identidade-hifen-discricionario-2026-09-28/{initial.json,before/,envelope-probe/}`.
- Large-operator glyph replacement: `math-large-identidade-2026-09-30`; an
  outer scope gave zero-height Poppler boxes, the inside-BT/ET scope restores
  positive boxes and order in both modes. Never infer text from GIDs.
- Solid opacity inside replacements:
  `lab/results/construction/diagnostics/tiling-overlap-2026-10-14/before.json.gz`;
  per-leaf q/ExtGState, discharged only after EMC.
- Semantic opening passed directly to `push_str`
  (`avisos-clippy-tekt-2026-10-15/before.json.gz`).
- Text gradient package approved 2026-11-24
  (`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`):
  the gradient prefix is emitted inside the same isolation as opacity.

## Tests

Replacement and semantic controls run through the dispatch
(`readiness_unicode_outer_replacement_owns_nested_text`,
`solid_alpha_is_scoped_across_text_replacement_and_next_leaf` in
`03_infra/src/export/stream/draw.rs`) and the export-level tagged and PDF/UA
suites.

## L3 package C (2026-12-04)

Moved from `03_infra/src/export/stream/draw.rs` at `39c2785aa`: page arms
`:900–965` (TextReplacement) and `:966–986` (Semantic); local arms
`:1569–1634` and `:1635–1655`; helpers `:258–302` and `:326–334`. Bodies are
moved unchanged; PDF output is byte-identical.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package C, ADR-0109 atomization of the PDF draw dispatch and tag structure.

# L0 — stream/draw
Hash do Código: 0ffe2103

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/export/word-joiner-unicode.toml sha256:3fbe26365aae1904cecc40eb2cb61bd6c73ea0f6a4d84ca9ba7a8820f028075f
- 00_nucleo/prompts/_nuclei/fonts/shaped-face-identity.toml sha256:06ae067763e4c77876f7d999903f2e5e4144df34eb799eb62f2c52a31d8a030b
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/layout/text-separators.toml sha256:88391e330334a2221170109c82b5dbf1fb60c4d2f6e2660e732df24b67554d9f
- 00_nucleo/prompts/_nuclei/paragraph-bidi-origin.toml sha256:a4a76bdb3fa5069232468af724106217bcd1dc85231c9d2cf54b4da69e241425
- 00_nucleo/prompts/_nuclei/pdf-group-local-space.toml sha256:94c2f27db514ce909100e929a459524e08ebeb09583f4a39173f53f457c770cd
- 00_nucleo/prompts/_nuclei/pdf-solid-opacity.toml sha256:afd5a809b6e3f2ac1f9a752fb1f6c6d704139eb1f71b085d430d9417f826b04e
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d



**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/stream/draw.rs`
**Governance:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130

## Consumer evidence

`03_infra/src/export/stream/draw.rs:7` identifies the current exclusive consumer and
declares its unit modules. The clauses below are checked against that source and
its delegated calls. They specify current export observables and ownership, not
full upstream byte or algorithm equality.

## Delegated owners

Each dispatch arm delegates to a free function in its owning unit (ADR-0109 form B):

- `00_nucleo/prompts/infra/export/stream/draw/text.md` owns `03_infra/src/export/stream/draw/text.rs` (Text, TextShaped, TextSeparator, Glyph and the local text reflection envelope).
- `00_nucleo/prompts/infra/export/stream/draw/geometry.md` owns `03_infra/src/export/stream/draw/geometry.rs` (Line, Shape and their line/path/stroke-style helpers).
- `00_nucleo/prompts/infra/export/stream/draw/image.md` owns `03_infra/src/export/stream/draw/image.rs` (Image, EXIF matrix, effective clip).
- `00_nucleo/prompts/infra/export/stream/draw/group.md` owns `03_infra/src/export/stream/draw/group.rs` (Group, Link).
- `00_nucleo/prompts/infra/export/stream/draw/marked.md` owns `03_infra/src/export/stream/draw/marked.rs` (TextReplacement, Semantic).

Units hold a `top_*` (page coordinates) and a `local_*` (group-local
coordinates) function per kind, side by side and separate. Units that recurse
reach the dispatch and the child loops through `super::`.

## Recursive painting

Own the exhaustive static `draw_item_top`/`draw_item_local` dispatch over
`FrameItem`, the child loops `draw_children_top`/`draw_children_local` and the
joiner-pair certificate. Preserve paint order and visit each child exactly once.
Top-level painting uses `page_height - y`; top-level Link children use that same
convention. Local painting runs under a Group matrix that already established
Y-down space. The match stays lean: every arm is one call into its unit, and the
guards (`if defer_restore` on Text and TextShaped) and exhaustive arms are kept.

Each dispatch keeps a common prelude and postlude around the match:

- Inside an authored replacement, a nested TextReplacement paints its children
  directly with the replacement scope, forwarding the deferred-restoration
  request to the last child, and returns their pending count.
- Under UA1, `ua1_leaf_opening` opens `/Span` for textual leaves and `/Figure`
  for images with the supplied MCID; Line and Shape are wrapped in
  `/Artifact << /Type /Layout >> BDC`. Containers and replacements open nothing.
  Every opening is closed with `EMC` after the arm.
- Solid opacity and the text paint prefix open `q` plus their operators before
  the arm; the matching `Q` follows the arm, or is counted as pending when the
  dispatch defers restoration.
- The returned pending count is the arm's own pending restorations plus the
  deferred opacity scope. It equals the number of `q` left open.

With tags disabled, Semantic is visually transparent. Delegate text and geometry
to their units; resource IDs and ParentTree belong outside this owner.

## Readiness: source joiner prefix beside a causal separator (2026-10-28)

### Measurement before decision

readiness-fixes-2026-10-28/fraction-{candidate,extras}/comparison.json retain
identical original outline PDF/SVG paint after the allocation correction but
failed exact word strings. outline-scope-experiment/receipt.json binds exact
QDF/PDF/source/tool/worker hashes, HEAD/dirty stat, UTC, commands, frozen
compiler inputs and independent rasters. Two separate scopes pass exact words and
0.001pt boxes with identical paint: the existing space carries space+U+2060 and
the original shaped run carries only its suffix. wj-before/receipt.json binds the
joined/split DejaVu sources, compiler/oracle bytes and source hashes. This is
observable text identity/bounds, not byte or operator parity.

### Exclusive responsibility and acceptance

Own a private typed certificate for two adjacent original leaves in the SAME parent: causal TextSeparator with positive finite advance, followed by TextShaped starting with one or more U+2060. Require identical style, no BidiSpan, LTR/default direction, finite positions, same baseline and exact separator.x+advance==run.x. Require the actual supplied face's empty-space glyphs for the complete leading prefix, each with zero advance/offset, and the same selected font-resource identity for separator and shaped run; bitmap/Type1/missing-face or unproved cases refuse. Do not create a separator from distance, cross Group/Link/Semantic boundaries or pair inside any authored TextReplacement. Preserve original item references and MCIDs, parent bbox, opacity/clip/transforms/paint order and deferred restores.

For a certified pair, delegate separate scopes: the separator paints its original
U+0020 with ActualText original-space+leading-prefix; the shaped item paints its
ORIGINAL payload with ActualText exact-remainder. A private pair helper serves
page assembly and both child loops. Never clone a leaf or build a synthetic
FrameItem.

### Measured authored Group-tail refinement

wj-readiness-green.json/log and wj-candidate1-source.json.gz freeze the first
candidate at HEAD 212aed0449150dd296ceea13fc2be665cc5db01a. Carry the existing
deferred-restoration request to the original last child through Group, Link and
Semantic and return its pending graphic tails so the enclosing authored
ActualText closes before them. Keep pairs disabled inside an authored
replacement. The Group side of this obligation is in
`00_nucleo/prompts/infra/export/stream/draw/group.md`.

## Effective face in the pair certificate

`identidade-fonte-shaped-2026-10-05/{initial.json.gz,probe.txt,bilateral.json}`
and manifesto `f4a17206500baf5952f898135944d55f9fca905285eafc995315ead1121dd409`
approve TextShaped.font. In the multifont scenario the pair certificate compares
the bound resources of separator and run by original face plus axes, never by
names or slots alone. Shared invariants remain in the pinned shaped-face-identity
nucleus.

## Exhaustive existing FrameItem decisions

`lab/results/construction/diagnostics/tekt-frame-items-2026-10-16/before.json.gz`
retains the pre-code AST classification. `ua1_leaf_opening` lists every
non-leaf FrameItem explicitly (TextReplacement, Semantic, Line, Shape, Group,
Link) instead of a wildcard. The dispatch matches and every unit match stay
exhaustive; no `_` arm over a domain enum and no compound guard.

## Verification

Check top/local coordinate composition, nested reflection, clips, balanced
semantic/artifact envelopes, UA1 boundary/leaf behavior and the joiner pair.
The dispatch tests in `03_infra/src/export/stream/draw.rs` keep the cross-unit
controls: joiner-prefix eligibility and MCIDs, nested authored replacement,
Group composition and clip, Shape paths inside Groups, unpainted-path isolation
and solid alpha across a replacement. Test fixtures use the shared glyph storage
of `00_nucleo/prompts/core/entities/shared_glyphs.md` through `.into()`.

## Moved clauses

The following historical clauses now live with the unit that holds their code,
with their evidence paths:

- Effective image clipping, EXIF and SVG/SVGZ image metadata → `00_nucleo/prompts/infra/export/stream/draw/image.md`.
- Text identity dispatch, certified terminal literal-space boundary, authored
  replacement text scope and local text reflection → `00_nucleo/prompts/infra/export/stream/draw/text.md`.
- Unpainted paths, conic occurrence transport, prepared Shape fixture transport,
  R5 line coordinates, issue 8894 cap and issue 8583 stroke style → `00_nucleo/prompts/infra/export/stream/draw/geometry.md`.
- Nested affine groups and clip scope, approved paint-root transport → `00_nucleo/prompts/infra/export/stream/draw/group.md`.
- Glyph-only replacement scope, solid opacity inside replacements, semantic and
  artifact openings, text gradient prefix → `00_nucleo/prompts/infra/export/stream/draw/marked.md`.

## L3 package C (2026-12-04)

At `39c2785aa`, `03_infra/src/export/stream/draw.rs` had 2663 lines:
`draw_item_top_inner` at `:354–1000` (match `:399–987`) and
`draw_item_local_inner` at `:1048–1668` (match `:1093–1656`), with the arm
bodies inline. The arm bodies, their helpers and the single-unit tests moved to
the five units above; the dispatch keeps its preludes, postludes, guards,
exhaustive arms, the child loops, the joiner-pair certificate and
`ua1_leaf_opening`. PDF output is byte-identical.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package C, ADR-0109 atomization of the PDF draw dispatch and tag structure.

# L0 — stream/draw/text
Hash do Código: 96e42665

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/export/word-joiner-unicode.toml sha256:3fbe26365aae1904cecc40eb2cb61bd6c73ea0f6a4d84ca9ba7a8820f028075f
- 00_nucleo/prompts/_nuclei/fonts/shaped-face-identity.toml sha256:06ae067763e4c77876f7d999903f2e5e4144df34eb799eb62f2c52a31d8a030b
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/layout/text-separators.toml sha256:88391e330334a2221170109c82b5dbf1fb60c4d2f6e2660e732df24b67554d9f
- 00_nucleo/prompts/_nuclei/paragraph-bidi-origin.toml sha256:a4a76bdb3fa5069232468af724106217bcd1dc85231c9d2cf54b4da69e241425
- 00_nucleo/prompts/_nuclei/pdf-group-local-space.toml sha256:94c2f27db514ce909100e929a459524e08ebeb09583f4a39173f53f457c770cd

**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/stream/draw/text.rs`
**Parent dispatch:** `00_nucleo/prompts/infra/export/stream/draw.md`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132

## Purpose

Own the draw arms for the textual leaves `Text`, `TextShaped`,
`TextSeparator` and `Glyph`, in page coordinates (`top_*`) and in
group-local coordinates (`local_*`). Each function receives the item or its
bound fields from the exhaustive dispatch in
`03_infra/src/export/stream/draw.rs` and writes text operators to the page
stream. Glyph selection, encoding, ToUnicode, compact/verbose envelopes and
faux-bold remain with the stream text owner
`00_nucleo/prompts/infra/export/stream/text.md`; separator emission remains
with `00_nucleo/prompts/infra/export/stream/separator.md`.

## Functions and contracts

- `top_text`, `top_shaped`, `top_glyph` paint at `(x, page_height - y)`.
  `top_separator` passes the same point to the separator owner.
- `top_text_deferred` and `top_shaped_deferred` are the forms requested by the
  dispatch for the last visual child of a TextReplacement. They paint the
  same operators and return whether a graphics restoration is pending, without
  emitting it.
- `local_text`, `local_shaped`, `local_glyph`, `local_separator` wrap the
  call in the reflection envelope `q / 1 0 0 -1 0 0 cm / Q` opened by
  `group_text_flip_open` (which returns `-y`) and closed by
  `group_text_flip_close`. Under the Group matrix this restores the text
  helpers' Y-up precondition: glyphs stay upright and the reflected
  coordinate returns to the local Y-down position.
- `local_text_deferred` and `local_shaped_deferred` open the same reflection
  inline, leave it open and return the number of pending restorations: one for
  the reflection plus one when the text helper leaves its own tail pending.
- A `TextShaped` with a supplied occurrence string delegates to the stream
  text owner's occurrence emitter. Inside an authored replacement it uses the
  inner kernels without automatic Unicode ActualText. Otherwise it uses the
  ordinary compact or verbose emitter selected by `StreamMode`.
- `TextSeparator` passes its `origin` and `bidi` span unchanged; with an
  occurrence string it uses the separator owner's marked form.

## Invariants

- Paint each leaf exactly once, with its original glyphs, face, style,
  position and advance. Never add an advance, infer a separator from distance
  or emit invisible text.
- The returned pending count equals the number of `q` left open. Every
  non-deferred path is q/Q balanced.
- Use the `TextShaped.font` face supplied by the shaper; a `None` face follows
  the legacy resolution.

## Moved obligations

The following clauses of `00_nucleo/prompts/infra/export/stream/draw.md`
govern this code and are restated here.

- Local text reflection: measured mirrored glyphs under a Group `cm`
  (`.typ/sec_36.typ`); the reflection envelope with `(x, -y)` restores the
  helpers' precondition.
- TextSeparator: RED source→PDF probes in
  `lab/results/construction/diagnostics/fatia-funcional-tekt-2026-09-28/`;
  delegate in top/local coordinates with no added advance. Both dispatches
  pass `origin` and `bidi.as_ref()`; certification and ActualText stay with the
  separator owner
  (`lab/results/construction/diagnostics/espaco-terminal-2026-10-06/before.json`).
- Deferred restoration: `lab/results/construction/diagnostics/identidade-hifen-discricionario-2026-09-28/envelope-probe/`
  shows EMC must precede the pending Q; the private deferred variants emit the
  text and report whether Q is pending, with no operator-text scanning.
- Authored replacement scope: inside an outer TextReplacement, shaped painting
  uses the existing kernels without automatic Unicode ActualText
  (`readiness-fixes-2026-10-28/unicode-alias-green.log`).
- Joiner-prefix occurrence: the shaped run of a certified pair paints its
  original payload with the exact remainder as ActualText
  (`readiness-fixes-2026-10-28/outline-scope-experiment/receipt.json`).
- Effective face: `identidade-fonte-shaped-2026-10-05/` and the approved
  manifesto `f4a17206500baf5952f898135944d55f9fca905285eafc995315ead1121dd409`.

## Tests

The text arms are exercised through the dispatch tests in
`03_infra/src/export/stream/draw.rs` (joiner pair, nested replacement, solid
alpha with text) and the stream text owner's tests.

## L3 package C (2026-12-04)

Moved from `03_infra/src/export/stream/draw.rs` at `39c2785aa`: page arms
`:400–419` (Text deferred), `:420–476` (TextShaped deferred), `:477–498`
(TextSeparator), `:503–562` (TextShaped), `:564–584` (Text), `:601–623`
(Glyph); local arms `:1094–1125`, `:1126–1197`, `:1198–1214`, `:1436–1496`,
`:1497–1518`, `:1519–1542`; reflection helpers `:1019–1027`. Bodies are moved
unchanged; PDF output is byte-identical.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package C, ADR-0109 atomization of the PDF draw dispatch and tag structure.

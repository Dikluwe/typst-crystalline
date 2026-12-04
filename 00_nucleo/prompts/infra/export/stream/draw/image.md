# L0 — stream/draw/image
Hash do Código: d636aef5

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/pdf-group-local-space.toml sha256:94c2f27db514ce909100e929a459524e08ebeb09583f4a39173f53f457c770cd
- 00_nucleo/prompts/_nuclei/svg-preparation.toml sha256:fe0ab743c1021c51893406cde3ae40925535e1739888ef9b8287f66edfdaf896

**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/stream/draw/image.rs`
**Parent dispatch:** `00_nucleo/prompts/infra/export/stream/draw.md`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132

## Purpose

Own the `Image` draw arm in page coordinates (`top`) and group-local
coordinates (`local`), the private EXIF matrix composition
`image_exif_matrix` and the clip decision `image_clip_needed`. Image
resources, XObject naming and encoding belong to the images owners; this unit
only references the XObject already registered in the page context.

## Functions and contracts

- An image whose data pointer has no registered XObject paints nothing.
- `top` emits `q`, an optional clip `x y w h re W n` (three decimals), then
  `a b c d e f cm /Name Do Q` with five decimals. The image's lower-left corner
  is at `page_height - y - height`; the clip rectangle is reflected the same
  way.
- `local` emits the same structure at local `(x, y)` with three-decimal matrix
  and clip values.
- `image_exif_matrix` composes the EXIF orientation 1–8 with the final layout
  width and height (already swapped by L1 for orientations 5–8) and the
  position, once. Orientation 1 and unknown values are the identity placement.
- `image_clip_needed` is true only when the transformed image rectangle is not
  entirely contained in the clip rectangle. Any exceeding edge keeps the clip;
  exact point geometry, no epsilon.

## Invariants

- Each image is q/Q balanced. Alt text is never painted.
- Same clip decision in top and local space.

## Moved obligations

- Effective image clipping: bilateral `image.typ` (1×1 JPEG, 80×80pt target)
  differed by 321 edge pixels at 144 dpi because an unneeded clip preceded the
  placement; omit the clip only when the image is contained.
- EXIF: matrices compose once at the existing precision; JPEGs are not
  re-encoded.
- SVG/SVGZ materialization: image literals carry the approved optional
  format/SVG metadata (`lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`);
  frame geometry and raster behavior are unchanged.

## Tests

`03_infra/src/export/stream/draw/image.rs` holds
`image_clip_is_emitted_only_for_real_crop_in_top_and_local_streams` and
`exif_rotation_preserves_image_origin`.

## L3 package C (2026-12-04)

Moved from `03_infra/src/export/stream/draw.rs` at `39c2785aa`: page arm
`:624–666`, local arm `:1394–1430`, helpers `:222–256`, tests `:2090–2128`.
Bodies are moved unchanged; PDF output is byte-identical.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package C, ADR-0109 atomization of the PDF draw dispatch and tag structure.

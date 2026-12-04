# L0 — stream/draw/group
Hash do Código: 4725c227

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/pdf-group-local-space.toml sha256:94c2f27db514ce909100e929a459524e08ebeb09583f4a39173f53f457c770cd
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff

**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/stream/draw/group.rs`
**Parent dispatch:** `00_nucleo/prompts/infra/export/stream/draw.md`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132

## Purpose

Own the container arms `Group` and `Link` in page coordinates (`top_group`,
`top_link`) and group-local coordinates (`local_group`, `local_link`).
Children are painted through the parent dispatch's child loops
(`draw_children_top`, `draw_children_local`), reached through `super::`.

## Functions and contracts

- `top_group` opens `q` and concatenates the Group matrix with the Y axis
  flipped, `a -b c -d (x + tx) (page_height - y - ty) cm` (six decimals for the
  linear part, five for the translation). This establishes Y-down local space
  for the children.
- `local_group` opens `q` and concatenates `a b c d (x + tx) (y + ty) cm`
  without a second reflection, because the enclosing Group already set Y-down.
- Both apply the optional clip mask once, over the full inner size, with
  `emit_shape_path_local` followed by `W n`, inside the Group's own `q`.
- Both pass the Group's bounding box (`group_bbox_from_fields`) to the children
  as their parent box.
- A Group with `paint_root` sets the page context's text paint root to itself
  for its children and restores the outer root afterwards.
- With `defer_restore`, the Group leaves its `Q` open and returns its own
  restoration plus the children's pending count; otherwise it emits `Q` and
  returns 0.
- `top_link` paints the children through the page-coordinate dispatch, so
  top-level Link children keep `page_height - y`. `local_link` paints them in
  the current local space with the inherited parent box. Neither emits an
  annotation; annotations belong to the navigation owner.

## Invariants

- Clip and matrix never leak to siblings: both stay inside the Group's q/Q.
- Rotation, reflection, scale and shear are preserved; no bounding-box
  substitution.
- The deferred-restoration request reaches the original last child through
  Group and Link so an enclosing authored ActualText closes before the Group's
  pending restorations.

## Moved obligations

- Nested affine groups:
  `lab/results/construction/diagnostics/grupos-aninhados-2026-10-13/before.json.gz`
  measured local Groups discarding position, matrix and clip.
- Top-level Link children previously took the local path and landed at the
  page bottom; they follow the page-coordinate path.
- Paint roots: `lab/results/construction/diagnostics/paint-root-2026-10-14/before/results.json.gz`;
  the received `paint_root` is preserved, never inferred from dimensions,
  clipping or transforms. Text gradient paint tracks the root around Groups.
- Measured Group tail in an authored replacement:
  `readiness-fixes-2026-10-28/wj-readiness-green.json`.

## Tests

Group composition and clip controls (`nested_group_*`,
`r5_local_path_remains_inside_its_transformed_clip`,
`unpainted_path_does_not_escape_its_group_into_sibling_paint`) exercise Group
together with Line or Shape and stay in `03_infra/src/export/stream/draw.rs`.

## L3 package C (2026-12-04)

Moved from `03_infra/src/export/stream/draw.rs` at `39c2785aa`: page arms
`:835–884` (Group) and `:890–899` (Link); local arms `:1348–1392` (Group) and
`:1559–1568` (Link). Bodies are moved unchanged; PDF output is byte-identical.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package C, ADR-0109 atomization of the PDF draw dispatch and tag structure.

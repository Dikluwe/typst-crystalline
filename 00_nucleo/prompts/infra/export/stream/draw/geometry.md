# L0 — stream/draw/geometry
Hash do Código: af90d4fd

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/pdf-conic-placement.toml sha256:3d2d44a53e9fb6a6c8d59ddee7b362412ae0ab05fac0e37e50ddf731d987c132
- 00_nucleo/prompts/_nuclei/pdf-group-local-space.toml sha256:94c2f27db514ce909100e929a459524e08ebeb09583f4a39173f53f457c770cd
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff

**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/stream/draw/geometry.rs`
**Parent dispatch:** `00_nucleo/prompts/infra/export/stream/draw.md`
**Governance:** ADR-0107, ADR-0109, ADR-0127, ADR-0129, ADR-0132

## Purpose

Own the draw arms for `Line` and `Shape` in page coordinates (`top_line`,
`top_shape`) and group-local coordinates (`local_line`, `local_shape`), plus
the private helpers `emit_shape_line`, `emit_positioned_line`,
`emit_straight_path` and `emit_shape_stroke_style`. Shape primitives
(rounded rectangles, local clip paths, paint emission, bounding boxes) stay in
`03_infra/src/export/stream/shape.rs` under
`00_nucleo/prompts/infra/export/stream/shape.md`; this unit only composes them.

## Functions and contracts

- `top_line` emits `q [RG] w [J] x1 y1 m x2 y2 l S Q` with endpoints at
  `page_height - y` and five decimals; `local_line` emits the same structure
  in local coordinates with one decimal. A `None` color and a Butt cap emit no
  prefix.
- `top_shape`/`local_shape` open `q`, emit fill paint, then stroke style and
  stroke paint, then the path for the `ShapeKind`, then exactly one paint
  operator: `B` (fill and stroke), `f` (fill), `S` (stroke) or `n` (neither),
  then `Q`. The top form places the shape at `page_height - y - height`; the
  local form uses `y` unchanged because the enclosing Group already set Y-down.
- Fill and stroke paints receive the current Shape item and the effective
  bounding box: `parent_bbox_at_emit` on the page, `parent_bbox_at_emit`
  falling back to the dispatch's `parent_bbox_override` in local space.
- `emit_shape_stroke_style` serializes the prepared `FrameStroke` cap, join
  (`1 j`/`2 j`), miter limit when not 4 (`M`, five decimals) and dash array and
  phase (`d`), with `LineWidth` dash entries resolved to the thickness.
- `ShapeKind::Line` translates to its physical start endpoint (offset by the
  size on negative `dx`/`dy`) and draws the signed delta, with a `cm` that
  reflects Y on the page (`1 0 0 -1`) and does not reflect in local space.
- `ShapeKind::Path` of exactly `MoveTo`+`LineTo` with no Tiling paint uses the
  same positioned-line form. Other paths emit `m`/`l`/`c`/`h` with two
  decimals; local points are `pos + point` in Y-down with no extra negation.

## Invariants

- Each Shape is q/Q balanced and its path is always consumed by a paint
  operator or `n`, so it never joins a later paint or clip.
- Line and path coordinates keep five-decimal precision for the positioned
  form; no double reflection inside Groups.
- Never resolve font-relative thickness here; the prepared scalar is used.

## Moved obligations

- Unpainted paths: `lab/results/construction/diagnostics/pdf-caminho-vazio-2026-10-14/before-full/results.json.gz`
  measured an invisible Rect/Ellipse/RoundedRect path joining the next paint;
  both dispatches end such a path with `n` before `Q`.
- Conic occurrence: `lab/results/construction/diagnostics/conic-posicionamento-2026-10-14/placement-before.json.gz`;
  pass the current Shape item to the fill/stroke helpers, with the Pattern
  matrix prepared elsewhere.
- Prepared Shape transport: Shape carries `FramePaint`/`FrameStroke`
  (`lab/results/construction/diagnostics/tiling-nativo-2026-10-14/before.json.gz`,
  manifesto `d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d`).
- R5 line coordinates: `lab/results/construction/diagnostics/painting-r5-2026-10-24/`
  (`before-local/receipt.json`, `residual-experiments/receipt.json`); signed
  deltas from the physical start, top reflection, local translation only, and
  the straight-path form.
- Issue 8894 cap: `lab/results/construction/diagnostics/issue-8894-2026-10-31/before.json`;
  serialize the prepared cap inside the existing q/Q.
- Issue 8583 stroke style: `lab/results/construction/diagnostics/issue-8583-2026-10-31/`;
  preserve join, miter limit and dash array/phase in both scopes.

## Tests

`03_infra/src/export/stream/draw/geometry.rs` holds
`r5_shape_line_endpoints_keep_fractional_geometry_and_local_direction`,
`r5_straight_path_keeps_its_start_and_fractional_signed_endpoint`,
`issue8894_shape_keeps_cap_in_top_and_local_pdf` and
`issue8583_pdf_preserves_prepared_side_stroke_styles`. They interpret the
emitted operators independently of the emitter. Shape-in-Group and
unpainted-path controls stay with the dispatch tests.

## L3 package C (2026-12-04)

Moved from `03_infra/src/export/stream/draw.rs` at `39c2785aa`: page arms
`:585–600` (Line) and `:667–834` (Shape); local arms `:1215–1345` (Shape) and
`:1543–1557` (Line); helpers `:1670–1728` and `:2639–2663`; tests
`:1943–1990`, `:2035–2088`, `:2527–2637`. Bodies are moved unchanged; PDF output
is byte-identical.

Approved on 2026-12-04 (“Sim, confirmo”): L3 package C, ADR-0109 atomization of the PDF draw dispatch and tag structure.

# L0 — stdlib/shapes/frame
Hash do Código: 88e12372

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/set/declared-properties.toml sha256:f6c29c882bcf71b8a9c01b5821c5de90850ae02f92c81cc18162cdfd6299a5db

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/shapes/frame.rs`
**Governance:** ADR-0107, ADR-0127, ADR-0129, ADR-0132.

## Contract

Own the admission, normalization and construction shared by rect, square, circle and
ellipse, and the pure projection of declared properties onto every shape.

- One optional positional body: content, string, symbol or none. Anything left over
  fails with `unexpected argument` at its span. A body is never discarded.
- `circle.radius` becomes equal width and height, `square.size` the same; with either
  of them, width or height is `unexpected argument: NAME`. An auto radius or size
  leaves width and height free.
- width and height admit auto, relative length and, for height, fraction, plus the
  existing numeric extension. inset and outset admit relative lengths or a dictionary
  of sides; the default inset is 5pt. stroke admits auto, none, every stroke form and,
  for rect and square, a dictionary of sides. An auto or absent stroke is 1pt black
  without fill and nothing with fill, decided after declarations are applied.
- The lexical named arguments are kept with the element. Declarations fill what they
  omit: stroke folds by side and component, inset and outset by side, anything else
  is taken whole. An explicit auto stroke restores the default. Declared values are
  admitted only if this same construction accepts them; a declared fraction has no
  effect yet.
- With a body the result is a Block whose outline is the shape, so every traversal of
  a Block reaches the body once. Without a body it stays a leaf Shape.

Line, polygon and curve keep their own construction; only their omitted paint, and for
line its extent, is projected.

## Acceptance

RED→GREEN for each clause through the CLI and unit controls for normalization, folding
and leftovers. No shape loses its body.

## Evidence

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/shapes-package-2026-11-24.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `rect`, `square`, `circle` and `ellipse` report `UnexpectedNamedArgument`, `UnexpectedArgument` and `ExpectedFound` as keyed messages. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Shape field and block stroke parity (2026-12-08)

Measurement: at HEAD `4d4a2d50d` (clean tree) the base release binary and the vanilla oracle `lab/typst-original/target/release/typst` (pin in `lab/parity/vanilla.json`) ran every section of visualize/*.typ, layout/container.typ, styling/*.typ, layout/flow/*.typ and layout/table.typ with the shared test preamble. Only `visualize/stroke.typ` `stroke-fields-complex` (`shape does not have field "stroke"`) and `styling/show.typ` `show-selector-where` (`unexpected key "left"`) differed among the sections this package concerns. Vanilla `visualize/shape.rs`, `line.rs`, `polygon.rs` and `curve.rs` declare the fields measured with the oracle: `rect(..)[x].fields()` gives width, height, fill, stroke, radius, inset, outset and body in declaration order; `square(size: 2pt)` gives width and height; `circle(radius: 2pt)` gives width and height `0% + 4pt`; sides and corners collapse to one value when uniform (`layout/sides.rs:206-231`, `layout/corners.rs:148-173`).

What must hold: `shape_field_names` lists each shape's fields; `shape_fields` projects the given constructor arguments into language values: lengths as relative lengths, strokes as stroke values (per side for rect and square), corners and sides with vanilla key precedence and collapse, line points as arrays of relative lengths, polygon vertices from the given points, curve components as given. `polygon.regular` keeps its `Geometry` origin and is not covered.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of shape fields and block strokes without a pipeline phase change.

## Relative polygon vertices (2026-12-09)

**Measurement.** Vanilla `lab/typst-original/crates/typst-library/src/visualize/polygon.rs:48` stores `vertices: Vec<Axes<Rel<Length>>>`; `lab/typst-original/crates/typst-layout/src/shapes.rs:308-323` (`layout_polygon`) resolves each vertex at layout with `resolve(styles)` and `relative_to(region.size)` and sizes the frame by the largest vertex from the origin, failing with `cannot create polygon with infinite size`. At the base, `01_core/src/compiler/stdlib/shapes/coordinates.rs:57-82` rejected `Ratio` and `Relative` components with `RelativeCoordinateUnsupported` and `01_core/src/compiler/stdlib/shapes/polygon.rs:27` converted every vertex to points during evaluation, dropping `em`. Four upstream sections failed only in crystalline with “a relative coordinate cannot be resolved at evaluation time”: `visualize/polygon.typ` `polygon`, `layout/hide.typ` `hide-polygon`, `visualize/tiling.typ` `tiling-relative-polygon` and `layout/grid/grid.typ` `issue-grid-skip`. Vanilla probes: `repr(polygon((0pt, 0pt), (100%, 5pt), (50%, 1em + 10%)).vertices)` is `((0% + 0pt, 0% + 0pt), (100% + 0pt, 0% + 5pt), (50% + 0pt, 10% + 1em))` and two such calls are equal; with 10pt text `measure(polygon((0pt, 0pt), (1em, 1em)))` is 10pt by 10pt (base: 0pt by 0pt); `polygon((0pt, 0pt), (100%, 0pt), (50%, 100%))` in a 30pt by 20pt box fills the box; in an auto-height page a vertical ratio resolves to zero.

Provenance: base commit `f2e71ac7e` (clean tree; release product binary SHA-256 `12b27e90708f428b88514cdf7948058d7f87f120586c5e18e260ce7657b1a4b7`); after: the uncommitted working tree of this package (2026-12-09, files listed by `git diff HEAD --stat`); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`). Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard test preamble and `--root lab/typst-original/tests` from a scratch directory under that tree, removed afterwards.

**What must hold.** The shape record built here initialises the new `ShapeExtra::vertices` to `None`; nothing else changes.

Approved on 2026-12-09 (“Polígonos relativos”): relative polygon vertices resolve at layout as in vanilla; reviewed and approved by the user on 2026-12-09 (“Aprovar e commitar”).

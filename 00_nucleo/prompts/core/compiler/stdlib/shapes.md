# L0 — stdlib/shapes — geometric primitive façade
Hash do Código: 54a6680c

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/stdlib/shapes.rs`

## Evidence before specification

Exclusive L1 façade/test/reexport consumer `01_core/src/compiler/stdlib/shapes.rs`; canonical `00_nucleo/prompts/core/compiler/stdlib/shapes/` child owners implement paint/rect-square/ellipse-circle/line/coordinates/polygon/curve. Shared `00_nucleo/prompts/core/compiler/stdlib/mod.md` conventions. This accumulated language catalog is cross-owner boundary criteria, not façade algorithm ownership. Historical probes against `9f2b6e8715237cb086899a42873660fe744622e8` retain their original snapshot limits and do not certify later pins. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for new comparisons. Language semantics, syntax, morphology and observable diagnostics govern acceptance; enum/match/algorithm structure is mechanics. Source inspection is not inferred upstream intent.

Measured Length-only Polygon versus numeric legacy Curve tuples (P734/P741) separates public semantics and geometry phase; container-relative percent and unavailable inline-height base were explicit scoped debt, not zero cast. P1286 line probes/pinned shapes 28-51 distinguish absolute nonzero start/max-of-coordinates size from absdelta/bbox normalization. String paint rejection measured at baseline 3360722a3eb3b63371d2ad9e2d1758d85cd9f98d refutes duplicate 19CSSpalette; explicit owner compatibility-break approval 2026-09-18 after proposale5505f17c covers deletion, never automatic removal of other extensions.

Regular Polygon 2026-09-21/586e1bd43fae probes/pinned polygon 53-88 measure namespace/size 1em/vertices 3/u64/degenerate 0-2/closedN+1/normalization; human confirmation after 3ac60a578 approves route, no public entity. Independent 8 RED integration replaced prohibited f64sin/cos in both production/test with permitted deterministic libm equivalents; no new architectural dispatch. Full exact former source/formula/probes remain `lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/compiler/stdlib/shapes.md`.

## Exclusive façade and preserved geometric surface

Preserve static native signatures `(ctx,args,world,current_file) -> SourceResult<Value>`, child reexports and local regressions. Add no dynamic dispatch, I/O, global state or entity rendering. Child paint helpers retain typed Color and Paint Color/Tiling/Gradient/None where permitted. Required Stroke conversion and rich Stroke preserve paint/thickness/cap/join/dash/miter/overhang/presence. Later transported rich fields supersede the old nonexistent-rich-Stroke scope-out. Remove the local String color palette, reject String fill/stroke with measured errors and preserve omission/default-None semantics; add no copied palette or name lookup.

Rect width/height are optional Length/legacy point numbers where permitted by its child. Named fill is Paint, with stroke and radius. The common Rect shape needs no Square entity. Default black1pt applies only when both fill and stroke are absent; fill without stroke means no stroke. Explicit none follows the later optional-stroke nucleus/uniform-Dict amendment rather than being ignored. Per-side dictionaries retain the unsupported uniform-entity compatibility gap. Ellipse has the same dimension/paint defaults; Circle uses twice the radius for both dimensions. Square requires positional/named width, defaults height to width and accepts an explicitly different height as generic Rect. No new Value/Content/layout/render follows. Child-specific cast/default gaps remain, without a blanket morphology-parity claim.

Line's legacy dx/dy default0/0, using Length/legacy numbers, black1pt and no fill. start defaults(0,0) and may accompany end or length/angle; end is a coordinate pair exclusive with dx/dy. With end supplied, ignore length/angle. Otherwise the length/angle form defaults30pt/Angle0 and computes endpoint=start+length×(cos(angle),sin(angle)), including negative length. Wrong angle reports `expected angle, found {type}`. dx/dy conflicts with length/angle/end. The bare legacy zero-length line deliberately remains compatible despite upstream's30pt default. Nonzero start uses existing open Path MoveTo(start)/LineTo(end), with width=max(0,start.x,end.x), height=max(0,start.y,end.y), never max−min, absolute delta or rebasing. Zero origin may retain Line. Eval invents no percentage/em resolution; unmeasured mixed percentages/infinities/clipping stay Unknown.

Polygon takes variadic coordinate pairs of Length only, rejecting Float/Int with exact `expected relative length, found integer` or the corresponding float diagnostic. Ratio/em/Relative without a dimension retain explicit graded scope-out, not a false relative-type error or silent zero. Build the existing Move-Line-Close path and path_bbox dimensions; default black1pt when neither paint is supplied, and no stroke for fill-only. Curve's numeric tuple extension does not expand Polygon. No abrupt entity/inline-subframe/export-stream change follows from this façade.

Curve accepts variadic Content::Curve segments or legacy tuples named move,line,cubic(control1,control2,end),quadratic(control,end),close. Quadratic converts to cubic with C1=(P0+2C)/3 and C2=(P2+2C)/3. Tuple close is straight; namespaced curve.close defaults Smooth, with straight mode explicit. Preserve smooth terminal/opposite/start-control geometry rather than prematurely collapsing to ClosePath. Concatenate through the existing arbitrary path/path_bbox. Preserve fill-rule non-zero(default)/even-odd through Shape/frame, rich Stroke, default black1pt and no stroke for fill-only. Invalid outer input reports `expected content, found {type}`; inner coordinates/arity/unknown kinds keep legacy errors. Namespace Move/Line/Cubic/Quad/Close are pure Content::Curve constructors using the shared Length/Float/Int pair-to-points extractor. Existing calc/layout owns geometry; duplicate no Paint/path helper.

polygon.regular is a qualified member of the existing polygon Func namespace, native name polygon.regular, without wrapper/entity. It accepts only named size (Length, default1em, circumscribed diameter), vertices (u64, default3) and fill/stroke with base Polygon fallback. Negative vertices report `number must be at least zero`; Float `expected integer, found float`; unknown named `unexpected argument: <nome>`; any positional `unexpected argument`. Degenerate0/1/2 vertices are accepted. Keep the measured formula radius=size/2 and angle(i)=π×(1/2−1/N)+2π×i/N. For i=0..=N, compute(radius×cos(angle)+radius,radius×sin(angle)+radius), fold minima starting at(radius,radius), then subtract minima from each coordinate. Preserve N+1 points/repeated first/normalization with deterministic libm cos/sin. Reuse Paint/Stroke/path_bbox/Move-Line-Close/ShapePath. The archived upstream “byte-by-byte” wording prescribes this formula, not Rust bytes as acceptance. Copy no macro/representation/performance gate.

## Acceptance and explicit limits

Preserve façade tests/reexports/child 1:1 pins and independent expected values/tolerances. Rect/Ellipse/Circle/Square basic dims/fill/stroke/omission/unknown; line legacy negative/end start/length angle/precedence/nonzero negative origin/logical max box; Polygon closed vertices/numeric rejection/percent scope-out/default paint; Curve tuple+Content concatenation/quad formula/smooth versus straight/fill-rule/errors; regular 3→4 coordinates/default 1em/zero 1-2/negative float/extra/unknown/qualified identity/deterministic points. Actual geometric/paint output—not representation/group counts or mirrored implementation formula alone—governs; original independent regular oracle remains historically measured, later controls need meaningful language refutation.

No new public ShapeKind/Value/Content/phase/default/compatibility from form-B extraction. Rich per-side Stroke/relative Polygon-curve coordinates/complete Square defaults/ratio Line/current unmeasured geometry remain scoped gaps with own measured carriers/gates; cannot mask by dropping Paint/Stroke. L0 before RED→GREEN/full L1/shapes suites/build/crystalline-lint/strict lineage/restricted reseal, no unmeasured speed claim or exporter implementation authority from façade.


## Ratified Circle constructor origin

### Evidence and approval before implementation

At HEAD `954d13185e26a1ed90f6d7c60f6ba27760ca9889`, the source/owner audit in
`lab/results/v16-corrections-2026-10-19/circle-origin/l0-before.json` freezes
UTC, exact diffstat and hashes. The approved proposal
`lab/results/v16-corrections-2026-10-19/batch-f/agents/geometry/circle-deferred/proposal/review.md`
(SHA-256 `5b7136bc18f419004113d8d83c9c54adb816e3b70389039aeeed35e1c6f772e8`)
binds the baseline equality and rejected full-Length candidate receipts.
`stdlib/shapes/ellipse.rs:92-104` erased the em component;
`entities/elements/shape.rs:21-29` used one geometry carrier for both constructors.
Those observations concern language identity and geometry, not mandatory upstream
Rust structure. The explicit user approval is recorded in
`lab/results/v16-corrections-2026-10-19/circle-origin/approval-receipt.json`;
it satisfies ADR-0127 section 2 for exactly this public type/field and migration.

### Exclusive approved responsibility

Keep the facade's signatures/reexports/tests and all unrelated geometric
contracts. Native Circle now has distinct typed constructor origin while sharing
ShapeKind::Ellipse rendering with generic Ellipse. Its child owner specifies
canonical full-Length radius, preserved numeric extension and explicit Auto debt.
The historical no-new-public-field/compatibility exclusion is superseded only by
the approved ShapeOrigin type and ShapeElem.origin migration. Do not infer complete
Circle reflection/default/selector/body support or other Shape identities.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: the shape constructors share the keyed helpers imported here from the stdlib hub. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** The curve constructors need `CurveControl` and `CurveElem` from the curve entity.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** The module imports them.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Argument and value parity (2026-12-05)

**Measurement.** After the negative checks moved out of the shape casts (owners `stdlib/shapes/rect.md` and `stdlib/layout/casting.md`), the hub `01_core/src/compiler/stdlib/shapes.rs:13-16` no longer used `negative_diag`.

**Decided behavior.** The hub stops importing `negative_diag`; nothing else changes.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Relative polygon vertices (2026-12-09)

**Measurement.** Vanilla `lab/typst-original/crates/typst-library/src/visualize/polygon.rs:48` stores `vertices: Vec<Axes<Rel<Length>>>`; `lab/typst-original/crates/typst-layout/src/shapes.rs:308-323` (`layout_polygon`) resolves each vertex at layout with `resolve(styles)` and `relative_to(region.size)` and sizes the frame by the largest vertex from the origin, failing with `cannot create polygon with infinite size`. At the base, `01_core/src/compiler/stdlib/shapes/coordinates.rs:57-82` rejected `Ratio` and `Relative` components with `RelativeCoordinateUnsupported` and `01_core/src/compiler/stdlib/shapes/polygon.rs:27` converted every vertex to points during evaluation, dropping `em`. Four upstream sections failed only in crystalline with “a relative coordinate cannot be resolved at evaluation time”: `visualize/polygon.typ` `polygon`, `layout/hide.typ` `hide-polygon`, `visualize/tiling.typ` `tiling-relative-polygon` and `layout/grid/grid.typ` `issue-grid-skip`. Vanilla probes: `repr(polygon((0pt, 0pt), (100%, 5pt), (50%, 1em + 10%)).vertices)` is `((0% + 0pt, 0% + 0pt), (100% + 0pt, 0% + 5pt), (50% + 0pt, 10% + 1em))` and two such calls are equal; with 10pt text `measure(polygon((0pt, 0pt), (1em, 1em)))` is 10pt by 10pt (base: 0pt by 0pt); `polygon((0pt, 0pt), (100%, 0pt), (50%, 100%))` in a 30pt by 20pt box fills the box; in an auto-height page a vertical ratio resolves to zero.

Provenance: base commit `f2e71ac7e` (clean tree; release product binary SHA-256 `12b27e90708f428b88514cdf7948058d7f87f120586c5e18e260ce7657b1a4b7`); after: the uncommitted working tree of this package (2026-12-09, files listed by `git diff HEAD --stat`); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`). Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard test preamble and `--root lab/typst-original/tests` from a scratch directory under that tree, removed afterwards.

**What must hold.** For polygons this replaces “Ratio/em/Relative without a dimension retain explicit graded scope-out, not a false relative-type error or silent zero.” and the polygon part of “relative Polygon-curve coordinates” among the scoped gaps: polygon vertices accept `Rel<Length>` and resolve at layout against the region and the effective font size. Curve coordinates keep their current treatment. This owner's code is unchanged.

Approved on 2026-12-09 (“Polígonos relativos”): relative polygon vertices resolve at layout as in vanilla; reviewed and approved by the user on 2026-12-09 (“Aprovar e commitar”).

## Shapes with an infinite size (2026-12-14)

**What must hold.** A shape returned by a call now keeps its call origin; the `polygon.regular` tests read the path through `Content::source_body`. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/shape.md` (section of the same date).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of shapes with an infinite size; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

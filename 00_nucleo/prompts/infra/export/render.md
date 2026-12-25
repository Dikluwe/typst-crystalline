# L0 — infra/export/render
Hash do Código: 4b9e235d

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/export/raster-decode.toml sha256:2f0f61bd281ffb77a1c9b62a8b40733e248ef55dff4bf2b81104c3c0d6ce5d0f
- 00_nucleo/prompts/_nuclei/fonts/shaped-face-identity.toml sha256:06ae067763e4c77876f7d999903f2e5e4144df34eb799eb62f2c52a31d8a030b
- 00_nucleo/prompts/_nuclei/layout/text-replacement.toml sha256:395a968c2fe49429b03b369cd5047df513132bfef6511ec21af466670ec2e147
- 00_nucleo/prompts/_nuclei/layout/text-separators.toml sha256:88391e330334a2221170109c82b5dbf1fb60c4d2f6e2660e732df24b67554d9f
- 00_nucleo/prompts/_nuclei/paragraph-bidi-origin.toml sha256:a4a76bdb3fa5069232468af724106217bcd1dc85231c9d2cf54b4da69e241425
- 00_nucleo/prompts/_nuclei/svg-preparation.toml sha256:fe0ab743c1021c51893406cde3ae40925535e1739888ef9b8287f66edfdaf896
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d
- 00_nucleo/prompts/_nuclei/tiling-frame-transport.toml sha256:96c5b3ef9be3d171d3ca4c57f30fe826068c568fc17437f83b2b9b5d7372aeff


**Layer:** L3
**Exclusive consumer:** `03_infra/src/export/render.rs`
**Governance:** ADR-0107, ADR-0108, ADR-0109, ADR-0126, ADR-0127, ADR-0128, ADR-0129, ADR-0130

## Consumer evidence

`03_infra/src/export/render.rs:40` identifies the current exclusive consumer. The clauses below
are checked against that source and its delegated calls. They specify current
export observables and ownership, not full upstream byte or algorithm equality.

## Raster contract

Own RenderOptions, FontKey, raster entrypoints, rendering state, recursive item
dispatch, glyph/image/shape rasterization and PNG encoding. Inputs are resolved Page
or PagedDocument values and caller-supplied fonts; outputs are in-memory PNG bytes.
Do not read files, fetch fonts, interpret CLI/PPI or run layout.

RenderOptions defaults to pixel_per_pt=2.0 and render_bleed=false. The scale is
pixels per typographic point, not PPI; the caller resolves physical units.
Use max(pixel_per_pt, 0.01), round each scaled dimension and require at least one
pixel. Without bleed use the logical page; with bleed use the physical canvas and
translate by bleed.left/top once. Auto fill is white, None retains transparency,
and Paint uses the existing to_color projection. Paint background, body and foreground
in order. The current allocation path may panic with "tamanho validado acima";
no independent maximum allocation bound is implemented here.

TextShaped renders only with a matching FontList/FontVariant/FontVariations and a
valid supplied face. Preserve glyph advances, offsets, position, scale and alpha;
the current pixglyph path uses its existing raster/outline support. Plain Text is
omitted by dispatch, even with fonts; direct Glyph follows the section of
2026-12-23 below; do not promise tofu or
complete mathematical glyph coverage.

Line maps Butt/Round/Square to the corresponding tiny-skia cap without changing
thickness, color, transforms or coordinates. Shape consumes resolved ShapeKind<Pt>
and all four Corners<Pt> directly, never resolving Length in a neutral context.
Preserve paths, ellipse/rounded geometry and the prepared-paint support specified below.
The shape path consumes the transported NonZero/EvenOdd fill rule and all resolved
stroke geometry: cap, join, miter limit, dash lengths and phase. Odd dash arrays
repeat once to form even pairs; LineWidth entries resolve against thickness.

Images use existing decoding/texture preparation on the resolved box. EXIF
orientation remains transported but unconsumed by this renderer. Groups compose position and matrix and intersect clip_mask with the inherited
device-space mask before recursing, using the supplied inner dimensions.
Image clip_rect intersects in the current parent coordinates before image placement.
Empty clips paint nothing; unmasked siblings retain their original state.
Link and Semantic are visually transparent containers: recurse without painting
target, kind, placement or alt. No PDF tagged structure or accessible text layer
is produced by raster.

Encode straight RGBA from the premultiplied canvas, preserving alpha and existing
encoding failure behavior; do not claim compressed PNG bytes as language parity.

## Verification

Check IHDR dimensions, bleed/fill/layers, supported shaped text, image orientation,
resolved radii, and deterministic line endpoint coverage. Compare visible geometry
and color/alpha, not PNG compression bytes. Unsupported direct glyphs remain a recorded limitation, not validated equivalence. Clipping must apply to every currently rendered primitive, including
manual TextShaped glyph compositing, with antialiased intersection and no state leak.

## Textual carriers and effective face

Source→PDF RED probes/handler inspection in `lab/results/construction/diagnostics/fatia-funcional-tekt-2026-09-28/` preceded layout_types public approval 2026-09-28. TextSeparator paints no pixels: advance is not ink. `lab/results/construction/diagnostics/identidade-hifen-discricionario-2026-09-28/{initial.json,before/}` preserves eight equal-geometry U+002D/SHY controls; approved-before records traversal inspection and owner confirmation. TextReplacement is visually transparent, recursing with identical text/order/coordinates/calculation and no new algorithm/advance. Shared claims remain pinned; require text/bbox/causal/recursive/literal-hyphen controls, no byte/new-selection claim.



`lab/results/construction/diagnostics/bidi-contexto-2026-10-05/inventory.json`
records unit references/1:1 owners; confirmed manifesto 1ae7513e requires None for
uncertified constructors and `..` read patterns, preserving language observations
under the pinned origin nucleus without phase/API expansion.

`identidade-fonte-shaped-2026-10-05/{initial.json.gz,probe.txt,bilateral.json}`
distinguishes regular GIDs from Oblique selection. Human approval of public
TextShaped.font: Option<Font> is manifesto
`f4a17206500baf5952f898135944d55f9fca905285eafc995315ead1121dd409`;
implementation state/inventory: identidade-fonte-shaped-implementacao-2026-10-05/.

Migrate only this owner's references: legacy constructors None, transforms preserve
Font, shaped comparison/join distinguishes face/axes. The shaper supplies the actual
Font clone even on hits without semantic/style changes to force selection. Collectors/
subset/CMap/PDF bind the same original face and style coordinates. PNG/SVG prepare
local bindings and instance once per face/request before render, keeping original
resource index separate from instanced bytes; None follows legacy resolution.
Preserve public APIs/FontKey, no fabricated fonts/unsafe/globals/new phase; private
functions may receive Font/bindings explicitly.

Association uses original face bytes plus axes, never names/slots alone. Table
lifetime is export-local; preserve supplied resource order and append missing faces.
For multifont distribute items once before per-font collectors; no cross-face
GID/CMap reuse. References never share ownership. Require RED→GREEN/bilateral
miss/hit/variable-font controls without a promised speedup. Shared invariants remain
in pinned shaped-face-identity, no second productive owner.

## Raster masks, stroke geometry and alpha

`lab/results/construction/diagnostics/raster-mascaras-2026-10-14/{before-source.json.gz,before-explicit-ppi/results.json.gz}` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted tree/UTC/diffstat/source/argv/binary SHA, historical oracle9f2b6e8715237cb086899a42873660fe744622e8. At explicit144PPI on120×100pt: PNG clip19200 red pixels versus3744 SVG/local+oracle; image-cover2048 versus768; oversized tiling cell14300 versus4800. render.rs:229/584 ignores clip_mask, :208 clip_rect, :443 forces Winding, :454–458 Butt/Miter without dash, :619 sends premultiplied bytes to straight ImageRgba8. The interrupted initial implicit-PPI probe generated17280×14400; do not copy that default because Tekt already resolves PPI/72. curve(stroke:none/0pt) fails before raster and remains a constructor refuter, never exporter success.

Historical typst-render/src/lib.rs:226–262 transforms clips then intersects masks; shape.rs:55–77,131–137 preserves fill-rule/stroke/dash pairs. Local tiny-skia0.12.0/mask.rs:253, 346 provides device-pixel coverage/intersection. Masks belong to canvas, not child box. Nested transforms/empty clips/glyph/image/line/unclipped siblings/EvenOdd holes/dash/cap/join/alpha recomposition refute incomplete fixes.

Private State carries Option<&Mask> with transform; mask is recursion-local/canvas-sized. Compose T(pos)*matrix before Group clip; use full path/inner dimensions, no approximate bbox. Antialiased intersection preserves earlier clips; empty/invalid clips never release child painting. Image clip_rect remains parent-relative without adding bitmap position twice. Forward same mask to Shape/Line/Image tiny-skia calls; multiply manual rasterized glyph coverage by corresponding mask value, preserving unmasked route. No sibling/frame leakage. Map FillRule/all geometric Stroke fields; resolve LineWidth against current thickness, repeat odd dash arrays, preserve phase. Encoder unpremultiplies RGB for straight PNG RGBA, alpha unchanged.

At this mask slice declarative Paint/native tiling was intentionally unchanged; the later approved native/gradient contracts below supersede only that limitation. Internal parity adds no public API/flag/default/phase. L0 first/RED→GREEN: actual clip visibility/composition/isolation/fill-rule/stroke/alpha pixels with fixed local fonts; explicit-resolution bilateral CLI PNG/SVG, infra/build/doc/fmt/lineage/inventory, no tolerance widening. Masks are a prerequisite for native tiling, not certification alone. Direct Glyph/EXIF/curve constructors/color-bitmap fonts and complete math remain open; affine supported-glyph handling is separately specified below.


## Prepared Shape fixture transport

### Evidence and approval

`lab/results/construction/diagnostics/tiling-nativo-2026-10-14/before.json.gz`
retains HEAD/tree/diffstat/UTC/sources/owners before migration. layout_types.rs:510–511
carried Paint/Stroke; shape.rs:151–191 materialized only group fills; tiling.rs:85
limited/cloned its grid. prepare_cell already returns TilingFrame once per
occurrence. `tiling-preparacao-2026-10-14/{before,after}-renders/results.json.gz`
shows dense-open/stroke-open divergences across all three targets. Manifesto
`d0c1f0c189769ccb40eb538e09e251ce1fd56650cbb23b2b94c357a1341ba32d` was approved;
receipt `lab/history/construction/records/00_nucleo/materialization/tiling-transporte-2026-10-14/approval-receipt.json`.
Preparation/object counts are transport mechanics; rendering/outlines/text/geometry/
diagnostics are language observables.

### Contract and acceptance

Consume FramePaint/FrameStroke in Shape. Render a prepared cell to a transparent periodic texture with local clip; fold negative-spacing overlap in paint order, Repeat-shade fill and stroke while preserving cap/join/dash/alpha/masks. Derive resolution from transformed pitch; subpixel reduction uses premultiplied area mean, never representative color. Propagate affine root-relative transform, reset at paint_root; each cell is its own root. Reuse fonts/images, no grid clones proportional to target area.
Consume the pinned nucleus. Approval supersedes only old approval-pending or
Shape-declarative-Paint/Stroke clauses within this package; other behavior survives.
L0 first, RED→GREEN, explicit fixture/consumer migration, no total From<Paint>,
carrier PartialEq or solid fallback merely to compile. Do not raise the old limit
or move layout to L3. Validate fill/stroke/resource/clipping/affine Parent/native-
target/Solid/Gradient/page semantics and full suite/build/doc/fmt/lineage. The
prepared transport, native-target integration and parity slices recorded as
T1c/T2/T3 are complete only after integrated verification; broken/partial states
are no production certificate. T4 and publication remain out of scope.

native-v1/dense-open reveals indiscriminate supersampling blur: a2px cell was enlarged to16 then Triangle-reduced. Render periods≥1px directly; only subpixel periods supersample and use premultiplied area mean. Do not blur aligned integral edges through redundant reduction. Use pinned libm::hypotf for matrix-column(sx,ky)/(kx,sy) norms once per axis, preserving ceil/subpixel threshold. Pass updated logical root through State to render_group without extra bool, retaining physical transform/masks. No raised limit/allow; before/after suites/renders/fmt/doc/lineage.

## Position-sampled raster gradients

`lab/results/construction/diagnostics/png-gradientes-2026-10-14/before-final/results.json.gz` preserves HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, dirty status/diffstat/UTC/source+binaries/commands/28 bilateral144PPI controls at historical9f2b6e8715237cb086899a42873660fe744622e8. Solid matches; counts above16 maximum-channel difference: linear4440, radial4785, conic4426, Parent-cell4200, background44800. Threshold describes inventory, not acceptance tolerance. before/before-valid keeps invalid fixtures rejected by both, not raster-defect proof. render.rs:515–517 and:120 reduce gradients to solid, State:56–60 lacks root dimensions. Pinned typst-render/paint.rs:135–248 and visualize/gradient.rs:969–1057 sample normalized position/aspect/center/focus/angle/colors with Self bbox/Parent rigid root; shape.rs:55–77 includes stroke in gradient bbox. These are color/geometry observables, not bytes.

Internal parity supersedes only Shape/PageFill's solid Gradient projection; layout still prepares cells. Position-sample Linear/Radial/Conic using existing L1 offsets/color-space/alpha, never representative color or premature alpha byte. Linear preserves aspect/orientation; radial both circles/focus/focal radius and zero-radius center without NaN; conic center/angle/aspect/turn. Use libm trig. State retains root size/sampling densities. Page/Group.paint_root/prepared cell create roots; technical groups only compose matrix. Parent uses root↔shape affine inverse including position, never clip-based root inference. Self uses geometric bounds including stroke, curve extrema/stroke rather than control points/full canvas. Negative rectangles mirror orientation with positive raster bounds. Keep dash/cap/join/miter/fill-rule/masks. Fill/stroke are independent; one absent texture must not block the other.

Gradient textures cover bbox/root at explicit resolution with Pad/Nearest, never Repeat. Respect anti_alias, sample integer pixel coordinates, convert float RGBA→gamut clamp→premultiply→bytes. Background uses physical canvas with bleed, content logical root. Tiling retains Repeat/period composition/resources; cell bodies may contain gradients without fallback. No global cache/public L1 interpolation change/new API/flag/default/phase.

Require pixel RED→GREEN for three geometries/alpha/Self/Parent/group root/tiling/stroke/background/negative rectangles. Repeat bilateral negative-angle/displaced-focus/stops/sharp/transform/clip/overlap corpus without tolerance increase or realignment; separately record prior layout/interpolation failures. Revalidate suites/build/doc/fmt/direct-reverse lineage/warning inventory. These controls certify neither direct fonts, ICC/CMYK, allocation bounds, performance nor all PNG parity.

png_gradients_tiling_root_and_anisotropic_sampling in anisotropic-red.log/anisotropic-red-source.rs.txt measures(149,0,106) where geometry requires(128,0,128): raw pixel aspect changes45° under unequal densities. Use (width_px/density_x)/(height_px/density_y). Density is sampling, never author angle/center; isotropic-only success is insufficient.

isolation/results.json.gz and svg-controls/results.json use first-pass/candidate-final.json.gz: Round-solid has 396 pixels above16 in PNG, zero SVG at144PPI. svg/geometry.rs:78–99/current L0 defines external radii with centerline max(radius−thickness/2,0); raster failed to inset. Do not repair geometry through gradient sampling. For stroked RoundedRect build closed fill and stroke path open back to origin, subtract half thickness from all radii/clamp to smaller semiaxis. No-stroke/clips retain original radii. Stroke gradient bbox uses that path. Test declared corner coverage/asymmetric/dash/cap/clip controls, scoped lineage and fresh full suite.

## Affine outlines for supported shaped glyphs

`lab/results/construction/diagnostics/transformacoes-2026-10-14/refuters-third/results.json.gz` preserves sources/commands/HEAD/diffstat/UTC/binaries. reflow-wrap-rotate matches SVG, diverges PNG; PDF in refuters-pdf-first. render.rs:402–405 uses sy ppem and only sx/sy origin, ignores kx/ky and leaves uniform shape. Pinned typst-render/text.rs:53–91 uses full outline matrix when uniform raster is insufficient. This measures language position/shape, not PNG bytes/cache mechanics; existing transport authorizes internal correction without new API/phase.

Keep supported TextShaped advances/offsets/prepared face/alpha. For rotation/shear/nonuniform scale/reflection render same-face outlines with full group transform→glyph origin→font-unit scale→vertical inversion, preserving accumulated device mask. Positive uniform route may remain pixglyph; large sizes may use outlines. Close open contours including CFF2. Missing outline creates no invented ink. Direct Glyph/plain unshaped Text/color-bitmap fonts/complete math remain uncertified. Refuters: asymmetric glyph90°/nonuniform/shear/reflection against geometric coverage distribution, masked siblings unchanged; uniform controls unchanged, source→PNG follows SVG/PDF/pinned geometry without realignment.

## Exact leaf arity exceptions and dead transport

`lab/results/construction/diagnostics/too-many-arguments-2026-10-15/{before.json.gz,classification.json}` preserves audited source/prior L0/signatures/hashes/HEAD/tree/status/diffstat/UTC2026-10-15T16:39:18.873477+00:00. render_text_shaped:349 has 9 arguments(C047), render_glyph:388 has 8(C048), render_shape:839 has 10(C049), threshold7. Glyph receives resolved target/state/face-GID/position/size/color; Shape resolved geometry/fill-stroke-rule/state/texture fonts. All are real leaf inputs; regrouping globally or repeating selection/layout violates boundaries. No new parity/functional-defect claim.

clippy-locais-2026-10-16/clippy-inventory.json records 79 warnings; clippy-excecoes-2026-10-16/before.json.gz retains source/spans/reasons/signatures/hash/HEAD/tree/UTC/diffstat. Its direct nominal follow-up authorizes only C048/C049, not the conditional C047 before repair. clippy-aridade-interna-2026-10-16/before.json.gz then records checked current sources/callers/contracts/spans/28-warning inventory: remove only private _text parameter/argument and the unused dispatcher TextShaped text binding. Keep author FrameItem field, painting body/face/upem.max(1)/offsets/alpha/transforms/omitted paths; no invisible PNG text/HTML/PDF change. Only after confirming eight real inputs may the residual C047 expectation apply. This supersedes its pending status only with the dead transport removed.

Preserve signatures/order/semantics for direct exceptions and exact literals:

- `#[expect(clippy::too_many_arguments, reason="C048: Leaf raster recebe alvo, estado gráfico, face/GID, posição, tamanho e cor resolvidos")]`
- `#[expect(clippy::too_many_arguments, reason="C049: Leaf de Shape consome geometria resolvida, fill/stroke/fill-rule, estado e fontes para textura")]`
- `#[expect(clippy::too_many_arguments, reason="ID: motivo prescrito")]`
- `#[expect(clippy::too_many_arguments, reason="C047: Leaf raster usa oito inputs efetivos de pintura; texto autoral não é transportado para PNG")]`

Use only the named function/lint;  no module/impl/crate/global application, threshold
increase or other lint. This narrowly supersedes generic suppression bans only
for named item/lint. If no longer over threshold remove/review the expectation;
never silence unfulfilled_lint_expectations. Conditional exceptions requiring
dead-argument removal still require that correction; pending correction cases
(including historical C047/C066) gain no annotation here.



Continuous ADR-0127 changes only lint metadata, no public contract/executable body/
cfg/default/phase/dependency/architecture. L0 first/scoped resealing. Removing added
attributes and lineage header must recover prior rustfmt-normalized source.
Measure real RED, then all-target inventory: historical batch exactly 46 arities
plus five test warnings satisfied by 49 expectations, no new warnings and
unfulfilled_lint_expectations as error; its 11 correction arities remain visible.
Keep owner functional/call controls without fixture/tolerance relaxation; private
signature corrections migrate callers/L0 before code and new public/compatibility
needs another ADR-0127 gate. Validate build/fmt/strict/reverse lineage/Tekt no new
errors/warnings, existing Counter/coverage tests under 12 GiB, zero swap, one job.
Prior full suite is evidence for identical executable code, not a fresh run;
no lint-attribute mirror tests or new performance comparison for metadata.

For the six-case private arity slice, only conditional C047/C066 residual expectations are permitted after their respective _text removals; five other correction arities remain visible. L0/private caller owners precede code, no external contract/default/phase/dependency/semantics/new global state. Preserve public fields/values, PNG/SVG/PDF/precedence/diagnostics/resources/MCIDs and unchanged fixtures/expectations/tolerances. Real selected RED→GREEN/denied expectations, workspace/build/all-target Clippy/Rustdoc/fmt/strict reverse lineage, 12GiB/swap0/jobs1; no private-carrier mirror tests or claimed performance from representation.


## JPEG, GIF and WebP byte admission — completion

Evidence and explicit user request: `lab/results/construction/diagnostics/raster-bytes-2026-10-31/`.
The original ImageElem schema gate remains ratified. This extension adds no public
field, signature, trait, default, phase or compatibility change. ADR-0127 continuous
flow covers raster admission and the measured internal WebP color correction.
PNG behavior and source invariants remain; SVG/PDF and format/raw pixels stay out.

Use the export-private raster decode helper in build_texture; keep PNG page stacking, geometry, resizing, clipping, premultiplication and all defaults untouched. This repairs the measured existing WebP color error for bitmap as well as PDF. Test lossy WebP texture colors before implementation; no file/font IO or layout.


## Approved SVG/SVGZ extension — 2026-11-01

Human ADR-0127 approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Exact contract and phase: `lab/results/construction/diagnostics/svg-image-gate-2026-10-31/proposal.md`. This scoped extension supersedes earlier SVG scope-out/prohibitions only for this feature; preserve unrelated contracts.

Render already-prepared SVG with an L3 SVG raster backend at requested output scale; preserve fractional geometry, alpha and existing transform/clip pipeline. No source/World IO, font lookup or layout in export. Keep existing corrected WebP/raster decoder and static GIF/WebP behavior.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Apply the approved SVG extension while preserving original source and existing raster behavior.


## Approved SVG/SVGZ materialization — 2026-11-01

Human approval: `lab/results/construction/diagnostics/svg-svgz-2026-11-01/approval.json`. Preserve unrelated contracts.

Migrate legacy image literals to the approved optional format/SVG metadata; do not synthesize original source. Preserve format on reconstruction, existing frame geometry and raster behavior.

## C06: immutable glyph storage

Evidence at baseline `0a15ccebf861e3cc0ea16d0397d55dc057664556`: `layout_types.rs:411` uses Vec glyph storage at this baseline. Fixture constructions in this consumer require adaptation to the newly authorized SharedGlyphs field. Wrapper ownership remains `00_nucleo/prompts/core/entities/shared_glyphs.md`; no other productive behavior change is authorized here.


Only test fixture compatibility is authorized here: convert finished Vec fixtures with .into(), add explicit Vec collection types when necessary, and explicitly copy to Vec in test helpers. For the existing malformed-glyph negative test, thaw a private test copy, perform the same mutations, then replace the complete frozen payload. Preserve every assertion, input, tolerance and cfg.

## Approved text gradient package

On 2026-11-24 the owner approved (“Aprovo o pacote”) the scope in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`, including
the measured RED cases and the limits. Raster glyphs and lines sample the gradient at each covered device pixel in root unit space. The gradient-package candidate over `88672ddc7d4e50019564ba14b7a6476e4cd35209` allocated and visited a page-sized mask for each affine glyph. Use an antialiased mask bounded by the transformed outline or stroke and intersect it with the canvas. Composite only that region. Keep paint sampling and clip access in original device coordinates. Compare the cropped path to the former page-mask result for transformed, partially clipped glyphs and strokes. Preserve coverage, positions and solid blending. Direct FrameItem::Glyph remains outside raster output.
Apply the pinned text-gradient-paint nucleus. Verify a gradient case that asserts
paint, a solid control and the absence of tiling on this route.

## Removal of unused production code (L3 package A)

Measurement at HEAD `11c78c210` (clean tree): `render_document_to_png` (vertical stacking of decoded page PNGs) had no production caller in L1–L4. Its only references were its own re-export in `export/mod.rs`, one unit test and the lab test `lab/experiments/catalog-tests/tests/c21_png_stack.rs`. It was removed with the paragraph that specified it and the post-validation premultiplication note that applied only to it. `render_page_to_png_with_fonts` was kept: `export_png_with_fonts` calls it in the production raster path.

Deleted because the behavior exists only in the removed function: the unit test `raster_document_stack_premultiplies_decoded_pages_before_composition` and the lab test file `c21_png_stack.rs` (a standalone lab crate outside the workspace).

Approved on 2026-12-03 (“Aprovo A”).

## Direct glyphs in PNG output (2026-12-23)

Measurement (base commit `f09ab9cdaa`, clean tree; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-23): `--format png` of a matrix of four rows, a tall root, an under-brace or a `cases` shows the body without its stretched delimiters; the PDF of the same document shows them. Those items are `FrameItem::Glyph`, which this owner dropped.

Classification: language (visible content of the PNG), a recorded limitation being lifted. No flag, default or phase change.

What must hold: `render_page_to_png_with_glyph_fonts` paints each direct glyph by its glyph id, at its baseline position, size and text paint, with the face resolved for its base character (the same context the SVG export uses), under the current transform and mask. It does so inside groups, links and replacements. A glyph whose face is unknown paints nothing. The older entry points keep omitting direct glyphs.

Limits: direct glyphs inside a tiling cell are still not painted; plain unshaped Text is unchanged. Statements above that leave direct glyphs out of raster output are superseded by this section.

Approved on 2026-12-23 (“Sim, pacote do PNG”): stretched math glyphs appear in PNG output; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

## Text stroke (2026-12-25)

Source: `lab/typst-original/crates/typst-render/src/text.rs:61,84`.

What must hold: a stroked glyph is painted from its outline, filled and then stroked, with the stroke width in points. The path is converted to points before painting, so that the glyph scale does not scale the stroke (rationale moved here from a code comment on 2026-12-25; approved by the user on 2026-12-25, “Sim, aprovo”).

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

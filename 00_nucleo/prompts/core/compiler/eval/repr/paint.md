# L0 — compiler/eval/repr/paint
Hash do Código: d6233d5b

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/eval/repr/paint.rs`. At HEAD `6b147bd213e07e1dc896a8e798b84bf4d8dbbdcb` with a clean tree, `01_core/src/compiler/eval/repr.rs:330-570` contains the separated behavior. SHA-256, time and state are recorded in `lab/results/construction/diagnostics/atomizacao-repr-2026-09-30-before.json.gz`. The purpose is to make algorithms discoverable by behavior, with no presumed performance gains.

## Contract

Format Color, Stroke, Gradient, Tiling, Paint and Align. Preserve the morphological presence of Stroke fields, color spaces, alpha and explicit parameters; do not infer fields from resolved values.

The detailed contract and historical parity evidence remain in `00_nucleo/prompts/core/compiler/eval/repr.md`; extraction preserves output, public signatures and phase. No I/O or mutable global state is permitted.

## Acceptance

Preserve language morphology tests, build, and pass `crystalline-lint .` with a valid owner and hash.


## Issue 8894 — approved Stroke migration

Measurement: the source inventory and previous owner bytes in
`lab/results/construction/diagnostics/issue-8894-2026-10-31/` bind exact
HEAD/dirty diffstat/UTC and each affected source/owner before migration.
`stdlib/layout/stroke.rs:430–434` erases em; geometry.rs:81 carries only f64.
The explicit user approval in approval.json ratifies the public Length field
and occurrence-layout resolution, as specified by
`00_nucleo/prompts/core/entities/geometry.md`. This consumer retains its
exclusive responsibility and all other ratified clauses and controls.

Preserve full Length thickness through eval construction, field access and repr.
Resolve thickness with the effective occurrence font at existing layout consumers
and prepared FrameStroke boundary before scalar geometry/overhang is calculated.
Keep all other values, field-presence, validation/error priority, behavior and
previous approvals. Point-only fixtures retain exactly their numeric values.
The approved public/phase contract is bound in approval.json. RED→GREEN and
full proportional validation plus forward/reverse lineage remain required.


## Shape field and block stroke parity (2026-12-08)

Measurement: at HEAD `4d4a2d50d` (clean tree) the base release binary and the vanilla oracle `lab/typst-original/target/release/typst` (pin in `lab/parity/vanilla.json`) ran every section of visualize/*.typ, layout/container.typ, styling/*.typ, layout/flow/*.typ and layout/table.typ with the shared test preamble. Only `visualize/stroke.typ` `stroke-fields-complex` (`shape does not have field "stroke"`) and `styling/show.typ` `show-selector-where` (`unexpected key "left"`) differed among the sections this package concerns. Base `repr/paint.rs:148-161` printed dash entries and phase in points. Vanilla prints `(dash: (array: (3pt, 4em), phase: 2em))`.

What must hold: dash entries and phase are printed as lengths with their em parts, from `Stroke::declared_dash`, using the existing length repr.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of shape fields and block strokes without a pipeline phase change.


## Gradient repr and tiling text fill parity (2026-12-08)

Measurement: base commit `e91b0cc2b` (clean tree; release binary SHA-256 `877dbfc6d07b83bf08613ac2137e1414e8ba742e155fe8875456d9d971be483d`) against the pinned vanilla oracle `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), sections compiled with the standard suite preamble and `--root lab/typst-original/tests`. `foundations/repr.typ` `repr` failed with `gradient.linear((rgb("#0074d9"), 0%), (rgb("#ff4136"), 100%))` where the section expects `gradient.linear(dir: rtl, space: rgb, ...)`. Base `repr/paint.rs:178-203` printed only the stops of a linear gradient and `gradient(...)` for radial and conic gradients. Vanilla `crates/typst-library/src/visualize/gradient.rs:1096-1140` (linear), `:1164-1222` (radial) and `:1242-1290` (conic) print the non-default arguments before the stops: linear `dir`/`angle`, radial `center`, `radius`, `focal-center`, `focal-radius`, conic `angle` (when its angle modulo a full turn is not zero) and `center`, then `space` (omitted for Oklab, otherwise the variant constructor name: `rgb`, `luma`, `linear-rgb`, `oklch`, `cmyk`, `hsl`, `hsv`, or the spot colorant repr) and `relative` (only when not `auto`, as `"self"` or `"parent"`). Conic stop offsets print as angles (offset times 360deg). Classification: language (repr morphology).

Vanilla bug, not copied: `gradient.rs:1101-1104` labels an angle of 90deg `dir: rtl` and 180deg `dir: ttb`, but its own constructor maps `ttb` to 90deg and `rtl` to 180deg, so `eval(repr(gradient.linear(blue, red, dir: ttb, space: rgb))).angle()` is `180deg` in vanilla while the original is `90deg` (measured with the oracle above). Crystalline prints `dir: ttb` for 90deg, `dir: rtl` for 180deg and `dir: btt` for 270deg; a zero angle modulo a full turn prints nothing, other angles print `angle: <angle repr>`. The `foundations/repr.typ` `repr` section therefore stays failing only at the assertion that expects `dir: rtl` for `dir: ttb`; with that single expectation changed to `dir: ttb`, every assertion of the section passes with the new binary.

What must hold: gradient repr follows the vanilla argument order and default omission above, with stops converted to the interpolation space and automatic offsets resolved, and cardinal linear directions named by the direction that produces them. Tiling repr, Color, Stroke, Paint and Align repr are unchanged. This replaces the base behavior stated only in code (`gradient(...)` for radial and conic); no L0 sentence is replaced. Tests: `linear_gradient_repr_prints_direction_space_and_relative`, `gradient_space_repr_uses_constructor_names`, `radial_gradient_repr_prints_non_default_geometry` and `conic_gradient_repr_prints_offsets_as_angles` in this module (RED at the base, GREEN after).

Tiling text fill (`text/font.typ` `issue-5499-text-fill-in-clip-block`, `a tiling is not supported as a text fill`, raised at `01_core/src/compiler/stdlib/text/constructor.rs:103-109`) is outside this consumer. The `carrier` claim of `00_nucleo/prompts/_nuclei/text-gradient-paint.toml` forbids storing a tiling in text fill or line paint, and that nucleus is pinned by `00_nucleo/prompts/core/compiler/layout/decorations.md`, which this package must not edit; the case is left unchanged.

Provenance after: uncommitted working tree on `e91b0cc2b` (2026-12-09 UTC), files listed by `git diff HEAD --stat`.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

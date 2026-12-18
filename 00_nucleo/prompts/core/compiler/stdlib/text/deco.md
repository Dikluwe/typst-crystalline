# L0 — stdlib/text/deco
Hash do Código: c1689974

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/text/deco.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/text/deco.rs:32`, `01_core/src/compiler/stdlib/text/deco.rs:38`, `01_core/src/compiler/stdlib/text/deco.rs:161` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own native_underline/strike/overline, their private DecoKind/build_decoration parser, highlight and its local default color helper. Require one Content|Str body. Lines accept stroke: typed Color|none, offset/extent: Length|Int|Float|none (bare numbers are points), emitting their corresponding Content carriers. Default render offsets remain +0.10em underline, -0.25em strike, -0.80em overline; rendering belongs to layout, not this constructor. Rich Stroke remains outside this specified line parser. evade/background retain educational scope-out diagnostics, including their literal historical P284/ADR references as message text, not as current architectural ownership. Other named errors preserve `{fn}(): argumento nomeado inesperado '{name}'`.

highlight accepts fill: typed Color|none (default RGBA 255,242,54,255; none disables), radius/extent: Length|none, and emits Content::highlight_full with its style carriers. Gradient fill and math-mode scope limitations remain; radius/extent are supported, not historical scope-outs.

Only Value::Color is a color value here: a string such as "red" is not a color alias; named color constants work after evaluation. Preserve typed rejection diagnostics, none/defaults, geometry and carriers. Reuse the existing shapes color coercion helper; do not add a replacement CSS table or fallback. Do not render, read World/context or introduce global state. Keep private helpers private.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, for documentation-only maintenance. Preserve the pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0109, ADR-0127, ADR-0129 and ADR-0132. Historical evidence does not establish parity against a newer snapshot.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the errors of `underline`, `strike`, `overline` and `highlight` are keyed (`ExpectedFound` with the vanilla unit hint, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`, and the crystalline-only `NamedArgumentUnsupported` for `evade` and `background`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/text/deco.rs:57-80` accepted only a color stroke, failing on `stroke: aqua + 4pt` and `stroke: 10pt` with self-contradicting messages. Vanilla `lab/typst-original/crates/typst-library/src/text/deco.rs:27,96` has `stroke: Smart<Stroke>`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** `auto`, a length or a stroke are accepted; the paint of a stroke with a solid specified paint is kept. Thickness is not represented by the decoration element (the layout owner is outside this change), a visual difference noted for `text/deco.typ:strike-with`.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla `underline`, `overline` and `strike` declare `evade: bool` (`lab/typst-original/crates/typst-library/src/text/deco.rs:57`, `:131`); `underline(stroke: red, evade: false)` compiles (`text/deco.typ:underline-overline-strike`). Crystalline (`01_core/src/compiler/stdlib/text/deco.rs:116-122` at the base) rejected `evade` with `NamedArgumentUnsupported`. The crystalline decoration never skips glyph outlines, which is exactly `evade: false`.

**Decided behavior.** `evade` accepts a boolean and any other type reports `expected boolean`; it has no layout effect, so `evade: false` is exact and `evade: true` keeps the existing default rendering. `background` stays unsupported. `highlight(stroke:)` stays out of scope: it needs stroke painting in the highlight layout. RED-first test: `decoration_accepts_evade`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Highlight runs and strokes (2026-12-17)

**Measurement.** Vanilla turns `highlight` into a text decoration (`lab/typst-original/crates/typst-layout/src/rules.rs:639-657`) that is drawn once per shaped text item, that is per run of equally styled text within a line, spaces between its words included: one rectangle of the run width plus twice `extent`, from the top to the bottom edge, filled with `fill`, stroked per side by `stroke` and rounded by `radius` through `styled_rect` (`lab/typst-original/crates/typst-layout/src/inline/deco.rs:13-35`). At base the crystalline constructor rejected `stroke` with “unexpected argument: stroke” (`01_core/src/compiler/stdlib/text/deco.rs:181-241`), and layout drew one filled rectangle per word (`01_core/src/compiler/layout/word_layout.rs:99-125`), so the spaces of a highlighted run stayed unpainted: `#highlight(radius: 3pt)[abc def ghi]` rendered three rounded boxes where vanilla renders one.

**What must hold.** `native_highlight` accepts `stroke`: `none` draws no border, a sides dictionary (`left`, `top`, `right`, `bottom`, `x`, `y`, `rest`) gives each side its stroke as `rect` reads it, and any other stroke value is the same stroke on every side, cast as for `rect`; a value of another type fails with “expected length, color, gradient, tiling, dictionary, stroke, or none”, as vanilla reports it (measured with `#highlight(stroke: 5)[x]`; `rect` accepts `auto` and names it, the highlight does not). The strokes reach the content through `Content::highlight_stroked`. `set highlight` keeps its declared limitation (accepted without effect). The default fill is the translucent yellow `rgb("#fffd11a1")` of vanilla (`lab/typst-original/crates/typst-library/src/text/deco.rs:222`); at base it was the opaque `#fff236` of an earlier version, a colour difference that the grey 72 dpi suite comparison does not show and that the 300 ppi render of `#highlight[abc def ghi]` measured as (255, 254, 105) in vanilla against (255, 242, 54) at base inside the rectangle.

Provenance: base commit `0079234a99` (clean tree), crystalline release product binary SHA-256 `20c00c6d8d36b32d91d06bc8afc074bf8459fc8d46c70760fc8b0167059a2adf` (same product code as the base) and the pinned vanilla `lab/typst-original/target/release/typst`, rendered on 2026-12-17 at 22:45 (UTC−3); upstream section `text/deco.typ:highlight-stroke`.

**After.** Measured on 2026-12-18 between 00:22 and 00:24 (UTC−3) from an uncommitted working tree on base `0079234a99` (40 files: the 20 L0 owners and 20 consumers named in this package's sections), crystalline release product binary SHA-256 `b46164fdfbcbd357251f1dfe73e0d668eb35070f2c0d2f6b12896b7653bbfb3a`, against the pinned vanilla. Base column: the base product binary `20c00c6d8d36b32d91d06bc8afc074bf8459fc8d46c70760fc8b0167059a2adf` (commit `0079234a99`, clean tree), measured on 2026-12-17 at 23:09. Pixels differing by more than 40 in some channel at 150 ppi, base → after: `#highlight[abc def ghi]` 1651 → 1; `fill: blue` 244 → 106; `radius: 3pt` 1608 → 0; `extent: 2pt` 1312 → 24; `a #highlight[b c] d` 463 → 24; `#highlight[abc *def* ghi]` 1703 → 24; `#highlight[#lorem(20)]` 21329 → 437; justified `#lorem(20)` 24005 → 444; `#align(center, highlight[abc def])` 1101 → 0; eight stroke forms (`1pt`, `2pt + blue`, sides dictionaries, `stroke` with `radius`, `fill: none`, dashed, `none`) refused at base → 0 each. In the SVG output the highlight rectangles have the same position and size as vanilla (to 0.01pt) in every probe with a plain rectangle; rounded and per-side cases draw the same pixels with a different path encoding; the remaining PNG pixels sit on the one-pixel antialiased edges of rectangles whose SVG geometry is equal (rasterizer mechanics, ADR-0107). Wrong stroke types give the vanilla message (`#highlight(stroke: 5)[x]`, unknown sides key). Upstream suite with the same binaries (base run `r9` on 2026-12-17): `text/deco.typ:highlight-stroke` tekt-error → match; `model/figure.typ:figure-par` 97 → 92 and `model/par.typ:par-semantic` 1693 → 1675 differing pixels; class totals match 1196 → 1197 and tekt-error 4 → 3, no other section changed class or pixel count (`foundations/datetime.typ:datetime-display` changes only the date in its vanilla-error message, from the clock).

Approved on 2026-12-17 (“Sim, tekt-error”, “Sim, highlight”): vanilla-parity correction of highlight geometry, of highlight strokes and of the default highlight fill, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

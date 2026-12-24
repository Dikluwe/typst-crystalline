# L0 — math/layout/stretchy
Hash do Código: 37cd5491


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/math/layout/stretchy.rs`

## Consumer evidence

`01_core/src/compiler/math/layout/stretchy.rs:21` locates `fn apply_delim_short_fall(target_du: f64, upem: f64) -> f64`.
This audit locates the existing consumer; it does not establish language parity.
Historical evidence and unresolved discrepancies are archived in
`lab/results/construction/diagnostics/sanitization-remaining-compiler-history.md`.

## Font-derived variant selection

Own vertical and horizontal stretch selection/emission, not part assembly.
Consume the active style's GlyphVariants, GlyphAssembly and FontMetrics.
Keep axis-specific implementations: vertical geometry centers ink on the
math axis; horizontal geometry remains baseline-anchored.

Ordinary vertical delimiters use target minus 0.1em, floored at zero.
Radicals and explicit stretch use zero shortfall. Horizontal callers supply
their own shortfall: accents 0.5em, spreaders and explicit stretch zero.
Do not replace these distinct policies with one shared constant.

Horizontal selection keeps the base if the short target fits its shaped/hmtx
advance, not its MATH variant AdvanceMeasurement. Otherwise choose a sufficient
variant; if none, assemble when possible; without assembly retain the largest
available variant, then fall back to the base if none exists.
Preserve the vertical selection/fallback route separately rather than
assuming horizontal symmetry.

Glyph horizontal width/x_advance uses hor_advance, never the stretch-axis
advance. An unmapped vertical variant uses actual ink bounds for centering:
`shift_y=(ink_up-ink_down)/2-axis`, with extents around that axis.
Retain the base glyph's applicable italics correction in its logical advance.
Horizontal glyph extents use signed ink bounds, not global font ascent or
clamped positive-only values; lower spreader ink may have negative ascent.
A mapped-character path remains distinct from explicit glyph emission.

Delegate repeated parts to `00_nucleo/prompts/core/compiler/math/layout/assembly.md`.
Acceptance discriminates keep-base, sufficient/largest variant, assembly,
axis advance versus horizontal advance, signed ink and shortfall policies.
Do not treat fallback approximations as proof of universal font parity.

## A delimiter taller than every variant (2026-12-23)

Measurement (base commit `68b2954a75`, clean tree; pinned vanilla SHA-256 prefix `e36333ee02be2066`; 2026-12-23): `⟨` around three rows (`math-cases-delim`, `mat(delim: chevron.l, a; b; c)`) stays at its base size; vanilla draws its largest variant.

Source: `lab/typst-original/crates/typst-layout/src/math/fragment/glyph.rs:278-298`.

Classification: language (visible size of the delimiter).

What must hold: when no vertical variant reaches the target and the font has no assembly for the character, the largest variant is drawn.

Approved on 2026-12-23 (“Sim, pacote gap/delim”): a delimiter with no tall enough variant keeps the largest one; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

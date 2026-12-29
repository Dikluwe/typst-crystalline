# L0 — math/layout/stretchy
Hash do Código: c7c1340e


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

## Symbol rules over stretched signs (2026-12-26)

**Measurement.** Measured 2026-12-26 on `0b7fd383e9` against the pinned vanilla
(`e36333ee02be2066…`). A function or `set` rule that keeps the symbol keeps it
stretched, in the rule's colour, size or other character. A string replacement
is text: it does not stretch and stands on the baseline. `none` removes it.

**Fonts without a MATH table (measured 2026-12-28 on `ce3870c59a`).** The
installed `Noto Sans Math` has no MATH table. Vanilla then draws the delimiter or
radical at its base size, under a symbol rule as under
`#show math.equation: set text(font: "Noto Sans Math")`; a `set text` outside the
equation does not change the math font. Crystalline, with or without this
section, stretches the sign: under the equation show-set it already did so
before this section, in line with the limit on MATH constants in
`00_nucleo/prompts/core/compiler/layout/equation.md` (“Equation font”). A symbol
rule changes nothing in that. The suite sections `math-delim-show-rule-1` and
`math-root-show-rule-1` differ by it, and give equal pages once the `font:`
argument is removed. This section does not change the difference.

**What must hold.** Target sizes stay absolute when the rule changes the size of
the sign.

Prepared on 2026-12-26; reviewed and approved by the user on 2026-12-28 (“Sim, aprovo”).

## Italic correction and extended shapes (2026-12-28)

Measurement (base `7cf47552e3`, clean tree; pinned vanilla; 11pt, New Computer
Modern Math; `measure(...).width`): `$integral$` 7.32pt in vanilla and 9.3pt in
the product; `$integral_0^1$` 12.31pt and 14.29pt; `$integral f$` 15.53pt and
17.51pt; `$sum$` and `$f$` equal. Vanilla adds the italics correction to a
glyph's advance only when the font does not list the glyph as an extended shape
(`typst-layout/src/math/fragment/glyph.rs:210-214`). The correction itself stays
available for script and accent placement.

Classification: geometry, vanilla-parity correction (ADR-0107), continuous flow
(ADR-0127).

When the base glyph is picked, the correction added to its advance is what the
metrics add to the math advance of the character (their difference from the
text-item advance), so an extended shape gets none.

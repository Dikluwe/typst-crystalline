# L0 — math/layout/root
Hash do Código: 3265c6e6

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/text-gradient-paint.toml sha256:fa3c28e2415136777f2f215bb4e3e2cf8501a15ecb41b063d5368e232e7ccd4d


**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/math/layout/root.rs`

## Consumer evidence

`01_core/src/compiler/math/layout/root.rs:19` locates `pub(super) fn layout_root(`.
This audit locates the existing consumer; it does not establish language parity.
Historical evidence and unresolved discrepancies are archived in
`lab/results/construction/diagnostics/sanitization-remaining-compiler-history.md`.

## Radical geometry

Own square and indexed radical layout. Index absence is distinct from a
present empty/zero index; index_explicit is preserved by the core but has no
effect on geometry.

Layout the radicand cramped, retaining its baseline. Layout an index cramped
at absolute ScriptScript size: relative to the incoming size, factor is
sscript in Display/Text, sscript/script in Script and 1 in ScriptScript.
Use radical_display_style_vertical_gap in Display, otherwise radical_vertical_gap.
Use radical_rule_thickness and stretch the surd with zero shortfall.

Select the surd with the original minimum gap, then redistribute excess
height before computing placement:
`gap=max(gap,(sqrt_height-thickness-radicand_height+gap)/2)`.
Place the rule at `-(radicand.ascent+gap+thickness/2)` and align the surd's
top with the top of that rule, not its center. Do not shift the radicand or
axis-center the complete radical.

For an index, consume RadicalKernBeforeDegree, RadicalKernAfterDegree,
RadicalDegreeBottomRaisePercent and RadicalExtraAscender:
`sqrt_offset=kern_before+index.width+kern_after`;
`shift_up=raise_percent*(inner_ascent-descent_surd)+index.descent`;
`index_x=-min(sqrt_offset,0)+kern_before`;
`index_y=-shift_up`; `sqrt_x=max(sqrt_offset,0)`;
`ascent=max(inner_ascent,shift_up+index.ascent)`.
Place rule and radicand consistently with the surd's horizontal offset.
Do not hardcode the constants of a particular font.

Acceptance covers upper-rule separation, display gap, tall surd selection,
overshoot redistribution, indexed-root position and shared neighboring
baselines. Historical descent/extra-ascender residuals require current
attributable evidence; do not turn them into new language requirements.

## Approved text gradient package

On 2026-11-24 the owner approved (“Aprovo o pacote”) the scope in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`, including
the measured RED cases and the limits. The radical rule inherits the text Paint, as upstream does. None remains black. This supersedes its unconditional None.
Apply the pinned text-gradient-paint nucleus. Verify a gradient case that asserts
paint, a solid control and the absence of tiling on this route.

## Line breaks in inline and nested math (2026-12-18)

**What must hold.** A radicand with a line break is centred on the math axis: its baseline lies half its height plus the axis height below its top. Transport for the line-break package; behaviour and measurement in `00_nucleo/prompts/core/compiler/math/layout/grid_composition.md` (section “Line breaks in inline and nested math”, 2026-12-18).

Provenance: base commit `1d70d7d84c` (clean tree); crystalline release product binary SHA-256 `8fab574e2eaf9e838cb02475debeb5a4a1f85301954bb699d4db373e540b623a`, built from the working tree later committed as `1d70d7d84c` with identical code (only the L0 text and the lineage hash header differ); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); rendered on 2026-12-18 between 19:55 and 20:20 (UTC−3) at 10pt on a 120pt-wide page.

Approved on 2026-12-18 (“Seguir para o pacote B”): vanilla-parity correction of the line breaks of equations, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

## Text stroke (2026-12-25)

What must hold: the horizontal bar is emitted by `math_rule` and takes the text stroke (`math/layout/mod.md`).

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

## Radical under a symbol rule (2026-12-26)

**Vanilla source.** `typst-layout/src/math/radical.rs`: the rule thickness, gap,
extra ascender and colour of the line come from the radical sign.

**What must hold.** They follow the size and colour that a symbol rule gives the
radical sign.

**Divergence kept.** With a text in place of the sign, vanilla sizes the frame
from the sign alone (`crates/typst-layout/src/math/radical.rs`: the descent is the
sign's height minus the ascent), which assumes that the sign stretched to cover
the radicand. Measured 2026-12-28: under `#show "√": "!"`,
`$ sqrt((a + b) / c) $` followed by `#line(length: 100%)`, the line is drawn
across the denominator. Crystalline keeps room for the radicand
(`math-root-show-rule-3`, 1.5pt).

Prepared on 2026-12-26; reviewed and approved by the user on 2026-12-28 (“Sim, aprovo”).

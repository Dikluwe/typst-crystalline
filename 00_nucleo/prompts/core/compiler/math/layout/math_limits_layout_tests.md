# L0 — core/compiler/math/layout/math_limits_layout_tests
Hash do Código: 05e587a0


**Layer:** L1 (tests)
**Exclusive consumer:** `01_core/src/compiler/math/layout/math_limits_layout_tests.rs`

## Consumer evidence

`01_core/src/compiler/math/layout/math_limits_layout_tests.rs:14` locates `fn style() -> TextStyle`.
This audit locates the existing consumer; it does not establish language parity.
Historical evidence and unresolved discrepancies are archived in
`lab/results/construction/diagnostics/sanitization-remaining-compiler-history.md`.

## Test-only obligation

Own `01_core/src/compiler/math/layout/math_limits_layout_tests.rs` only.
The productive core is owned by
`00_nucleo/prompts/core/compiler/math/layout/mod.md`.

Prove that apply_math_default recurses through the body and exactly preserves
limits, inline and inline_explicit, including subsequent morphology.
Changing only inline_explicit must not alter items or geometry.
Omitted inline and explicit true preserve stacking in inline/display;
inline=false uses side scripts inline and stacked limits in display.
Scripts stays lateral even display.

Position assertions observe stacked-versus-lateral relationships, not render
bytes, helper choice or Rust representation. Coverage is self-contained
and does not depend on external artifacts.


## Block tests use the Display math size (2026-12-18)

Measurement and source: `00_nucleo/prompts/core/compiler/math/layout/attach.md`, “Limits follow the math size (2026-12-18)”. Limits and the large-operator display construction now follow `TextStyle::math_size`, and a block equation starts in the Display size (`00_nucleo/prompts/core/compiler/layout/equation.md`). The tests that build a block layouter to observe limits, stacked operators or display variants therefore pass a style of math size Display, as the product does; their expected geometry is unchanged.

Provenance: base commit `e11b4153e3` (clean tree); crystalline release product binary SHA-256 `fe397c9e906566601a1c714bda94f50ae83992893dd86e52a5774930ead3d805`, built from the index later committed as `4ab2a52eca`, whose math code is identical to `e11b4153e3` (the rebase onto `e7f8a4407b` brought no math file); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); rendered on 2026-12-18 between 23:00 and 23:30 (UTC−3) at 11pt on pages of automatic size with a 1pt margin, sizes read with `pdfinfo`.

Approved on 2026-12-18 (“Pacote E”): vanilla-parity correction of when attachments become limits and when a large operator takes its display size, without a pipeline phase change; reviewed and approved by the user on 2026-12-18 (“Sim, aprovo”).

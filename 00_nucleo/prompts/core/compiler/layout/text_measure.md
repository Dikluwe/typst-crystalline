# L0 — text_measure
Hash do Código: bf6c522c

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/text_measure.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

Inspection of `01_core/src/compiler/layout/text_measure.rs:85`, `word_layout.rs:89` and `space.rs:162` found, respectively, a textual boundary, baseline admission and an initial-space integration test owned by other responsibilities. Exact state, sources and prior prompts are in `lab/results/construction/diagnostics/separacao-tracking-2026-09-29/initial.json` and `before/`. The previously measured correction is in `lab/results/construction/diagnostics/correcao-tracking-2026-09-29.md`; this separation preserves its results and limits. Positions, text and styles are language observables; function placement is mechanical. Inspection establishes neither historical intent nor new bilateral parity.

## Current contract

Own only `default_text_width`, `word` and `space`. `default_text_width` uses `advance_shaped` when available, otherwise `advance`, preserving the existing formula order: base width plus resolved tracking times the number of Unicode codepoint pairs. `word` delegates to `FontMetrics.text_width` and respects injected overrides; `space` measures `advance(" ")` with the active size/style. Do not consult Layouter, decide boundaries, select breaks, emit items or request vertical metrics. The codepoint formula is a fallback, not proof of complete cluster-based selection.

## Acceptance and limits

Preserve existing causal tests and the text, positions, styles, pages and diagnostics of controls preceding the separation. Require 1:1 ownership, valid pins, and error-free build and lint. This is internal movement under ADR-0109/0127: static descendant functions and no new state. Tracking limits for mixed styles, RTL, global selection and cluster counting remain as recorded in the correction diagnostic.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Vanilla `typst-library/src/text/mod.rs:347-349` declares `text.spacing: Rel<Length> = 100%`; `typst-layout/src/inline/shaping.rs:1274-1288` replaces each space advance by `spacing` relative to it, with the length converted at the glyph's own size (so `em` follows a synthesized script size). Base crystalline accepted `spacing` without effect (`stdlib/text/constructor.rs:306`, warning at `eval/rules/set/text.rs:608`) and measured `measure(super(text(spacing: 100% + 1pt + 1em)[A B])).width` as 7.66pt against vanilla 13.67pt; the candidate measures 13.67pt.

`space` returns `rel * advance + abs`, where `abs` resolves `em` at the style's size (the script size for synthesized scripts). Every word-space measurement routed through `space` therefore follows `text.spacing`. Tracking keeps its separate rule; the sibling `issue-text-tracking-synthesized-scripts` still differs only by float summation order (19.665000000000003 vs 19.665), not chased.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

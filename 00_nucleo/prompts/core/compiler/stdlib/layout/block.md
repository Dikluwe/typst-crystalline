# L0 — stdlib/layout/block — block
Hash do Código: e6d38e6f

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/set/declared-properties.toml sha256:f6c29c882bcf71b8a9c01b5821c5de90850ae02f92c81cc18162cdfd6299a5db

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/block.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` contains this family's logic in `01_core/src/compiler/stdlib/layout.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical decisions, measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/layout.md`.

## Language contract

block preserves relative sizing, height fractions, inset/outset, radius, clip, fill, stroke, spacing, sticky, parity and all existing defaults.

Extraction preserves signatures, function identity, syntax, morphology, errors and validation precedence. The hub and registry continue to forward calls statically without duplicating algorithms. Preserve public contracts, default behavior and pipeline phase.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity is at the language level under ADR-0107/0108; mechanics may diverge. Preserve exclusive ownership under ADR-0129/0130.

## Declared set properties

Approved on 2026-11-24 (“Aprovo A–F”): `00_nucleo/diagnostics/set-contract-package-2026-11-24.pt-BR.md`.
Parse block arguments through one function shared by the constructor and by
declarations. Record omitted properties, by side for inset and outset. Own the pure
projection that fills omitted properties of a BlockElem from a StyleChain: explicit
sides and strokes fold over declared ones; radius is taken whole; auto restores the
default. Admit a declared value only if that same parser accepts it.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `block` and `pagebreak(to:)` report `ExpectedFound`, `Expected`, `UnexpectedArgument`, `UnexpectedNamedArgument` and the Crystalline-only `NegativeUnsupported` as keyed messages, with the accepted types of the pinned vanilla. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/layout/block.rs:150-161` accepted only a color fill, reporting `expected color, gradient, tiling, or none, found gradient`. Vanilla `lab/typst-original/crates/typst-library/src/layout/container.rs:302` has `fill: Option<Paint>`. Probe: `#block(fill: gradient.linear(red, purple, space: oklch))` (suite `visualize/gradient.typ:*`).

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** The fill is any paint through the shared `parse_paint`.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla `block` declares `width: Smart<Rel<Length>>`, `height: Sizing`, `inset`/`outset: Sides<Option<Rel<Length>>>` without sign checks (`lab/typst-original/crates/typst-library/src/layout/container.rs:269-322`); `block(height: -1pt)` and `block(height: -25pt)[b]` compile (`layout/container.typ:issue-5262-block-negative-height`, `issue-5262-block-negative-height-in-flow`). Crystalline `parse_block` (`01_core/src/compiler/stdlib/layout/block.rs:102-124` at the base) rejected a negative width or height with `NegativeUnsupported`.

**Decided behavior.** A negative width, height (relative or fractional), inset or outset is accepted; the layout owner decides its extent. `spacing`/`above`/`below` keep their existing validation. RED-first test: `negative_height_width_inset_and_outset_are_accepted`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.


## Shape field and block stroke parity (2026-12-08)

Measurement: at HEAD `4d4a2d50d` (clean tree) the base release binary and the vanilla oracle `lab/typst-original/target/release/typst` (pin in `lab/parity/vanilla.json`) ran every section of visualize/*.typ, layout/container.typ, styling/*.typ, layout/flow/*.typ and layout/table.typ with the shared test preamble. Only `visualize/stroke.typ` `stroke-fields-complex` (`shape does not have field "stroke"`) and `styling/show.typ` `show-selector-where` (`unexpected key "left"`) differed among the sections this package concerns. Base `stdlib/layout/block.rs:137-140` parsed `stroke` with `specified_stroke` only, so `block(stroke: (left: ..))` failed with `unexpected key "left"`; vanilla `layout/container.rs:307` accepts sides.

What must hold: `stroke` accepts a side dictionary (`left`, `top`, `right`, `bottom`, `x`, `y`, `rest`) through the box side parser, or one stroke for all sides; four absent sides mean no stroke. `#set block(stroke: ..)` with side dictionaries folds per side; an explicit stroke folds side by side over the declared one.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of shape fields and block strokes without a pipeline phase change.

## Fractional flow spacing parity (2026-12-08)

Measurement: `layout/spacing.typ:spacing-fr-weak-versus-fr-block-spacing` (`#block(above: 2fr, below: 0pt, height: 0pt)`) failed on the base with `expected relative length, fraction, or auto, found fraction` from `01_core/src/compiler/stdlib/layout/block.rs:145-158`; vanilla `typst-library/src/layout/container.rs` accepts `Smart<Spacing>` for `spacing`/`above`/`below`. Base `#set block(spacing: 1fr)` was ignored.

What must hold: a fraction is accepted for `spacing`, `above` and `below`; the side length becomes zero and `fractions.above`/`below` record the weight of an explicit side, otherwise of `spacing`. `declared_block` carries the fraction of a declared side together with its length. Lengths keep their existing validation. RED-first test: `block_spacing_accepts_fractions_with_side_precedence`.

Provenance: base commit `e91b0cc2b` (clean tree). Every section of layout/*.typ, layout/flow/*.typ, model/*.typ and visualize/*.typ (and, as a wider control, every other suite file) was compiled with the shared test preamble by the pinned vanilla `lab/typst-original/target/release/typst`, the base release binary and the release binary of the uncommitted working tree of this package (`git diff HEAD --stat`: entities/elements/block.rs, stdlib/layout/block.rs, stdlib/layout/spacing.rs, layout/sequence.rs, layout/sequence/fractional_preflight.rs, eval/observation/elements.rs, content/construction/layout.rs and BlockElem test literals); renders were compared with pdftoppm and word positions with pdftotext.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of flow spacing without a pipeline phase change.

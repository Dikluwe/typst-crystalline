# L0 — stdlib/layout/spacing — spacing and line breaks
Hash do Código: fa3f9f5a

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/spacing.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` contains this family's logic in `01_core/src/compiler/stdlib/layout.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical decisions, measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/layout.md`.

## Language contract

h/v preserve fraction, length, weak and validation; linebreak preserves justify, arity and the resulting content element.

Extraction preserves signatures, function identity, syntax, morphology, errors and validation precedence. The hub and registry continue to forward calls statically without duplicating algorithms. Preserve public contracts, default behavior and pipeline phase.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity is at the language level under ADR-0107/0108; mechanics may diverge. Preserve exclusive ownership under ADR-0129/0130.

## Layout family package

`v(fr)` is a fractional block without spacing; `v` accepts negative amounts. `h` keeps rejecting them.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `h`, `v` and `linebreak` report `ExpectedFound`, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument` and `NegativeUnsupported` as keyed messages. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/layout/spacing.rs:51-56` rejected a negative `h` amount after truncating the ratio of a relative length, so `h(100% - 3.1em)` failed with `negative values are not supported for amount`. Vanilla `lab/typst-original/crates/typst-library/src/layout/spacing.rs:37` accepts the relative length.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** A relative amount with a nonzero ratio is not rejected for its truncated absolute part; the existing rejection of plainly negative `h` lengths is unchanged.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Argument and value parity (2026-12-05)

**Measurement.** Vanilla `h` and `v` take `amount: Spacing` with no sign check (`lab/typst-original/crates/typst-library/src/layout/spacing.rs:37` and `:99`); `h(-0.14em)`, `h(-1fr)` and `v(-1fr)` compile (`layout/spacing.typ:spacing-fr-h-negative`, `spacing-fr-v-negative`, `layout/transform.typ:transform-tex-logo`, `math/root.typ:math-root-frame-size-index`, `styling/show-text.typ:show-text-regex`, `text/space.typ:space-collapsing-with-h`). Crystalline `build_spacing` (`01_core/src/compiler/stdlib/layout/spacing.rs:38-61` at the base) rejected negative fractions and negative absolute `h` amounts with `NegativeUnsupported`. The earlier note "`h` keeps rejecting them" recorded the base state, not a language decision; vanilla accepts both.

**Decided behavior.** `h` and `v` accept negative lengths and negative fractions; a negative fractional `v` becomes a fractional block of that negative weight. This supersedes the sentence "`h` keeps rejecting them" of the layout family package. RED-first test: `h_and_v_accept_negative_amounts`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Fractional flow spacing parity (2026-12-08)

Measurement: base `01_core/src/compiler/stdlib/layout/spacing.rs:100-110` turned `v(fr, weak: ..)` into a fractional block and dropped `weak`; vanilla `typst-layout/src/flow/collect.rs:150-157` keeps it as `Child::Fr(fr, weak as u8)`. Base renders of `spacing-fr-weak-collapse`/`standalone-start`/`standalone-end` differed from vanilla (word `0` at 47.64 instead of 19.04 in standalone-start).

What must hold: the block produced by a fractional `v` records `fractions.spacing = Some(weak)`; other behaviour is unchanged. RED-first test: `fractional_v_keeps_its_weakness_for_flow`.

Provenance: base commit `e91b0cc2b` (clean tree). Every section of layout/*.typ, layout/flow/*.typ, model/*.typ and visualize/*.typ (and, as a wider control, every other suite file) was compiled with the shared test preamble by the pinned vanilla `lab/typst-original/target/release/typst`, the base release binary and the release binary of the uncommitted working tree of this package (`git diff HEAD --stat`: entities/elements/block.rs, stdlib/layout/block.rs, stdlib/layout/spacing.rs, layout/sequence.rs, layout/sequence/fractional_preflight.rs, eval/observation/elements.rs, content/construction/layout.rs and BlockElem test literals); renders were compared with pdftoppm and word positions with pdftotext.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of flow spacing without a pipeline phase change.

# L0 — stdlib/layout/page — page e geometria
Hash do Código: d3743f42

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/page.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` contains this family's logic in `01_core/src/compiler/stdlib/layout.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical decisions, measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/layout.md`.

## Language contract

page preserves paper, flipped, binding, margins, canvas, numbering and named-argument validation. Positional paper and horizontal binding helpers preserve their Boolean decisions.

Extraction preserves signatures, function identity, syntax, morphology, errors and validation precedence. The hub and registry continue to forward calls statically without duplicating algorithms. Preserve public contracts, default behavior and pipeline phase.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity is at the language level under ADR-0107/0108; mechanics may diverge. Preserve exclusive ownership under ADR-0129/0130.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `page` reports keyed messages with the vanilla accepted types (`ExpectedFound`, `Expected` for an unknown paper size, `UnexpectedKeyValid` for margin and bleed keys, `InsideOutsideExclusive`, `NumberMustBePositive`, `ExpectedTopBottomFound`, `MissingArgument`, `UnexpectedArgument`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/layout/page.rs:262-269,300-312` rejected `auto` inside a margin dictionary (`expected relative length, found auto`). Vanilla `lab/typst-original/crates/typst-library/src/layout/page.rs:168` takes `Margin<Smart<Rel<Length>>>`. Probe: `#page(margin: (top: 10pt, rest: auto))[x]`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** An `auto` side in the margin dictionary is the automatic margin.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Measure and position parity (2026-12-07)

**Measured.** `layout/page.typ:issue-3671-get-from-page-call` failed only in Tekt: `page(margin: 10pt, context page.margin)` read the outer value because `native_page` built the page run without the set-rule declarations that get rules read. Vanilla `PageElem::construct` styles the whole body with the arguments it sets (`lab/typst-original/crates/typst-library/src/layout/page.rs:510-529`), so a get rule inside the body sees them.

**Decided behavior.** When `page(..)` is called with arguments, its body is wrapped in a styled node that declares those arguments under the `page.*` keys produced by the set-rule schema (`01_core/src/compiler/stdlib/layout/page.rs:226-231`). Layout and page geometry are unchanged; only get rules observe the declarations.

Provenance: base commit `4d59d1f26` (detached) plus this package's uncommitted changes to `01_core/src/compiler/eval/call_dispatch/contextual_calls.rs`, `01_core/src/compiler/eval/context_reads.rs`, `01_core/src/compiler/eval/rules.rs`, `01_core/src/compiler/layout/measurement.rs` and `01_core/src/compiler/stdlib/layout/page.rs` (working tree of 2026-12-07). Upstream sections compiled with the standard test preamble against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (binary SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`) and the crystalline release product binary built from the base commit and from that working tree.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of measure and position introspection without a pipeline phase change.

## Option contents (2026-12-11)

**What must hold.** `page(..)` checks a `numbering` pattern with `check_numbering_pattern` (`compiler/stdlib/numbering.md`, same date, with the measurement) at the span of the value, and reports `InvalidNumberingPattern` before applying anything from that option.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of option contents; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

# L0 — stdlib/layout/columns — columns e colbreak
Hash do Código: 82ff6aed

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/layout/columns.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-layout-2026-09-30-before.json.gz` contains this family's logic in `01_core/src/compiler/stdlib/layout.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical decisions, measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/layout.md`.

## Language contract

columns preserves count, gutter and body; colbreak preserves weak and break content, including argument validation.

Extraction preserves signatures, function identity, syntax, morphology, errors and validation precedence. The hub and registry continue to forward calls statically without duplicating algorithms. Preserve public contracts, default behavior and pipeline phase.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity is at the language level under ADR-0107/0108; mechanics may diverge. Preserve exclusive ownership under ADR-0129/0130.

## Diagnostic catalog migration (ADR-0133)

Batch `batch5`: `columns` and `colbreak` report `ExpectedFound`, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument` and `NegativeUnsupported` as keyed messages. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Balanced columns parity (2026-12-07)

Measured from base `fc94ba378` (clean tree) against the pinned oracle `lab/typst-original/target/release/typst`, with the uncommitted working tree of this package (changed files listed in the package report) on 2026-12-07. Vanilla `crates/typst-library/src/layout/columns.rs:86,132`; before this package the call rejected
`balanced` and `separator` as unexpected arguments.

`columns` accepts `balanced` (boolean, default `false`) and `separator` (content, string or `none`, default
`none`) and stores them on the element (`01_core/src/compiler/stdlib/layout/columns.rs:62-84`). A wrong type
reports the existing keyed `ExpectedFound` message (`boolean`; `content` or `none`). No new message key.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity feature — balanced columns.

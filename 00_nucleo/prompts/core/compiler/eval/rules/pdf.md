# L0 — compiler/eval/rules/pdf — PDF option validation
Hash do Código: 0d2e2e2c

Layer: L1
Exclusive consumer: `01_core/src/compiler/eval/rules/pdf.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-eval-rules-2026-09-30-before.json.gz` contains this family's routines in `01_core/src/compiler/eval/rules.rs`. The L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not a benchmark or new bilateral vanilla parity evidence. Historical measurements and pin qualifications remain in `00_nucleo/prompts/core/compiler/eval/rules.md`.

## Language contract

Preserve pages and standard validation, closed names, ranges, typed PdfStandards conflicts, first-error order, hints, spans and the original validated Value. Do not perform PDF export.

Preserve observed signatures, identities, casts, defaults, error precedence and evaluation phase. The parent retains shared diagnostics and static bindings; selector matching, termination and textual realization retain their exclusive owners. Do not duplicate those algorithms.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Parity concerns semantics, syntax and morphology (ADR-0107/0108); preserve exclusive ownership and valid pins (ADR-0129/0130).

## Diagnostic catalog migration (ADR-0133)

`format.pdf` reports `PageNumbersStartAtOne`, `PageRangeEmpty`, `PageRangeStartAfterEnd`, `UnexpectedKeyValid`, `ExpectedFound` and the standards conflicts `PdfConflictingVersions`, `PdfMultipleArchival`, `PdfMultipleAccessibility`, `PdfNoOverlappingRange` and `PdfVersionOutOfRange` with `PdfRequiresVersion` hints. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

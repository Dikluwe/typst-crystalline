# L0 — stdlib/collections/array_sequence — Array sequence transformations
Hash do Código: b9c7fb55

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/collections/array_sequence.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-collections-2026-09-30-before.json.gz` contains this family's routines in `01_core/src/compiler/stdlib/collections.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not new bilateral vanilla parity evidence or a benchmark. The historical contract and vanilla pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/collections.md`.

## Language contract

rev, zip, enumerate, chunks, windows, flatten, join, intersperse, split and to-dict preserve order, bounds, defaults, result shape and the exact/truncation criteria specified by the parent L0.

Bound-method dispatch and type exposure remain in the parent owner; both must call this behavior without algorithm duplication. Preserve operation identity, syntax, morphology, errors, spans and validation precedence of the measured implementation. Internal extraction preserves the public contract, default behavior, pipeline phase and compatibility.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Vanilla comparison must measure semantics, syntax and morphology under ADR-0107/0108 without assuming mechanical equality. Ownership remains 1:1 under ADR-0129/0130.

## Value equality

`split` compares elements with the language equality owned by
`00_nucleo/prompts/core/compiler/eval/operators/equality.md`, never Rust equality.
Measured and approved in
`00_nucleo/diagnostics/value-comparison-package-2026-11-24.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

The collection methods (array, dictionary, string, bytes and `arguments`) report keyed messages: `ExpectedFound`, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`, `PositionalNamed`, `NumberMustBePositive`, `NumberMustBeAtLeastZero` and the new `ArrayIsEmpty`, `StringIsEmpty`, `SumOfEmptyArray`, `ProductOfEmptyArray`, `ArrayIndexOutOfBounds`, `ArrayIndexOutOfBoundsNoDefault`, `ByteIndexOutOfBounds`, `ByteIndexOutOfBoundsNoDefault`, `StringIndexOutOfBounds`, `StringIndexOutOfBoundsNoDefault`, `StringIndexNotCharBoundary`, `EndCountExclusive`, `CannotAdd`, `ValueTooLarge`, `ZipSecondArrayLength`, `ZipArrayLength`, `ExpectedPairsFound`, `ExpectedKeyStringFound`, `ExpectedPairLength`, `DictMissingKey`, `DictMissingKeyNoDefault`, `NoPositionalArgumentNoDefault`, `NoNamedArgumentNoDefault`, `TypeHasNoMethod`, `Expected`, `ExpectedStartOrEnd` and `ExpectedExactlyOneCharacter`. Messages that were Portuguese now carry the vanilla text. Errors of the language's own operators (`join`, `compare`, `+`) are carried as `External` until their owners migrate. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Operator and comparison errors are the keyed messages of `eval/operators` instead of `External` text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla `array.enumerate` takes only a named `start: int` (default 0) and fails with `array index is too large` on overflow (`lab/typst-original/crates/typst-library/src/foundations/array.rs:487-506`). Crystalline (`01_core/src/compiler/stdlib/collections/array_sequence.rs:80-95`) took a positional start and rejected `start:` (`foundations/array.typ:array-enumerate`).

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** `start` is named only; a positional argument is `unexpected argument`, another name `unexpected argument: name`; overflow uses the new key `ArrayIndexTooLarge`. RED-first test: `script_evaluation_enumerate_start`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

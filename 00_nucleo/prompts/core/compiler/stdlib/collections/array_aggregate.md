# L0 — stdlib/collections/array_aggregate — Array aggregation
Hash do Código: 9f3c15f2

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/collections/array_aggregate.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-collections-2026-09-30-before.json.gz` contains this family's routines in `01_core/src/compiler/stdlib/collections.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not new bilateral vanilla parity evidence or a benchmark. The historical contract and vanilla pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/collections.md`.

## Language contract

sum and product use language operations and require a default for empty arrays; fold traverses in order with init; reduce returns none for empty input.

Bound-method dispatch and type exposure remain in the parent owner; both must call this behavior without algorithm duplication. Preserve operation identity, syntax, morphology, errors, spans and validation precedence of the measured implementation. Internal extraction preserves the public contract, default behavior, pipeline phase and compatibility.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Vanilla comparison must measure semantics, syntax and morphology under ADR-0107/0108 without assuming mechanical equality. Ownership remains 1:1 under ADR-0129/0130.

## Diagnostic catalog migration (ADR-0133)

The collection methods (array, dictionary, string, bytes and `arguments`) report keyed messages: `ExpectedFound`, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`, `PositionalNamed`, `NumberMustBePositive`, `NumberMustBeAtLeastZero` and the new `ArrayIsEmpty`, `StringIsEmpty`, `SumOfEmptyArray`, `ProductOfEmptyArray`, `ArrayIndexOutOfBounds`, `ArrayIndexOutOfBoundsNoDefault`, `ByteIndexOutOfBounds`, `ByteIndexOutOfBoundsNoDefault`, `StringIndexOutOfBounds`, `StringIndexOutOfBoundsNoDefault`, `StringIndexNotCharBoundary`, `EndCountExclusive`, `CannotAdd`, `ValueTooLarge`, `ZipSecondArrayLength`, `ZipArrayLength`, `ExpectedPairsFound`, `ExpectedKeyStringFound`, `ExpectedPairLength`, `DictMissingKey`, `DictMissingKeyNoDefault`, `NoPositionalArgumentNoDefault`, `NoNamedArgumentNoDefault`, `TypeHasNoMethod`, `Expected`, `ExpectedStartOrEnd` and `ExpectedExactlyOneCharacter`. Messages that were Portuguese now carry the vanilla text. Errors of the language's own operators (`join`, `compare`, `+`) are carried as `External` until their owners migrate. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Operator and comparison errors are the keyed messages of `eval/operators` instead of `External` text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla `array.sum` (`lab/typst-original/crates/typst-library/src/foundations/array.rs:630-646`) takes the first item (or `default:` when empty) and folds the rest with `ops::add`. Crystalline (`01_core/src/compiler/stdlib/collections/array_aggregate.rs:11-52`) only summed integers and floats, so `(arguments(..), arguments(..)).sum()` failed with `cannot add integer and arguments` (`foundations/arguments.typ:arguments-plus-sum-join`).

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** `sum` folds with the language `+` from the first item; integer overflow keeps the `ValueTooLarge` message that `sum` already gave. RED-first test: `script_evaluation_sum_adds_any_values`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

# L0 — stdlib/collections/str_search — String search and matching
Hash do Código: 62528a3b

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/collections/str_search.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-collections-2026-09-30-before.json.gz` contains this family's routines in `01_core/src/compiler/stdlib/collections.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not new bilateral vanilla parity evidence or a benchmark. The historical contract and vanilla pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/collections.md`.

## Language contract

position, match, matches, contains, starts-with, ends-with and find preserve literal/regex search, byte offsets, captures and nonoverlapping order.

Bound-method dispatch and type exposure remain in the parent owner; both must call this behavior without algorithm duplication. Preserve operation identity, syntax, morphology, errors, spans and validation precedence of the measured implementation. Internal extraction preserves the public contract, default behavior, pipeline phase and compatibility.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Vanilla comparison must measure semantics, syntax and morphology under ADR-0107/0108 without assuming mechanical equality. Ownership remains 1:1 under ADR-0129/0130.

## Diagnostic catalog migration (ADR-0133)

The collection methods (array, dictionary, string, bytes and `arguments`) report keyed messages: `ExpectedFound`, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`, `PositionalNamed`, `NumberMustBePositive`, `NumberMustBeAtLeastZero` and the new `ArrayIsEmpty`, `StringIsEmpty`, `SumOfEmptyArray`, `ProductOfEmptyArray`, `ArrayIndexOutOfBounds`, `ArrayIndexOutOfBoundsNoDefault`, `ByteIndexOutOfBounds`, `ByteIndexOutOfBoundsNoDefault`, `StringIndexOutOfBounds`, `StringIndexOutOfBoundsNoDefault`, `StringIndexNotCharBoundary`, `EndCountExclusive`, `CannotAdd`, `ValueTooLarge`, `ZipSecondArrayLength`, `ZipArrayLength`, `ExpectedPairsFound`, `ExpectedKeyStringFound`, `ExpectedPairLength`, `DictMissingKey`, `DictMissingKeyNoDefault`, `NoPositionalArgumentNoDefault`, `NoNamedArgumentNoDefault`, `TypeHasNoMethod`, `Expected`, `ExpectedStartOrEnd` and `ExpectedExactlyOneCharacter`. Messages that were Portuguese now carry the vanilla text. Errors of the language's own operators (`join`, `compare`, `+`) are carried as `External` until their owners migrate. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/collections/str_search.rs:101-114` read the pattern of `contains`, `starts-with` and `ends-with` through `expect_one_str`, so a regex failed with `expected string, found regex`. Vanilla `lab/typst-original/crates/typst-library/src/foundations/str.rs:348-396` takes a `StrPattern` (string or regex); `starts-with` needs a match at byte 0 and `ends-with` retries overlapping matches from the next code point until one ends at the end. Probe: `#"abc".contains(regex("b"))` — vanilla ok, crystalline error.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** The three methods accept a string or a regex pattern with the vanilla match rules; any other type reports `expected string or regex`; the missing-argument name is `pattern`.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

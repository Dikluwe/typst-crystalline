# L0 — stdlib/collections/str_transform — String transformations
Hash do Código: 33b3cad2

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/collections/str_transform.rs`

## Evidence before decision

The uncommitted working tree captured in `lab/results/construction/diagnostics/atomizacao-stdlib-collections-2026-09-30-before.json.gz` contains this family's routines in `01_core/src/compiler/stdlib/collections.rs`; the complete L1 suite passed with 6401 tests and 2 ignored before extraction. This is structural measurement, not new bilateral vanilla parity evidence or a benchmark. The historical contract and vanilla pin qualifications remain in `00_nucleo/prompts/core/compiler/stdlib/collections.md`.

## Language contract

normalize, replace, trim, split, repeat, to-upper, to-lower, to-unicode and rev preserve defaults, pattern validation, Unicode forms and language results.

Bound-method dispatch and type exposure remain in the parent owner; both must call this behavior without algorithm duplication. Preserve operation identity, syntax, morphology, errors, spans and validation precedence of the measured implementation. Internal extraction preserves the public contract, default behavior, pipeline phase and compatibility.

## Acceptance

The L1 suite and `crystalline-lint .` must remain regression-free. Vanilla comparison must measure semantics, syntax and morphology under ADR-0107/0108 without assuming mechanical equality. Ownership remains 1:1 under ADR-0129/0130.


## Unused internal helper boundary

### Evidence before decision

compiler/stdlib/collections/str_transform.rs:72 contains the compiler-flagged
unused/visibility item. Before-edit usage research and active dispatchers are
preserved in
`lab/results/construction/diagnostics/caminhos-residuais-ci-2026-10-13/before.json.gz`,
with sources/L0, HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted
working tree, UTC, status and diffstat. This is not new bilateral parity evidence.

### Contract and acceptance

Remove only the uncalled internal str_trim helper. trim still uses str_trim_dispatch with existing defaults, patterns, at/repeat and diagnostics.

This ADR-0127 internal continuous-flow correction introduces no public signature,
product default or phase. Preserve language results and test expectations.
Revalidate all targets, core suite, build, Clippy and lineage; do not substitute
warning suppression for the correction.

## Diagnostic catalog migration (ADR-0133)

The collection methods (array, dictionary, string, bytes and `arguments`) report keyed messages: `ExpectedFound`, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`, `PositionalNamed`, `NumberMustBePositive`, `NumberMustBeAtLeastZero` and the new `ArrayIsEmpty`, `StringIsEmpty`, `SumOfEmptyArray`, `ProductOfEmptyArray`, `ArrayIndexOutOfBounds`, `ArrayIndexOutOfBoundsNoDefault`, `ByteIndexOutOfBounds`, `ByteIndexOutOfBoundsNoDefault`, `StringIndexOutOfBounds`, `StringIndexOutOfBoundsNoDefault`, `StringIndexNotCharBoundary`, `EndCountExclusive`, `CannotAdd`, `ValueTooLarge`, `ZipSecondArrayLength`, `ZipArrayLength`, `ExpectedPairsFound`, `ExpectedKeyStringFound`, `ExpectedPairLength`, `DictMissingKey`, `DictMissingKeyNoDefault`, `NoPositionalArgumentNoDefault`, `NoNamedArgumentNoDefault`, `TypeHasNoMethod`, `Expected`, `ExpectedStartOrEnd` and `ExpectedExactlyOneCharacter`. Messages that were Portuguese now carry the vanilla text. Errors of the language's own operators (`join`, `compare`, `+`) are carried as `External` until their owners migrate. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/collections/str_transform.rs:33-50` (`replace`), `:53-118` (`trim`) and `:121-127` (`split`) accepted only string patterns and a string replacement; `split()` without a pattern returned the whole string. Vanilla `lab/typst-original/crates/typst-library/src/foundations/str.rs:501-563` replaces string or regex matches with a string or with a function called on the match dictionary (`start`, `end`, `text`, `captures`), `:569-650` trims regex matches at the start and end runs, and `:660-676` splits at whitespace without a pattern and at regex matches. Probe: `#"a".replace(regex("a"), "b")` — vanilla ok, crystalline `expected string, found regex`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** Vanilla semantics for all three, including the function replacement (whose result must be a string, else `expected string, found {type}`), regex trimming and whitespace splitting. A bad replacement reports `expected string or function`.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla `str.rev` reverses grapheme clusters (`lab/typst-original/crates/typst-library/src/foundations/str.rs:687-690`); crystalline reversed chars (`01_core/src/compiler/stdlib/collections/str_transform.rs:266-268`, `foundations/str.typ:string-rev`).

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** `rev` reverses `graphemes(true)`. RED-first test: `script_evaluation_rev_keeps_graphemes`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

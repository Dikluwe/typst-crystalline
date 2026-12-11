# L0 — stdlib/numbering
Hash do Código: 962b4b2a

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/numbering.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/numbering.rs:22`, `01_core/src/compiler/stdlib/numbering.rs:55`, `01_core/src/compiler/stdlib/numbering.rs:134` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own native_numbering, format_pattern, application of entities::numbering::Numbering and conversion of its result to Content. numbering(pattern, ..numbers) requires a pattern and nonnegative integer numbers; wrong types/negative numbers fail. String and symbol patterns recognize every counting symbol that is a shorthand of a codex named numeral system, preserving prefixes, numeral pieces and suffix. Drop unused pattern pieces; when numbers exceed pieces repeat the last piece using its prefix, or its suffix when its prefix is empty. Patterns without a counting symbol fail.

Each number is represented by the codex numeral system of its counting symbol. A number the system cannot represent warns `the numeral system \`{name}\` cannot represent zero` or `the number {n} is too large to be represented with the \`{name}\` numeral system`, with the hint `this will become a hard error in the future`, and is emitted in decimal.

Func patterns invoke apply_func once with numbers as positionals and return any resulting Value; content realization uses normal markup morphology (42 displays 42; none is empty). format_pattern is shared with counter.display, including circled numerals. realize_numbering is exposed for L3 orchestration; layouter/PageStore must not receive Engine or execute callbacks, and consumers must not duplicate Pattern/Func dispatch.

Calculated usize/u32-to-Int callback arguments use Args::from_parts with empty named and absent occurrences; retain aggregate span, order and callback count without invented lexical origins. Do not incidentally fix the existing u32 conversion or claim general diagnostic parity for synthetic callbacks. Preserve existing public helper visibility/signatures.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.


## Internal iteration maintenance

### Evidence before decision

compiler/stdlib/numbering.rs:168 contains the compiler's unused/visibility item.
Before-edit usage/active-dispatch research is in
`lab/results/construction/diagnostics/caminhos-residuais-ci-2026-10-13/before.json.gz`,
with sources/L0, HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, uncommitted working
tree, UTC, status and diffstat. This is not new bilateral parity evidence.

### Contract and acceptance

Traverse prefix/symbol pairs without enumerating an unused index. Preserve
order, numbers_iter consumption, formatter calls, errors and stopping when
numbers run out. Emitting apostrophe with push(char) preserves the same text.
This ADR-0127 internal continuous-flow correction adds no public signature,
product default or phase. Preserve language results/test expectations and
revalidate all targets, core suite, build, Clippy and lineage. Do not replace
the correction with warning suppression.

## List labels (2026-11-24)

`numbering_text` and `numbering_level` format a pattern without an engine, for layout:
all numbers, or one number with the counting symbol of its level between the first
prefix and the suffix. A number outside the numeral system, or a pattern without a
counting symbol, reads as decimal.

Approved on 2026-11-24: `00_nucleo/diagnostics/lists-package-2026-11-24.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the errors of `numbering()` are keyed (`MissingArgument`, `NumberMustBeAtLeastZero`, `ExpectedFound`, and the crystalline-only `NumberingPatternNoSymbol`); the warnings for zero in the Hebrew system and for a circled number above 50 are keyed (`HebrewCannotRepresentZero`, `NumeralTooLargeCircled`) and carry the vanilla hint `WillBecomeHardError`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Codex numeral systems in numbering (2026-12-09)

**Measurement.** Base `d2d55ce89` (release binary SHA-256 `41c322ee136be77d2a517c86c2efb9ff54ade1a233db414aeca7a2bf971981ea`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/typst-original/target/release/typst`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), 2026-12-10 UTC. Vanilla parses a pattern with `NamedNumeralSystem::from_shorthand` for each character (`lab/typst-original/crates/typst-library/src/model/numbering.rs:303`), represents each number with the system's `represent`, reports `RepresentationError::Zero` and `TooLarge` with the system's name (`:256–268`) and, as a warning with the hint `this will become a hard error in the future`, falls back to `arabic` (`:277–291`). A string parameter also accepts a symbol (`lab/typst-original/crates/typst-library/src/foundations/value.rs:637`). At base, crystalline recognized only `1`, `a`, `A`, `i`, `I`, `א` and `①` (`01_core/src/compiler/stdlib/numbering.rs:136`, `:181` at base) with its own tables, accepted only a string or a function (`:112` at base) and warned only for Hebrew zero and circled numbers above 50. So `model/numbering.typ` `numbering` and `numbering-illegal-zero` failed only in crystalline with `numbering pattern must contain a counting symbol such as '1', 'a', or 'i'`, `model/enum.typ` `enum-numbering-pattern` rendered `(1.*)` where vanilla renders `(1)`, letters after 27 repeated (`bb` for 28, vanilla `ab`), Roman zero read `0` (vanilla `N`) and Hebrew thousands differed (vanilla 3999 is `תתתתתתתתתשצט`). Classification: the counting symbols, the represented numbers, the accepted pattern types and the warnings are language semantics and observable diagnostics; the numeral tables are mechanics.

**What must hold.** The counting symbols are exactly the shorthands of codex `NamedNumeralSystem`, through the existing codex dependency at the pinned revision. `numbering()` accepts a symbol pattern as its text. `format_pattern` warns, through the catalog keys `NumeralSystemCannotRepresentZero` (system name) and `NumeralTooLarge` (number, system name) with the hint `WillBecomeHardError`, and emits the number in decimal; `numbering_text` and `numbering_level` emit decimal without a warning. These keys replace `HebrewCannotRepresentZero` and `NumeralTooLargeCircled`, whose texts were the Hebrew and circled cases of the same vanilla templates. A pattern without a counting symbol still fails with `NumberingPatternNoSymbol` when it is applied; the codex types stay inside this owner's implementation and no public signature changes.

Replaced sentences: “String patterns recognize 1, a, A, i, I, א and ①, preserving prefixes, numeral pieces and suffix.” and “Hebrew zero warns `the numeral system \`hebrew\` cannot represent zero` and emits decimal 0. Circled zero is ⓪; 1–50 use ①–㊿; larger values warn `the number {n} is too large to be represented with the \`arabic.o\` numeral system` and fall back to decimal. Preserve alphabetic, Roman and Hebrew formatting, including 15 -> טו.” The `batch4` paragraph's `HebrewCannotRepresentZero` and `NumeralTooLargeCircled` are superseded by the two keys above.

Approved on 2026-12-09 (“Liberar numbering”): numbering uses the codex numeral systems through the existing codex dependency; reviewed and approved by the user on 2026-12-10 (“Aprovar e commitar”).

## Option contents (2026-12-11)

**Measurement.** Base `78f9e14b2` (clean tree; release binary SHA-256 `e49163fec05716aed994ea59c5e09f490a0249ee6270f40f051896daa51d4c14`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-11. `""`, `"(())"`, `"x"` and `"é"` were accepted as the `numbering` of `enum`, `heading`, `footnote`, `figure` and `math.equation`, and refused with a crystalline-only message by `page` and `numbering()`. The pinned vanilla refuses all of them when it casts the pattern (`lab/typst-original/crates/typst-library/src/model/numbering.rs:294-338`): “invalid numbering pattern”.

**Decided behavior.** `check_numbering_pattern(value, span)` refuses a string or symbol without a counting symbol with `InvalidNumberingPattern`, and admits every other value, whose type is the caller's concern. Every entry of a `numbering` option calls it. `numbering()` checks the pattern before the numbers, at the pattern's own span, also when there is no number; a pattern of a wrong type and a wrong number are reported at their own spans too. `format_pattern` uses the same key. `NumberingPatternNoSymbol` leaves the catalog.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of option contents; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

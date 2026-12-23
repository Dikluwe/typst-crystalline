# Prompt L0 — entities/source_result
Hash do Código: a12dc782

**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/source_result.rs`

## Contract

SourceResult<T> transports compiler results; SourceDiagnostic represents an
error or warning; Tracepoint represents an error-stack point. These are pure
Span/message/hints data with no I/O. Preserve the interface:

```rust
pub enum Severity { Error, Warning }

pub enum Tracepoint {
    Call(Option<String>),
    Show(String),
    Import(String),
    Include(String),
}

pub struct SourceDiagnostic {
    pub severity: Severity,
    pub span:     Span,
    pub message:  Message,
    pub hints:    Vec<Message>,
    pub trace:    Vec<Spanned<Tracepoint>>,
}

impl SourceDiagnostic {
    pub fn error(span: Span, message: Message) -> Self
    pub fn warning(span: Span, message: Message) -> Self
    pub fn with_hint(self, hint: Message) -> Self
}

pub type SourceResult<T> = Result<T, Vec<SourceDiagnostic>>;
```

Use String instead of the historical EcoString, Vec<SourceDiagnostic> instead
of EcoVec, Vec<Message> hints (ADR-0133) instead of spanned EcoString hints, and
Vec<Spanned<Tracepoint>> traces instead of EcoVec. Adding spans to hints was
previously deferred to evaluator migration; it remains pending rather than
silently authorized by this cleanup.

SourceDiagnostic has structural field equality/hash for transport through the
internal tracked warning channel. This changes neither messages, severity,
spans, hints, traces, nor deduplication by (span,message).

## Acceptance

error(Span::detached(), m) has Severity::Error and message m;
error(...).with_hint(h) has hints vec![h].
SourceResult::Err(vec![diag]).is_err() is true, and
SourceResult::Ok(42u32).unwrap() is 42. Preserve warning construction and the
existing public field/return types.

## Historical record

The original specification and its construction chronology are preserved in
`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/entities/source_result.md`. Historical observations are not a new parity certification.

## Diagnostic catalog package (ADR-0133)

`MessageKey` is a closed enumeration of diagnostic messages, with `ALL` and `name()`. `MessageArg` is the typed argument (`Name`, `Type`, `Types`, `Repr`, `Int`, `Text`, `External`) and `Message` pairs a key with its arguments. `SourceDiagnostic` gains `keyed: Option<Message>` and `keyed_hints: Vec<Message>`, built with `error_key`, `warning_key` and `with_hint_key`; a keyed diagnostic has an empty `message` and empty `hints`. The text of a key is owned by the L2 catalog, never by L1. The legacy `message` and `hints` stay as the migration channel.

Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch1` (ADR-0133) added the keys of the `calc`, `counter`, `foundations` and `primitives_constructors` stdlib messages to `message_keys!` (for example `ResultTooLarge`, `NumberOutOfRange`, `ContextRequired`, `DatetimeParse*`, `External`), each documented with its English template.

Batch `batch2` (ADR-0133) added the keys of the `collections`, `loading`, `color` and `gradients` stdlib messages and of the shared helpers (for example `Expected`, `ArrayIsEmpty`, `ArrayIndexOutOfBounds`, `StringIndexOutOfBounds`, `DictMissingKey`, `FailedToParse`, `FailedToEncode`, `FileNotValidUtf8`, `GradientTwoStops`, `CannotSaturateSpot`), each documented with its English template; the test helper `described` renders a keyed diagnostic as `Key(args)` for L1 tests. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch3` (ADR-0133) added the keys of the `structural` stdlib messages to `message_keys!` (for example `DuplicateArgument`, `InvalidDelimiter`, `ExpectedDelimiterCount`, `CannotDrawHorizontalLine`, `DocumentBundleOnly`, `ExpectedOutlineEntry`, `GridHlineAsTableLine`, `UnknownStyle`, `HeadingLevelTooLarge`), each documented with its English template; the test helpers `described` and `described_message` render a keyed diagnostic or message as `Key(args)`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4` (ADR-0133) added the keys of the root stdlib files and of `stdlib/text` to `message_keys!` (for example `AssertionFailed`, `PanickedWith`, `LabelNameEmpty`, `TryLengthUnit`, `ArrayTwoItems`, `TileSizeAbsolute`, `UnknownImageFormat`, `TextPaintRelativeParent`, `FontFallbackEmpty`, `WillBecomeHardError`), each documented with its English template and, when the language has no such message, with a `Crystalline-only:` line. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch5` (ADR-0133) added the keys of `stdlib/shapes`, `stdlib/html` and `stdlib/layout` to `message_keys!` (for example `UnexpectedKey`, `UnexpectedKeyValid`, `NegativeUnsupported`, `ArrayItemContainsComma`, `TagNameEmpty`, `PlaceParentNeedsFloat`, `InsideOutsideExclusive`, `TableHlineAsGridLine`, `CurveSegmentPoints`, `PolygonNeedsVertex`), each documented with its English template and, when the language has no such message, with a `Crystalline-only:` line. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch6` (ADR-0133): the diagnostics of this unit (math arguments, delimiters, `scripts`/`limits`/`sqrt`/`root`/`floor`/`ceil`/`norm`/`bar` arity, unknown math variables and their hints, symbol deprecation warnings) are keyed messages, with the vanilla English text measured on the pinned binary; the deprecation text of a symbol is carried as `External`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

For tests of L1, `SourceDiagnostic::described()` and `SourceDiagnostic::described_hints()` (both `#[cfg(test)]`) render the keyed message and the hints as `Key(args)`, falling back to the legacy text.

Batch 7 adds the keys of the remaining eval owners: imports (`CyclicImport`, `UnresolvedImport`, ...), operators (`CannotSubtract`, `CannotCompare`, `CannotJoin`, ...), loops and flow, show and set rules, `format.pdf` standards, bibliography and the Crystalline-only limits of the set rules. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch8` adds the keys of layout, realize, introspection and the entities: the depth limits (`MaxLayoutDepth`, `MaxHtmlDepth`, `MaxCallDepth`), the grid and cell placement errors, the reference errors, the font axis tag errors, the `quotes` and `text.costs` errors, the unexpected-keys plural and the Crystalline-only internal invariants. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

`MessageArg::QuotedAnd(Vec<String>)` is a list of words L2 quotes and joins with the locale's "and" (the vanilla `separated_list(..., "and")`). `Message::plain` builds a message without arguments, and `Message::debug_description` renders `Key(args)` for debug output. The syntax layer adds the keys of the lexer and parser messages (`UnexpectedEndOfBlockComment`, `UnclosedUnicodeEscape`, `UnclosedRawText`, `UnclosedString`, `CharNotValidInCode`, `InvalidNumberSuffix`, `InvalidBaseNumber`, `ExpectedThing`, `UnexpectedToken`, `KeywordNotIdentifier`, `UnclosedDelimiter`, `MaxParsingDepth`, `DuplicateKey`, `DuplicateParameter`, `DuplicateBinding`, `NoTextWithinStars` and their hints); the syntax errors that are `expected X, found Y` reuse `ExpectedFound`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog final shape (ADR-0133)

Batch `finalB` removed the legacy text channel. `SourceDiagnostic.message` is a `Message` and `SourceDiagnostic.hints` is a `Vec<Message>`; the `keyed` and `keyed_hints` fields and the text constructors are gone. The constructors `error`, `warning` and `with_hint` take `Message` (they replace `error_key`, `warning_key` and `with_hint_key`). `Message::external(text)` builds the `External` message for text that comes from outside the compiler's catalog (a plugin's error, a user's `panic` payload) and for the diagnostics that L3 and L4 still build as English text; L2 shows it verbatim. The `Sink` deduplicates by `(span, message)`. For tests of L1, `described()` and `described_hints()` render `Key(args)`; the single `described` function of this file serves every L1 test module. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `finalC` added the keys for the diagnostics that L3 and L4 built from English text (export, pipeline, bundle, SVG, query, variable fonts, CLI warnings); `Message::external` remains only for text from outside the compiler. `Message` has no `Display` outside the tests of L1, so a `to_string()` on a message cannot compile in production and cannot leak a key's name; `Message::debug_description` is the named helper that renders `Key(args)` for debug output and tests. `PagedDocument::layout_warnings` and `PreparedSvg::warnings` are `Vec<Message>`. New keys, with their English templates and `pt-BR` translations in L2: the file and package family (`FileNotFound`, `FileAccessDenied`, `FileIsDirectory`, `FileNotSource`, `FileInvalidUtf8`, `FailedToLoadFile`, `FailedToLoadFileWith`, `CannotAccessFileSystem`, `PathEscapesRoot`, `PathBackslash`, `PackageNotFound`, `PackageVersionNotFound`, `FailedToDownloadPackage`, `PackageManifestMalformed`, `MissingField` and the Crystalline-only path, sandbox and world keys), the plugin family, the SVG preparation family, the command-line family (`InputFileNotFound`, `FailedToReadStdin`, `FailedToWrite...`, `Watch...`, the project-init keys, the page-range keys) and `MessageArg::Nested`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `finalE` (2026-12-02), External audit: Batch `finalE` adds `MessageArg::Joined` (messages joined with `, `), `Message::into_arg`, and the keys `PackageSpec*`, `PackageVersion*`, `VersionComponentOutOfBounds`, `CannotOutline`, `SymbolDeprecated`, `Bibtex*`, `ImageWebp*`, `SvgPdf*`, `SvgBackend*`, `CsvUnequalLengths`, `DetailAtPosition`, `DetailInFile`, `DetailInFileAt` and `JoinedMessages`. `External` remains only for text from outside the compiler: a user's `panic` or `assert` payload, a plugin's error, a third-party library's error and the operating system's error text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Message keys carry no text (ADR-0133)

`message_keys!` lists key names only: no doc comment holds an English template or a `Crystalline-only:` line. The English text of each key lives only in `02_shell/locales/en.json`, and the origin of each key that is not vanilla text lives in its `origin` object (`{"kind": "crystalline-only" | "crystalline-improvement", "reason": "..."}`). The key name is the link: the L2 tests of `00_nucleo/prompts/shell/catalog.md` assert that `MessageKey::ALL` equals the catalog key sets and that every `origin` key exists, and `python3 lab/tools/contracts/message_key.py <Key|substring>` prints a key's text, arity, origin and use sites. An improvement over the vanilla text (ADR-0133 section 2a) is recorded with kind `crystalline-improvement`.

Approved on 2026-12-03 (“Retire os comentários do código. Deve ter jeito melhor de lincar.”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Orphan keys (L3 package A)

The keys `QueryResultNotLocatable`, `InvalidSelectorEmpty`, `InvalidSelectorEmptyLabel`, `InvalidSelectorComplex`, `InvalidSelectorUnknownKind` and `GraphAcquisitionFailed` lost their last producer and are removed. The gate `lab/tools/ci/check_message_keys.py` now also fails when a declared key has no producer in non-test code of L1–L4. Approved on 2026-12-03 (“Aprovo A”).


## Value-cast parity (2026-12-04)

**Measurement.** New vanilla messages needed keys: `cannot destructure values of {type}` (`lab/typst-original/crates/typst-eval/src/flow.rs:167-169`), `float is not a valid decimal: {repr}` (`lab/typst-original/crates/typst-library/src/foundations/decimal.rs:312-316`), `coverage regex may only use dot, letters, and character classes` with hint `the regex is applied to each letter individually` (`lab/typst-original/crates/typst-library/src/text/mod.rs:1060-1063`).

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** `CannotDestructureValuesOf`, `FloatNotValidDecimal`, `CoverageRegexSingleClass`, `CoverageRegexPerLetter`, with English (vanilla text) and pt-BR catalog entries; no `origin` entries because the text is vanilla.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla `array.enumerate` overflow says `array index is too large` (`lab/typst-original/crates/typst-library/src/foundations/array.rs:499-500`); no key carried that text.

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** `ArrayIndexTooLarge` (no arguments), with the English vanilla text and a pt-BR entry; no `origin` entry because the text is vanilla.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

## Set and show placement parity (2026-12-05)

**Measurement.** Vanilla rejects a `set` or `show` rule evaluated as an ordinary expression with "{set|show} is only allowed directly in code and content blocks" at the rule span (`lab/typst-original/crates/typst-eval/src/code.rs:78-83`); only the statement loops of code blocks (`code.rs:25-64`) and markup evaluate rules directly. Measured with vanilla: `#(set text(red))`, `#{ (set text(red)) }`, `#{ let x = set text(blue) }`, `#let f() = set text(red)` then `#f()`, `#context set text(red)`, `#(1 + show heading: none)` and `#((show: body => 2) * body)` are errors; `#show heading: set text(red)`, rules inside `if`/`for` blocks, `[#set text(red); a]`, and `eval("set text(red)")` in code and markup mode compile. Crystalline accepted every forbidden case (upstream `styling/show.typ:show-selector-in-expression`, `show-bare-in-expression`, `styling/set.typ:set-in-expr`).

Provenance: base commit `9e1942291` plus the uncommitted script-evaluation package; probes with the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release binary built from that working tree (`/dev/shm/typst-h` accepted every forbidden case before this change).

**Decided behavior.** Two catalog keys without arguments, `SetOnlyDirectlyInBlocks` and `ShowOnlyDirectlyInBlocks`, render vanilla's wording in `en` and have `pt-BR` translations.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

## Argument and value parity (2026-12-05)

**Measurement.** After the argument and value parity package, `python3 lab/tools/ci/check_message_keys.py` reported four keys with no producer: `StrokeThicknessNotPositive` (vanilla accepts any stroke thickness, `lab/typst-original/crates/typst-library/src/visualize/stroke.rs:120`), `PolygonNeedsVertex` (vanilla `polygon` has no minimum vertex count, `lab/typst-original/crates/typst-library/src/visualize/polygon.rs:48`), `ShowRuleTypeSelectorNeedsFunction` (a string is a show-rule transformation, `lab/typst-original/crates/typst-library/src/foundations/styles.rs:565-569`) and `TilePitchPositive` (vanilla reports no degenerate pitch). All four were Crystalline-only.

**Decided behavior.** The four keys leave `message_keys!` and both locale catalogs, with their `en` argument counts and Crystalline-only metadata.

Provenance: base commit `28206150d` plus the uncommitted argument and value parity package.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

## Field and context parity (2026-12-05)

Measured before deciding at clean HEAD `8430de9c284709709931cd4c11a600ccf59110df` (release product binary built from that tree, 2026-12-05) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (binary SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), running the upstream suite sections with the standard test preamble. `ShowRuleMustReturnContent` had no vanilla counterpart (vanilla displays any recipe result, `crates/typst-library/src/foundations/styles.rs:497–525`) and lost its last producer; the key is removed from `MessageKey` and from both locale catalogs.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element fields and context.

## Layout feature parity (2026-12-06)

**Measurement.** The grid resolver and raw-pixel images need vanilla's messages (`lab/typst-original/crates/typst-library/src/layout/grid/resolve.rs:2143` and the header/footer expansion messages near it, `lab/typst-original/crates/typst-library/src/visualize/image/raster.rs:103`, `:118`, `:122`). Placement no longer produces `HeaderGroupsOverlap`, `HeaderRowsConflictEarlierCell` or `HeaderAfterFooter`; all three were Crystalline-only.

**Decided behavior.** New keys with `en` vanilla text and `pt-BR` translations: `CellConflictsWithFooter` (row), `TryReducingRowspanOrMovingFooter`, `CellExpandsHeaderToNonEmptyRow` (row), `CellExpandsFooterToNonEmptyRow` (row), `TryMovingCellsToAvailableRows`, `ZeroSizedImage`, `PixelDataMismatch`, `PixelDimensionsTooLarge`. The three keys without producers leave `message_keys!` and both catalogs, with their Crystalline-only metadata.

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

## Layout and morphology parity (2026-12-06)

**Measurement.** After grids and tables with row groups and lines are placed in document order, `OrderedHeadersWithLines` and `TableHeaderLevelDuplicate` have no producer (see `00_nucleo/prompts/core/compiler/layout/grid/row_groups.md` and `00_nucleo/prompts/core/compiler/stdlib/structural/table_grid.md`).

**Decided behavior.** Both keys leave `MessageKey` and the catalogs.

Provenance: base commit `2e3cce6e2` plus the uncommitted working tree of this package (2026-12-06); upstream sections compiled with the standard test preamble and `--root lab/typst-original/tests` against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”, “Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Floating placement parity (2026-12-07)

**Measurement.** Vanilla reports "automatic positioning is only available for floating placement" for a non-float `place(auto)` (`lab/typst-original/crates/typst-layout/src/flow/collect.rs:308-311`).

**Decided behavior.** New key `PlaceAutoNeedsFloat` (vanilla `en` text, `pt-BR` translation, arity 0), produced by `01_core/src/compiler/layout/place.rs`. `PlaceParentNeedsFloat` and `TryPlaceFloat` keep their text and move their producer from the `place` constructor to layout.

Provenance: base commit `1932bf904` (clean tree) plus the uncommitted working tree of this package (2026-12-07; files listed by `git diff HEAD --stat`). Upstream sections were compiled with the standard test preamble and `--root lab/typst-original/tests` against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from the base commit and from this working tree; the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of floating placement without a pipeline phase change.

## Footnote reference and numbering parity (2026-12-07)

**Measurement.** Vanilla's footnote body is `FootnoteBody` = `Content | Label` and its numbering is `Numbering` = pattern | function (`lab/typst-original/crates/typst-library/src/model/footnote.rs:81`, `:86`, `:185–197`). A label body references another footnote: its marker displays the counter of the declaring footnote with the referencing note's own numbering, it steps no counter (`:175–179`) and the flow lays out no entry for it (`crates/typst-layout/src/flow/compose.rs:636`); `declaration_location` reports `referenced element should be a footnote` and `footnote cannot reference itself`, and a missing or repeated label reports the label query error (`footnote.rs:157–170`). A numbering function is applied through `counter.display_at` with the declaring location as context, for the marker and for the entry (`:150`, `:323`). At base `72ca50f2c`, `native_footnote` accepted only a content or string body and a string numbering (`01_core/src/compiler/stdlib/structural/footnote.rs:36–41`, `:48–57` at base), so `layout/flow/footnote.typ` `footnote-ref-call` and `footnote-self-ref` and `pdftags/footnote.typ` `footnote-tags-ref-to-other-footnote` failed only in Tekt with `expected content or label, found label`, and `pdftags/link.typ` `issue-7301-link-tags-empty-link-body-footnote` failed with `expected string or function, found function`; `set footnote(numbering: f)` warned that it had no effect (`01_core/src/compiler/eval/rules/set.rs:207–210` at base). Classification: the accepted body and numbering, the counter, the marker text, the entries and the errors are language semantics. Applying the numbering function in the existing runtime introspection post-pass, as equation numbering functions already are, is mechanics and changes no pipeline phase.

**Decided behavior.** New keys `FootnoteCannotReferenceItself` (“footnote cannot reference itself”) and `ReferencedElementShouldBeFootnote` (“referenced element should be a footnote”), with vanilla `en` text, `pt-BR` translation and arity 0, produced by `01_core/src/compiler/layout/footnote.rs`.

Provenance: base commit `72ca50f2c` (clean tree), release product binary SHA-256 `e1b7c5a3778d3b727e22c1e326871392cb37bc89330700e4b2be4b6d02915474`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `layout/flow/*.typ`, `model/*.typ`, `pdftags/*.typ` and `introspection/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of footnote references and numbering functions without a pipeline phase change.

## Miscellaneous evaluation parity (2026-12-07)

Measured: vanilla `crates/typst-syntax/src/lexer.rs:1031-1062` leaves invalid non-decimal digits and out-of-range decimal integers to the AST (`Err(_) => Ok(())`, "Decimal integer errors are handled in the AST"), reports only an empty base literal (`expected a{n} {name} number`) and keeps `invalid {name} number` when a bad suffix also errs; `crates/typst-syntax/src/ast.rs:1455-1481` (`Int::get` returns `IntLiteralError::{PosOverflow, InvalidDigit}`), `crates/typst-eval/src/code.rs:195-204,439-503` and `crates/typst-eval/src/ops.rs:12-16,115-150` raise the errors when the literal is evaluated. Crystalline at the base lexed `9223372036854775808` as a float (`01_core/src/compiler/lexer/code.rs:178-189`) and turned every invalid base literal into a lexer error (`code.rs:231-237`), so `#let _ = () => 0b123` failed with `expected expression` (`foundations/int.typ` `int-bounds-invalid-no-syntax-error`) and `#9223372036854775808`, `#(-9223372036854775808)` compiled. Classification: language (syntax and observable diagnostics).

Keys added to `message_keys!` with their English templates from the pinned vanilla: `ExpectedBinaryNumber`,
`ExpectedOctalNumber`, `ExpectedHexadecimalNumber` (lexer), `IntegerInvalidBinaryDigits`,
`IntegerInvalidOctalDigits`, `IntegerInvalidHexadecimalDigits` (`integer contains digits that are not valid
for a/an {name} number`), `InvalidDigitSingle`, `InvalidDigitPair`, `InvalidDigitList`, `BaseAllowsDigits`,
`FloatCouldApproximateInteger`, `TryAppendingDotForFloat`, `CannotWriteMinimumInteger`,
`IntegersInitiallyPositive`, `TwoPow63DoesNotFitI64`, `TryWritingIntMin`. The `a`/`an` article of the
invalid-digit and empty-literal messages is part of each key, one key per base, so the catalog stays
translatable. No key lost its producer.

Provenance: base commit `4d59d1f26` (clean tree; release binary SHA-256 `7c784a548374f7ee83632c6cf562bcba3f6eee0222c61851de40de2c7168f6c3`) against the pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); after: the uncommitted working tree of this package (2026-12-07, files listed by `git diff HEAD --stat`). Sections were compiled with the standard suite preamble and `--root lab/typst-original/tests`.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Measure, columns and text parity (2026-12-08)

**Decided behavior.** Two keys are appended for figure placement scope: `FigureParentNeedsFloat` and its hint `TryFigureFloat` (`01_core/src/entities/source_result.rs:965-966`), with English and Portuguese text in `02_shell/locales/` (vanilla text from `lab/typst-original/crates/typst-layout/src/rules.rs:343-346`).

Provenance: base commit `a2449c152` (detached) plus this package's uncommitted changes (working tree of 2026-12-08); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from the base commit and from that working tree.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction of layout without a pipeline phase change.

## Relative polygon vertices (2026-12-09)

**Measurement.** Vanilla `lab/typst-original/crates/typst-library/src/visualize/polygon.rs:48` stores `vertices: Vec<Axes<Rel<Length>>>`; `lab/typst-original/crates/typst-layout/src/shapes.rs:308-323` (`layout_polygon`) resolves each vertex at layout with `resolve(styles)` and `relative_to(region.size)` and sizes the frame by the largest vertex from the origin, failing with `cannot create polygon with infinite size`. At the base, `01_core/src/compiler/stdlib/shapes/coordinates.rs:57-82` rejected `Ratio` and `Relative` components with `RelativeCoordinateUnsupported` and `01_core/src/compiler/stdlib/shapes/polygon.rs:27` converted every vertex to points during evaluation, dropping `em`. Four upstream sections failed only in crystalline with “a relative coordinate cannot be resolved at evaluation time”: `visualize/polygon.typ` `polygon`, `layout/hide.typ` `hide-polygon`, `visualize/tiling.typ` `tiling-relative-polygon` and `layout/grid/grid.typ` `issue-grid-skip`. Vanilla probes: `repr(polygon((0pt, 0pt), (100%, 5pt), (50%, 1em + 10%)).vertices)` is `((0% + 0pt, 0% + 0pt), (100% + 0pt, 0% + 5pt), (50% + 0pt, 10% + 1em))` and two such calls are equal; with 10pt text `measure(polygon((0pt, 0pt), (1em, 1em)))` is 10pt by 10pt (base: 0pt by 0pt); `polygon((0pt, 0pt), (100%, 0pt), (50%, 100%))` in a 30pt by 20pt box fills the box; in an auto-height page a vertical ratio resolves to zero.

Provenance: base commit `f2e71ac7e` (clean tree; release product binary SHA-256 `12b27e90708f428b88514cdf7948058d7f87f120586c5e18e260ce7657b1a4b7`); after: the uncommitted working tree of this package (2026-12-09, files listed by `git diff HEAD --stat`); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`). Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard test preamble and `--root lab/typst-original/tests` from a scratch directory under that tree, removed afterwards.

**What must hold.** `RelativeCoordinateUnsupported` lost its last producer and is removed from `MessageKey`.

Approved on 2026-12-09 (“Polígonos relativos”): relative polygon vertices resolve at layout as in vanilla; reviewed and approved by the user on 2026-12-09 (“Aprovar e commitar”).

## Codex numeral systems in numbering (2026-12-09)

**Measurement.** Base `d2d55ce89` against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), 2026-12-10 UTC; after: the uncommitted working tree of this package. Vanilla reports a number a numeral system cannot represent with two templates parameterized by the system's name, “the numeral system `{name}` cannot represent zero” and “the number {n} is too large to be represented with the `{name}` numeral system” (`lab/typst-original/crates/typst-library/src/model/numbering.rs:256–268`); its suite expects them for `korean.syllable`, `arabic.o` and `arabic.oo` (`lab/typst-original/tests/suite/model/numbering.typ`). At base, `message_keys!` held only their Hebrew and circled instances, `HebrewCannotRepresentZero` and `NumeralTooLargeCircled` (`01_core/src/entities/source_result.rs:288–289` at base). Classification: observable diagnostics.

**What must hold.** `message_keys!` replaces `HebrewCannotRepresentZero` and `NumeralTooLargeCircled` with `NumeralSystemCannotRepresentZero` (system name) and `NumeralTooLarge` (number, system name).

Approved on 2026-12-09 (“Liberar numbering”): numbering uses the codex numeral systems through the existing codex dependency; reviewed and approved by the user on 2026-12-10 (“Aprovar e commitar”).

## Text option values (2026-12-10)

**What must hold.** `message_keys!` gains `ExpectedRegionCode`, `ExpectedScriptCode`, `LangRegionSeparate` (language, region), `StylisticSetRange` and `FeaturesUseDictionary`, with the vanilla texts of `lab/typst-original/crates/typst-library/src/text/lang.rs:529-605` and `text/mod.rs:1337-1390`. `TagInvalidCluster` and `TagOccurredAt` take the value's repr, so their templates no longer add quotes.

Approved on 2026-12-10 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of text option values.

## Option contents (2026-12-11)

**What must hold.** The catalog gains `InvalidNumberingPattern`, `LimitValueInvalid`, `LengthMustBeNegativeOrZero`, `LengthMustBePositiveOrZero` and `RatioMustBePositive`, with the pinned vanilla's English text, and loses the crystalline-only `NumberingPatternNoSymbol`. Measurement in `compiler/eval/rules/set/schema.md` of the same date.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of option contents; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

## Invalid values at evaluation (2026-12-11)

**What must hold.** The catalog gains `InvalidSymbolModifier`, `DuplicateVariantModifier`, `ModifiersUnordered`, `DuplicateDefaultVariant`, `DuplicateVariant`, `VariantsOrderIrrelevant` and `TryLabelLiteral`, with the English text of the pinned vanilla. Measurement in `compiler/stdlib/foundations/cast.md` and `compiler/stdlib/structural/bibliography.md` of the same date.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of invalid values at evaluation; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

## Shown entries without a location (2026-12-14)

**What must hold.** The catalog gains `FootnoteEntryMustHaveLocation` (`footnote entry must have a location`) and the hint `TryQueryOrShowRuleFootnote` (`try using a query or a show rule to customize the footnote instead`), with the English text of the pinned vanilla (`typst-library/src/model/footnote.rs:318-319`). Measurement in `00_nucleo/prompts/core/compiler/layout/footnote.md` (section “Shown footnote entries need a located note”).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of shown entries without a location; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Page rules and page breaks inside containers (2026-12-14)

**What must hold.** The catalog gains `PagebreakInContainer` (`pagebreaks are not allowed inside of containers`), the hint `TryColbreak` (`try using a \`#colbreak()\` instead`) and `DocumentFormatOnlyInBundle` (`setting the document format is only supported in the bundle target`), with the English text of the pinned vanilla. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/mod.md` (section “Page rules and page breaks inside containers”).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of page rules and page breaks inside containers; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Grid and table items of the other kind (2026-12-14)

**What must hold.** `MessageKey` has `GridCellAsTableCell` (“cannot use `grid.cell` as a table cell”) and `TableCellAsGridCell` (“cannot use `table.cell` as a grid cell”), both without arguments. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/stdlib/structural/table_grid.md` (section of the same date).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of grid and table items of the other kind; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Shapes with an infinite size (2026-12-14)

**What must hold.** `MessageKey` has `LineInfiniteLength` (“cannot create line with infinite length”), without arguments. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/shape.md` (section of the same date).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of shapes with an infinite size; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Spot colorants with distinct fallbacks in PDF/A (2026-12-14)

**What must hold.** `MessageKey` has `SpotColorantDistinctFallbacks` (“spot colorant `{0}` appeared with multiple distinct fallback colors”, one argument) and `DefineSpotColorantOnce` (“define a particular spot colorant once and store it in a variable to reuse it later”, no arguments). The behaviour and the measurement are in `00_nucleo/prompts/infra/pipeline/pdf.md` (section of the same date).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of spot colorants with distinct fallbacks in PDF/A; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

## Citations without a bibliography entry (2026-12-14)

**What must hold.** `MessageKey` has `CiteWithoutBibliography` (“the document does not contain a bibliography”, no arguments), `CiteKeyNotInBibliography` (“citation key `{0}` is not present in the bibliography”, one argument) and `CiteKeyNotInAnyBibliography` (“citation key `{0}` is not present in any bibliography”, one argument). The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/cite.md` (section of the same date).

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of citations without a bibliography entry; reviewed and approved by the user on 2026-12-15 (“Sim, aprovo”).

## Regrouping of a paragraph show rule product (2026-12-17)

**What must hold.** `MessageKey::MaxGroupingDepth` (`maximum grouping depth exceeded`, no arguments) reports the regrouping limit of a paragraph show rule product. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/realize/recipes.md` (section of the same date).

Approved on 2026-12-17 (“Continue com o próximo pacote de tekt-accepts e as esperas”): vanilla-parity correction of the regrouping of a paragraph show rule product; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Document set rules inside containers (2026-12-17)

**What must hold.** `MessageKey::DocumentRuleInContainer` (`document set rules are not allowed inside of containers`, no arguments) reports a document set rule inside a container. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/realize/mod.md` (section of the same date).

Approved on 2026-12-17 (“Pacote A (document)”): vanilla-parity correction of document set rules inside containers; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Raw syntax and theme files (2026-12-17)

**What must hold.** `MessageKey::BytesNotValidUtf8At` (`failed to convert to string (file is not valid UTF-8 at {0}:{1})`, line and column) reports syntax bytes that are not UTF-8; `ThemeFilesUnsupported` is removed. The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/stdlib/structural/markup.md` (section of the same date).

Approved on 2026-12-17 (“B1 completo”): vanilla-parity correction of raw syntax and theme files, reversing the earlier refusal of theme files; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Equation font (2026-12-17)

**What must hold.** New keys: `NoFontFound` (“no font could be found”), `FontNotDesignedForMath` (“font family is not designed for math: {0}”) and the hint `RenderingMayBePoor` (“rendering may be poor”). The behaviour and the measurement are in `00_nucleo/prompts/core/compiler/layout/equation.md` (section of the same date).

Approved on 2026-12-17 (“C2 completo”): vanilla-parity correction of the equation font, its fallback and its diagnostics; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Infinite stacks and grids (2026-12-17)

**What must hold.** `MessageKey` has `StackSpacingIsInfinite` (“stack spacing is infinite”), `CannotExpandIntoInfiniteWidth` (“cannot expand into infinite width”), `GridInfiniteWidth` (“cannot create grid with infinite width”) and `GridInfiniteHeight` (“cannot create grid with infinite height”), none with arguments. Measurement and vanilla source in `00_nucleo/prompts/core/compiler/eval/call_dispatch/contextual_calls.md` (section “Layout size and infinite stacks and grids”, 2026-12-17).

Approved on 2026-12-17 (“O completo”): vanilla-parity correction of the size given to `layout()` and of the errors for stacks and grids of infinite size, without a pipeline phase change; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

## Line breaks in cells are ignored (2026-12-23)

Measurement, source and classification: see “Line breaks in cells are ignored (2026-12-23)” in `00_nucleo/prompts/core/compiler/math/layout/matrix.md`.

What must hold: the message keys `LinebreaksIgnoredInCells`, `LinebreaksIgnoredInElements`, `LinebreaksIgnoredInBranches` and `UseCommasForLines` exist, without arguments; their texts live in the L2 catalog (ADR-0133).

Approved on 2026-12-23 (“Sim, com aviso”): matrix, vector and case cells ignore line breaks and warn as vanilla does; reviewed and approved by the user on 2026-12-23 (“Sim, aprovo”).

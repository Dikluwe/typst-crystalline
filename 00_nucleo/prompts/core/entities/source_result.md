# Prompt L0 — entities/source_result
Hash do Código: 6a14a789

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

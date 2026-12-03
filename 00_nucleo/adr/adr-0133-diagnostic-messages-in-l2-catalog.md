# ADR-0133 — Diagnostic messages as keys in L1 and a localized catalog in L2

**Status:** ACCEPTED
**Date:** 2026-12-01
**Accepted:** 2026-12-01, by the owner in chat (“Aceito”).
**Decision owners:** Typst Crystalline maintainers; the direction was stated by the owner on 2026-12-01 (“as mensagens devem viver no L2 … e nunca em hardcode. E as mensagens devem estar em inglês, português é a tradução”).

## Evidence

[Catalog of L1 diagnostic outputs](../diagnostics/message-catalog-l1-2026-12-01.pt-BR.md), commit `a67e6b6d3`. Every non-test L1 file was scanned with `lab/tools/contracts/message_catalog.py`; three hand-labelled samples brought false positives to 0 of 60.

| Measurement | Value |
|---|---|
| Diagnostic message arguments in L1 | 2,073 in 250 owners |
| Judgeable messages that are not texts of the language | 857 of 1,901 (45%), in 170 owners |
| … of which Portuguese | about 633, in 125 owners |
| Messages built from a variable, a constant or parts (not judgeable) | 172 |
| Reads of `SourceDiagnostic::message` in L1 production code | 19, in 13 files |
| Reads of `.message` in L1 tests | 941, in 147 files |
| Files in L3, L4 and wiring tests that read `.message` | 15 |

**How the outputs drifted.** The origin trace (`lab/tools/contracts/message_origin.py`) found no English invented message that translates an earlier Portuguese one. Each executor wrote, in the language of the moment, the message that seemed right, inline at the call site.

**Code that decides from text.** At least one production path in L1 decides from the text: `call_dispatch/invoke.rs` anchors an error's span using `error.message`.

**Messages that are not the compiler's own text.** Some messages pass external text through verbatim:
- the payload of a user's `panic`;
- an error returned by a WebAssembly plugin;
- parser errors from admitted crates (YAML, BibTeX, CSL).

**Earlier intent.** In 2026-06, step 386 set the goal of making the compiler ready for full i18n, with a catalog keyed by message and by `Lang`, English by default for parity, and the compiler's message language kept separate from the document's language. Step 387, which was to deliver that inventory and ADR, was never carried out (`lab/results/construction/diagnostics/typst-i18n-adiado-para-passo-387-passo-386.md`).

**Current structure.** L2 already owns diagnostic presentation (`02_shell/src/diagnostic.rs`). Today it receives `SourceDiagnostic { message: String, hints: Vec<String>, … }` with text already built in L1.

*Inference:* text built at the call site is why outputs drifted, because nothing closes the set of messages and nothing separates the canonical text from its translations. *Refuted by:* a measurement showing comparable drift where messages already come from a closed catalog, for example the lexer and parser, whose messages all match the language.

## Decision

### 1. L1 emits message keys and typed arguments, never text

A diagnostic in L1 carries a message identity and its arguments, not prose:

- `message: Message { key: MessageKey, args: Vec<MessageArg> }`, and each hint is a `Message` too.
- `MessageKey` is a closed enumeration owned by L1 entities. Each variant names one message of the language, such as `MissingArgument` or `ExpectedFound`, with an explicit name and no free-form string.
- `MessageArg` holds typed values: a parameter name, a type name, a list of accepted types, a value's `repr`, a number, a path, a span-free source excerpt. Text from outside the compiler (a user's `panic` payload, a plugin's error, a third-party parser's message) is carried as `MessageArg::External(String)` and shown verbatim. It is never translated or interpreted.

L1 never matches on rendered text: logic that today reads `message` reads the key.

### 2. L2 owns the catalog and renders the text

- The catalog lives in L2 as data, one JSON file per locale under `02_shell/locales/`, embedded at build time and read with the JSON support L2 already has. It maps every `MessageKey` to a template whose placeholders name the arguments.
- **English is canonical.** The `en` text of a key is the pinned vanilla's text for that message (ADR-0107). A key with no vanilla counterpart (a crystalline-only limit, an internal invariant) has an English text decided with its owner.
- **Portuguese is a translation.** `pt-BR` translates the English text. A key missing from a translation falls back to English.
- Rendering (`02_shell/src/catalog.rs`; presentation stays in `02_shell/src/diagnostic.rs`) resolves key and arguments into text for the selected locale. Type names, lists and values are formatted by the catalog's rules for that locale.

### 2a. Improvements over the vanilla text are extra hints, decided one by one

Improving the language's error messages remains a goal. An improvement never replaces the vanilla text:
- The `error:` or `warning:` line keeps the vanilla text (ADR-0107). So do the vanilla's own hints.
- An improvement is an additional hint with a key of its own, appended after the vanilla hints. Examples: naming the expected signature, or suggesting the likely fix.
- The key's entry in the `origin` object of `en.json` has kind `crystalline-improvement`, and its reason states what the vanilla text lacks and records the owner's approval in chat (keys carry no doc comments). A migration agent never adds one on its own initiative.
- An improvement must add information the vanilla output does not already give, counting its span marker. Restating the vanilla text in other words is not an improvement.

*Evidence:* `#grid(grid.cell())` gave `grid_cell() exige body como argumento posicional` before the migration. That text named an internal function, added nothing to the vanilla `missing argument: body`, and lost the span marker. A sample of 25 removed messages (batches 1–3) showed the same pattern: restatements of the vanilla text in Portuguese, sometimes with a shorter list of types. Only one form, `recebeu N` (the number of arguments received), added a fact, and the vanilla span marker already shows it.

Approved in chat on 2026-12-02 (“Sim, registre”).

### 3. Locale selection is an explicit mode, default English

The default output stays English and byte-equal to the vanilla text. Selecting another locale is a new CLI mode (an option and an environment variable), which this ADR authorizes in principle. Its exact surface is decided in the change that implements it, under ADR-0127. The message locale is independent of the document's `text.lang`.

Surface chosen and approved on 2026-12-03 (“Autorizo a criar um modo I18n”): the global option `--locale <en|pt-BR>` with environment variable `TYPST_LOCALE`, default `en`, case-insensitive, selecting the language of diagnostics, hints and the CLI's own reports (`short` format included); clap help stays English.

### 4. A gate keeps text out of L1

A check (initially `lab/tools/contracts/message_catalog.py`, later a linter rule) rejects any string literal or format template passed as a diagnostic message or hint in L1. A completeness test in L2 proves:
- every `MessageKey` has an `en` text;
- every `en` text names exactly the arguments its key carries;
- translations name the same placeholders.

### 5. Migration

While the migration lasts, `SourceDiagnostic` keeps its text fields (`message`, `hints`) as the legacy channel, which L2 shows as-is, beside the keyed fields (`keyed`, `keyed_hints`). Keeping the field types avoids changing about 950 test reads at once. The gate counts the legacy sites and the count only goes down, owner by owner.

Each migrated owner:
- replaces its literals with keys, taking the English text from the vanilla (measured, as in the domain-contracts pilot);
- moves its Portuguese wording, where it adds nothing, to the `pt-BR` translation of the same key;
- updates its tests to assert keys and arguments in L1, with rendered text asserted in L2 or wiring tests.

Owners whose messages change observable text follow ADR-0127 per package. The legacy fields are removed when the count reaches zero.

The count reached zero and the legacy fields were removed in batch `finalB` (2026-12-02): `SourceDiagnostic` now has one `message: Message` and `hints: Vec<Message>`, the text constructors are gone, `error_key`, `warning_key` and `with_hint_key` became `error`, `warning` and `with_hint`, and L2 has no legacy fallback. Text that L3 and L4 still build in English (export, pipeline and CLI diagnostics) travels as `External` messages (`Message::external`), shown verbatim and not translated; giving those their own keys remains open work.

Batch `finalD` (2026-12-02) moved the user-facing text that travelled outside the `Message` channel to keys as well: `FileError` carries keyed variants (`NotFound(path)`, `AccessDenied`, `IsDirectory`, `Other(Option<Message>)`, and the Crystalline-only `Keyed(Message)`) and no `thiserror` text; the `World` path and package methods, the plugin host, the package downloader, `typst init`, the CLI's own error, warning and hint lines and the `--pages` value errors return or print keyed messages that L2 renders (`format_cli_report`). The gate also rejects `FileError::Other(<text>)`, `exit_argument_error(<text>)`, `write_stderr("error: ...")` and `#[error("...")]`.

**External audit (batch `finalE`, 2026-12-02).** Every production use of `MessageArg::External`, `Message::external` and `PluginError::external` in L1, L2, L3 and L4 was traced to the origin of its text. The compiler's own text that had travelled through `External` became keys: the package specification and version errors (`PackageSpec*`, `PackageVersion*`), `Version::at` (`VersionComponentOutOfBounds`), the outline entry body (`CannotOutline`), the `lang` code (`ExpectedLanguageCode`), the local symbol deprecation (`SymbolDeprecated`), the errors of this repository's BibTeX parser (`Bibtex*`), the internal checks of the SVG and WebP image paths (`SvgPdf*`, `SvgBackend*`, `ImageWebp*`), the CSV and CBOR location suffixes (`DetailAtPosition`, `DetailInFile`, `DetailInFileAt`, `CsvUnequalLengths`), and the joined errors of `typst query` (`MessageArg::Joined`, `JoinedMessages`). `typst init` now decides from the key of the specification error, not from its text. The `Display` and `Error` impls that only produced user text (`PackageSpecError`, `PackageVersionError`, `BibTeXError`, `QueryError`) are removed. What remains `External` is text the compiler does not write, by category:
- **A user's payload:** the `panic` message and the `message:` of `assert`, `assert.eq` and `assert.ne` (3 sites).
- **A WebAssembly plugin:** the runtime's instantiation, load and trap texts and the message a plugin returns (5 sites).
- **A third-party library:** the YAML, TOML, JSON, XML, CSV, CBOR, regex, `time` (datetime format and format description), hayagriva, CSL, `toml` manifest, image decoder, usvg, svg2pdf, flate, HTTP and codex (symbol deprecation) texts, each inside the keyed wrapper the language puts around it, such as `failed to parse {0} ({1})` (32 sites).
- **The operating system:** the `std::io::Error` text of reading, writing, creating and renaming files and directories (8 sites).

A new `External` of the compiler's own text is rejected in review; one of these four categories is the only reason to add it. Counts come from `grep` of the non-test code at the commit of the batch.

## Consequences

**Positive**
- One English text per message, equal to the language's, and translations kept apart from it.
- The set of messages is closed and checkable, which removes the drift measured in the catalog. It also gives proposed domain contracts (Tekt ADR-0006 pilot) a key to name in `rejects` clauses.
- Presentation and wording leave L1. L1 tests become independent of wording.
- Portuguese output becomes possible as a deliberate translation, not as untranslated leftovers.

**Negative**
- About 2,000 message sites and about 950 test assertions change. This is a long migration.
- Every new message needs a key and a catalog entry before code: more friction, by design.
- Rendering rules for lists and type names move to L2 and must match the vanilla exactly in English.

**Neutral**
- Spans, severity and traces stay in L1 unchanged.

## Rejected alternatives

| Alternative | Reason |
|---|---|
| Keep text in L1 and add a translation table keyed by the English string | The English text stays scattered and unchecked; any wording change breaks the table silently. |
| Put the catalog in L1 | Text and locale are presentation; L1 would gain locale state and data files. |
| Free-form string keys (`"int.missing-value"`) | Not closed; a typo creates a new message silently. An enumeration is checked by the compiler. |
| Translate in place, keeping Portuguese as default | Contradicts language parity (ADR-0107) and the owner's direction. |

## Relation to other decisions

- **Refines** ADR-0107: the English rendering is the observable message.
- **Respects** ADR-0127: changes of observable text and the new locale mode remain gated per package. It extends the presentation role of L2 already established by the diagnostic formatter.
- **Takes up** the i18n goal of step 386, which never reached a decision.

## Reevaluation

Revisit if:
- the migration stalls with a large legacy count;
- the vanilla's own messages move to a keyed catalog that could be reused directly;
- the rendering rules cannot reproduce the vanilla English text for some family of messages without losing the key structure.

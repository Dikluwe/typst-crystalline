# L0 — Diagnostic message catalog
Hash do Código: d0eb8377

**Layer:** L2
**Exclusive consumer:** `02_shell/src/catalog.rs`

## Evidence and boundary

`02_shell/src/diagnostic.rs` (846 lines at `b50c6a4f9`) held two responsibilities: the message catalog engine (`Locale`, `Catalog`, `render_arg`, `fill`, `render_message`, their tests) and the diagnostic presentation (codespan files, traces, color). ADR-0109 asks for each unit to own one responsibility, and ADR-0129 for one owner per productive file. The catalog engine now lives in `catalog.rs`; `diagnostic.rs` keeps presentation and calls it. No observable text changed: the golden tests moved with the engine and still pass.

The catalog is data (`02_shell/locales/en.json`, `pt-BR.json`) embedded with `include_str!`; the engine reads it with `serde_json`. No I/O, no clap, no L3/L4 import. A cached catalog per locale lives in a `OnceLock`, as before.

## Public API

```rust
pub enum Locale { En, PtBr }            // Default = En
pub fn render_message(message: &Message, locale: Locale) -> String;
```

Everything else (`Catalog`, `render_arg`, `fill`, the embedded JSON constants) is private. A key missing from the locale falls back to English; a key missing from English renders as its name.

## Catalog shape and the link between keys and text

`en.json` has `messages` (a template per key), `arity`, `types`, `conjunction`, `conjunction_and`, `oxford_comma` and `origin`. `pt-BR.json` has the same except `arity` and `origin`.

`origin` maps each key that is not the pinned vanilla's text to `{"kind": "crystalline-only" | "crystalline-improvement", "reason": "..."}`. A key absent from `origin` is vanilla text. This replaces the doc comments (`Crystalline-only:`) that used to sit on each key in `message_keys!`; the English template exists only in `en.json`.

The key name is the link between code and text, checked by tests and a tool, not by comments:
- `adr0133_key_sets_of_the_enumeration_and_the_catalogs_are_equal`: `MessageKey::ALL` equals the key set of `en.json` `messages`, of `en.json` `arity` and of `pt-BR.json` `messages`.
- `adr0133_every_origin_names_a_key_and_a_reason`: every `origin` key is a `MessageKey`, with a known kind and a non-empty reason.
- `adr0133_every_key_has_an_english_template_and_arity` and `adr0133_placeholders_match_arity_in_both_locales`.
- `python3 lab/tools/contracts/message_key.py <Key|substring>` prints a key's English and pt-BR text, arity, origin and the `file:line` sites that use `MessageKey::<Key>`.

A new key therefore needs: a bare name in `message_keys!`, `messages` and `arity` entries in `en.json`, a `messages` entry in `pt-BR.json`, and an `origin` entry when it is not vanilla text.

## Diagnostic catalog package (ADR-0133)

Moved here from `shell/diagnostic.md` when the catalog engine became its own unit. Every formatting path of `diagnostic.rs` renders `SourceDiagnostic::message` and `hints` through `render_message(message, Locale)`. The catalog is data: `02_shell/locales/en.json` (canonical, equal to the pinned vanilla text) and `02_shell/locales/pt-BR.json` (translation), embedded with `include_str!` and parsed with `serde_json`. Shape: `messages` (template per key, arguments by position `{0}`, `{1}`, …), `types` (localized type names) and `arity` (the number of arguments of each key). A key missing in `pt-BR` falls back to `en`. `Types` renders as a language list (`a`, `a or b`, `a, b, or c`; pt-BR `ou`); `Type` and each `Types` item go through `types`; `Name`, `Text`, `Repr`, `Int` and `External` are inserted verbatim. The caller chooses the `Locale`; the command line selects it with `--locale` (see `00_nucleo/prompts/shell/cli.md`). Tests prove that every `MessageKey` has an `en` template, that placeholders match the arity, and that `pt-BR` uses the same placeholders.

`render_message` is public: `diagnostic.rs` and `cli.rs` render through it.

Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch1` (ADR-0133) added the matching templates and arities of the new `calc`, `counter`, `foundations` and `primitives_constructors` keys to `en.json`, with their `pt-BR` translations and the extra `pt-BR` type names.

## Diagnostic catalog migration (ADR-0133)

The golden test of the untranslated-type fall-through uses `relative length`, because `length` now has a `pt-BR` type name. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch2` (ADR-0133) added the matching English templates and arities of the new `collections`, `loading`, `color` and `gradients` keys to `en.json`, with their `pt-BR` translations. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch3` (ADR-0133) added the matching English templates and arities of the new `structural` keys to `en.json`, with their `pt-BR` translations. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch4` (ADR-0133) added the locale entries of the root stdlib files and `stdlib/text` keys (for example `AssertionFailed`, `PanickedWith`, `TryLengthUnit`, `TileSizeAbsolute`, `FontFallbackEmpty`), and the `pt-BR` type names `none`, `auto`, `table` and `relative length`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch5` (ADR-0133) added the English and Brazilian Portuguese templates of the `stdlib/shapes`, `stdlib/html` and `stdlib/layout` keys to `02_shell/locales/en.json` and `pt-BR.json`, and the `direction` type name to the `pt-BR` table. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch6` (ADR-0133) added the matching English templates and arities of the new eval keys to `en.json`, with their `pt-BR` translations and the `state`, `arguments` and `regex` type names. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

`render_message` also renders the hints of a diagnostic that L4 builds itself; the new keys of batch 7 are in both locale files. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch8` (ADR-0133): the locale files carry the new keys of layout, realize, introspection and the entities, and the `positive integer` type name in the `pt-BR` table. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

L2 renders `MessageArg::QuotedAnd` as the words in `"` joined with the locale's `conjunction_and` entry (`and` in `en.json`, `e` in `pt-BR.json`) and the locale's comma rule; the locale files carry the keys of the syntax layer and the `pt-BR` names of the syntax token kinds in the `types` table. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `finalB` (ADR-0133) removed the legacy text channel from `SourceDiagnostic`: L2 renders `message` and `hints` only, as keyed messages, and `message_text` and `hint_texts` no longer exist (callers use `render_message(&diag.message, locale)`). A message of key `External` is shown verbatim, as text from outside the catalog. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `finalC` added the English templates and arities of the keys of the L3 and L4 diagnostics (export, pipeline, bundle, SVG, query, variable fonts, CLI warnings) to `en.json`, with their `pt-BR` translations. `render_message` renders `MessageArg::Nested` in the same locale, and `format_cli_report` prints the bare `error:`/`warning:` line and ` = hint:` lines of the command line itself from keyed messages. `en.json` and `pt-BR.json` carry the new keys. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `finalE` (2026-12-02), External audit: Batch `finalE` adds the rendering of `MessageArg::Joined` (each message rendered in the locale and joined with `, `) and the catalog entries of the new keys listed in `core/entities/source_result.md`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Message locale mode (ADR-0133 section 3)

`Locale` is the value the new `--locale` option selects (`00_nucleo/prompts/shell/cli.md`). The catalog engine does not read arguments or the environment; the caller passes the `Locale`. Clap-generated help and usage stay English and are not rendered through this catalog.

Approved on 2026-12-03 (“Autorizo a criar um modo I18n”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Approved on 2026-12-03 (“Separe as responsabilidades”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Localized labels and traces (ADR-0133 §3)

The catalogs carry a `labels` section beside `messages`, because severity names, the hint label and the trace texts are presentation, not messages, and so are not `MessageKey`s. Its keys are `error`, `warning`, `hint`, `trace_call_named` (`while calling `{0}``), `trace_call`, `trace_show`, `trace_import`, `trace_include`, `trace_at` (`{0} at {1}:{2}:{3}`) and `trace_unavailable` (`{0} (source unavailable)`); placeholders are numeric as in `messages`. Public `LabelKey` enumerates them (with `name` and `arity`) and `render_label(label, args, locale) -> String` fills them; a label missing from a locale falls back to English. English is the vanilla text, pt-BR uses `erro`, `aviso`, `dica`, `ao chamar`, `ao mostrar o elemento`, `ao importar`, `ao incluir`, `em` and `fonte indisponível`. Tests: both catalogs have exactly the `LabelKey` keys, their placeholders match the arity, and both locales render.

Approved on 2026-12-03 (“Faça os itens 1 e 2”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Orphan keys (L3 package A)

The catalogs drop the six keys that lost their producer when L3 package A removed the legacy query path; every catalog key now has a producer, which the message gate checks. Approved on 2026-12-03 (“Aprovo A”).

## Layout and morphology parity (2026-12-06)

**Measurement.** `OrderedHeadersWithLines` and `TableHeaderLevelDuplicate` lost their last producer when grids and tables with row groups and lines moved to document-order placement.

**Decided behavior.** Both locales drop the two keys and their Crystalline-only origin entries.

Provenance: base commit `2e3cce6e2` plus the uncommitted working tree of this package (2026-12-06); upstream sections compiled with the standard test preamble and `--root lab/typst-original/tests` against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”, “Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Floating placement parity (2026-12-07)

**Measurement.** Layout now produces vanilla's automatic-positioning error (`lab/typst-original/crates/typst-layout/src/flow/collect.rs:308-311`).

**Decided behavior.** Both locales add `PlaceAutoNeedsFloat` (vanilla text, so no `origin` entry) with `arity` 0.

Provenance: base commit `1932bf904` (clean tree) plus the uncommitted working tree of this package (2026-12-07; files listed by `git diff HEAD --stat`). Upstream sections were compiled with the standard test preamble and `--root lab/typst-original/tests` against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from the base commit and from this working tree; the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of floating placement without a pipeline phase change.

## Miscellaneous evaluation parity (2026-12-07)

Measured: vanilla `crates/typst-syntax/src/lexer.rs:1031-1062` leaves invalid non-decimal digits and out-of-range decimal integers to the AST (`Err(_) => Ok(())`, "Decimal integer errors are handled in the AST"), reports only an empty base literal (`expected a{n} {name} number`) and keeps `invalid {name} number` when a bad suffix also errs; `crates/typst-syntax/src/ast.rs:1455-1481` (`Int::get` returns `IntLiteralError::{PosOverflow, InvalidDigit}`), `crates/typst-eval/src/code.rs:195-204,439-503` and `crates/typst-eval/src/ops.rs:12-16,115-150` raise the errors when the literal is evaluated. Crystalline at the base lexed `9223372036854775808` as a float (`01_core/src/compiler/lexer/code.rs:178-189`) and turned every invalid base literal into a lexer error (`code.rs:231-237`), so `#let _ = () => 0b123` failed with `expected expression` (`foundations/int.typ` `int-bounds-invalid-no-syntax-error`) and `#9223372036854775808`, `#(-9223372036854775808)` compiled. Classification: language (syntax and observable diagnostics).

The English and Brazilian Portuguese templates and the arity of the sixteen integer-literal keys listed in
`00_nucleo/prompts/core/entities/source_result.md` are added to `02_shell/locales/en.json` and `pt-BR.json`.

Provenance: base commit `4d59d1f26` (clean tree; release binary SHA-256 `7c784a548374f7ee83632c6cf562bcba3f6eee0222c61851de40de2c7168f6c3`) against the pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); after: the uncommitted working tree of this package (2026-12-07, files listed by `git diff HEAD --stat`). Sections were compiled with the standard suite preamble and `--root lab/typst-original/tests`.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Relative polygon vertices (2026-12-09)

**Measurement.** Vanilla `lab/typst-original/crates/typst-library/src/visualize/polygon.rs:48` stores `vertices: Vec<Axes<Rel<Length>>>`; `lab/typst-original/crates/typst-layout/src/shapes.rs:308-323` (`layout_polygon`) resolves each vertex at layout with `resolve(styles)` and `relative_to(region.size)` and sizes the frame by the largest vertex from the origin, failing with `cannot create polygon with infinite size`. At the base, `01_core/src/compiler/stdlib/shapes/coordinates.rs:57-82` rejected `Ratio` and `Relative` components with `RelativeCoordinateUnsupported` and `01_core/src/compiler/stdlib/shapes/polygon.rs:27` converted every vertex to points during evaluation, dropping `em`. Four upstream sections failed only in crystalline with “a relative coordinate cannot be resolved at evaluation time”: `visualize/polygon.typ` `polygon`, `layout/hide.typ` `hide-polygon`, `visualize/tiling.typ` `tiling-relative-polygon` and `layout/grid/grid.typ` `issue-grid-skip`. Vanilla probes: `repr(polygon((0pt, 0pt), (100%, 5pt), (50%, 1em + 10%)).vertices)` is `((0% + 0pt, 0% + 0pt), (100% + 0pt, 0% + 5pt), (50% + 0pt, 10% + 1em))` and two such calls are equal; with 10pt text `measure(polygon((0pt, 0pt), (1em, 1em)))` is 10pt by 10pt (base: 0pt by 0pt); `polygon((0pt, 0pt), (100%, 0pt), (50%, 100%))` in a 30pt by 20pt box fills the box; in an auto-height page a vertical ratio resolves to zero.

Provenance: base commit `f2e71ac7e` (clean tree; release product binary SHA-256 `12b27e90708f428b88514cdf7948058d7f87f120586c5e18e260ce7657b1a4b7`); after: the uncommitted working tree of this package (2026-12-09, files listed by `git diff HEAD --stat`); pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`). Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard test preamble and `--root lab/typst-original/tests` from a scratch directory under that tree, removed afterwards.

**What must hold.** Both locale catalogs drop `RelativeCoordinateUnsupported` (text, arity and classification), which lost its producer.

Approved on 2026-12-09 (“Polígonos relativos”): relative polygon vertices resolve at layout as in vanilla; reviewed and approved by the user on 2026-12-09 (“Aprovar e commitar”).

## Codex numeral systems in numbering (2026-12-09)

**Measurement.** Base `d2d55ce89` against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), 2026-12-10 UTC; after: the uncommitted working tree of this package. Vanilla's numeral-system warnings are parameterized by the system's name (`lab/typst-original/crates/typst-library/src/model/numbering.rs:256–268`); the base catalogs held only the Hebrew and circled instances (`02_shell/locales/en.json:233–234` at base).

**What must hold.** Both locale catalogs replace `HebrewCannotRepresentZero` and `NumeralTooLargeCircled` with `NumeralSystemCannotRepresentZero` (“the numeral system `{0}` cannot represent zero”, arity 1) and `NumeralTooLarge` (“the number {0} is too large to be represented with the `{1}` numeral system”, arity 2), English equal to the vanilla text and `pt-BR` translated with the same placeholders.

Approved on 2026-12-09 (“Liberar numbering”): numbering uses the codex numeral systems through the existing codex dependency; reviewed and approved by the user on 2026-12-10 (“Aprovar e commitar”).

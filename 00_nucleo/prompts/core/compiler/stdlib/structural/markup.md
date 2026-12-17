# L0 — stdlib/structural/markup
Hash do Código: d5b1c70e

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/raw-field-presence.toml sha256:93054c60b918734522155fc8d1140982c656478ffccbc1ce55b14911309e1a5c

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/structural/markup.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/structural/markup.rs:28`, `01_core/src/compiler/stdlib/structural/markup.rs:54`, `01_core/src/compiler/stdlib/structural/markup.rs:78` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own strong/emph/raw/link construction and validation, not show matching or layout. strong/emph wrap Content|Str with Bold(true)/Italic(true). raw accepts only Str, optional lang and block, and emits Content::Raw; never coerce Content to raw text. link requires a nonempty Str URL and optional Content body, defaulting the body to the URL text, with no named arguments. Preserve the existing exact diagnostics, lang/block casts/defaults and pure execution without Engine/I/O.

The original requirement that all these natives support no-argument show-selector sentinels remains a contract obligation. Code discrepancy: strong/emph/raw produce empty content on no arguments, but native_link rejects the missing URL at `01_core/src/compiler/stdlib/structural/markup.rs:164`. Do not silently weaken that requirement or change the code during sanitation; function-valued show selection is not proof that no-argument native calls satisfy it.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Ratified Raw lexical presence

### Evidence before decision

content-serialization-2026-10-14/{before,raw-controls}/results.json.gz records
HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, working tree, UTC, sources/binaries
and historical pin `9f2b6e8715237cb086899a42873660fe744622e8`.
RawElem raw.rs:21–25 loses omission; native_raw markup.rs:78–136 collapses absent/
false/none. Fields, equality and encoders distinguish those states at the pin.
This is semantics/morphology, not Rust mechanics.

### Exclusive responsibility and acceptance

native_raw marks block when lexical Bool and lang whenever the argument is
present, including none. Legacy block:none remains omitted; preserve legacy
casts/diagnostics/arity. Approved manifest:
`b799576490d06bb6fde27c32c78572b63e1279b599d4684629fe4484bc4e0a45`,
receipt `lab/history/construction/records/00_nucleo/materialization/raw-presenca-2026-10-14/approval-receipt.json`.
This completes only Raw's formerly incomplete presence contract and supersedes
no-mask clauses. Preserve other contracts; add no phase/default/render behavior.
Validate RED→GREEN tests, suite, build and lineage.

## Layout family package

`raw` accepts `tab-size` (non-negative integer), `align` (horizontal alignment), `syntaxes` and `theme` (see the section “Raw syntax and theme files”, 2026-12-17, which replaces the earlier refusal of theme files). Unlike the pinned reference, a `tab-size` given to the constructor applies: the reference reads only `set raw`, a proven defect that is not reproduced.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics of this unit are keyed messages (`NumberMustBeAtLeastZero`, `ThemeFilesUnsupported`, `UrlMustNotBeEmpty`, `MissingArgument`, `UnexpectedNamedArgument`, `ExpectedFound`), with typed arguments; the English text of each key is the language's text, confirmed against the pinned vanilla, and the invented Portuguese messages were replaced. The unit no longer builds message text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Figure, counter and introspection parity (2026-12-07)

Measurement and the full section list are recorded in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (same section). Vanilla casts `none` to empty content for content parameters (`lab/typst-original/crates/typst-library/src/foundations/value.rs:191–193`); probe `#strong(none)#emph(none)x` renders `x` in vanilla and failed at base with `expected content, found none` (`01_core/src/compiler/stdlib/structural/markup.rs:41`, `:61`), which stopped `model/figure.typ` `figure-theorem`. What must hold: `strong(none)` and `emph(none)` produce the element with an empty body; other arguments keep their casts and errors. This extends the sentence “strong/emph wrap Content|Str with Bold(true)/Italic(true).” to Content|Str|none. RED-first test: `strong_and_emph_accept_none_as_empty_content`.

Provenance: base commit `c68510984` (clean tree), release product binary SHA-256 `a64b315aed05de23a6cd7cace4eac80b66822103df4c69849fb222efb5595c74`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of figure fields, counters and introspection without a further pipeline phase change.

## Internal link destination parity (2026-12-07)

**Measurement.** Vanilla casts the `link` destination to `LinkTarget` = `Destination` | `Label` (`lab/typst-original/crates/typst-library/src/model/link.rs:298–306`), where `Destination` = `Url` (nonempty string) | `PagedPosition` | `Location` (`:410–420`); a position is a dictionary with exactly `page` (positive integer), `x` and `y` (lengths, absolute part) (`crates/typst-library/src/introspection/position.rs:92–102`). The body may be omitted only for a URL; any other destination requires it (`link.rs:207–214`). A label resolves to the location of its unique element, with ``label `<x>` does not exist in the document`` and ``label `<x>` occurs multiple times in the document`` otherwise (`link.rs:268–282`; `crates/typst-library/src/introspection/introspector.rs:114`, `:382`). At base, `native_link` accepted only a string and reported any other value with the full expected list (`01_core/src/compiler/stdlib/structural/markup.rs:181–220` at base, `:198`), so `model/link.typ` `link-to-label`, `link-to-page`, `link-html-id-attach`, `link-html-label-disambiguation`, `link-html-here`, `link-html-nested-empty`, `model/outline.typ` `outline-entry-complex` and four `pdftags/link.typ` sections failed only in Tekt with `expected string, dictionary, location, or label, found label|dictionary|location`. Classification: the accepted destinations, their casts and errors are language semantics; resolution to a page point is export mechanics observable as the place a link goes. No pipeline phase changes: the label check runs where layout already resolves references.

**Decided behavior.** `native_link` (`markup.rs:182`) casts the destination with `link_dest` (`:210`): a nonempty string is a URL (`URL must not be empty` unchanged), a label, a location, or a dictionary cast by `link_position` (`:228`) in vanilla order — missing key (`DictMissingKey`), `page` integer ≥ 1 (`NumberMustBePositive`, other types `ExpectedFound(integer, …)`), `x`/`y` lengths (`ExpectedFound(length, …)`), then unexpected keys (`UnexpectedKeyValid`/`UnexpectedKeysValid` with `page`, `x`, `y`). A content or string body is accepted for every destination; without a body a URL keeps its own text and any other destination reports `missing argument: body`. The result is `LinkElem { dest: LinkDest, body }`. This replaces the sentence “link requires a nonempty Str URL and optional Content body, defaulting the body to the URL text, with no named arguments.” of “Contract and ownership” with: link requires a nonempty Str URL, a label, a location or a `(page:, x:, y:)` dictionary; the body is optional only for a URL, defaulting to the URL text; no named arguments. RED-first tests: `link_accepts_internal_destinations`, `link_internal_destinations_require_a_body_and_valid_position` (measured RED against the base constructor).

**Package results.** Verified with the standard preamble on the final release binary: `model/link.typ` `link-to-label`, `link-to-page`, `link-html-id-attach`, `link-html-label-disambiguation`, `link-html-here`, `link-html-nested-empty` and `model/outline.typ` `outline-entry-complex` now compile; `link-to-label-missing` now reports vanilla's ``label `<hey>` does not exist in the document``. The `link-to-label`, `link-to-page`, `link-html-*` renders match vanilla (pdftoppm at 100 dpi; at most 9 differing pixels). Owners: `entities/elements/link.md`, `entities/layout_types.md`, `compiler/layout/link.md`, `compiler/layout/link_capture.md`, `compiler/layout/physical_memo.md`, `entities/elements/outline_entry.md`, `infra/export/builder/navigation.md`, `infra/export/svg/navigation.md`, `entities/content/construction.md`, `entities/content/traversal.md`, `entities/content/fields.md`, `compiler/introspect/materialize_time.md`, `compiler/eval/observation/elements.md`, `compiler/eval/repr/content.md`, `compiler/stdlib/loading/encoding.md`. Measured residuals: `link-to-label-duplicate` compiles because a label on plain text is not registered as an element (the same residual as `counter-label`), so two `Text <hey>` occurrences are not counted; duplicates on registered elements report the vanilla error. `outline-entry-complex` compiles and its two level-1 entries link to their headings' pages, but its render differs from vanilla in outline layout outside this package (the `box(width: 1fr, repeat[--·--])` inside `it.indented` overflows the line, `it.page()` shows `I` instead of `III` after `counter(page).update(3)`, and the second page is 144.67pt high instead of 30pt). `layout/flow/footnote.typ` `footnote-ref-call` (`footnote(<fn>)`) and `pdftags/link.typ` `issue-7301-link-tags-empty-link-body-footnote` (`footnote(numbering: it => "")`) still fail: vanilla's footnote body is `Content | Label` and a referencing footnote does not step the counter or produce an entry (`crates/typst-library/src/model/footnote.rs:86`, `:125–176`, `:185–197`), and its numbering accepts a function (`:80–81`); Tekt's `FootnoteElem` has only a content body and a pattern numbering (`01_core/src/compiler/stdlib/structural/footnote.rs:36–41`, `:48–57`), and a function numbering needs a context producer at the footnote marker. Both need a footnote-element shape change across the footnote walk, plan and layout owners and are left to a footnote package.

Provenance: base commit `1932bf904033b238808912cdd03d05317cb19aef` (clean tree), release product binary SHA-256 `ae579e09fc067a0774443e96bcfe07e51bef6f46c37bc7ca34165cf57cd7104e`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `model/link.typ`, `model/outline.typ`, `layout/flow/footnote.typ`, `model/ref.typ`, `pdftags/*.typ` and `introspection/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of internal link destinations without a pipeline phase change.

## Option contents (2026-12-11)

**Measurement.** Base `78f9e14b2` (clean tree; release binary SHA-256 `e49163fec05716aed994ea59c5e09f490a0249ee6270f40f051896daa51d4c14`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-11. `#set raw(align: top)` was accepted, and `raw(align: top)` failed as “expected alignment, found alignment”. The pinned vanilla casts to a horizontal alignment (`lab/typst-original/crates/typst-library/src/text/raw.rs:381`).

**Decided behavior.** `raw_align(value, span)` gives the horizontal alignment, `ExpectedHorizontalAlignment(repr)` for an alignment with a vertical part and `ExpectedFound(alignment, ..)` for another type. `raw_options` and the set rule share it.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of option contents; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

## Raw syntax and theme files (2026-12-17)

**Measurement.** Base `origin/Tekt` at `2eab891cb2` (clean tree), release product binary SHA-256 `834b1811ae3765962f538a7f0b9d055ec46864f01d64058daf0b42ec8e2ce14c`, pinned vanilla (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`), 2026-12-17, with the upstream assets `SExpressions.sublime-syntax` and `halcyon.tmTheme` (typst-dev-assets `e26d7ca`). The upstream sections `text/raw.typ:raw-syntaxes`, `raw-syntaxes-types`, `raw-theme` and `raw-theme-types` are accepted only by crystalline (the suite harness has no assets, so vanilla reports `file not found`); `raw-syntaxes-invalid-sublime-syntax` fails in crystalline with `unexpected argument: syntaxes`. Of 30 probes: crystalline ignores `set raw(syntaxes:)` with the warning `set: raw.syntaxes has no effect yet` and `set raw(theme: <file>)` silently, refuses both in the constructor (`unexpected argument: syntaxes`, `ThemeFilesUnsupported`), accepts missing files and invalid data, and gives `auto` and `()` as the fields. Vanilla loads the files, highlights `sexp` with the syntax and colours tokens with the theme, reports `file not found (searched at …)` at the argument, `failed to parse syntax (…)`, `failed to parse theme (…)` and `failed to convert to string (file is not valid UTF-8 …)`, refuses another type with `expected path, string, bytes, or array` / `expected path, string, bytes, none, or auto` (and `expected path, string, or bytes` for an array item, at the array), folds successive `set raw(syntaxes:)` and gives the sources as the fields (`"…"`, `path("…")`, `bytes(n)`). The constructor's `syntaxes` replace those of `set raw`. This is language behavior; the earlier refusal of theme files rested on “loading is I/O”, while `read`, `json` and `image` already load through the `World` contract.

**Vanilla source (language).** `crates/typst-library/src/text/raw.rs:408-454` loads `syntaxes` (`RawSyntax::load`, `SyntaxDefinition::load_from_str` of the UTF-8 text) and `theme` (`RawTheme::load`, `ThemeSet::load_from_reader`) when the argument is parsed; `raw.rs:552-623` prefers the user syntaxes, in order, over the built-in set and highlights with the user theme, keeping the text fill for tokens whose colour is the theme's foreground; `raw.rs:740-834` formats the errors.

**What must hold.** `raw_syntax_sources` and `raw_theme_source` take a `syntaxes` or `theme` value: a string or path is read through the `World` (as `read` does), bytes are used as they are. A syntax must be UTF-8 (`FileNotValidUtf8` for a file, `BytesNotValidUtf8At` for bytes) and must parse (`FailedToParse` with `syntax` and the parser's reason); a theme must parse (`FailedToParse` with `theme`). Errors are reported at the argument. Other types fail with `ExpectedFound`; an array item with `path, string, or bytes`, at the array. `none` and `auto` keep their meaning for `theme`. `decode_raw_syntax` (UTF-8 text) and `decode_raw_theme` (bytes) parse with syntect and are memoized, so that the raw layout reuses the parse. The theme parser needs a seekable reader; `ThemeBytes` reads the bytes already in memory (no I/O), because `std::io::Cursor` is refused in L1 by V4. The constructor accepts `syntaxes` and `theme` and keeps them in its `RawOptions`; `ThemeFilesUnsupported` is removed.

**Limits.** A parse error of a loaded file is reported at the argument, not at its line in the file, as for the other loaders in crystalline. `repr` of a raw call still omits its options. Theme background and foreground settings are not applied, as in vanilla.

**After (2026-12-17).** Measured on an uncommitted working tree over `2eab891cb2` (20 changed files: the owners and L0s of this section, `02_shell/locales/{en,pt-BR}.json`, `03_infra/src/pipeline/tests.rs` and `04_wiring/tests/language_and_export_contract.rs`), release binary SHA-256 `207d91175028b13dd4ad621fbc1594e4aa8edcd008e1ae0dc8317a569c9206a3` before the wiring test change (code unchanged since), pinned vanilla `e36333ee…bb3b`. Probes with the upstream assets: 29 of 32 match vanilla; the three left are earlier divergences outside this section (path shown with a leading `/` as `read` does, `lines: (dynamic,)` in the field repr, line breaking of a long repr). `sexp` with `SExpressions.sublime-syntax` and `rust` with `halcyon.tmTheme` render pixel-identical to vanilla (118 and 93 differing pixels before). Upstream suite without assets: `tekt-accepts` 17 → 13; `raw-syntaxes`, `raw-syntaxes-types`, `raw-theme` and `raw-theme-types` now fail as vanilla does, `raw-syntaxes-invalid-sublime-syntax` now has the vanilla message, no other section changed. `typ` blocks still show no colour in Crystalline, with the default theme as before; this is outside this section.

Approved on 2026-12-17 (“B1 completo”): vanilla-parity correction of raw syntax and theme files, reversing the earlier refusal of theme files; reviewed and approved by the user on 2026-12-17 (“Sim, aprovo”).

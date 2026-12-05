# L0 — lexer/markup
Hash do Código: 6eaa381b


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/lexer/mode-boundaries.toml sha256:8ac65bcca69910f497bdf8a35ad55ac1fdeb628ae05aca729295caf22d213a31

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/lexer/markup.rs`

## Consumer evidence

`01_core/src/compiler/lexer/markup.rs:23` locates `pub(super) fn markup(&mut self, start: usize, c: char) -> SyntaxKind`.
This audit locates the existing consumer; it does not establish language parity.
Historical evidence and unresolved discrepancies are archived in
`lab/results/construction/diagnostics/sanitization-remaining-compiler-history.md`.

## Markup grammar

Own text, structural markers, links, labels, references, escapes and raw
mechanics. Recognize escapes/linebreaks, HTTP(S) autolinks, labels, reference
markers, shorthands, content/math delimiters, smart quotes and heading/list/
enumeration/term markers at their existing whitespace/end boundaries.
Star and underscore are delimiters only outside words; CJK scripts do not
act as Western alphanumeric word interiors for that decision.

Text groups contiguous content up to a lexical boundary. It absorbs an ASCII
space exactly when the following scalar is alphanumeric. Tabs, newlines,
Unicode whitespace and space before punctuation remain hub trivia.
Incomplete special prefixes remain text rather than fabricating links,
references or shorthands. Quotes yield SmartQuote only in this mode;
localization and contextual quote choice belong to downstream owners.

Inline raw preserves non-newline whitespace and emits RawTrimmed for newlines.
Block raw recognizes a language tag, computes minimum character-based dedent
and retains delimiter/text/trimmed nodes. Preserve unterminated-raw and escape
diagnostics. Autolinks reject unbalanced brackets; labels require nonempty
content and closing `>`; references leave likely trailing dot/colon for
adjacent text. Preserve `unclosed Unicode escape sequence`,
`label cannot be empty` and `unclosed label` diagnostics.

Acceptance covers text/trivia morphology, marker boundaries, raw node
preservation, dedent, quotes and malformed special forms without changing
Code or Math behavior.

## Diagnostic catalog migration (ADR-0133)

The lexer's errors and hints are keyed messages (`Message`, with `MessageKey` and typed arguments) instead of hardcoded text: `error`, `error_with_kind` and `hint` take a `Message`. Their English text is the lexer text of the pinned vanilla (`crates/typst-syntax/src/lexer.rs`), kept in the L2 catalog; the invalid Unicode codepoint error reuses `InvalidUnicodeCodepoint`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Argument and value parity (2026-12-05)

**Measurement.** The pinned vanilla lexer takes an identifier as the raw language tag and keeps the rest of the line as text (`lab/typst-original/crates/typst-syntax/src/lexer.rs:244-261`): in ```` ```lang.tag++ test``` ```` the tag is `lang` and the text `.tag++ test` (`text/raw.typ:raw-lang-non-ident`). Crystalline `blocky_raw` (`01_core/src/compiler/lexer/markup.rs:194-197` at the base) took everything up to the first whitespace (`lang.tag++`), the behavior vanilla announces for a future version.

**Decided behavior.** The tag is an identifier (`is_id_start` then `is_id_continue`); without one there is no tag. Vanilla's warning and hints for a tag followed by non-whitespace are not emitted (out of scope; the section compiles). RED-first test: `raw_language_tag_is_an_identifier`.

Provenance: base commit `28206150d` (clean tree). Each upstream section was compiled with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit, then from the uncommitted working tree of this package (`/dev/shm/build-pkgC/release/typst`, files listed by `git diff HEAD --stat`); the scratch sections ran from a temporary directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of element arguments and values.

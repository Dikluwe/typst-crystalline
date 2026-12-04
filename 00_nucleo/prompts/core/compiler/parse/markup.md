# L0 — parse/markup
Hash do Código: e90cad5f

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/parse/core.toml sha256:b6a95a7684745e45903417a81eabc019a17eb3b8fab9fe246e8840978d5d42c8

Layer: L1
Exclusive consumer: `01_core/src/compiler/parse/markup.rs`

## Evidence and classification

`01_core/src/compiler/parse/markup.rs:24` (pubsuper) fn markup); `01_core/src/compiler/parse/markup.rs:39` (pubsuper) fn markup_exprsp: &mut Parser, mut at_start: bool, stop_set: SyntaxSet) {); `01_core/src/compiler/parse/markup.rs:54` (fn reparse_markup) identifies the current owner and its local entrypoints. This is implementation inspection, not a new bilateral parity measurement or an inference of upstream intent. The historical decision evidence and its original snapshot qualifications are retained in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own markup productions, strong/emphasis, headings, list/enum/term items, references and equations. Start-of-line constructs are recognized only when at_start is true; preserve wrap_trivia and the existing indentation/newline rules. Nested brackets remain text until the corresponding nesting level.

Enter Math for dollar-delimited equations and Code after hash, using the state owner's scoped restoration. Closed empty strong/emphasis delimiters produce the existing warnings and hints; an unclosed delimiter remains an error. Grammar-specific wording, severity, hints, delimiter positions and zero-length warning morphology remain unchanged. Generic error insertion belongs to `00_nucleo/prompts/core/compiler/parse/parser/diagnostics.md`.

Whitespace token aggregation belongs to the lexer, not this grammar. Do not normalize Content or change token origins to reproduce an old probe. Preserve ordinary markup, references, line structures, empty/open strong/emphasis and equation CSTs.

## Acceptance

Preserve the specified language semantics, syntax, morphology, diagnostics, spans, defaults and public identities. Do not change signatures, compatibility, feature defaults or phase ownership through this documentary revision. Shared pinned claims remain authoritative; this prompt owns only its exclusive consumer. Architectural decisions follow ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.

## Diagnostic catalog migration (ADR-0133)

The parser's errors, hints and warnings are keyed messages instead of hardcoded text: `expected`/`expected_at` build `ExpectedThing` with the expected thing as a type-name argument, `hint`, `warn_at` and `wrap_error` take a `Message`, and the duplicate, sink, delimiter and depth errors have their own keys. Their English text is the pinned vanilla text (`crates/typst-syntax/src/parser.rs`), kept in the L2 catalog. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

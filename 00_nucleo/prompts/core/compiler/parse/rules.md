# L0 — parse/rules
Hash do Código: 99d5449d

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/parse/core.toml sha256:b6a95a7684745e45903417a81eabc019a17eb3b8fab9fe246e8840978d5d42c8

Layer: L1
Exclusive consumer: `01_core/src/compiler/parse/rules.rs`

## Evidence and classification

`01_core/src/compiler/parse/rules.rs:21` (pubsuper) fn let_bindingp: &mut Parser) {); `01_core/src/compiler/parse/rules.rs:52` (pubsuper) fn set_rulep: &mut Parser) {); `01_core/src/compiler/parse/rules.rs:71` (pubsuper) fn show_rulep: &mut Parser) {) identifies the current owner and its local entrypoints. This is implementation inspection, not a new bilateral parity measurement or an inference of upstream intent. The historical decision evidence and its original snapshot qualifications are retained in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own let/set/show/context, if/while/for, import/include and break/continue/return grammar productions. Wrap each statement with its existing SyntaxKind and preserve source order, colon/pattern/import/block diagnostics and hints. Keep import-list and compound-structure newline policies.

Expressions and blocks delegate to `00_nucleo/prompts/core/compiler/parse/code.md`; arguments/parameters/patterns delegate to `00_nucleo/prompts/core/compiler/parse/patterns.md`. This unit produces CST only: no evaluation, name resolution, import I/O or runtime control-flow execution.

## Acceptance

Preserve the specified language semantics, syntax, morphology, diagnostics, spans, defaults and public identities. Do not change signatures, compatibility, feature defaults or phase ownership through this documentary revision. Shared pinned claims remain authoritative; this prompt owns only its exclusive consumer. Architectural decisions follow ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.

## Diagnostic catalog migration (ADR-0133)

The parser's errors, hints and warnings are keyed messages instead of hardcoded text: `expected`/`expected_at` build `ExpectedThing` with the expected thing as a type-name argument, `hint`, `warn_at` and `wrap_error` take a `Message`, and the duplicate, sink, delimiter and depth errors have their own keys. Their English text is the pinned vanilla text (`crates/typst-syntax/src/parser.rs`), kept in the L2 catalog. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

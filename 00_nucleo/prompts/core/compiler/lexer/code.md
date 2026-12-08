# L0 — lexer/code
Hash do Código: 508996f6


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/lexer/mode-boundaries.toml sha256:8ac65bcca69910f497bdf8a35ad55ac1fdeb628ae05aca729295caf22d213a31

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/lexer/code.rs`

## Consumer evidence

`01_core/src/compiler/lexer/code.rs:19` locates `pub(super) fn code(&mut self, start: usize, c: char) -> SyntaxKind`.
This audit locates the existing consumer; it does not establish language parity.
Historical evidence and unresolved discrepancies are archived in
`lab/results/construction/diagnostics/sanitization-remaining-compiler-history.md`.

## Code-mode grammar

Own `Lexer::code`, code strings, identifiers, numbers and invalid-operator
diagnostics. The hub owns the cursor and universal trivia; consume only the
contiguous suffix after the first scalar supplied by the hub.

Recognize braces, brackets, parentheses, dollar, comma, semicolon, colon, dot
and simple operators. Compound operators win over their prefixes:
`==`, `!=`, `<=`, `>=`, `+=`, `-=`, `*=`, `/=`, `..`, `=>`.
Minus accepts ASCII hyphen and U+2212.

Identifiers start with `is_id_start` and continue with `is_id_continue`.
Recognize keywords except after a single dot or at-sign. An isolated underscore
is Underscore; other identifiers are Ident.

Numbers support binary, octal, decimal and hexadecimal bases, decimal floats,
exponents and units `pt`, `mm`, `cm`, `in`, `deg`, `rad`, `em`,
`fr` and `%`. Distinguish Int, Float and Numeric. Do not consume range
`..` or method access as a decimal separator. Preserve separate empty-base,
invalid-base-with-bad-suffix, incomplete-float and invalid-suffix diagnostics;
invalid digits and integer overflow are evaluation errors (see §"Miscellaneous
evaluation parity (2026-12-07)").

Strings end at an unescaped double quote; unterminated strings report an error.
Invalid characters preserve the existing diagnostic and hints for redundant
hash, `&&`, `||`, `!` and `~=`, without accepting incompatible aliases.
Preserve `unclosed string` and the operator hints (including code-word spelling):

```text
in Typst, `and` is used for logical AND
in Typst, `or` is used for logical OR
in Typst, `not` is used for negation
or did you mean to write `!=` for not-equal?
in Typst, `!=` is used for not-equal
```

Code quotes produce Str, not SmartQuote. Acceptance checks compound precedence,
valid/invalid numerics, token text and observable diagnostics.

## Diagnostic catalog migration (ADR-0133)

The lexer's errors and hints are keyed messages (`Message`, with `MessageKey` and typed arguments) instead of hardcoded text: `error`, `error_with_kind` and `hint` take a `Message`. Their English text is the lexer text of the pinned vanilla (`crates/typst-syntax/src/lexer.rs`), kept in the L2 catalog; the invalid Unicode codepoint error reuses `InvalidUnicodeCodepoint`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Miscellaneous evaluation parity (2026-12-07)

Measured: vanilla `crates/typst-syntax/src/lexer.rs:1031-1062` leaves invalid non-decimal digits and out-of-range decimal integers to the AST (`Err(_) => Ok(())`, "Decimal integer errors are handled in the AST"), reports only an empty base literal (`expected a{n} {name} number`) and keeps `invalid {name} number` when a bad suffix also errs; `crates/typst-syntax/src/ast.rs:1455-1481` (`Int::get` returns `IntLiteralError::{PosOverflow, InvalidDigit}`), `crates/typst-eval/src/code.rs:195-204,439-503` and `crates/typst-eval/src/ops.rs:12-16,115-150` raise the errors when the literal is evaluated. Crystalline at the base lexed `9223372036854775808` as a float (`01_core/src/compiler/lexer/code.rs:178-189`) and turned every invalid base literal into a lexer error (`code.rs:231-237`), so `#let _ = () => 0b123` failed with `expected expression` (`foundations/int.typ` `int-bounds-invalid-no-syntax-error`) and `#9223372036854775808`, `#(-9223372036854775808)` compiled. Classification: language (syntax and observable diagnostics).

What must hold: a decimal integer without a fraction or exponent always lexes as Int, whatever its size;
a non-decimal literal with an empty digit string errs `ExpectedBinaryNumber`, `ExpectedOctalNumber` or
`ExpectedHexadecimalNumber`; a non-decimal literal whose digits do not parse lexes as Int unless its
suffix also errs, in which case `InvalidBaseNumber` with the suffix hint is kept. Valid non-decimal
literals with a suffix keep `NumberCannotHaveSuffix` and `TryUsingDecimalNumber`. This replaces the
former grammar sentence "Preserve separate invalid-base, hexadecimal, incomplete-float and
invalid-suffix diagnostics" (rewritten above): invalid digits and overflow are no longer lexer diagnostics; they belong to
evaluation (`00_nucleo/prompts/core/compiler/eval/expression_dispatch.md`). Tests:
`int_literal_parity_tests` (RED at the base, GREEN after).

Provenance: base commit `4d59d1f26` (clean tree; release binary SHA-256 `7c784a548374f7ee83632c6cf562bcba3f6eee0222c61851de40de2c7168f6c3`) against the pinned vanilla `lab/typst-original/target/release/typst` (SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`); after: the uncommitted working tree of this package (2026-12-07, files listed by `git diff HEAD --stat`). Sections were compiled with the standard suite preamble and `--root lab/typst-original/tests`.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

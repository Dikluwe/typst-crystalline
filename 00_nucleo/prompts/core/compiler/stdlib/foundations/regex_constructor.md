# L0 — core/compiler/stdlib/foundations/regex_constructor
Hash do Código: e9eb9b47

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/foundations/regex_constructor.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/foundations/regex_constructor.rs:16` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own native_regex and its local tests, not string instance methods or evaluation dispatch. Require exactly one positional Str and no named arguments. Compile eagerly through the L1 Regex entity, returning Value::Regex; reject invalid patterns, wrong types/arity and named arguments with the existing exact diagnostics, including the regex engine's error text. Preserve pure execution without a global mutable cache, new engine options or public signature changes. The global binding's established Type::Regex identity and dispatch linkage are supplied by their registry/call owners; do not revert it to a function binding.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `foundations/regex_constructor.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. The regex engine's text is shown verbatim as an `External` argument, without the invented Portuguese prefix, as the vanilla does. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

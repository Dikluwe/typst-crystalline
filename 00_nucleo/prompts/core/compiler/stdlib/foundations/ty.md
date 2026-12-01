# L0 — stdlib/foundations/ty
Hash do Código: e73831e8

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/foundations/ty.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/foundations/ty.rs:20` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

native_type accepts exactly one positional value and returns `Value::Type(value.type_of())`, not a string. Preserve `type(1) == int`, `type(int) == type`, `type(none)` returns `Value::Type(Type::None)` and `repr(type(1)) == "int"`. Missing/extra values retain the diagnostic prefix `type() requer 1 argumento`; do not translate language-visible diagnostic literals. Named arguments remain rejected through expect_no_named. The old examples omitted the current suffix `, recebeu {n}`; retain the actual diagnostic text without treating the abbreviated examples as a new parity result.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `foundations/ty.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

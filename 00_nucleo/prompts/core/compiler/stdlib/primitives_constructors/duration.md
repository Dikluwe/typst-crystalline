# L0 — stdlib/primitives-constructors/duration
Hash do Código: 12e15461

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/stdlib/primitive-calls.toml sha256:b7a180bc63908fdeadc405b120c0db8b1c2587f2217d815980b9db35f0e282c4

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/primitives_constructors/duration.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/primitives_constructors/duration.rs:17`, `01_core/src/compiler/stdlib/primitives_constructors/duration.rs:114` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

native_duration has two exclusive forms. A single positional string has canonical d/h/m/s components, optional leading sign and fractional seconds. Reject empty/malformed strings, unknown/out-of-order suffixes, wrong types or mixing positional and named forms. The named form sums integer weeks, days, hours, minutes, seconds, milliseconds, microseconds and nanoseconds, including negatives, in i128 nanoseconds. No arguments produces zero. Return Value::Duration through Duration::from_nanos, preserving units/sign/diagnostics.

Do not narrow arithmetic or compare a represented i128 total against impossible outside-i128 bounds. Retain the existing string compatibility route; do not add casts, .in(unit), .display() or component extractors. Callable-type dispatch delegates to this same pure free function.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `primitives_constructors/duration.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

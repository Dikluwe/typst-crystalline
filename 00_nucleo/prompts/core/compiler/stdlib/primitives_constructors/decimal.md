# L0 — stdlib/primitives-constructors/decimal
Hash do Código: 1f832cbc

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/stdlib/primitive-calls.toml sha256:b7a180bc63908fdeadc405b120c0db8b1c2587f2217d815980b9db35f0e282c4

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/primitives_constructors/decimal.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/primitives_constructors/decimal.rs:19` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

native_decimal accepts exactly one positional Str and no named arguments, parses Decimal::from_str and returns Value::Decimal. Reject invalid strings, wrong types and wrong cardinality with existing diagnostics. Do not read World/current_file, add casts, Value variants or arithmetic. The callable-type entry delegates to this same free function without a semantic wrapper.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `primitives_constructors/decimal.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/primitives_constructors/decimal.rs:35-51` accepted only strings (`decimal(10)` → `expected string, found integer`). Vanilla `lab/typst-original/crates/typst-library/src/foundations/decimal.rs:298-321,430-448` accepts a decimal, integer, boolean, float (exact binary value, `float is not a valid decimal: {repr}` for NaN/inf) or string (with the minus sign U+2212).

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** Vanilla casts and messages; the float-literal warning is not emitted (the native has no source access; noted).

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

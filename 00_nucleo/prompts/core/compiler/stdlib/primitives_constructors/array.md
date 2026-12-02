# L0 — stdlib/primitives-constructors/array
Hash do Código: 1e5f33b1

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/stdlib/primitive-calls.toml sha256:b7a180bc63908fdeadc405b120c0db8b1c2587f2217d815980b9db35f0e282c4

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/primitives_constructors/array.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/primitives_constructors/array.rs:15` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Deliberately incomplete: this unit owns only array(Bytes), not Array/Version conversions or other upstream forms; no completion step is authorized for them. Own the internal native_array_bytes using the pinned constructor ABI, with already evaluated Args and no expression reevaluation, callbacks or I/O. Public dispatch selects this route only when its first positional is Bytes.

Consume exactly that positional and reject the first causal leftover: `unexpected argument` positional, `unexpected argument: <name>` named, at occurrence span with aggregate fallback only when detached. Return Value::Array with one unsigned Int in 0..255 per byte, in unchanged order/length. Empty bytes produce an empty array; never mutate Bytes, reverse, apply endian, convert text or truncate. Defensive non-Bytes input may fail `type array does not have a constructor` at Args.span without expanding dispatch.

Do not add Array methods, public Rust API, Type/Value/Args changes, array(version), array(array), missing/named-only routes or Func identity/With expansion. Preserve productive local tests; retired externally included p1339_observation harnesses must not return or acquire substitute instrumentation without a separately specified formal cfg. This prerequisite does not establish general array or float-conversion parity.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `primitives_constructors/array.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch6` (ADR-0133): the tests of this unit assert the keyed messages (`Key(args)`) of the eval `bindings`, `call_dispatch` and `math` migration instead of their former English text; no production message of this unit changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

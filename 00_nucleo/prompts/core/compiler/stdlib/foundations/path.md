# L0 — stdlib/foundations/path
Hash do Código: 50d34f65

**Vanilla ratificado:** `a51e02804`

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/foundations/path.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/foundations/path.rs:15`, `01_core/src/compiler/stdlib/foundations/path.rs:27`, `01_core/src/compiler/stdlib/foundations/path.rs:37` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own native_path and the resolve_path_value/read_path_value helpers. resolve_path_value preserves Path identity and resolves Str through World; read_path_value materializes bytes only after obtaining RootedPath. native_path rejects named arguments, requires one positional, preserves Path and resolves Str relative to current_file; other types fail `expected path or string`. Preserve normalization, rooted identity and retention across callers/files. No direct filesystem I/O or physical-path resolution in L1.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `foundations/path.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

`resolve_path_value` and `read_path_value` now return keyed diagnostics (`ExpectedFound` for a value that is not a path or string, `External` for the world's own error text) instead of `String`; their callers in loading, plugin, image and bibliography adapt. The errors of the `World` path and package methods arrive as keyed `Message`s and become the diagnostic's message unchanged (`message_diags`), instead of `External` text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

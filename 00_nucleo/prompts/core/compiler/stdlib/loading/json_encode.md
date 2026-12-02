# L0 — stdlib/loading/json_encode
Hash do Código: b2c64eae

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/introspection/content-snapshot.toml sha256:d9b2ab50748dec1246d8a55c0b702fa2ee5e23dd737bedf3689e6c9f0297ac29

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/stdlib/loading/json_encode.rs`. At HEAD `4ac3e2082e6e708dd815ab01b47ac8ed281a14fa` with a clean tree, encoders were in `01_core/src/compiler/stdlib/loading.rs:40-646`; complete state in `lab/results/construction/diagnostics/atomizacao-loading-2026-09-30-before.json.gz`. Separation is internal and is not a performance measurement.

## Contract

Convert Value to a JSON tree with Content/LocatedContent projected through public fields; emit pretty or compact according to Args, preserving numeric exponents and strings without normalizing string content. Diagnostics preserve the value span.

The detailed specification and historical evidence are in `00_nucleo/prompts/core/compiler/stdlib/loading.md`. A present snapshot is authoritative under the pinned nucleus; do not reconstruct from the current style.

## Acceptance

Preserve output and existing diagnostics, build, and pass the L1 suite and `crystalline-lint .`.

## Diagnostic catalog migration (ADR-0133)

The data loaders and encoders report keyed messages: `FailedToParse` and `FailedToEncode` (the format name and the parser's own reason, carried as `External`), `FileNotValidUtf8`, `DataNotValidUtf8`, `MapKeyMustBeString`, `UnsupportedValue`, `UnsupportedYamlAlias`, `UnsupportedNone`, `DelimiterNotAscii`, `ExpectedExactlyOneCharacter`, `Expected`, `ExpectedFound`, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`, `PositionalNamed` (hint `TryRemovingName`) and `IntegerTooLarge`. The text-joining path of `textual_content_fields` now returns `EncodeError`, which carries keyed diagnostics instead of text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

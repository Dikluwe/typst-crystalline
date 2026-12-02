# L0 — stdlib/loading/toml
Hash do Código: ab6061f7

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/stdlib/loading/toml.rs`.
At HEAD `4ac3e2082e6e708dd815ab01b47ac8ed281a14fa` with a clean tree, `01_core/src/compiler/stdlib/loading.rs:746-773` contains the corresponding behavior. SHA-256, time and state are recorded in `lab/results/construction/diagnostics/atomizacao-loading-2026-09-30-before.json.gz`. This is internal separation under ADR-0109/0127/0129, without a new public contract or measured performance claim.

## Contract

Decode UTF-8 TOML into Value with table order. Datetime retains the textual graded representation defined by the existing L0; do not introduce a new type. UTF-8 and parser failures remain diagnostics.

Detailed rules and historical behavior evidence remain in `00_nucleo/prompts/core/compiler/stdlib/loading.md`; this unit inherits them while preserving parity and pipeline phases. The consumer operates in L1, receives data/World through arguments and introduces no direct I/O or mutable global state.

## Acceptance

Preserve language results and existing diagnostics. Build and pass the L1 suite and `crystalline-lint .` with valid ownership and hashes.

## Diagnostic catalog migration (ADR-0133)

The data loaders and encoders report keyed messages: `FailedToParse` and `FailedToEncode` (the format name and the parser's own reason, carried as `External`), `FileNotValidUtf8`, `DataNotValidUtf8`, `MapKeyMustBeString`, `UnsupportedValue`, `UnsupportedYamlAlias`, `UnsupportedNone`, `DelimiterNotAscii`, `ExpectedExactlyOneCharacter`, `Expected`, `ExpectedFound`, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`, `PositionalNamed` (hint `TryRemovingName`) and `IntegerTooLarge`. The text-joining path of `textual_content_fields` now returns `EncodeError`, which carries keyed diagnostics instead of text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

# L0 — stdlib/text/shift
Hash do Código: b7920425

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/text/shift.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/text/shift.rs:28`, `01_core/src/compiler/stdlib/text/shift.rs:89` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

sub and super require one Content|Str body and optional size: Length. Convert Str to Content::text; emit sub_with_size/superscript_with_size with their existing styles and optional size. Preserve the language name super even though the Rust native uses superscript. Missing body: `{fn}() exige body como argumento posicional`; wrong body: `{fn}() espera content ou string, recebeu {type}`; extra: `{fn}() recebeu {n} argumentos posicionais (espera 1)`; wrong size: `{fn}(size:) espera length, recebeu {type}`; other named: `{fn}() argumento nomeado inesperado '{name}'`.

Preserve the paired validation/surface/transport; configurable offset remains unsupported. Layout owns size fallback and baseline displacement under `00_nucleo/prompts/core/compiler/layout/text.md`. Do not move rendering here, factor the paired bodies as part of this documentary revision, read World/context or change phase ownership.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the errors of `sub` and `super` are keyed (`ExpectedFound` with the vanilla unit hint, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Layout feature parity (2026-12-06)

**Measurement.** Vanilla `sub` and `super` take a boolean `typographic` (`lab/typst-original/crates/typst-library/src/text/shift.rs:33`, `:92`); `false` always synthesizes the script instead of using the font's OpenType feature. Crystalline rejected the argument (`sub-super`, `long-scripts`).

**Decided behavior.** Both functions validate `typographic` as a boolean (`01_core/src/compiler/stdlib/text/shift.rs:25`). `super(typographic: false)` wraps its content in the custom style `super.typographic = false` (`shift.rs:114`), which the text style owner reads. `sub(typographic: false)` is validated only, because Crystalline does not use a native subscript feature.

Provenance: base commit `66d17ba83` plus the uncommitted layout feature parity package (working tree of 2026-12-06); upstream sections compiled with the standard test preamble against the pinned vanilla `lab/typst-original/target/release/typst` and the crystalline release product binary built from that working tree.

Approved on 2026-12-06 (“Seguir sem fase”): vanilla-parity correction of layout features without a pipeline phase change.

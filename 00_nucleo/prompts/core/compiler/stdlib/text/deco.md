# L0 — stdlib/text/deco
Hash do Código: 7f47ff2c

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/text/deco.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/text/deco.rs:32`, `01_core/src/compiler/stdlib/text/deco.rs:38`, `01_core/src/compiler/stdlib/text/deco.rs:161` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own native_underline/strike/overline, their private DecoKind/build_decoration parser, highlight and its local default color helper. Require one Content|Str body. Lines accept stroke: typed Color|none, offset/extent: Length|Int|Float|none (bare numbers are points), emitting their corresponding Content carriers. Default render offsets remain +0.10em underline, -0.25em strike, -0.80em overline; rendering belongs to layout, not this constructor. Rich Stroke remains outside this specified line parser. evade/background retain educational scope-out diagnostics, including their literal historical P284/ADR references as message text, not as current architectural ownership. Other named errors preserve `{fn}(): argumento nomeado inesperado '{name}'`.

highlight accepts fill: typed Color|none (default RGBA 255,242,54,255; none disables), radius/extent: Length|none, and emits Content::highlight_full with its style carriers. Gradient fill and math-mode scope limitations remain; radius/extent are supported, not historical scope-outs.

Only Value::Color is a color value here: a string such as "red" is not a color alias; named color constants work after evaluation. Preserve typed rejection diagnostics, none/defaults, geometry and carriers. Reuse the existing shapes color coercion helper; do not add a replacement CSS table or fallback. Do not render, read World/context or introduce global state. Keep private helpers private.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, for documentation-only maintenance. Preserve the pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0109, ADR-0127, ADR-0129 and ADR-0132. Historical evidence does not establish parity against a newer snapshot.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the errors of `underline`, `strike`, `overline` and `highlight` are keyed (`ExpectedFound` with the vanilla unit hint, `MissingArgument`, `UnexpectedArgument`, `UnexpectedNamedArgument`, and the crystalline-only `NamedArgumentUnsupported` for `evade` and `background`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/text/deco.rs:57-80` accepted only a color stroke, failing on `stroke: aqua + 4pt` and `stroke: 10pt` with self-contradicting messages. Vanilla `lab/typst-original/crates/typst-library/src/text/deco.rs:27,96` has `stroke: Smart<Stroke>`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** `auto`, a length or a stroke are accepted; the paint of a stroke with a solid specified paint is kept. Thickness is not represented by the decoration element (the layout owner is outside this change), a visual difference noted for `text/deco.typ:strike-with`.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

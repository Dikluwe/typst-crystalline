# L0 — core/compiler/stdlib/text/mod
Hash do Código: 93ecd833

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/text/mod.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/text/mod.rs:1` (@prompt) identifies the current owner and its local entrypoints. This is implementation inspection, not a new bilateral parity measurement or an inference of upstream intent. The historical decision evidence and its original snapshot qualifications are retained in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own only the text module's declarations and direct native reexports. Preserve constructor, case, deco, lorem, shift, smallcaps and smartquote descendants and their existing public function paths.

Native text construction, case/replace, underline/strike/overline/highlight, lorem, sub/super, smallcaps and smartquote semantics belong to the respective owners under `00_nucleo/prompts/core/compiler/stdlib/text/`. Private casts and validators remain inside their unit. Tests are owned by the actual atomized test consumers rather than a historical monolithic stdlib suite.

There is no dispatch table or native wrapper in this hub. Regex lives in `00_nucleo/prompts/core/compiler/stdlib/foundations/regex_constructor.md`. Bindings belong to `00_nucleo/prompts/core/compiler/stdlib/registry/text.md`; layout belongs to layout owners. Do not translate or erase an existing step-named error literal merely because its wording is obsolete: it is a public diagnostic discrepancy, recorded for separate correction.

## Acceptance

Preserve the specified language semantics, syntax, morphology, diagnostics, spans, defaults and public identities. Do not change signatures, compatibility, feature defaults or phase ownership through this documentary revision. Shared pinned claims remain authoritative; this prompt owns only its exclusive consumer. Architectural decisions follow ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.

## Approved text gradient package

On 2026-11-24 the owner approved (“Aprovo o pacote”) the scope in
`00_nucleo/diagnostics/text-gradient-fill-package-2026-11-24.pt-BR.md`. Reexport the crate-private self-relative check for set text.
Verify a gradient case that asserts paint and a solid control.


## Value-cast parity (2026-12-04)

**Measurement.** The set rule for `text.font` (`01_core/src/compiler/eval/rules/set/text.rs`) needs the dictionary reader of `01_core/src/compiler/stdlib/text/constructor.rs`.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** `font_family_name` is re-exported inside `crate::compiler` next to `reject_self_relative`.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Re-exports `text_spacing` to the compiler (shared cast of `text.spacing`).

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Text option values (2026-12-10)

Re-exports `check_text_options`, `parse_text_lang`, `parse_text_style`, `parse_text_weight` and `reject_leftover` to the compiler, so that `#set text` and `text(..)` share one cast per option (`00_nucleo/prompts/core/compiler/stdlib/text/constructor.md`).

Approved on 2026-12-10 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of text option values.

## Text stroke (2026-12-25)

What must hold: `text_stroke` is re-exported to the set rule.

Prepared on 2026-12-25; reviewed and approved by the user on 2026-12-25 (“Sim, aprovo”).

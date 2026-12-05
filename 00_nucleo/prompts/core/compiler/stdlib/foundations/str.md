# L0 — stdlib/foundations/str
Hash do Código: cd2b3602

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/foundations/str.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/foundations/str.rs:24`, `01_core/src/compiler/stdlib/foundations/str.rs:96`, `01_core/src/compiler/stdlib/foundations/str.rs:119` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own native_str, native_str_from_unicode and native_str_to_unicode. str supports none, bool, int, float, str, auto, length, ratio, angle, UTF-8 Bytes, Label and Symbol, but rejects Color. base applies only to Int and must be 2–36. Preserve 3.0 -> "3.0", integer base 16 lowercase output, compound length formatting, and `bytes are not valid UTF-8` / `str() não suporta color`. Label becomes its internal name without angle brackets; Symbol clones its entire value, including multiple codepoints. Never substitute repr, canonical symbol name, first scalar or normalization.

str.from-unicode requires an integer Unicode scalar; reject outside the scalar range and surrogates. U+0000 is valid. str.to-unicode requires a string containing exactly one Unicode scalar and returns its codepoint; reject empty/multiple-scalar strings through the char cast. Do not use bytes or grapheme clusters. The bound string method in collections delegates here with character as first positional; preserve the same Func identity. Regex construction belongs only to `00_nucleo/prompts/core/compiler/stdlib/foundations/regex_constructor.md`.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Methods and dates package

`str.from-unicode` reports `expected integer, found T`.

Approved on 2026-11-25 (“Aprovo A–D”): `00_nucleo/diagnostics/methods-dates-package-2026-11-25.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

The error and hint messages built in `foundations/str.rs` are keyed messages (`SourceDiagnostic::error_key`, `with_hint_key`) instead of hardcoded text. Their English text is the pinned vanilla text for the same situation, kept in the L2 catalog (`02_shell/locales`), with a Portuguese translation; keys with no vanilla counterpart are documented `Crystalline-only:` on the key. Text that comes from outside the compiler is carried as `MessageArg::External`. Tests assert the key and arguments. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.


## Value-cast parity (2026-12-04)

**Measurement.** Base `01_core/src/compiler/stdlib/foundations/str.rs:110-127` rejected decimals, versions and types although its expected list names them. Vanilla `lab/typst-original/crates/typst-library/src/foundations/str.rs:863-873` displays decimals (U+2212 minus), versions and the long type name.

Provenance: base commit `9191afc6d`; probes compiled with the pinned vanilla `lab/typst-original/target/release/typst` and the baseline crystalline binary `/dev/shm/pkgA/typst-base`, as listed in `/dev/shm/pkgA/sections.tsv` (upstream suite sections that only crystalline rejects).

**Decided behavior.** Decimals, versions and types convert to their display text.

Approved on 2026-12-04 (“Erros só do cristalino”): vanilla-parity correction of value casts.

## Script-evaluation parity (2026-12-05)

**Measurement.** Vanilla `str(int)` uses `repr::format_int_with_base` with the minus sign U+2212 (`lab/typst-original/crates/typst-library/src/foundations/repr.rs:56-90`, `str.rs:168-180`) and `str(float)` uses `repr::display_float` (`repr.rs:133-144`: no forced `.0`, U+2212, `NaN`, `∞`). Crystalline (`01_core/src/compiler/stdlib/foundations/str.rs:114-115`, `format_radix` at `str.rs:182-199`) used `-` and kept `.0` (`foundations/str.typ:str-constructor`, `str-from-int`, `str-from-float`).

Provenance: base commit `9e1942291` (clean tree); probes compiled each upstream section with the pinned vanilla `lab/typst-original/target/release/typst` and with the crystalline release binary built from that commit (copy `cry0`), then with the binary built from the uncommitted working tree of this package; RED: every `script_evaluation_*` test expression fails on the base binary and holds on vanilla.

**Decided behavior.** `format_radix` writes U+2212 and handles `i64::MIN` through the unsigned magnitude; `display_float` follows vanilla; the unused `format_float` is removed. RED-first test: `script_evaluation_str_uses_minus_sign`.

Approved on 2026-12-05 (“Continue com os erros só do cristalino”): vanilla-parity correction of script evaluation.

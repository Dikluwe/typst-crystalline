# L0 — stdlib/ref
Hash do Código: f69813c4

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/ref.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/ref.rs:23` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own only native_ref's construction and validation. Require a nonempty first positional Str label name and emit Content::Ref with the name and optional explicit Content supplement. Omitted supplement remains None, allowing the referenced element's default; reject non-string names and non-content supplements with the existing contextual diagnostics. Preserve form: "normal" | "page", default Normal, rejecting other strings. Explicit supplement may suppress or override the page supplement. Numeric resolution, introspection, numbering, render defaults and legacy fallbacks belong to the layout/reference owners, not this constructor; preserve their received carrier without doing those operations here.

Contract/code discrepancy: the current native also accepts Value::Label names and Str/None supplements, and does not enforce a closed leftover-argument policy. These observed extensions are not authorization to broaden the original constructor contract. Preserve code during this sanitation and resolve the discrepancy separately before any implementation change.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Diagnostic catalog migration (ADR-0133)

Batch `batch4`: the errors of `ref()` are keyed (`ExpectedFound`, `Expected`, `MissingArgument`, with the vanilla hint `TryLabelFunction` for an empty string). The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Invalid values at evaluation (2026-12-11)

**Measurement.** Base `bdda106e1` (clean tree; release binary equivalent to it, SHA-256 `ce26244fedc02976432a7ddcfa1687f5ba4a7137ffd57ea5c0b1322414fd88d8`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-11, comparing acceptance, message, hints and position. `ref("name")` was accepted as a label name; the target of the language is a label (`lab/typst-original/crates/typst-library/src/model/reference.rs`).

**Decided behavior.** This section replaces the string target described above: the target of `ref(..)` is a label, and any other value is `expected_label_diags` at the value.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of invalid values at evaluation; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

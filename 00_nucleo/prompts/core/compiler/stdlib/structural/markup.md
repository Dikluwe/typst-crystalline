# L0 — stdlib/structural/markup
Hash do Código: 3e4fa7ca

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/raw-field-presence.toml sha256:93054c60b918734522155fc8d1140982c656478ffccbc1ce55b14911309e1a5c

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/structural/markup.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/structural/markup.rs:28`, `01_core/src/compiler/stdlib/structural/markup.rs:54`, `01_core/src/compiler/stdlib/structural/markup.rs:78` identifies the current ownership boundary. This inspection is not a new bilateral parity measurement or proof of upstream intent. Historical decision evidence retains its original snapshot qualifications in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own strong/emph/raw/link construction and validation, not show matching or layout. strong/emph wrap Content|Str with Bold(true)/Italic(true). raw accepts only Str, optional lang and block, and emits Content::Raw; never coerce Content to raw text. link requires a nonempty Str URL and optional Content body, defaulting the body to the URL text, with no named arguments. Preserve the existing exact diagnostics, lang/block casts/defaults and pure execution without Engine/I/O.

The original requirement that all these natives support no-argument show-selector sentinels remains a contract obligation. Code discrepancy: strong/emph/raw produce empty content on no arguments, but native_link rejects the missing URL at `01_core/src/compiler/stdlib/structural/markup.rs:164`. Do not silently weaken that requirement or change the code during sanitation; function-valued show selection is not proof that no-argument native calls satisfy it.

## Acceptance

Preserve the specified syntax, semantics, morphology, errors/hints/spans, defaults and public identities, with no productive-code change. Preserve pinned shared claims and the exclusive owner boundary under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130. Historical evidence does not establish parity against a newer snapshot.

## Ratified Raw lexical presence

### Evidence before decision

content-serialization-2026-10-14/{before,raw-controls}/results.json.gz records
HEAD `06848cdcb5450f2c555626bf116bc7acd82bd82b`, working tree, UTC, sources/binaries
and historical pin `9f2b6e8715237cb086899a42873660fe744622e8`.
RawElem raw.rs:21–25 loses omission; native_raw markup.rs:78–136 collapses absent/
false/none. Fields, equality and encoders distinguish those states at the pin.
This is semantics/morphology, not Rust mechanics.

### Exclusive responsibility and acceptance

native_raw marks block when lexical Bool and lang whenever the argument is
present, including none. Legacy block:none remains omitted; preserve legacy
casts/diagnostics/arity. Approved manifest:
`b799576490d06bb6fde27c32c78572b63e1279b599d4684629fe4484bc4e0a45`,
receipt `lab/history/construction/records/00_nucleo/materialization/raw-presenca-2026-10-14/approval-receipt.json`.
This completes only Raw's formerly incomplete presence contract and supersedes
no-mask clauses. Preserve other contracts; add no phase/default/render behavior.
Validate RED→GREEN tests, suite, build and lineage.

## Layout family package

`raw` accepts `tab-size` (non-negative integer), `align` (horizontal alignment) and `theme` (`none` or `auto`; theme files are I/O and fail explicitly). Unlike the pinned reference, a `tab-size` given to the constructor applies: the reference reads only `set raw`, a proven defect that is not reproduced.

Approved on 2026-11-26 (“Aprovo A–E”): `00_nucleo/diagnostics/layout-package-2026-11-26.pt-BR.md`.

## Diagnostic catalog migration (ADR-0133)

Batch `batch3` (ADR-0133): the diagnostics of this unit are keyed messages (`NumberMustBeAtLeastZero`, `ThemeFilesUnsupported`, `UrlMustNotBeEmpty`, `MissingArgument`, `UnexpectedNamedArgument`, `ExpectedFound`), with typed arguments; the English text of each key is the language's text, confirmed against the pinned vanilla, and the invented Portuguese messages were replaced. The unit no longer builds message text. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Figure, counter and introspection parity (2026-12-07)

Measurement and the full section list are recorded in `00_nucleo/prompts/core/compiler/eval/rules/apply.md` (same section). Vanilla casts `none` to empty content for content parameters (`lab/typst-original/crates/typst-library/src/foundations/value.rs:191–193`); probe `#strong(none)#emph(none)x` renders `x` in vanilla and failed at base with `expected content, found none` (`01_core/src/compiler/stdlib/structural/markup.rs:41`, `:61`), which stopped `model/figure.typ` `figure-theorem`. What must hold: `strong(none)` and `emph(none)` produce the element with an empty body; other arguments keep their casts and errors. This extends the sentence “strong/emph wrap Content|Str with Bold(true)/Italic(true).” to Content|Str|none. RED-first test: `strong_and_emph_accept_none_as_empty_content`.

Provenance: base commit `c68510984` (clean tree), release product binary SHA-256 `a64b315aed05de23a6cd7cace4eac80b66822103df4c69849fb222efb5595c74`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `lab/typst-original/tests/suite/**/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of figure fields, counters and introspection without a further pipeline phase change.

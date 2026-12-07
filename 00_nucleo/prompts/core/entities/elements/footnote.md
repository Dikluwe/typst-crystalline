# Prompt L0 — `entities/elements/footnote` — `FootnoteElem`
Hash do Código: e3faf10b

**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/elements/footnote.rs`

## Evidence and scope

Historical upstream `e0e8ca4d`, `footnote.rs:224-231`, associates a footnote
with a counter location. Its Element counter key differs intentionally from
the crystalline string key. At `footnote.rs:114-124,174-178`, a reference
footnote reuses a number: `(!is_ref).then(Step)` excludes a new counter step.
The 2026-08-13 observation at HEAD `4f64e4e69` (working tree containing only
L0 edits) used that upstream: `A#footnote[Um] <fn> B#footnote(<fn>) C#footnote[Dois]`
yielded A1 B1 C2 and entries 1 Um / 2 Dois; the local result was
`footnote() espera content ou string, recebeu label`. This is historical
language evidence, not certification of the current pin.

## Contract

`Footnote` carries `body: Content` and `numbering: Option<EcoString>` and derives
Debug/Clone/PartialEq/Hash. `Content::Footnote` holds Arc. Preserve
`footnote(body)` with numbering None and `footnote_with_numbering(body, numbering)`.
The native constructor accepts numbering; marker formatting remains separately
owned. `plain_text` delegates to body; `is_empty` remains false because the marker
is visible even when body is empty. Both content/text maps recurse into body and
preserve numbering. Preserve derived field-sensitive equality/hash; the original
body-only equality summary does not authorize dropping numbering.

The locatable payload is `Some(Footnote { counter_update: Step })` and the flat
`"footnote"` counter advances once, without a caption/numbering gate.
`counter(footnote)` resolves this counter. This supersedes the original
marker-only scope. Default `get_field` and `element_kind` behavior remains;
locatability does not itself introduce a new kind result.

## Acceptance and unresolved work

Preserve constructors, traversal, payload, counter step and derived equality.
Label arguments/reference footnotes remain an explicit language gap, requiring
a separately approved public contract; their historical counter exception is
not implemented by this editorial consolidation. Numbering acceptance alone
must not be reported as marker-formatting closure.

## Historical record

The original specification and its construction chronology are preserved in
`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/entities/elements/footnote.md`. Historical observations are not a new parity certification.

## Footnote reference and numbering parity (2026-12-07)

**Measurement.** Vanilla's footnote body is `FootnoteBody` = `Content | Label` and its numbering is `Numbering` = pattern | function (`lab/typst-original/crates/typst-library/src/model/footnote.rs:81`, `:86`, `:185–197`). A label body references another footnote: its marker displays the counter of the declaring footnote with the referencing note's own numbering, it steps no counter (`:175–179`) and the flow lays out no entry for it (`crates/typst-layout/src/flow/compose.rs:636`); `declaration_location` reports `referenced element should be a footnote` and `footnote cannot reference itself`, and a missing or repeated label reports the label query error (`footnote.rs:157–170`). A numbering function is applied through `counter.display_at` with the declaring location as context, for the marker and for the entry (`:150`, `:323`). At base `72ca50f2c`, `native_footnote` accepted only a content or string body and a string numbering (`01_core/src/compiler/stdlib/structural/footnote.rs:36–41`, `:48–57` at base), so `layout/flow/footnote.typ` `footnote-ref-call` and `footnote-self-ref` and `pdftags/footnote.typ` `footnote-tags-ref-to-other-footnote` failed only in Tekt with `expected content or label, found label`, and `pdftags/link.typ` `issue-7301-link-tags-empty-link-body-footnote` failed with `expected string or function, found function`; `set footnote(numbering: f)` warned that it had no effect (`01_core/src/compiler/eval/rules/set.rs:207–210` at base). Classification: the accepted body and numbering, the counter, the marker text, the entries and the errors are language semantics. Applying the numbering function in the existing runtime introspection post-pass, as equation numbering functions already are, is mechanics and changes no pipeline phase.

**Decided behavior.** `FootnoteElem` (`01_core/src/entities/elements/footnote.rs:21–25`) carries `body: Content`, `numbering: Option<Numbering>` (pattern or function) and `reference: Option<Label>`; a reference footnote has an empty body. Both maps preserve numbering and reference. The payload is `Footnote { counter_update }` with `Some(Step)` for a declaring note and `None` for a reference (`:60–67`). This replaces, in “Contract”, the sentence “`Footnote` carries `body: Content` and `numbering: Option<EcoString>` and derives Debug/Clone/PartialEq/Hash.” with: `Footnote` carries `body: Content`, `numbering: Option<Numbering>` and `reference: Option<Label>` and derives Debug/Clone/PartialEq/Hash; the sentence “The locatable payload is `Some(Footnote { counter_update: Step })` and the flat `"footnote"` counter advances once, without a caption/numbering gate.” now applies to declaring notes only; and the gap “Label arguments/reference footnotes remain an explicit language gap” is closed. RED-first test: `reference_footnotes_do_not_step_the_counter`.

**Package results.** Verified with the standard preamble on the final release binary: `footnote-ref-call` and `issue-7301-link-tags-empty-link-body-footnote` now compile, with vanilla's markers (`1111` and an entry `1 Hi`; an empty marker and the entry `asdf`); `footnote-tags-ref-to-other-footnote` compiles (vanilla rejects it only for PDF/UA-1 `missing document title`); `footnote-self-ref` reports vanilla's `footnote cannot reference itself`. Measured residuals outside this package: the footnote errors carry no source span, as label errors of `link` already do; spaces before a call and the extra pages of footnotes on `height: auto` pages are unchanged from base (`footnote-ref` already had them); a numbering function that reads `here().position()` sees no converged position (vanilla `true`, Tekt `false`); `repr` of a footnote is unchanged.

Provenance: base commit `72ca50f2c` (clean tree), release product binary SHA-256 `e1b7c5a3778d3b727e22c1e326871392cb37bc89330700e4b2be4b6d02915474`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `layout/flow/*.typ`, `model/*.typ`, `pdftags/*.typ` and `introspection/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of footnote references and numbering functions without a pipeline phase change.

# L0 — compiler/introspect/from_tags/displays
Hash do Código: 75ec8f74

## Ownership and evidence

Layer L1. Exclusive productive consumer: `01_core/src/compiler/introspect/from_tags/displays.rs`. The original logic was in `01_core/src/compiler/introspect/from_tags.rs:288-461` at HEAD `4e2a321ce`, clean tree, 2026-09-30 23:49:20 UTC. This is internal extraction; inspection is neither new parity evidence nor a performance measurement.

## Contract

Own state and counter display realization after update passes. Preserve callback argument shape, defensive conversion/error behavior and typed location-indexed storage. Preserve public contracts, pipeline phase, defaults, compatibility, static dispatch and L1 purity.

## Acceptance

L1 tests, `cargo build` and `crystalline-lint .` must pass. Do not infer performance gains.


## Ratified State reads at display demand

### Evidence before decision

HEAD `b1b486f3d42431f8ea360bc5712637ee1e3d4f6c`, uncommitted working tree;
before.json.gz and final-freeze.json.gz under
`lab/results/construction/diagnostics/lote-a1-callbacks-reflexao-seletores-2026-10-17`
preserve UTC/status/diffstat/sources. state-counterproof.json.gz records bilateral
RED: readers initialized to 1/10 with the same key require 2/11 after +1; an
unread callback never executes; reused updates execute per occurrence. Pin:
`bd5ebec285505889e8ff1d4f68804ab147a699f3`; upstream
introspection/state.rs:226–245,419–455,477–520. The reader's init starts the
sequence; document order, not the Location integer, orders it. The measured
method treats Func as Set and eager postprocessing loses that semantics. These
are language values/errors, not Rust equality or a mandated algorithm.
The earlier State proposal was withdrawn; the owner ratified the object-reader
runtime gate in that session. Review:
`lab/history/construction/records/00_nucleo/materialization/state-reader-runtime-2026-10-17/review.md`,
SHA-256 `6d6a176b8e27cc53c38fe6650c03c217448059f4e7287fd8848fe54e80247fa4`.

### Exclusive responsibility and partial supersession

Legacy State display demands action resolution with Engine at its own point.
The outer display callback and defensive coercions retain previous behavior.
Add an internal fallible helper to propagate demanded-update errors; public
apply_state_displays retains unit return and defensive behavior for explicit
callers. Runtime/fixpoint use the internal helper without executing undemanded
State callbacks. Counter display and its contracts remain unchanged. This
supersedes only the historical State phase.

### Acceptance and boundaries

The object-reader gate is ratified for its five signatures and read phase.
L0 first, functional RED before code; GREEN against the stated pin for language
and independent controls for Tekt extensions. Do not broaden other public
contracts. Validate build/workspace/doctests, strict Clippy/Rustdoc, fmt,
V1/V5/V15/V26 and reverse lineage; no increase in V16. Limits:
MemoryMax 12 GiB/High 8 GiB/swap0/jobs1; heavy tasks sequentially. Measure consumption
without inferring global benefit from representation alone.

## Footnote reference and numbering parity (2026-12-07)

**Measurement.** Vanilla's footnote body is `FootnoteBody` = `Content | Label` and its numbering is `Numbering` = pattern | function (`lab/typst-original/crates/typst-library/src/model/footnote.rs:81`, `:86`, `:185–197`). A label body references another footnote: its marker displays the counter of the declaring footnote with the referencing note's own numbering, it steps no counter (`:175–179`) and the flow lays out no entry for it (`crates/typst-layout/src/flow/compose.rs:636`); `declaration_location` reports `referenced element should be a footnote` and `footnote cannot reference itself`, and a missing or repeated label reports the label query error (`footnote.rs:157–170`). A numbering function is applied through `counter.display_at` with the declaring location as context, for the marker and for the entry (`:150`, `:323`). At base `72ca50f2c`, `native_footnote` accepted only a content or string body and a string numbering (`01_core/src/compiler/stdlib/structural/footnote.rs:36–41`, `:48–57` at base), so `layout/flow/footnote.typ` `footnote-ref-call` and `footnote-self-ref` and `pdftags/footnote.typ` `footnote-tags-ref-to-other-footnote` failed only in Tekt with `expected content or label, found label`, and `pdftags/link.typ` `issue-7301-link-tags-empty-link-body-footnote` failed with `expected string or function, found function`; `set footnote(numbering: f)` warned that it had no effect (`01_core/src/compiler/eval/rules/set.rs:207–210` at base). Classification: the accepted body and numbering, the counter, the marker text, the entries and the errors are language semantics. Applying the numbering function in the existing runtime introspection post-pass, as equation numbering functions already are, is mechanics and changes no pipeline phase.

**Decided behavior.** `apply_footnote_numberings` (`01_core/src/compiler/introspect/from_tags/displays.rs:198`) visits every Footnote whose introspected numbering is a function. It resolves the declaring footnote by following label bodies (`footnote_declaration`, `:246`: unique label, a footnote target, no cycle; otherwise it leaves the note to layout's diagnostics). It then calls the function with the counter numbers at the declaring Location, inside a known context whose location is that declaration, as `counter.display(at:)` does. Errors propagate. The displayed value becomes content and is stored in the existing `counter_displays` store under the footnote counter key and the note's own Location. A labelled declaring note also records the display's text as its resolved label. RED-first test (in `from_tags.rs`): `footnote_numbering_functions_display_the_declaration_counter`.

**Package results.** Verified with the standard preamble on the final release binary: `footnote-ref-call` and `issue-7301-link-tags-empty-link-body-footnote` now compile, with vanilla's markers (`1111` and an entry `1 Hi`; an empty marker and the entry `asdf`); `footnote-tags-ref-to-other-footnote` compiles (vanilla rejects it only for PDF/UA-1 `missing document title`); `footnote-self-ref` reports vanilla's `footnote cannot reference itself`. Measured residuals outside this package: the footnote errors carry no source span, as label errors of `link` already do; spaces before a call and the extra pages of footnotes on `height: auto` pages are unchanged from base (`footnote-ref` already had them); a numbering function that reads `here().position()` sees no converged position (vanilla `true`, Tekt `false`); `repr` of a footnote is unchanged.

Provenance: base commit `72ca50f2c` (clean tree), release product binary SHA-256 `e1b7c5a3778d3b727e22c1e326871392cb37bc89330700e4b2be4b6d02915474`; after: uncommitted working tree of this package (files listed by `git diff HEAD --stat`), release binary built from this sealed tree (its SHA-256 is recorded in the package report); pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a`, SHA-256 `e36333ee02be2066646ad632996d92468af9a60b834c6e518ce00ccf3221bb3b`. Every section of `layout/flow/*.typ`, `model/*.typ`, `pdftags/*.typ` and `introspection/*.typ` ran with the standard preamble from a scratch directory under `lab/typst-original/tests`, removed afterwards.

Approved on 2026-12-07 (“Sim, continuar”): vanilla-parity correction of footnote references and numbering functions without a pipeline phase change.

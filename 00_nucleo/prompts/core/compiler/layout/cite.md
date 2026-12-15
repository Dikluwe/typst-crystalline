# L0 — cite
Hash do Código: e6603ee6

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/element-form-b.toml sha256:7510f3bba27256221d4447db608839af562ac71b4eacc0c042f693b531a95184
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/cite.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

The current consumer implements the operations specified below at `01_core/src/compiler/layout/cite.rs:25`.

Source inspection establishes current behavior and mechanical ownership; it is not a new bilateral parity measurement or evidence of upstream intent. Observable text, morphology, geometry and errors remain language-level obligations; buffer layout and traversal structure are implementation mechanics. Historical probes and their snapshot-specific qualifications are recorded in `lab/results/construction/diagnostics/sanitization-layout-history.md`. The former reference `9f2b6e8715237cb086899a42873660fe744622e8` and older vanilla pins are historical snapshots. They do not certify later snapshots. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for a new comparison.

## Ownership and contract

This prompt owns only the named consumer. State storage and general coordination remain in `00_nucleo/prompts/core/compiler/layout/mod.md`; the contract below defines this unit's operations, not ownership of that hub.

Use cached CSL Content for the requested citation form/key when available, then render any supplement. Otherwise retain the local style/form fallbacks: numeric citation-order number, bibliography-order fallback or key; prose/author/year use the stored entry fields where available. Preserve consecutive numeric Normal `ibid.` and previously cited non-consecutive `op. cit.` handling and the causal last/previously-cited-key updates. Render supplements on every applicable branch. This unit does not own bibliography ordering or CSL cache construction.

## Acceptance and limits

Preserve the unit's current rendered content, morphology, causal positions/pages, styles and diagnostics, including the explicitly documented limits. Follow the existing static descendant interface without altering public signatures, defaults, compatibility or pipeline phase. This documentation does not authorize implementation of unresolved proposals.

## Source-planned citation supplement

### Evidence before decision

At the approved physical-page implementation baseline, cite.rs:43, :75, :101
and :159 render the actual rich supplement with ordinary layout_content; the
CSL cache and local fallback text use that same generic call but are generated
content, not source child packets. The exact source and L0 bytes before this
amendment are retained in
lab/results/set-page-header-implementation-2026-10-21/agents/realization/citation-routing/before.json.
The approved five-facade package and physical-page Nucleus require the actual
selected source child to retain its typed plan edge without assigning source
identity to generated citation text. This is source-routing mechanics, not a new
citation syntax, numbering rule, callback or target.

### Exclusive routing contract

In every existing cached, ibid., op. cit. and local fallback branch, render the
actual supplement through layout_planned_child(CitationSupplement, supplement).
Keep the current style chain and citation-state update order. Cached CSL Content
and generated fallback/prefix strings remain unplanned. An ordinary Cite root
uses its own source edge; an actual bibliography-selected raw Ref uses the
conditional CitationSupplement edge under that Ref packet. A merely prospective
bibliography candidate does not authorize traversal or query membership.

Legacy rendering with no planned cursor preserves ordinary behavior through the
private adapter. Preserve all forms, style and empty-supplement precedence,
public signatures, errors, geometry and language morphology. Require actual
bibliography/non-bibliography controls and causal source supplement membership
with no generic Ref-field traversal or layout callback.

## Generated citation output without occurrences (2026-12-11)

The measurement and the cause are in `00_nucleo/prompts/core/compiler/layout/mod.md` (same section). Cached CSL Content, which can hold `Emph`, `Strong`, `Underline` or `Link`, is laid out through `layout_unindexed`, because introspection never sees it: it takes no location step and records no position. The supplement is a source child and keeps its `CitationSupplement` edge outside that operation. The text-only local fallbacks hold no locatable element and are unchanged.

**Supplement position.** Measured with the same binaries and files: `@knuth[p. 3]` renders `[1, p. 3]` in vanilla, while this unit painted the supplement after the cached citation, `[1]p. 3`. Vanilla passes the supplement to the CSL style as a transparent locator (`lab/typst-original/crates/typst-library/src/model/bibliography.rs:1163-1170`, `:1439`), so the style decides the separator and the place inside its delimiters. When `citation_locators` gives the generated content around the locator for the form and key (`00_nucleo/prompts/core/compiler/layout/bib_csl.md`, same section), this unit lays out the content before it through `layout_unindexed`, then the supplement through its `CitationSupplement` edge, then the content after it through `layout_unindexed`. When the style prints no locator, the former order stays.

**Limit.** A style without a locator for the form (`nature`, or the Author and Year forms) drops the supplement in vanilla; here it still follows the citation, as before this correction.

Approved on 2026-12-11 (“Sim, commitar”).

## Citations without a bibliography entry (2026-12-14)

**Measurement.** Vanilla refuses every shown citation that no bibliography covers. `prepare_cite_group` (`lab/typst-original/crates/typst-library/src/model/bibliography.rs:930-975`) calls `uncovered_citation` (`:1680-1704`), which reports at the citation's span "the document does not contain a bibliography" when the document has none, and otherwise "citation key `KEY` is not present in the bibliography" (one bibliography) or "… in any bibliography" (more than one). The check belongs to the shown citation group, so a citation that is only stored, or that a `show cite` rule replaces, is not refused. Probes with the pinned vanilla `lab/typst-original/target/release/typst` (2026-12-14, `compile -f pdf`): `#cite(<something>)`, `= A <x>` then `#cite(<x>)`, a cite inside `box`, `hide`, `footnote` and a page header, `#show cite: it => it` before a cite, and `#context query(cite).len()` before a cite are refused at the `cite(..)` call; `#cite(<nokey>)` with a bibliography holding only `netwok` reports the missing key; `#let c = cite(<x>)` alone, `#show cite: it => [X]` before a cite and two bibliographies holding the key compile. Crystalline accepted every refused case (upstream `model/cite.typ:cite-no-bib`). Provenance: base commit `f8e2f0d9b` (clean tree); crystalline release binary `/dev/shm/typst-p`, SHA-256 `4646b690f1c3a3a9e4e3c0cbfe86bf2f8610fc2f4ba946908bce629d0b85a020`, built from the tree of that commit before its reseal (only hash headers and L0 text differ).

**What must hold.** Before any rendering, `layout` reports at `layouter.current_source_span` (through `report_once`) `CiteWithoutBibliography` when the introspector holds no bibliography element, and otherwise, when no bibliography entry has the key, `CiteKeyNotInBibliography` (one bibliography) or `CiteKeyNotInAnyBibliography` (more than one), with the key as argument. Layout then continues through the current branches: the error ends the compilation, and a page-running pass whose introspector does not yet hold the bibliography keeps traversing the supplement (returning early broke `show_cite_rules_keep_contexts_and_references_in_the_supplement`, a reference to a covered key inside the supplement of a numbered-page document). A citation with a covered key keeps every current branch. The bibliography `target` selection of vanilla is not modelled; a key present in any bibliography counts as covered. A citation shown through a `show cite` rule that returns it reports at the rule's returned expression rather than at the `cite(..)` call (retained span divergence).

**After.** Uncommitted working tree on base `f8e2f0d9b` with the 14 files of this package (`git diff --cached --stat`), validated in the CI form (13 steps) at 20:32 on 2026-12-14; release binary `/dev/shm/typst-p`, SHA-256 `5577f54cb7c59442a093261eaaa547f15bcb7485db5eb168da70bd4ce61a4720`. Probes (26 documents, `compile -f pdf`, same vanilla): 23 agree in errors and positions. The three differences: the `show cite: it => it` position stated above; `$#cite(<a>)$` without a bibliography is still accepted, because a citation inside an equation is not laid out by this unit (limit); and the position of the missing `bibliography` file, which differs before this package. Upstream suite (3,829 sections, standard preamble): `tekt-accepts` 22 → 21; only `cite-no-bib` changed (now both refuse, with the same message). `eval-path-resolve-relative` changed message in both runs because of a race in the scratch runner (the `eval` section creates and removes `eval.typ` in the shared directory); compiled alone with an `eval.typ` beside it, both binaries accept it.

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of citations without a bibliography entry; reviewed and approved by the user on 2026-12-15 (“Sim, aprovo”).

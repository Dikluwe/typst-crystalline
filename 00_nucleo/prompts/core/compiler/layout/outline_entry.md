# L0 — outline entry
Hash do Código: 2df23fec

Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/layout/coordinates.toml sha256:3921c80230cfcc66a807429fbf8bc07ee090bae4988c351b6524023038bab84b
- 00_nucleo/prompts/_nuclei/layout/physical-page-occurrences.toml sha256:b33f2e3c6238da01aa48783aecee6a8b6153b4f36ddcdc23edfe78434bae5b42

**Layer:** L1
**Exclusive consumer:** `01_core/src/compiler/layout/outline_entry.rs`
**Architecture:** ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129, ADR-0130.

## Evidence before specification

The current consumer implements the operations specified below at `01_core/src/compiler/layout/outline_entry.rs:10`, `01_core/src/compiler/layout/outline_entry.rs:24`.

Source inspection establishes current behavior and mechanical ownership; it is not a new bilateral parity measurement or evidence of upstream intent. Observable text, morphology, geometry and errors remain language-level obligations; buffer layout and traversal structure are implementation mechanics. Historical probes and their snapshot-specific qualifications are recorded in `lab/results/construction/diagnostics/sanitization-layout-history.md`. The former reference `9f2b6e8715237cb086899a42873660fe744622e8` and older vanilla pins are historical snapshots. They do not certify later snapshots. The October reference was `bd5ebec285505889e8ff1d4f68804ab147a699f3`. Read `lab/parity/vanilla.json` for a new comparison.

## Ownership and contract

This prompt owns only the named consumer. State storage and general coordination remain in `00_nucleo/prompts/core/compiler/layout/mod.md`; the contract below defines this unit's operations, not ownership of that hub.

Dispatch `elem.body()` only when it returns `Ok`; ignore `Err` as the current consumer does. Do not synthesize an outline, prefix, filler or destination link. Outline construction belongs to `00_nucleo/prompts/core/compiler/layout/outline.md`.

## Acceptance and limits

Preserve the unit's current rendered content, morphology, causal positions/pages, styles and diagnostics, including the explicitly documented limits. Follow the existing static descendant interface without altering public signatures, defaults, compatibility or pipeline phase. This documentation does not authorize implementation of unresolved proposals.


## Planned source-child transport

The approved physical-page protocol is recorded in `lab/results/set-page-header-2026-10-21/review.md`; baseline source/owner evidence and actual semantic RED are preserved in `lab/results/set-page-header-implementation-2026-10-21/`. This consumer already dispatches the source child named below; ordinary layout_content intentionally isolates generated content and therefore cannot transport its source packet.

In a planned pass, descend by OutlineEntryBody when the existing body() succeeds. Preserve one actual source occurrence, its source authority and inherited deferred anchor. Known generated render output remains unplanned and cannot acquire source membership. Measurements and repeated visual copies do not execute or admit the source again. Preserve all existing geometry, wrappers, diagnostics, cache behavior, zero-render cases and unplanned entrypoints. No new public API/default or phase is authorized here.

## Shown entries need a located element (2026-12-14)

**Measurement.** Base `origin/Tekt` at `8217ee554` (clean tree), release product binary SHA-256 `afe45dfb64b73aae209755b029f031fa23597e35194ba6bdbbc69352d3042861`, pinned vanilla from `lab/parity/vanilla.json`. `#outline.entry(1, [Hello])` and `#outline.entry(1, heading[Hello])` compile in crystalline (the second prints its body); vanilla refuses them. The same holds for a figure and a block equation. In the pinned upstream suite, `issue-2530-outline-entry-panic-text` and `issue-2530-outline-entry-panic-heading` are accepted only by crystalline.

**Vanilla source (language).** The default show rule of `outline.entry` (`typst-layout/src/rules.rs:428-435`) calls `prefix`, `body` and `page`. `prefix` first requires an outlinable element (`typst-library/src/model/outline.rs:627`, error `cannot outline {name}` at the entry span, `:735-739`); `page` requires the element's location (`:669`, `:743-753`): an outlinable element without one gives `{name} must have a location` with the hint `try using a show rule to customize the outline.entry instead`. The outlinable elements are heading, figure and equation (`heading.rs:347`, `figure.rs:476`, `equation.rs:252`). A user show rule on `outline.entry` replaces the default rule, so no error occurs then.

**What must hold.** When layout reaches an outline entry (the default rule, no user rule replaced it) whose element has no location — the constructor recorded none and the element is not located content — the entry produces nothing and reports, at the entry's source span: `CannotOutline(name)` when the element is not a heading, figure or equation, otherwise `ElementMustHaveLocation(name)` with the hint `TryShowRuleOutlineEntry`. Entries realized by `outline()` and entries built from `it.element` carry the location and keep their behaviour.

**After.** Uncommitted working tree of this package on top of `8217ee554`, release product binary SHA-256 `3c65eb9622e27c66ba6e14f4b70f93fab06c5047795cf2c7aa2f37c2ac830747`. Of 15 probes (the refused entries over text, heading, figure, equation and footnote, and the accepted outlines, replaced entries and entries kept as values), 12 agree with the pinned vanilla in acceptance, message, hint, position and text; before, the five refused entries were accepted. In the pinned upstream suite (3,829 sections) the three sections above left the class accepted only by crystalline, from 32 to 29; no other section changed class.

**Limits.** An outline entry shown outside an outline from a located element (`#context outline.entry(1, query(heading).first())`, `#show heading: it => outline.entry(1, it)`) is refused by vanilla with `must be called within the context of an outline`; crystalline still prints it. A footnote entry over a located note is still not drawn. HTML export is not covered by this section.

Approved on 2026-12-14 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of shown entries without a location; reviewed and approved by the user on 2026-12-14 (“Sim, aprovo”).

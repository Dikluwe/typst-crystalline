# L0 — stdlib/structural/bibliography
Hash do Código: 5166513d

Layer: L1
Exclusive consumer: `01_core/src/compiler/stdlib/structural/bibliography.rs`

## Evidence and classification

`01_core/src/compiler/stdlib/structural/bibliography.rs:48`, `01_core/src/compiler/stdlib/structural/bibliography.rs:266`, `01_core/src/compiler/stdlib/structural/bibliography.rs:381` identifies the ownership boundary. Inspection is not new bilateral parity evidence or upstream intent. Historical evidence retains its original provenance in `lab/results/construction/diagnostics/sanitization-parser-stdlib-history.md`.

## Contract and ownership

Own bibliography/cite construction, entry extraction and strict citation-form/style parsing. bibliography accepts pre-parsed Array<Dict> entries or Path|Str loaded through the owning eval bibliography helper; Path identity goes directly to World::read_path, while Str resolves relative to the caller before reading through the same helper. No direct file I/O or local BibTeX parser; injected World access through the loader is not a filesystem dependency of this unit. Preserve cross-file rooted identity.

bibliography preserves title/style/locale and registers the same entries. Omitted style defaults to "ieee"; explicit Str selects it, explicit none disables it. Do not promote the textual style parameter to Path without a separately specified contract. cite accepts key and optional supplement/form/style, resolving only registered entries. Form/style matching is strict and case-sensitive; Auto/None becomes None, "prose" is valid but "Prose" is not. Preserve existing casts, diagnostics and entry semantics; loading/parsing and CSL/rendering remain with their owners.

## Acceptance

Preserve syntax, semantics, morphology, diagnostics/hints/spans, bindings, defaults and identities. No productive code or compatibility change is authorized by this sanitation. Preserve pinned shared claims and exclusive ownership under ADR-0107, ADR-0108, ADR-0109, ADR-0127, ADR-0129 and ADR-0130.

## Explicit optional locale extension

### Evidence before decision

At baseline HEAD `91ea6ee911`, `compiler/stdlib/structural/bibliography.rs:331-335`
retains Str locale and projects None or every other Value to absent locale.
The current pinned upstream BibliographyElem in
`lab/typst-original/crates/typst-library/src/model/bibliography.rs:143-224`
has no locale argument; text language/region supplies its locale at lines
1098-1108. The bilateral `lab/results/v16-corrections-2026-10-19/batch-f/agents/adapters/baseline.json`
confirms valid-source calls with supplied locale reject it as unexpected upstream,
and missing-source errors precede locale rejection. Tekt's existing locale surface
is therefore an extension, not a vanilla wrong-type cast to invent.

### Contract and acceptance

Keep this extension's current behavior explicitly: absent locale and every
non-Str Value produce None; any Str is retained verbatim without validation or
normalization. Enumerate the present Value variants exhaustively so future types
require a new decision. Preserve source loading/parsing before locale projection
and style resolution afterward, including failures and registration. Preserve
pre-parsed entries, rooted paths, title, default ieee and explicit style none.
Do not remove this extension or add validation in a V16 repair. Tests cover omitted,
None, valid/invalid-looking strings, Bool/Int/Content and collection-valued locale,
and source/style error precedence. A disposable new Value must produce E0004 at
this decision. ADR-0127 continuous flow applies to nominal coverage only.

## Diagnostic catalog migration (ADR-0133)

A path read error comes from `read_path_value` as a keyed diagnostic (`ExpectedFound` or `External`); this owner only places it at the call span. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch3` (ADR-0133): the diagnostics of this unit are keyed messages (`NumberMustBeAtLeastZero`, `StringMustNotBeEmpty`, `UnknownStyle`, `MissingArgument`, `UnexpectedNamedArgument`, `ExpectedFound`, `Expected`), with typed arguments; the English text of each key is the language's text, confirmed against the pinned vanilla, and the invented Portuguese messages were replaced. The unit no longer builds message text. The test doubles of this owner follow the new `FileError::NotFound(path)` and keyed `World` signatures of ADR-0133; no production message of this owner changed. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Vanilla `typst-library/src/model/bibliography.rs:169` declares `full: bool`, and lines 1103-1112 add every entry to the rendered list when it is true; lines 450-506 decode a bytes source by trying YAML, then non-empty BibLaTeX, and otherwise report the format whose `:`/`{` count dominates; lines 571-584 load a CSL style from bytes. Base crystalline rejected `full` (`stdlib/structural/bibliography.rs:305`) and bytes (`:331`, message `expected path, string, bytes, or array, found bytes`). Measured on 2026-12-08 with the section preamble of the upstream suite, base binary from HEAD `bb216ad38` and the candidate from the uncommitted working tree on that HEAD, against the pinned vanilla `lab/typst-original/target/release/typst`.

bibliography accepts `full: bool` (`ExpectedFound(boolean, ..)` otherwise). The current renderer already lists every loaded entry, which is the `full: true` behaviour; restricting the list to cited entries for `full: false` remains an existing divergence outside this package. A bytes source is decoded as UTF-8 and parsed by the owning eval helper (`parse_bibliography_data`); a bytes `style` is parsed as CSL by the same owner and registered for the element, whose textual style becomes the opaque `bytes:<hash>` so different style bytes keep distinct registry keys. This extends "explicit Str selects it": Str still selects a named/path style, bytes select inline CSL.

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Invalid values at evaluation (2026-12-11)

**Measurement.** Base `bdda106e1` (clean tree; release binary equivalent to it, SHA-256 `ce26244fedc02976432a7ddcfa1687f5ba4a7137ffd57ea5c0b1322414fd88d8`) against the pinned vanilla `a6dcd82927b2a44bb089bc9151e29566e84e7d5a` (`lab/parity/vanilla.json`), 2026-12-11, comparing acceptance, message, hints and position. `cite("key")` was accepted and `cite(<key>)` was refused with “expected label, found label”: the reverse of the language, whose key is a label (`lab/typst-original/crates/typst-library/src/model/cite.rs`).

**Decided behavior.** The key of `cite(..)` is a label. Any other value, a string included, is `ExpectedFound(label, ..)` at the value, through the shared `expected_label_diags` (`compiler/stdlib/mod.md`). The key is checked before the named arguments. This replaces the string key described above, and `StringMustNotBeEmpty` is no longer produced here.

**Limits.** A citation in a document without a bibliography still shows its key, where the pinned vanilla errs. The suite section `cite-no-bib` was hidden by the wrong cast error and is now accepted.

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of invalid values at evaluation; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

## Cited entries and unnumbered title (2026-12-11)

The measurement is in `00_nucleo/prompts/core/compiler/layout/bibliography.md` (same section, with the measurement).

**What must hold.** The element carries the `full` given in the call as `Some(value)` and None when it is absent. This replaces the sentence of 2026-12-08 that left the restriction to cited entries outside its package. Without a `title` argument the title is the level 1 heading “Bibliography” with `heading.numbering` false in its own styles, so it has no number and takes no counter step under `set heading(numbering: ..)`. `title: none` and an explicit title are unchanged.

**Limit.** An explicit title is still not wrapped in a heading, so it is absent from `outline()` and does not take the heading styles.

Approval: granted by the owner on 2026-12-11, including the new `full` field of `BibliographyElem`.

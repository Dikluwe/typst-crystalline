# L0 — entities/content/construction/references
Hash do Código: ad57480f

**Layer:** L1
**Exclusive consumer:** `01_core/src/entities/content/construction/references.rs`

## Evidence before specification

At clean commit `f7195cdf6` (2026-09-30), the extracted behavior was in
`01_core/src/entities/content/construction.rs:1351-1455,1654-1720`. This establishes the
ownership boundary; it measures neither performance nor new bilateral parity.

## Contract

Reference, outline, bibliography, and citation constructors preserve signatures, payloads, and defaults. Preserve public contracts, default behavior, pipeline phase,
compatibility, purity, and static dispatch.

## Acceptance

The L1 suite, build, and `crystalline-lint` must pass. Separation alone is not
proof of a performance improvement.

## Historical record

The original specification and its construction chronology are preserved in
`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/core/entities/content/construction/references.md`. Historical observations are not a new parity certification.

## Cited entries and unnumbered title (2026-12-11)

The three bibliography constructors keep their signatures and set `full: Some(true)`: their callers supply the entries to list and have no `full` argument. The language function builds the element itself and carries the authored value (`00_nucleo/prompts/core/compiler/stdlib/structural/bibliography.md`, same section).

Approval: granted by the owner on 2026-12-11, including the new `full` field of `BibliographyElem`.

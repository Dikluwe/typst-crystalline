# L0 — compiler/stdlib/tests/bibliography
Hash do Código: 8e741f2a

**Layer:** L1 test-only
**Exclusive consumer:** `01_core/src/compiler/stdlib/tests/bibliography.rs`
**Governance:** ADR-0107, ADR-0129, ADR-0130.

## Contract

Own only the bibliography regression tests and their local fixtures/assertions. Use the private shared support fixtures. Preserve arguments, diagnostic messages, spans and language-level observations. Expectations must be independent of candidate output. Do not implement namespace behavior or transfer production contracts into this test consumer.

## Acceptance

Verify the owned behavior through local tests and its existing integrations.
Preserve public paths and observable results. Ownership, nucleus integrity and
lineage checks must remain valid; no unrelated consumer is authorized by this prompt.

## Diagnostic catalog migration (ADR-0133)

A path read error comes from `read_path_value` as a keyed diagnostic (`ExpectedFound` or `External`); this owner only places it at the call span. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

Batch `batch3` (ADR-0133): the diagnostics reported through this unit are keyed messages, so its tests assert the key and arguments through `described` (or the rendered text where a legacy path still reports text) instead of reading `.message`. Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Spacing, smallcaps and bibliography parity (2026-12-08)

Tests cover `full` (accepted boolean, `ExpectedFound(boolean, integer)` otherwise), an unknown named argument still rejected, and entries plus a CSL style given as bytes. The former expectation that `full` is rejected is replaced (vanilla `bibliography.rs:169` declares it).

Approved on 2026-12-08 (“Sim, continuar”): vanilla-parity correction without a pipeline phase change.

## Invalid values at evaluation (2026-12-11)

**What must hold.** The `cite` tests of this owner pass the key as a label, and a string key, empty or not, is refused (`compiler/stdlib/structural/bibliography.md`, same date, with the measurement).

Approved on 2026-12-11 (“Continue com o próximo pacote de tekt-accepts”): vanilla-parity correction of invalid values at evaluation; reviewed and approved by the user on 2026-12-11 (“Sim, aprovo”).

## Cited entries and unnumbered title (2026-12-11)

The tests assert that `full` reaches the element as given and is None when absent, and that the default title is a heading whose own styles turn the numbering off (`00_nucleo/prompts/core/compiler/layout/bibliography.md` (same section, with the measurement)).

Approval: granted by the owner on 2026-12-11, including the new `full` field of `BibliographyElem`.

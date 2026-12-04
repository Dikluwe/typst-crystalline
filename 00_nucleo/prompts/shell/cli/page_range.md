# L0 — Shell CLI `--pages` argument parsing
Hash do Código: 820c96f2

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/page_range.rs`

## Ownership and boundary

This owner holds `PageRangeArg`, the keyed `ArgumentError` and the `--pages` token grammar. The PDF composition rules that consume the parsed ranges are in `00_nucleo/prompts/shell/cli/pdf_standard.md` and the productive owners. This prompt was split out of `00_nucleo/prompts/shell/cli.md` by the atomization below; the root owner keeps the command tree, parsing, intent dispatch and the clauses that span units. Clauses moved here keep their wording and their evidence.

## Page ranges

Range tokens accept N, A-B, A- and -B, with endpoint whitespace trimmed and positive integer physical indices. A single page is an inclusive equal-bound range; no counter/label remapping occurs. Preserve these parser messages:

| Condition | Message |
| --- | --- |
| Empty token | `page range must not be empty` |
| Literal zero | `page numbers start at one` |
| Invalid endpoint | `not a valid page number` |
| Both endpoints absent | `page range must have start or end` |
| Descending interval | `page range must end at a page after the start` |
| Multiple hyphens | `page range must have a single hyphen` |

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/page_range.rs`, split from `00_nucleo/prompts/shell/cli.md` with no behavior change; `ArgumentError` stays reachable as `typst_shell::cli::ArgumentError`.

Approved on 2026-12-03 (“vamos atomizar o cli”; “Sim, confirmo”): ADR-0109 atomization of the L2 CLI.

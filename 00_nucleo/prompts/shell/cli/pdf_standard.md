# L0 — Shell CLI `--pdf-standard` argument values
Hash do Código: 1db8bec2

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/pdf_standard.rs`

## Ownership and boundary

This owner holds `PdfStandardArg` and its conversion to the language `PdfStandard`. The composition clauses below describe how L4 combines this and the page selection with document options; they are retained here because they follow the standard names. This prompt was split out of `00_nucleo/prompts/shell/cli.md` by the atomization below; the root owner keeps the command tree, parsing, intent dispatch and the clauses that span units. Clauses moved here keep their wording and their evidence.

## PDF standards

Accept standard names exactly: `1.4`, `1.5`, `1.6`, `1.7`, `2.0`, `a-1b`, `a-1a`, `a-2b`, `a-2u`, `a-2a`, `a-3b`, `a-3u`, `a-3a`, `a-4`, `a-4f`, `a-4e`, `ua-1`. Unknown names exit 2. Preserve typed versions, archival/accessibility labels and raw order.

## PDF composition

PDF composition combines CLI overrides with document options: explicit CLI values precede document settings, which precede defaults. Preserve None/empty overrides so document settings remain observable. Modern tagged overrides legacy no-pdf-tags; absent both delegates to document/default. A nonempty standard override replaces the document's whole set rather than forming a union. With no document override, pretty is false, PNG PPI is 144, PDF version is 1.7 and automatic PDF tagging resolves true unless page selection or standard constraints require otherwise. Document-option precedence belongs to `00_nucleo/prompts/core/entities/document_format_options.md` and the format-specific pipeline owners, not L2.

For PDF, pages plus explicit tagged=true exits 1 before compilation with `error: cannot enable PDF tags when exporting a page range`. Page selection without an explicit tagging decision implies false. Accessible standards a-1a/a-2a/a-3a/ua-1 cannot resolve to untagged output; retain `error: cannot disable PDF tags when exporting a {name} document` and, when applicable, ` = hint: using --pages implies --pdf-tagged=false`. Conflict validation belongs to the domain standard resolver and productive composition, not clap.

This is a language/selection contract, not certification that every selected archival/accessibility profile satisfies full PDF/A or PDF/UA conformance. Pages/standards/tagging/oracle are neutral for direct PNG/SVG/HTML outputs; PNG/SVG multi-file page selection is not promised. The bundle branch forwards pages, tagged, compact, PPI and pretty to relevant generated assets, while its CLI standard override remains absent because the resolver runs only in the direct PDF branch. This exceeds older PDF-only descriptions and requires the recorded scope decision; it is not silently ratified here.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/pdf_standard.rs`, split from `00_nucleo/prompts/shell/cli.md` with no behavior change.

Approved on 2026-12-03 (“vamos atomizar o cli”; “Sim, confirmo”): ADR-0109 atomization of the L2 CLI.

## Test placement (ADR-0109)

The `--pdf-standard` tests now live in the inline `#[cfg(test)] mod tests` of `02_shell/src/cli/pdf_standard.rs`. Approved on 2026-12-03 (“Agora o 3”).

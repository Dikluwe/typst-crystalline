# L0 — Shell CLI pure resolution of output, format, root and color
Hash do Código: 151f49b5

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/resolve.rs`

## Ownership and boundary

This owner holds `resolve_output_with`, `resolve_output_format_with`, `resolve_root_with`, `resolve_colored` / `resolve_colored_with` and `display_commit`. They are pure decisions and read no filesystem path. This prompt was split out of `00_nucleo/prompts/shell/cli.md` by the atomization below; the root owner keeps the command tree, parsing, intent dispatch and the clauses that span units. Clauses moved here keep their wording and their evidence.

## Output path and format derivation

An explicitly selected non-bundle format does not change the default output filename's .pdf extension. Format selection and filename derivation are distinct contracts. Standard output/path interpretation belongs to the publication owner, not these pure path helpers.

## Pure resolution helpers

Keep pure resolution APIs and their argument types: `resolve_colored_with`, `resolve_output_with`, `resolve_output_format_with` and `resolve_root_with`. The output-format helper takes an explicit default supplied by its caller; compile supplies PDF. Parsing/world validation stays separate.

## Internal test-expression maintenance

`fixtures-ativos-ci-2026-10-13/before.json.gz` retains sources/owners/diagnostics,
HEAD/uncommitted tree/UTC/status/diffstat. `cli.rs:1858–1891` had 14 boolean
assertions for resolve_colored_with. The actual pre-edit suite record confirms
absence of the mathematical test; none of this is a new upstream comparison.

Use assert!(expression) for true and assert!(!expression) for false, preserving
arguments, case tables, names, polarities and NO_COLOR/TTY/Never/Always/Auto
precedence. Add no tests merely mirroring that substitution. This is internal
ADR-0127 maintenance without public/default/phase changes: L0 first, owner-limited
resealing, shell/infra suites, all-target compilation, formatting, lineage and
Clippy inventory. Test counts do not certify parity.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/resolve.rs`, split from `00_nucleo/prompts/shell/cli.md` with no behavior change; the four public helpers stay reachable at `typst_shell::cli::`.

Approved on 2026-12-03 (“vamos atomizar o cli”; “Sim, confirmo”): ADR-0109 atomization of the L2 CLI.

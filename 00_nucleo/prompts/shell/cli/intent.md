# L0 — Shell CLI intent carriers and argument translation
Hash do Código: 3324017b

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/intent.rs`

## Ownership and boundary

This owner holds the public `*Intent` carriers, `compile_intent`, the `--input` parsing (`parse_inputs`, `parse_input_entry`), `parse_uuid_bytes`, `resolve_cert_path` and `query_deprecation_hint`. `RunIntent`, `parse()` and the argument-error exit stay in `00_nucleo/prompts/shell/cli.md`. This prompt was split out of `00_nucleo/prompts/shell/cli.md` by the atomization below; the root owner keeps the command tree, parsing, intent dispatch and the clauses that span units. Clauses moved here keep their wording and their evidence.

## Document ID and input pairs

UUID's documented supported forms remain canonical 8-4-4-4-12 hexadecimal and unhyphenated hexadecimal. The consumer also strips all hyphens before checking length/digits, accepting noncanonical hyphen placement. Do not tighten or endorse that broader grammar without the recorded behavioral decision. Rejected values exit 2 with the exact literal:

```text
error: invalid document ID: expected a UUID (e.g., f81d4fae-7dec-11d0-a765-00a0c91e6bf6)
```

Malformed input pairs exit 2 with `error: invalid input '{raw}': expected the form key=value`. Do not parse values as numbers/booleans or silently deduplicate the raw vector; SystemWorld owns construction of sys.inputs.

## Intent carriers

`CompileIntent` fields are features, input, output, output_format, html_serialization, root, font_paths, colored, full_error, timings_json, document_id, inputs, compact, pretty, ppi, pdf_tagged, no_pdf_tags, oracle_pdf, cert_path, pages and pdf_standard. Preserve their current path/domain/boolean types, Option distinctions and vectors. `WatchIntent` wraps compile and no_serve/no_reload/port.

`EvalIntent` contains expression/input/format/pretty/colored/cert_path/features; `QueryIntent` input/selector/field/one/pretty/format/colored/cert_path; `FontsIntent` font_paths/include_system/variants; `CompletionsIntent` shell; `InfoIntent` format/pretty/cert_path; `InitIntent` template/directory/cert_path. Do not introduce a field or change its public type during documentation sanitation.

## Stdin requires an explicit output

### Evidence

`lab/results/construction/diagnostics/plano-debitos-2026-10-06/before.json.gz`
retains HEAD/working tree/UTC, sources, commands and binary hashes. Compile/c
with input `-` and no output wrote `-.pdf` in Tekt; the historical pin required
OUTPUT and exited 2. Upstream `args.rs:351-355` declares `required_if_eq(input, -)`,
evidence of intent; shell `cli.rs:922-935` derived output instead. Implicit `-`
invocation is an established Tekt extension, rejected as a subcommand by vanilla,
and is not itself a parity probe. `final.json.gz` measured an initial usage
presentation that omitted the executable name and displayed required arguments
as optional.

### Contract and acceptance

Before resolving format/output or constructing `RunIntent`, input exactly `-`
with neither positional output nor `-o`/`--output` exits 2 with diagnostic body
`the following required arguments were not provided:\n  <OUTPUT>`.
Use the existing clap tree for usage/help; acquire no stdin, World or file in L2.
Apply this to c, compile and the supported implicit form, including pdf/svg/html/
bundle. Either output form suffices; the flag retains precedence in either
argument order. Physical input still derives output. Public signatures, flags
and helpers remain unchanged.

Construct this error from a clone of the existing subcommand, with `bin_name`
`typst compile` and input/output required only on that error-presentation tree.
Require `Usage: typst compile` and `<INPUT> <OUTPUT>`. Preserve the actual parsing,
help and completion tree and accepted forms. Do not invent unsupported oracle
options such as creation-timestamp. Preserve raw stderr evidence; differing flag
surfaces prevent a claim of complete envelope identity.

Black-box controls reject absent output with empty stdout and no `-.pdf` or
bundle tree; accept positional/flag/stdout output, check flag precedence in both
orders, and preserve physical-input defaults. This parity correction follows
continuous ADR-0127 flow.

## Query replacement hint

### Evidence and approval

The query-clean/query-warning/query-error probes in
`plano-debitos-2026-10-06/before.json.gz` compare historical pin `9f2b6e871`:
Tekt's constant `query(...)`/`--in ...` hint differed from the exact expression
built by upstream `query.rs:126-161` using field/one and shell escaping. This is
L2 presentation. Human `confirmo` on 2026-10-06 approved the candidates and hashes
in `lab/history/construction/records/00_nucleo/materialization/warnings-cli-aprovacao-2026-10-06.json`.
`shell-escape 0.1.5 src/lib.rs:19-24` reads MSYSTEM in its non-Unix wrapper;
that measurement requires the pure platform-specific helpers below.

### Contract

`pub fn query_deprecation_hint(intent: &QueryIntent) -> String` is pure and
returns `use `, the replacement command in literal backticks, and ` instead`,
without warning/hint prefix, newline or I/O. Start with `query(selector)` using
the selector text. No one/field leaves that expression unchanged; one appends
`.first()`; field alone appends `.map(it => it{access})`; both append
`.first(){access}`. Access is `.FIELD` when `compiler::lexer::is_ident(field)`,
otherwise `.at(REPR)`, using the existing `Value::Str` representation through
`repr_value_for_serialization` and preserving escapes.

Use L2 `shell-escape =0.1.5`, the upstream pin: `unix::escape` under cfg(unix),
`windows::escape` otherwise, without reading environment. Unix is measured;
MSYS/Windows conformance is not. Input `-` adds no `--in`; a file adds `--in`
and its existing upstream display representation. Preserve the path-with-spaces
probe; this approval does not authorize hypothetical repairs of upstream hint
ambiguities. Parser, QueryIntent, value serialization, enums and environment
remain unchanged. Use only received data and pure utilities.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/intent.rs`, split from `00_nucleo/prompts/shell/cli.md` with no behavior change; every intent type and `query_deprecation_hint` stay reachable at `typst_shell::cli::`.

Approved on 2026-12-03 (“vamos atomizar o cli”; “Sim, confirmo”): ADR-0109 atomization of the L2 CLI.

## Test placement (ADR-0109)

The test of `--cert` resolution (`resolve_cert_path`) now lives in the existing inline `#[cfg(test)] mod tests` of `02_shell/src/cli/intent.rs`. Approved on 2026-12-03 (“Agora o 3”).

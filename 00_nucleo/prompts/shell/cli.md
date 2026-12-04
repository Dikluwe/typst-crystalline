# L0 — Shell CLI parsing and semantic serialization
Hash do Código: 321f7dd5

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli.rs`


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/compiler-feature-gates.toml sha256:09b32666fb1b1fa7ba8f2ef7c979c60cbc64cc515b8d9c46818bec19d7471fb1
- 00_nucleo/prompts/_nuclei/export/svg-output-files.toml sha256:c113eedd71c8ccb4bedb949e5765dadcc14cc8435a5a5485d6e2ff14eb02a570
- 00_nucleo/prompts/_nuclei/network/custom-ca-cert.toml sha256:4b9f69ff41790a55a5b2d6a7b9982da858092e4bb2f0c503d6332a14a510e3ec
- 00_nucleo/prompts/_nuclei/shell/build-identity.toml sha256:1bd114e8801a530f815767eb90e7861c6a3e4e332a59a175b66c717a44c6ea0f

## Evidence, ownership and classification

Before the atomization below (HEAD `9345a311c`), the consumer defined color/output enums at `02_shell/src/cli.rs:199`, command arguments at `:415`, command variants at `:550`, public intents at `:698`, translation at `:830`, semantic serialization at `:1021` and resolution helpers at `:1550`; those responsibilities now live in the units listed in the atomization section. These observations precede the contracts below; they do not establish new product decisions or global vanilla parity.

L2 owns syntax, argument translation, presentation choices and memory-only serialization. It reads argument/environment/TTY configuration but does not inspect filesystem paths, discover fonts, compile, lay out or export. L4 consumes typed `RunIntent` values rather than clap's private `Args`. Raw tri-state/optional overrides must remain distinguishable so their productive owner can combine CLI and document options.

CLI acceptance, diagnostics and serialized public value morphology are observables. Internal enums, arithmetic, generators and pipeline mechanics need not match vanilla. An observed parser quirk is not, by itself, evidence of intentional language design. Unresolved normative/consumer disagreements are retained in `lab/results/construction/diagnostics/sanitization-shell-history.md`; this translation authorizes no change of behavior.

## Commands, compatibility, help and identity

The command tree is named `typst`, with about literal `Typst compiler (crystalline)`. It exposes `compile` (accepted alias `c`), `watch` (visible alias `w`), `eval`, `fonts`, `completions`, `info` and `init`. `query` remains accepted but hidden from principal help; it is deprecated, not an alias of eval.

Preserve `typst INPUT [OUTPUT] ...` as implicit compile. The normalizer scans argument tokens for recognized command/alias names and `-h`, `--help`, `-V`, `--version`; if any is present, it does not insert compile. Otherwise it inserts `compile` after the executable name. Empty argument vectors are left unchanged. Do not describe this implementation as inspecting only the first positional token; collisions with command-looking argument values are not permission to change it.

`parse() -> RunIntent` uses clap's parser and translates the selected command. Help/version terminate successfully with exit 0; malformed/unknown arguments and closed-enum values exit 2 with clap diagnostics before productive execution. Missing compile input has the diagnostic body `the following required argument was not provided: <INPUT>`.

`command() -> clap::Command` returns the same derived tree used by parsing, including hidden commands, for completion generation.

Public version derives from `PARITY_VERSION`, not the workspace crate version, and appends ` ({short_commit})`. Compile-time `TYPST_COMMIT_SHA` supplies the first eight bytes (or shorter full value); absent identity displays `unknown commit`. `build_commit() -> Option<&'static str>` preserves the complete compile-time identity. Build capture belongs to `00_nucleo/prompts/shell/build.md`; parity version belongs to `00_nucleo/prompts/core/entities/version.md`. No runtime Git lookup or assumption that a version string proves oracle provenance is permitted.

## Global options and configuration

`--color auto|always|never` is global, default auto. `ColorWhen` is the closed public enum Auto/Always/Never. `resolve_colored_with(choice, no_color, is_tty) -> bool` applies explicit always/never first; in auto, presence of `NO_COLOR`, even empty, disables color; otherwise stderr TTY status decides. The formatter itself never discovers this state.

`--cert PATH` is global. Resolution is explicit flag, then `TYPST_CERT` presence, then no custom CA. Preserve optional path presence rather than treating an empty value as automatically absent. Pass the selected path to commands that resolve packages/world configuration; do not make it an unused decorative flag or disclose certificate path/bytes in info. TLS interpretation belongs to the pinned custom-CA nucleus and productive I/O owners.

Features are explicit repeatable/comma-delimited `--features html,a11y-extras,bundle` on compile/watch and eval only. Unknown names exit 2. Default is an empty set; repetitions/order are idempotent. Each name enables only its corresponding typed feature. Selecting HTML/bundle output does not implicitly enable that feature. `TYPST_FEATURES` is not a CLI activation source.

## Public carriers and pure helpers

Preserve the closed `RunIntent` variants Compile/Watch/Eval/Query/Fonts/Completions/Info/Init and their corresponding public structs. They remain data, not process handles, trait objects or executable callbacks.

## Command output integration

Productive composition is referenced at `00_nucleo/prompts/wiring/compile.md`, `00_nucleo/prompts/wiring/eval.md`, `00_nucleo/prompts/wiring/query.md` and the command-specific shell/wiring owners; those are not additional consumers of this L0.

Successful finite commands exit 0. Language evaluation/compilation errors, invalid query cardinality/fields and structured/raw serialization errors exit 1. Argument errors and operational source/stdin/stdout/timings failures exit 2. Watch is continuous: failed compilation reports status/diagnostics and waits for another change rather than being described as a successful finite exit.

Preserve `error: {error}` for eval/query serialization failures; `error: failed to write eval output: {error}` and `error: failed to write query output: {error}` for stdout failures. Preserve existing source-load/stdin diagnostics under their productive owner.

HTML/bundle export warnings, feature-required errors, page/tag/standard conflicts and full-error hints retain their source-produced literals. No translation of specification prose authorizes translation, suppression or rewording of these messages.

Preserve these experimental warning bodies and their final blank line; each is emitted for its corresponding target, not as a combined warning:

```text
warning: html export is under active development and incomplete
 = hint: its behaviour may change at any time
 = hint: do not rely on this feature for production use cases
 = hint: see https://github.com/typst/typst/issues/5512 for more information

warning: bundle export is experimental
 = hint: its behaviour may change at any time
 = hint: do not rely on this feature for production use cases

```

Missing feature selection exits 1. Preserve the diagnostic bodies below, including literal backticks. HTML retains hints `html export is under active development and incomplete` and `see https://github.com/typst/typst/issues/5512 for more information`; bundle retains `bundle export is experimental`:

```text
html export is only available when `--features html` is passed
bundle export is only available when `--features bundle` is passed
```

Bundle stdout refusal remains `error: cannot write bundle to standard output`; watch stdout refusal remains `error: watch requires a file output; stdout is not supported`. Do not substitute implicit feature activation for these errors.

## Acceptance and exclusions

Check command/alias inventory, hidden query, legacy invocation, help/version status, each closed selector, global color/cert precedence, font empty-token behavior, output/root/format precedence and all optional/tri-state carriers. Cover accepted and rejected input/page/UUID forms without silently resolving the recorded grammar discrepancies.

Check structured nested values, nominal repr, symbol/bytes/nonfinite handling, authoritative snapshots, labels, typed math-slot presence, generic query fields/cardinality and raw byte preservation. Check successful outputs and failure channels/status through the independently owned command envelope tests.

Do not assert global shell, HTML/bundle, query fallback or PDF-standard conformance. Unsupported argument families remain unadvertised. Public contract/default/pipeline/compatibility changes require ADR-0127; ownership and canonical links follow ADR-0129/0130.

## Historical evidence and current consolidation boundary

The original cumulative clauses, measurements, approvals and execution receipts
are preserved in
`lab/history/prompt-consolidation-2026-10-18/records/00_nucleo/prompts/shell/cli.md`.
The contracts below consolidate that material by responsibility. Measurements
against `9f2b6e8715237cb086899a42873660fe744622e8` remain evidence for that historical
snapshot; they do not certify the current ratified upstream pin. Diagnostic
paths below retain the recorded HEAD, uncommitted diff, UTC, source locations,
arguments, binary hashes and outputs. No new measurement or behavioral approval
is asserted by this consolidation.

## Bundle PDF-standard override: pending product decision

### Evidence

`lab/results/construction/diagnostics/pdf-standard-bundle-2026-09-30/results.json`
records timestamp, binary/input SHA-256 and commands for the debug working tree
at HEAD `17f13b1df79b87ea065ee62e78164b18e477da3d`. Without the flag, a missing title
compiles in direct PDF and bundle `document("one.pdf")`. With
`--pdf-standard=ua-1`, direct PDF fails with `PDF/UA-1 error: missing document title`,
while bundle publishes `one.pdf`. `04_wiring/src/compile.rs:155-219` constructs
the override only for `OutputFormat::Pdf`; `:305-325` already transports it to
`BundleCompileOptions`, and `03_infra/src/pipeline/bundle.rs` resolves each PDF
entry. The inferred missing CLI connection would be refuted if the flag changed
the internal PDF's effective standard; the UA-1 probe did not show this. This
is output-selection semantics, not PDF-byte equality.

### Pending contract and acceptance

The following remains a proposal, requiring owner confirmation under ADR-0127:
a nonempty `--pdf-standard LIST` would select the same explicit set for every
PDF generated inside a bundle, overriding each document's `format.pdf(standard: ...)`.
Absence would retain document/default selection per entry. HTML/SVG/PNG/assets
would be unaffected. Conflicts within the supplied list would fail before
`SystemWorld` construction for direct PDF and bundle, even a bundle without PDF.
The CLI-only accessible-standard/tag check would remain direct-PDF-only; each
bundle PDF would resolve and validate options in L3 without prematurely rejecting
non-PDF entries. Publication would be all-or-nothing on an entry failure.

Proposed acceptance: preserve current output without the flag; UA-1 without a
title fails without publishing any file; with a title, the internal PDF declares
UA-1; non-PDF entries receive no standard. No implementation is authorized until
the owner confirms. Then replace the earlier absent-override clause and reseal
the owning pair before RED→GREEN. This pending clause does not silently ratify
the broader bundle forwarding discrepancy described above.

## Ratified direct SVG page selection (2026-10-22)

### Evidence and ratification

`lab/results/remaining-parity-2026-10-22/svg-outputs-before/receipt.json.gz`
records exact UTC, HEAD/uncommitted diffstat, fixed executable/build/source archive,
font bytes and actual CLI results for the unchanged two-page finite source and
a separately pinned12-page source. `qualification.json` preserves strict1e-8 SVG
geometry, glyph/paint and complete destination-name comparisons: all10cases RED,
including selected page2 whose filename alone had concealed first-page content.
The human approved the exact additive proposal SHA-256
`d2a1ddfd71d9f741253b00b20c23084aae474e4c9cb979d70f3daa37b40d943d`;
`lab/results/remaining-parity-2026-10-22/svg-pages-approval.json` records the gate.
This is the existing paged compile/export phase, without source reconstruction,
new flag, second evaluation or PNG/bundle behavior change.

The existing parsed `--pages` value now reaches direct SVG's approved output
collection facade. This supersedes only the older claim that pages are neutral
for direct SVG and that SVG multi-file selection is not promised. Parser fields,
syntax, signatures, errors and defaults do not change. L3 owns image selection
and templates; L2 parses no template, writes no output and does not infer defaults.
PNG remains outside this ratification.

## Checked stderr composition — authorized 2026-10-22

### Measured evidence

`lab/results/stderr-watch-errors-2026-10-22/agents/measurement/baseline.json` (SHA-256
`9c6da7587761dd242cddf07abcf512169ad45d4bde63e3040dc1577e02e67b15`)
retains exact HEAD, uncommitted source/archive, UTC, dirty stat and binary identity.
`lab/results/stderr-watch-errors-2026-10-22/agents/measurement/before/receipt.json` (SHA-256
`e49aa4458f4cb413995af35f8297ecf4fcafd20141cbdab41067fc7ed5b3895c`)
retains the real failed-sink and healthy controls before this correction. The
source map is `lab/results/stderr-watch-errors-2026-10-22/agents/stderr/audit.md`.
These observations precede the narrowly owned correction below; a panic is not
required behavior or evidence of upstream intent.

### Owned correction and acceptance

Keep public `parse() -> RunIntent` and argument grammar unchanged. Replace only
the custom invalid document-ID and malformed input eprintln sites with private
checked write_all/flush helpers. The passed text retains its existing final LF.
The private terminal helper explicitly branches on actual write/flush failure,
then exits 2 through the existing argument-error process boundary; it must not
retry stderr, print to stdout, or route these messages through clap `.exit()`,
which the pinned dependency implements by ignoring `.print()` errors. The error
is observable as fatal exit 2 when its physical sink cannot emit text; do not
claim successful emission. Keep normal clap help/version/parser behavior separate;
no public parser contract, completion tree or command grammar changes.

Write the helper's meaningful injected-writer controls first: exact healthy bytes,
partial-write completion, original write error and flush error. No stdout success
message, new API, flag/default mode or phase is introduced. The user's explicit
stderr/watch correction request authorizes this exceptional terminal handling;
existing ordinary argument exit 2 is unchanged (ADR-0127). Validate real failed
sinks and healthy CLI parity, tests, hashes and lineage without suppressions.

## Diagnostic catalog migration (ADR-0133)

The command line's own errors are keyed: `--pages` value errors are an `ArgumentError` carrying `PageRangeEmpty`, `PageRangeNeedsBound`, `PageRangeEndBeforeStart`, `PageRangeSingleHyphen`, `PageNumbersStartAtOne` and `InvalidPageNumber`; `--document-id` and `--input` errors use `InvalidDocumentId` and `InvalidInputEntry`; `serialize_eval` and `serialize_query` return a `CliError` (keys `CannotPrintInRawFormat`, `RawFormatOnlyStringsAndBytes`, `ExpectedExactlyOneElement`, `NoSuchFieldForElement`, `FailedToSerializeResult`), and `query_deprecation_hint` returns a `Message` (`UseCommandInstead`). The type named in the raw-format error is the language's (`integer`, not `int`). Accepted on 2026-12-01 (“Aceito”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Message locale mode (ADR-0133 §3)

`--locale <LOCALE>` (env `TYPST_LOCALE`) is a global option, accepted by every command, beside `--color` and `--cert`. Accepted values are `en` (default) and `pt-BR`; `pt-br` and any other casing are accepted. An unknown value is a clap value error (exit 2, `[possible values: en, pt-BR]`). The option selects the language of the compiler's messages: diagnostics and their hints (human and `short` formats), and the command line's own error, warning and hint lines. It is independent of the document's `text.lang`. Clap-generated help, usage and value errors stay English. The default output is byte-identical to the English-only output.

Every intent (`CompileIntent`, `EvalIntent`, `QueryIntent`, `FontsIntent`, `CompletionsIntent`, `InfoIntent`, `InitIntent`; `WatchIntent` through its `compile`) carries `locale: Locale`. `CliError::report` and `format_cli_report` take it; argument errors raised while building the intent (`--input`, `--document-id`) use it. `--pages` value errors are produced inside clap's value parser, before the locale is known, and stay English. The `diagnostic-format` enum has no `json` variant, so no JSON diagnostic format exists to localize.

Approved on 2026-12-03 (“Autorizo a criar um modo I18n”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Atomization (ADR-0109)

The consumer `02_shell/src/cli.rs` keeps the module declarations and the `pub use` re-exports that preserve every public path `typst_shell::cli::X`, `parse()`, `command()`, `build_commit`, the top-level `Args` and `Command`, `RunIntent`, the legacy argument normalization and the argument-error exit. The remaining responsibilities are owned one-to-one by these units; the clauses that concern them moved with them, and the clauses that span units stay in this prompt.

| Unit | Owner | Responsibility |
| --- | --- | --- |
| `02_shell/src/cli/args.rs` | `00_nucleo/prompts/shell/cli/args.md` | clap argument structs and closed value enums |
| `02_shell/src/cli/page_range.rs` | `00_nucleo/prompts/shell/cli/page_range.md` | `PageRangeArg`, `ArgumentError`, `--pages` parsing |
| `02_shell/src/cli/pdf_standard.rs` | `00_nucleo/prompts/shell/cli/pdf_standard.md` | `PdfStandardArg` and its conversion |
| `02_shell/src/cli/intent.rs` | `00_nucleo/prompts/shell/cli/intent.md` | intent carriers, `compile_intent`, `--input` parsing, UUID, cert path, query hint |
| `02_shell/src/cli/resolve.rs` | `00_nucleo/prompts/shell/cli/resolve.md` | pure output, format, root and color resolution, `display_commit` |
| `02_shell/src/cli/semantic.rs` | `00_nucleo/prompts/shell/cli/semantic.md` | `SemanticValue` and the value projection |
| `02_shell/src/cli/semantic/content.rs` | `00_nucleo/prompts/shell/cli/semantic/content.md` | the content projection |
| `02_shell/src/cli/serialize.rs` | `00_nucleo/prompts/shell/cli/serialize.md` | `CliError`, eval/query serialization, JSON and YAML emission |
| `02_shell/src/cli/semantic_json_tests.rs` | `00_nucleo/prompts/shell/cli/semantic_json_tests.md` | cfg(test) regressions of the borrowed JSON emission, declared from `serialize.rs` |

The split moves code and clauses without changing behavior: the public API, error texts, clap definitions, help output and completions are unchanged. Inline `#[cfg(test)]` modules sit next to the unit they test and need no owner of their own; the tests that exercise the parser, the intents and several units together stay in `cli.rs`. Positions such as `cli.rs:1085` quoted by older clauses refer to the file before this split (HEAD `9345a311c`).

Approved on 2026-12-03 (“vamos atomizar o cli”; “Sim, confirmo”): ADR-0109 atomization of the L2 CLI.

## Localized labels and traces (ADR-0133 §3)

`--pages` value errors follow the locale. `parse()` reads `--locale <v>` / `--locale=<v>` from the raw arguments (last wins, `--` stops), then `TYPST_LOCALE`, then English, and builds the parsing command with `localized_command(locale)`: the `--pages` argument of every subcommand that has it gets a value parser closure capturing that locale, with no global state. Only our message part is localized; clap's wrapper (`invalid value '0' for '--pages <PAGES>':`), help, usage and completions stay English, and `command()` (help and completions) is unchanged. Help of the root and every subcommand and the bash, zsh and fish completions were compared before and after and are identical. An unknown locale value reads as English for the pre-scan and clap reports it as before.

Approved on 2026-12-03 (“Faça os itens 1 e 2”): `00_nucleo/adr/adr-0133-diagnostic-messages-in-l2-catalog.md`.

## Test placement (ADR-0109)

The tests of the root itself stay in `02_shell/src/cli.rs`: legacy-argument normalization, the locale pre-scan (`scan_locale`), the completion-shell domain and the argument-error stderr exit; the tests of the unit files moved to their owners, and the helper they share, `compile_args_for`, lives once in the `#[cfg(test)] pub(super) mod test_support` of `cli.rs`. Approved on 2026-12-03 (“Agora o 3”).

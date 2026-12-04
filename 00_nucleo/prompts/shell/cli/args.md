# L0 — Shell CLI argument structs and value enums
Hash do Código: 3b6a1e02

**Layer:** L2
**Exclusive consumer:** `02_shell/src/cli/args.rs`


Núcleos Tekt:
- 00_nucleo/prompts/_nuclei/compiler-feature-gates.toml sha256:09b32666fb1b1fa7ba8f2ef7c979c60cbc64cc515b8d9c46818bec19d7471fb1

## Ownership and boundary

This owner holds the clap argument structs and closed value enums of `typst`: color, output, diagnostic and deps formats, eval target, locale selector, the world options shared by compile/watch/eval, the feature selector, the compile/watch/eval/fonts/query/completions/info/init argument structs, the HTML serialization, completion shell, info/query/eval formats and the font-path value parser. It translates nothing into intents and resolves no precedence: those belong to `00_nucleo/prompts/shell/cli/intent.md` and `00_nucleo/prompts/shell/cli/resolve.md`. The root owner `00_nucleo/prompts/shell/cli.md` keeps `Args`, `Command` and global options. This prompt was split out of `00_nucleo/prompts/shell/cli.md` by the atomization below; the root owner keeps the command tree, parsing, intent dispatch and the clauses that span units. Clauses moved here keep their wording and their evidence.

## Compile and watch common arguments

`typst compile INPUT [OUTPUT] [OPTIONS]` and `typst watch INPUT [OUTPUT] [OPTIONS]` share:

| Argument | Current parsing/resolution contract |
| --- | --- |
| `-o FILE`, `--output FILE` | Flag wins over positional OUTPUT; otherwise derive input.with_extension("pdf"), except output-less explicit bundle uses input.with_extension(""). |
| `--root DIR` | Explicit flag wins over `TYPST_ROOT`, then nonempty input parent, then `.`. No path-existence validation in L2. |
| `--font-path DIR` | Repeatable; split each value and `TYPST_FONT_PATHS` on `:` on Unix or `;` on Windows. Explicit flag occurrences replace the whole environment list, not append to it. Filter empty slots; preserve order and nonempty duplicates. |
| `-f FORMAT`, `--format FORMAT` | Closed pdf/png/svg/html/bundle enum. Explicit format wins over the selected explicit output's case-insensitive pdf/png/svg/html extension, then PDF. A .bundle extension alone does not select bundle. |
| `--full-error` | Boolean, default false; pass it through for the extended show-rule recursion hint. |
| `--timings-json FILE` | Optional path, absent None; productive owner writes pipeline timings. |
| `--document-id UUID` | Explicit flag wins over `CRYSTALLINE_DOCUMENT_ID`, then None. Convert accepted UUID to 16 bytes in L2. |
| `--input chave=valor` | Repeatable raw key/value strings; split on the first equals sign. Nonempty key required; empty value and additional equals signs are allowed. Default empty vector. |
| `--compact` | Boolean, default false: verbose PDF remains production default; true selects compact PDF. Direct PNG/SVG/HTML outputs are unaffected; bundle PDF forwarding is recorded below. |
| `--pretty[=true|false]` | Tri-state Option<bool>: absent None, bare true, explicit equals value parsed as bool. Never erase absence in L2. |
| `--ppi PPI` | Option<f64>, default None, not a pre-applied 144. Ordinary f64 syntax; productive owner decides meaningful resolution/validation. |
| `--pdf-tagged[=true|false]` | Tri-state Option<bool>, absent None, bare true; explicit value uses equals. |
| `--no-pdf-tags` | Legacy boolean, absent false; explicit modern pdf-tagged choice wins when both occur. |
| `--pdf-standard LIST` | Closed comma-delimited PDF-standard names, translated to raw Vec<PdfStandard>; absent empty. Do not validate cross-name conflicts in L2. |
| `--oracle-pdf` | Boolean, absent false; diagnostic-only PDF path, not a production output format. |
| `--pages RANGES` | Optional comma-delimited physical one-based page ranges, converted to typed PageRanges; absence stays None. |

Font-path empty values are legitimate slots, unlike a flag missing its required argument. An explicitly empty flag still replaces an environment list before filtering. L2 does not convert empty slots to cwd. Unreadable-path warning conformance is a recorded pending decision, not repaired here.

For pretty/pdf-tagged, a following space-separated token is not the optional boolean value: it is parsed under ordinary positional rules. This differs from the prior unconditional claim that spaced pdf-tagged values are rejected; resolving that claim is pending, not a reason to alter the parser.

## Command-specific options

Compile alone accepts `--html-serialization crystalline|vanilla`, default crystalline. It selects the HTML escaping profile, not target or feature. The prior requirement limits effect to direct HTML output; current composition also forwards the choice to bundle HTML assets. That scope disagreement remains pending in the diagnostic, without granting a new default or changing either path. Vanilla selection is explicit; it is not a silent new default. Watch does not accept this option and carries Crystalline.

Watch adds `--no-serve` and `--no-reload` (false by default), plus `--port PORT` (Option<u16>, absent None). Serving/reload/port search are owned by `00_nucleo/prompts/infra/watch.md` and cycle composition by `00_nucleo/prompts/wiring/watch.md`; L2 starts no server.

`typst eval EXPRESSION [--in INPUT] [--format json|yaml|raw] [--pretty] [--features ...]`: expression is code text, format defaults json, pretty defaults false, input defaults None. Contextual input uses `--in`, not another positional; `--in -` lets L4 read stdin. Preserve ordinary JSON/Raw behavior with or without document context. No eval --target/root/font-path/sys-input options are accepted by this consumer.

`typst query INPUT SELECTOR [--field FIELD] [--one] [--format json|yaml] [--pretty]`: JSON default, absent field None, one/pretty false. INPUT `-` selects stdin in L4. It has no features or --in argument. Its deprecation warning is emitted by L4 after compilation diagnostics or successful serialization. The pure query_deprecation_hint function provides the specific eval replacement; acquisition/selection/serialization failures retain their measured boundaries. The warning message stays `the `typst query` subcommand is deprecated` and the generated hint follows the ratified contract below.

`typst fonts [--font-path DIR ...] [--ignore-system-fonts] [--variants]`: font-path handling is shared; include_system is the inverse of ignore-system-fonts, default true; variants false. Presentation belongs to `00_nucleo/prompts/shell/fonts.md`.

`typst completions SHELL` requires one of bash/elvish/fish/nushell/powershell/zsh. The typed public selector is `CompletionShell`; generation belongs to `00_nucleo/prompts/shell/completions.md`.

`typst info [-f json|--format json] [--pretty]` has no format by default (human); pretty false and requires format, otherwise exit 2. No unsupported info format or feature selection is advertised. Presentation belongs to `00_nucleo/prompts/shell/info.md`.

`typst init TEMPLATE [DIR]` carries template text, optional directory and selected cert path. Materialization belongs to `00_nucleo/prompts/infra/project_init.md`.

## Closed value enums

`OutputFormat` is Pdf/Png/Svg/Html/Bundle; `EvalFormat` Json/Yaml/Raw; `QueryFormat` Json/Yaml; `InfoFormat` Json; `HtmlSerialization` Crystalline/Vanilla. Preserve public Copy/Eq/Debug/ValueEnum traits where currently implemented.

## CLI options package

`compile`, `watch` and `eval` accept `--diagnostic-format human|short` (env `TYPST_DIAGNOSTIC_FORMAT`, default human), `--ignore-system-fonts` (env `TYPST_IGNORE_SYSTEM_FONTS`), `--ignore-embedded-fonts` (env `TYPST_IGNORE_EMBEDDED_FONTS`), `--creation-timestamp` (env `SOURCE_DATE_EPOCH`, Unix seconds) and `-j/--jobs` (positive integer, no observable effect). `--features` also reads `TYPST_FEATURES`. `compile` and `watch` accept `--deps FILE` with `--deps-format json|zero|make` (default json) and the hidden deprecated `--make-deps FILE`, which means make format and adds the warning `--make-deps is deprecated, use --deps and --deps-format instead`. `eval` accepts `--root`, `--input`, `--font-path` and `--target paged|html` (default paged). `fonts` accepts `--ignore-embedded-fonts`. The intents carry these raw choices to L4; L2 performs no I/O.

Approved on 2026-11-26 (“Aprovo A–F”): `00_nucleo/diagnostics/cli-options-package-2026-11-26.pt-BR.md`.

## Atomization (ADR-0109)

Owner of `02_shell/src/cli/args.rs`, split from `00_nucleo/prompts/shell/cli.md` with no behavior change; help text, clap definitions, defaults, environment variables and completions stay byte-identical.

Approved on 2026-12-03 (“vamos atomizar o cli”; “Sim, confirmo”): ADR-0109 atomization of the L2 CLI.

## Test placement (ADR-0109)

The tests of the argument structs, value enums, `--features` and `--font-path` now live in the inline `#[cfg(test)] mod tests` of `02_shell/src/cli/args.rs`: `--pretty`, `--pdf-tagged`, `--no-pdf-tags`, `--html-serialization`, `--format yaml`, `eval --in`, the font-path parser and the features bundle. Approved on 2026-12-03 (“Agora o 3”).

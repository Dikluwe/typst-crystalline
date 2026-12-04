//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli.md
//! @prompt-hash b03da54f
//! @layer L2
//! @updated 2026-12-03
//!
//! CLI do compilador cristalino (Passo 117, ADR-0049).
//!
//! Migrado de L3 (`ColorWhen`, `resolve_colored_with`) e L4 (`Args`,
//! `resolve_colored`) para respeitar a definição fundacional de L2
//! como camada "CLI — interface com utilizador".
//!
//! Exposições públicas:
//! - `ColorWhen` — enum do modo de coloração (clap `ValueEnum`).
//! - `RunIntent` — struct pura com `input`, `output`, `root`,
//!   `font_paths`, `colored`; produto de `parse()` consumido por L4.
//! - `parse() -> RunIntent` — ponto de entrada da CLI.
//! - `resolve_colored_with(choice, no_color, is_tty) -> bool` —
//!   função pura (decisão de precedência flag > NO_COLOR > isatty).

use std::ffi::OsString;
use std::path::PathBuf;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use typst_core::entities::source_result::{Message, Severity};

use crate::catalog::Locale;

mod args;
mod intent;
mod page_range;
mod pdf_standard;
mod resolve;
mod semantic;
mod serialize;

pub use args::{
    ColorWhen, CompletionShell, DepsFormat, DiagnosticFormat, EvalFormat, EvalTarget,
    HtmlSerialization, InfoFormat, LocaleArg, OutputFormat, QueryFormat,
};
pub use intent::{
    query_deprecation_hint, CompileIntent, CompletionsIntent, EvalIntent, FontsIntent,
    InfoIntent, InitIntent, QueryIntent, WatchIntent,
};
pub use page_range::ArgumentError;
pub use resolve::{
    resolve_colored_with, resolve_output_format_with, resolve_output_with, resolve_root_with,
};
pub use serialize::{serialize_eval, serialize_query, serialize_query_with_format, CliError};

use args::{
    resolve_features, CompileCommandArgs, CompletionsArgs, EvalArgs, FontsArgs, InfoArgs,
    InitArgs, QueryArgs, WatchArgs,
};
use page_range::PageRangeArg;
use intent::{compile_intent, parse_inputs, resolve_cert_path};
use resolve::{display_commit, resolve_colored};

// Passo 115 escopo (a): positional `input output`.
// Passo 116 (ADR-0048): + `--color=auto|always|never`.
// Passo 117 (ADR-0049): `Args` vive em L2.
// Passo 120 (ADR-0051): `output` opcional + `-o/--output` sinónimo
// + default derivado (`input.with_extension("pdf")`).
// Passo 121 (ADR-0051): + `--root DIR` (fallback para input.parent()).
// Passo 122 (ADR-0051): + `--font-path DIR` (repetível; raw para L3).
// Passo 123 (ADR-0051): env vars TYPST_ROOT + TYPST_FONT_PATHS;
// `--font-path` ganha `value_delimiter = ENV_PATH_SEP`.
// P796 — `version` deixa de ser o atributo implícito do clap (que lia
// `CARGO_PKG_VERSION` do crate `typst-shell`, "0.1.0", inconsistente com
// `sys.version`). Mostra a versão de **paridade** com a linguagem Typst
// (mesma constante que `sys.version`, `entities/version.md` §9) + hash do
// commit HEAD do próprio repositório cristalino (capturado em build.rs,
// mecânica copiada directamente do vanilla — decisão em `shell/cli.md`
// §"Decisão — número de versão do CLI"). Formato final: `typst 0.15.1
// (⟨commit curto⟩)`, mesmo formato do vanilla ratificado.
#[derive(Parser, Debug)]
#[command(
    name = "typst",
    version = format!(
        "{}.{}.{} ({})",
        typst_core::entities::version::PARITY_VERSION.0,
        typst_core::entities::version::PARITY_VERSION.1,
        typst_core::entities::version::PARITY_VERSION.2,
        display_commit(option_env!("TYPST_COMMIT_SHA")),
    ),
    about = "Typst compiler (crystalline)"
)]
struct Args {
    /// Command to run.
    #[command(subcommand)]
    command: Command,

    /// When to use coloured diagnostics.
    #[arg(long = "color", value_enum, default_value_t = ColorWhen::Auto, global = true)]
    color: ColorWhen,

    /// Add a custom certificate authority for HTTPS downloads.
    #[arg(long = "cert", value_name = "PATH", global = true)]
    cert_path: Option<PathBuf>,

    /// The language of the compiler's messages (`en` or `pt-BR`).
    #[arg(
        long = "locale",
        env = "TYPST_LOCALE",
        value_name = "LOCALE",
        value_enum,
        ignore_case = true,
        default_value_t,
        global = true
    )]
    locale: LocaleArg,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Compile an input file into a supported output format.
    #[command(alias = "c")]
    Compile(CompileCommandArgs),
    /// Compile continuously when the input or one of its dependencies changes.
    #[command(visible_alias = "w")]
    Watch(WatchArgs),
    /// Evaluate a piece of Typst code.
    Eval(EvalArgs),
    /// List all discovered fonts in system and custom font paths.
    Fonts(FontsArgs),
    /// Generate shell completion scripts.
    Completions(CompletionsArgs),
    /// Display debugging information about Typst.
    Info(InfoArgs),
    /// Create a new project from a template package.
    Init(InitArgs),
    /// Process an input file to extract metadata (deprecated).
    #[command(hide = true)]
    Query(QueryArgs),
}

#[derive(Debug)]
pub enum RunIntent {
    Compile(CompileIntent),
    Watch(WatchIntent),
    Eval(EvalIntent),
    Query(QueryIntent),
    Fonts(FontsIntent),
    Completions(CompletionsIntent),
    Info(InfoIntent),
    Init(InitIntent),
}

/// Ponto de entrada público da CLI.
///
/// Em erro de argumentos, `Args::parse()` (clap) imprime mensagem
/// em stderr e termina o processo com exit 2. Em sucesso, devolve
/// `RunIntent` com `output`, `root` e `colored` já resolvidos.
pub fn parse() -> RunIntent {
    let argv = normalize_legacy_args(std::env::args_os());
    // The locale is needed before clap parses, so that the `--pages` value
    // errors it raises render in it (ADR-0133 section 3).
    let pre_scanned = scan_locale(&argv, std::env::var_os("TYPST_LOCALE"));
    let mut command = localized_command(pre_scanned);
    let mut matches = command.clone().get_matches_from(argv);
    let args = Args::from_arg_matches_mut(&mut matches)
        .map_err(|error| error.format(&mut command))
        .unwrap_or_else(|error| error.exit());
    let colored = resolve_colored(&args.color);
    let cert_path = resolve_cert_path(args.cert_path, std::env::var_os("TYPST_CERT"));
    let locale = Locale::from(args.locale);
    match args.command {
        Command::Compile(compile) => RunIntent::Compile(compile_intent(
            compile.compile,
            compile.html_serialization,
            colored,
            cert_path,
            locale,
        )),
        Command::Watch(watch) => RunIntent::Watch(WatchIntent {
            compile: compile_intent(
                watch.compile,
                HtmlSerialization::Crystalline,
                colored,
                cert_path,
                locale,
            ),
            no_serve: watch.no_serve,
            no_reload: watch.no_reload,
            port: watch.port,
        }),
        Command::Eval(eval) => RunIntent::Eval(EvalIntent {
            locale,
            features: resolve_features(&eval.features),
            expression: eval.expression,
            input: eval.input,
            format: eval.format,
            pretty: eval.pretty,
            colored,
            cert_path,
            diagnostic_format: eval.world.diagnostic_format,
            include_system_fonts: !eval.world.ignore_system_fonts,
            include_embedded_fonts: !eval.world.ignore_embedded_fonts,
            creation_timestamp: eval.world.creation_timestamp,
            root: eval.root,
            inputs: parse_inputs(&eval.inputs, locale),
            font_paths: eval.font_paths.into_iter().flatten().collect(),
            target: eval.target,
        }),
        Command::Fonts(fonts) => RunIntent::Fonts(FontsIntent {
            locale,
            font_paths: fonts.font_paths.into_iter().flatten().collect(),
            include_system: !fonts.ignore_system_fonts,
            include_embedded: !fonts.ignore_embedded_fonts,
            variants: fonts.variants,
        }),
        Command::Completions(args) => {
            RunIntent::Completions(CompletionsIntent { locale, shell: args.shell })
        }
        Command::Info(args) => RunIntent::Info(InfoIntent {
            locale,
            format: args.format,
            pretty: args.pretty,
            cert_path,
        }),
        Command::Init(args) => RunIntent::Init(InitIntent {
            locale,
            template: args.template,
            directory: args.directory,
            cert_path,
        }),
        Command::Query(query) => RunIntent::Query(QueryIntent {
            locale,
            input: query.input,
            selector: query.selector,
            field: query.field,
            one: query.one,
            pretty: query.pretty,
            format: query.format,
            colored,
            cert_path,
        }),
    }
}

/// Árvore clap pública usada pela geração de completions. É a mesma fonte de
/// verdade do parser, incluindo comandos ocultos.
pub fn command() -> clap::Command {
    Args::command()
}

/// The locale named by `--locale <v>` / `--locale=<v>` in the raw arguments
/// (the last one wins, as in clap), else by `TYPST_LOCALE`, else English. An
/// unknown value reads as English: clap reports it when it parses.
fn scan_locale(args: &[OsString], environment: Option<OsString>) -> Locale {
    use clap::ValueEnum;
    let parse = |value: &std::ffi::OsStr| {
        value
            .to_str()
            .and_then(|text| LocaleArg::from_str(text, true).ok())
            .map(Locale::from)
            .unwrap_or_default()
    };
    let mut found = None;
    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        let Some(text) = arg.to_str() else { continue };
        if text == "--" {
            break;
        }
        if text == "--locale" {
            if let Some(value) = iter.next() {
                found = Some(parse(value));
            }
        } else if let Some(value) = text.strip_prefix("--locale=") {
            found = Some(parse(std::ffi::OsStr::new(value)));
        }
    }
    found.unwrap_or_else(|| environment.as_deref().map(parse).unwrap_or_default())
}

/// The parsing command with the `--pages` value parser built for `locale`.
/// Help and completions come from [`command`], which has no locale.
fn localized_command(locale: Locale) -> clap::Command {
    let command = Args::command();
    let names: Vec<String> =
        command.get_subcommands().map(|sub| sub.get_name().to_string()).collect();
    names.into_iter().fold(command, |command, name| {
        command.mut_subcommand(name, |sub| {
            if sub.get_arguments().any(|arg| arg.get_id() == "pages") {
                sub.mut_arg("pages", |arg| {
                    arg.value_parser(move |value: &str| PageRangeArg::parse(value, locale))
                })
            } else {
                sub
            }
        })
    })
}

/// Commit completo capturado no build de L2. A saída humana decide se o
/// abrevia; formatos estruturados recebem sempre o valor integral.
pub fn build_commit() -> Option<&'static str> {
    option_env!("TYPST_COMMIT_SHA")
}

fn write_argument_error_to(
    out: &mut impl std::io::Write,
    message: &str,
) -> std::io::Result<()> {
    out.write_all(message.as_bytes())?;
    out.flush()
}

fn exit_argument_error(message: &Message, locale: Locale) -> ! {
    let report = crate::diagnostic::format_cli_report(Severity::Error, message, &[], locale);
    let stderr = std::io::stderr();
    let mut out = stderr.lock();
    if let Err(_error) = write_argument_error_to(&mut out, &report) {
        std::process::exit(2);
    }
    std::process::exit(2);
}

/// Insere o subcomando canónico `compile` para a grafia histórica
/// `typst INPUT [OUTPUT] ...`. Help/version e subcomandos explícitos não são
/// alterados. A compatibilidade ocorre antes do parsing e não aparece no help.
fn normalize_legacy_args(args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut args: Vec<OsString> = args.into_iter().collect();
    if args.len() <= 1 {
        return args;
    }
    let tokens: Vec<&str> = args[1..].iter().filter_map(|arg| arg.to_str()).collect();
    let explicit_command = tokens.iter().any(|token| {
        matches!(
            *token,
            "compile"
                | "c"
                | "eval"
                | "fonts"
                | "completions"
                | "info"
                | "init"
                | "watch"
                | "w"
                | "query"
        )
    });
    let meta_only = tokens
        .iter()
        .any(|token| matches!(*token, "-h" | "--help" | "-V" | "--version"));
    if !explicit_command && !meta_only {
        args.insert(1, OsString::from("compile"));
    }
    args
}

#[cfg(test)]
mod p1360_ab_tests {
    use super::*;

    fn parsed_pretty(command: &str, spelling: Option<&str>) -> Option<bool> {
        let mut argv = vec!["typst", command, "p1360.typ"];
        if let Some(spelling) = spelling {
            argv.push(spelling);
        }
        let parsed =
            Args::try_parse_from(argv).expect("P1360 accepted spelling must parse");
        match parsed.command {
            Command::Compile(args) => args.compile.pretty,
            Command::Watch(args) => args.compile.pretty,
            _ => panic!("P1360 test selected an unexpected command"),
        }
    }

    #[test]
    fn p1360_ab_parser_tri_state_compile_watch_and_w() {
        for command in ["compile", "watch", "w"] {
            assert_eq!(parsed_pretty(command, None), None, "{command}: absent");
            assert_eq!(
                parsed_pretty(command, Some("--pretty")),
                Some(true),
                "{command}: bare"
            );
            assert_eq!(
                parsed_pretty(command, Some("--pretty=true")),
                Some(true),
                "{command}: true"
            );
            assert_eq!(
                parsed_pretty(command, Some("--pretty=false")),
                Some(false),
                "{command}: false"
            );
        }
    }

    #[test]
    fn p1360_ab_parser_separates_positional_and_rejects_invalid_booleans() {
        for command in ["compile", "watch", "w"] {
            let separate = Args::try_parse_from([
                "typst",
                command,
                "p1360.typ",
                "--pretty",
                "false",
            ])
            .expect(
                "the token after bare --pretty remains available to positional parsing",
            );
            let compile = match separate.command {
                Command::Compile(args) => args.compile,
                Command::Watch(args) => args.compile,
                _ => panic!("P1360 test selected an unexpected command"),
            };
            assert_eq!(compile.pretty, Some(true), "{command}: bare --pretty");
            assert_eq!(
                compile.output,
                Some(PathBuf::from("false")),
                "{command}: the separated token must be the output positional"
            );

            for invalid in ["--pretty=maybe", "--pretty="] {
                let error =
                    Args::try_parse_from(["typst", command, "p1360.typ", invalid])
                        .expect_err("an invalid explicit boolean must be rejected");
                assert_eq!(error.exit_code(), 2);
                let message = error.to_string();
                assert!(message.contains("--pretty"));
                if invalid.ends_with("maybe") {
                    assert!(message.contains("maybe"));
                }
                assert!(
                    message.contains("true") && message.contains("false"),
                    "diagnostic must expose the boolean domain: {message}"
                );
            }
        }
    }
}

#[cfg(test)]
mod p1500_font_path_tests {
    use super::*;
    use super::args::ENV_PATH_SEP;

    #[test]
    fn p1500_empty_slots_preserve_nonempty_order_and_duplicates() {
        let first = "p1500-first-font-dir";
        let second = "p1500-second-font-dir";
        let delimited = format!("{first}{ENV_PATH_SEP}{second}{ENV_PATH_SEP}");
        let parsed = Args::try_parse_from([
            "typst",
            "compile",
            "p1500.typ",
            "--font-path",
            "",
            "--font-path",
            delimited.as_str(),
            "--font-path",
            first,
            "--font-path=",
        ])
        .expect("P1500: tokens vazios devem parsear");
        let Command::Compile(args) = parsed.command else {
            panic!("P1500: compile esperado");
        };
        let intent =
            compile_intent(args.compile, HtmlSerialization::Crystalline, false, None, Locale::En);
        assert_eq!(
            intent.font_paths,
            vec![PathBuf::from(first), PathBuf::from(second), PathBuf::from(first)]
        );
    }
}

#[cfg(test)]
mod p1501_completion_shell_tests {
    use super::*;

    #[test]
    fn p1501_nushell_entra_no_dominio_sem_perder_shells_existentes() {
        for shell in ["bash", "elvish", "fish", "nushell", "powershell", "zsh"] {
            let parsed = Args::try_parse_from(["typst", "completions", shell])
                .unwrap_or_else(|error| panic!("{shell}: {error}"));
            assert!(matches!(parsed.command, Command::Completions(_)));
        }

        let invalid = Args::try_parse_from(["typst", "completions", "invalid-shell"])
            .expect_err("shell desconhecido deve continuar inválido");
        assert_eq!(invalid.exit_code(), 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use super::args::CompileArgs;

    fn os_args(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }

    #[test]
    fn p1293_c_html_serialization_compile_only_e_default_crystalline() {
        let omitted = Args::try_parse_from(["typst", "compile", "in.typ"])
            .expect("default deve parsear");
        let explicit = Args::try_parse_from([
            "typst",
            "compile",
            "in.typ",
            "--html-serialization",
            "vanilla",
        ])
        .expect("vanilla deve parsear");

        let Command::Compile(omitted) = omitted.command else { panic!() };
        let Command::Compile(explicit) = explicit.command else { panic!() };
        assert_eq!(omitted.html_serialization, HtmlSerialization::Crystalline);
        assert_eq!(explicit.html_serialization, HtmlSerialization::Vanilla);
        assert!(Args::try_parse_from([
            "typst",
            "compile",
            "in.typ",
            "--html-serialization",
            "other",
        ])
        .is_err());
        assert!(Args::try_parse_from([
            "typst",
            "watch",
            "in.typ",
            "--html-serialization",
            "vanilla",
        ])
        .is_err());
        assert!(Args::try_parse_from([
            "typst",
            "eval",
            "1",
            "--html-serialization",
            "vanilla",
        ])
        .is_err());
    }

    #[test]
    fn p1137_legacy_recebe_compile_implicito() {
        assert_eq!(
            normalize_legacy_args(os_args(&["typst", "main.typ", "out.pdf"])),
            os_args(&["typst", "compile", "main.typ", "out.pdf"]),
        );
    }

    #[test]
    fn p1137_subcomando_e_meta_nao_sao_reescritos() {
        for args in [
            os_args(&["typst", "compile", "main.typ"]),
            os_args(&["typst", "c", "main.typ"]),
            os_args(&["typst", "eval", "1 + 1"]),
            os_args(&["typst", "--help"]),
        ] {
            assert_eq!(normalize_legacy_args(args.clone()), args);
        }
    }

    #[test]
    fn p1137_cert_flag_vence_env_e_env_e_fallback() {
        assert_eq!(
            resolve_cert_path(
                Some(PathBuf::from("flag.pem")),
                Some(OsString::from("env.pem")),
            ),
            Some(PathBuf::from("flag.pem")),
        );
        assert_eq!(
            resolve_cert_path(None, Some(OsString::from("env.pem"))),
            Some(PathBuf::from("env.pem")),
        );
    }

    #[test]
    fn p1140_6_no_pdf_tags_pertence_a_compile_e_watch() {
        for command in ["compile", "watch", "w"] {
            let args =
                Args::try_parse_from(["typst", command, "in.typ", "--no-pdf-tags"])
                    .expect("flag deve ser aceite");
            let compile = match args.command {
                Command::Compile(args) => args.compile,
                Command::Watch(args) => args.compile,
                _ => panic!("comando inesperado"),
            };
            assert!(compile.no_pdf_tags);
            assert!(!compile.compact, "eixos devem permanecer independentes");
        }
    }

    #[test]
    fn p1359_pdf_tagged_tristate_parseia_e_chega_ao_compile_intent() {
        let cases = [
            (vec!["typst", "compile", "in.typ", "--pdf-tagged"], Some(true)),
            (vec!["typst", "compile", "in.typ", "--pdf-tagged=true"], Some(true)),
            (vec!["typst", "compile", "in.typ", "--pdf-tagged=false"], Some(false)),
            (vec!["typst", "compile", "in.typ"], None),
            (vec!["typst", "watch", "in.typ", "--pdf-tagged"], Some(true)),
            (vec!["typst", "watch", "in.typ", "--pdf-tagged=false"], Some(false)),
            (vec!["typst", "w", "in.typ", "--pdf-tagged=true"], Some(true)),
        ];

        for (argv, expected) in cases {
            let parsed = Args::try_parse_from(argv).expect("forma P1359 deve parsear");
            let compile = match parsed.command {
                Command::Compile(args) => args.compile,
                Command::Watch(args) => args.compile,
                _ => panic!("comando compile/watch esperado"),
            };
            assert_eq!(compile.pdf_tagged, expected);
            let intent =
                compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
            assert_eq!(intent.pdf_tagged, expected);
        }
    }

    #[test]
    fn p1359_pdf_tagged_exige_equals_e_bool_valido() {
        let cases = [
            (
                vec!["typst", "compile", "in.typ", "out.pdf", "--pdf-tagged", "false"],
                "unexpected argument 'false'",
            ),
            (
                vec!["typst", "compile", "in.typ", "--pdf-tagged=maybe"],
                "invalid value 'maybe'",
            ),
            (
                vec!["typst", "compile", "in.typ", "out.pdf", "--pdf-tagged="],
                "a value is required",
            ),
        ];

        for (argv, expected) in cases {
            let error =
                Args::try_parse_from(argv).expect_err("forma inválida deve falhar");
            assert!(
                error.to_string().contains(expected),
                "esperava {expected:?}; erro: {error}"
            );
        }
    }

    #[test]
    fn p1285_eval_e_query_aceitam_yaml_com_variantes_distintas() {
        let eval =
            Args::try_parse_from(["typst", "eval", "sys.version", "--format", "yaml"])
                .expect("eval --format yaml deve ser aceite");
        let Command::Eval(eval) = eval.command else {
            panic!("comando eval esperado");
        };
        assert!(matches!(eval.format, EvalFormat::Yaml));

        let query =
            Args::try_parse_from(["typst", "query", "-", "metadata", "--format", "yaml"])
                .expect("query --format yaml deve ser aceite");
        let Command::Query(query) = query.command else {
            panic!("comando query esperado");
        };
        assert!(matches!(query.format, QueryFormat::Yaml));
    }

    #[test]
    fn p1401_eval_in_transporta_path_e_hifen() {
        for input in ["doc.typ", "-"] {
            let parsed = Args::try_parse_from([
                "typst",
                "eval",
                "query(heading).len()",
                "--in",
                input,
            ])
            .expect("eval --in deve parsear");
            let Command::Eval(eval) = parsed.command else {
                panic!("eval esperado");
            };
            assert_eq!(eval.input.as_deref(), Some(Path::new(input)));
        }
    }

    // ── P1468 (RED — Agente B) — flag `compile --pages`. `CompileArgs`
    // ainda não tem o campo `pages` neste baseline; este módulo falha por
    // erro de compilação até `PageRangeArg`/`CompileArgs.pages`/
    // `CompileIntent.pages` serem materializados (Agente A, em paralelo),
    // conforme `shell/cli.md` §P1468.
    use typst_core::entities::document_format_options::{PageRange, PageRanges};

    fn single_page_ranges(n: usize) -> PageRanges {
        let p = std::num::NonZeroUsize::new(n).unwrap();
        PageRanges::new(vec![PageRange { start: Some(p), end: Some(p) }])
    }

    fn compile_args_for(argv: &[&str]) -> CompileArgs {
        let parsed = Args::try_parse_from(argv).expect("forma P1468 deve parsear");
        match parsed.command {
            Command::Compile(args) => args.compile,
            Command::Watch(args) => args.compile,
            _ => panic!("comando compile/watch esperado"),
        }
    }

    #[test]
    fn p1468_pages_absent_is_none_in_args_and_intent() {
        let compile = compile_args_for(&["typst", "compile", "in.typ"]);
        assert_eq!(compile.pages, None);
        let intent = compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
        assert_eq!(intent.pages, None);
    }

    #[test]
    fn p1468_pages_single_token_parses_single_page_range() {
        let compile = compile_args_for(&["typst", "compile", "in.typ", "--pages=3"]);
        let intent = compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
        assert_eq!(intent.pages, Some(single_page_ranges(3)));
    }

    #[test]
    fn p1468_pages_closed_range_parses_start_and_end() {
        let compile = compile_args_for(&["typst", "compile", "in.typ", "--pages=2-5"]);
        let intent = compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
        assert_eq!(
            intent.pages,
            Some(PageRanges::new(vec![PageRange {
                start: Some(std::num::NonZeroUsize::new(2).unwrap()),
                end: Some(std::num::NonZeroUsize::new(5).unwrap()),
            }]))
        );
    }

    #[test]
    fn p1468_pages_open_at_end_parses_start_only() {
        let compile = compile_args_for(&["typst", "compile", "in.typ", "--pages=3-"]);
        let intent = compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
        assert_eq!(
            intent.pages,
            Some(PageRanges::new(vec![PageRange {
                start: Some(std::num::NonZeroUsize::new(3).unwrap()),
                end: None,
            }]))
        );
    }

    #[test]
    fn p1468_pages_open_at_start_parses_end_only() {
        let compile = compile_args_for(&["typst", "compile", "in.typ", "--pages=-2"]);
        let intent = compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
        assert_eq!(
            intent.pages,
            Some(PageRanges::new(vec![PageRange {
                start: None,
                end: Some(std::num::NonZeroUsize::new(2).unwrap()),
            }]))
        );
    }

    #[test]
    fn p1468_pages_multiple_tokens_with_space_are_trimmed() {
        let compile = compile_args_for(&["typst", "compile", "in.typ", "--pages=1, 2"]);
        let intent = compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
        assert_eq!(
            intent.pages,
            Some(PageRanges::new(vec![
                PageRange {
                    start: Some(std::num::NonZeroUsize::new(1).unwrap()),
                    end: Some(std::num::NonZeroUsize::new(1).unwrap()),
                },
                PageRange {
                    start: Some(std::num::NonZeroUsize::new(2).unwrap()),
                    end: Some(std::num::NonZeroUsize::new(2).unwrap()),
                },
            ]))
        );
    }

    #[test]
    fn p1468_pages_compile_watch_and_alias_all_accept_the_flag() {
        for command in ["compile", "watch", "w"] {
            let compile = compile_args_for(&["typst", command, "in.typ", "--pages=2"]);
            assert!(compile.pages.is_some(), "{command}");
            let intent =
                compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
            assert_eq!(intent.pages, Some(single_page_ranges(2)), "{command}");
        }
    }

    #[test]
    fn p1468_pages_seven_schema_negatives_use_cli_specific_messages() {
        let cases = [
            ("", "page range must not be empty"),
            ("1--3", "page range must have a single hyphen"),
            ("-", "page range must have start or end"),
            ("abc", "not a valid page number"),
            ("0", "page numbers start at one"),
            // Mensagem CLI-only, DIFERENTE da versão documental
            // ("start of page range cannot be larger than end") —
            // `shell/cli.md` P1468 confirma que são dois pontos de
            // validação distintos, não o mesmo texto reaproveitado.
            ("3-1", "page range must end at a page after the start"),
        ];

        for (token, expected) in cases {
            let argv = ["typst", "compile", "in.typ", &format!("--pages={token}")];
            let error = Args::try_parse_from(argv)
                .expect_err(&format!("token {token:?} deveria falhar"));
            assert!(
                error.to_string().contains(expected),
                "token {token:?}: esperava {expected:?}; erro: {error}"
            );
        }
    }

    #[test]
    fn adr0133_scan_locale_reads_the_flag_then_the_environment() {
        let argv = |items: &[&str]| -> Vec<OsString> { items.iter().map(OsString::from).collect() };
        let env = |value: &str| Some(OsString::from(value));
        assert_eq!(scan_locale(&argv(&["typst", "compile", "a.typ"]), None), Locale::En);
        assert_eq!(scan_locale(&argv(&["typst", "--locale", "pt-BR"]), None), Locale::PtBr);
        assert_eq!(scan_locale(&argv(&["typst", "--locale=PT-br"]), None), Locale::PtBr);
        assert_eq!(scan_locale(&argv(&["typst", "a.typ"]), env("pt-BR")), Locale::PtBr);
        assert_eq!(
            scan_locale(&argv(&["typst", "--locale=en", "a.typ"]), env("pt-BR")),
            Locale::En,
            "the flag wins over the environment"
        );
        assert_eq!(
            scan_locale(&argv(&["typst", "--locale=pt-BR", "--locale", "en"]), None),
            Locale::En,
            "the last flag wins"
        );
        assert_eq!(scan_locale(&argv(&["typst", "--", "--locale=pt-BR"]), None), Locale::En);
        assert_eq!(scan_locale(&argv(&["typst", "--locale=xx"]), None), Locale::En);
    }

    #[test]
    fn adr0133_pages_errors_follow_the_locale_of_the_command() {
        let message = |locale: Locale| {
            localized_command(locale)
                .try_get_matches_from(["typst", "compile", "in.typ", "--pages=0"])
                .expect_err("page 0 is rejected")
                .to_string()
        };
        assert!(message(Locale::En).contains("page numbers start at one"), "{}", message(Locale::En));
        let pt = message(Locale::PtBr);
        assert!(pt.contains("invalid value '0' for '--pages <PAGES>'"), "{pt}");
        assert!(pt.contains("os números de página começam em um"), "{pt}");
        assert!(localized_command(Locale::PtBr)
            .try_get_matches_from(["typst", "watch", "in.typ", "--pages=3-1"])
            .expect_err("reversed range is rejected")
            .to_string()
            .contains("invalid value '3-1'"));
    }

    // ── P1469 (RED — Agente B) — flag `compile --pdf-standard` pública
    // (contrato de linguagem, escopo reduzido — ver `shell/cli.md` P1469,
    // e a retificação da secção `## P1286` no mesmo L0). `CompileArgs`
    // ainda tem só `_pdf_standard: Option<String>` (oculto, descartado)
    // neste baseline (`65e68ad45dcbfd8db00aeda78d0d2fbaaadefb27`); este
    // módulo falha por erro de compilação até `PdfStandardArg`/
    // `CompileArgs.pdf_standard`/`CompileIntent.pdf_standard` serem
    // materializados (Agente A, em paralelo).
    use typst_core::entities::document_format_options::PdfStandard;

    #[test]
    fn p1469_pdf_standard_absent_is_empty_in_args_and_intent() {
        let compile = compile_args_for(&["typst", "compile", "in.typ"]);
        assert!(compile.pdf_standard.is_empty());
        let intent = compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
        assert!(intent.pdf_standard.is_empty());
    }

    #[test]
    fn p1469_pdf_standard_single_name_parses_to_one_element() {
        let compile =
            compile_args_for(&["typst", "compile", "in.typ", "--pdf-standard=a-2b"]);
        assert_eq!(compile.pdf_standard.len(), 1);
        let intent = compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
        assert_eq!(intent.pdf_standard, vec![PdfStandard::A2b]);
    }

    #[test]
    fn p1469_pdf_standard_multiple_names_comma_separated_parses_in_order() {
        let compile =
            compile_args_for(&["typst", "compile", "in.typ", "--pdf-standard=a-2b,ua-1"]);
        let intent = compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
        assert_eq!(intent.pdf_standard, vec![PdfStandard::A2b, PdfStandard::Ua1]);
    }

    #[test]
    fn p1469_pdf_standard_all_seventeen_names_are_individually_valid_clap_values() {
        for name in [
            "1.4", "1.5", "1.6", "1.7", "2.0", "a-1b", "a-1a", "a-2b", "a-2u", "a-2a",
            "a-3b", "a-3u", "a-3a", "a-4", "a-4f", "a-4e", "ua-1",
        ] {
            let argv = ["typst", "compile", "in.typ", &format!("--pdf-standard={name}")];
            Args::try_parse_from(argv)
                .unwrap_or_else(|e| panic!("nome {name:?} deveria parsear: {e}"));
        }
    }

    #[test]
    fn p1469_pdf_standard_invalid_name_uses_clap_native_message_with_possible_values() {
        let error =
            Args::try_parse_from(["typst", "compile", "in.typ", "--pdf-standard=3.0"])
                .expect_err("nome inválido deve falhar");
        let rendered = error.to_string();
        assert!(
            rendered.contains("invalid value '3.0'"),
            "erro deve nomear o valor inválido (mensagem nativa do clap): {rendered}"
        );
        assert!(
            rendered.contains("possible values"),
            "erro deve listar os valores possíveis (comportamento nativo do clap, \
             não replicado manualmente): {rendered}"
        );
    }

    #[test]
    fn p1469_pdf_standard_compile_watch_and_alias_all_accept_the_flag() {
        for command in ["compile", "watch", "w"] {
            let compile =
                compile_args_for(&["typst", command, "in.typ", "--pdf-standard=a-4"]);
            assert_eq!(compile.pdf_standard.len(), 1, "{command}");
            let intent =
                compile_intent(compile, HtmlSerialization::Crystalline, false, None, Locale::En);
            assert_eq!(intent.pdf_standard, vec![PdfStandard::A4], "{command}");
        }
    }

    #[test]
    fn p1484_bundle_cli_compile_watch_eval_e_combinacoes() {
        use typst_core::entities::compiler_features::Feature;
        for command in ["compile", "watch"] {
            let parsed = Args::try_parse_from([
                "typst",
                command,
                "in.typ",
                "--features",
                "html,bundle,a11y-extras,bundle",
            ])
            .expect("features combinadas devem parsear");
            let args = match parsed.command {
                Command::Compile(args) => args.compile,
                Command::Watch(args) => args.compile,
                _ => panic!("compile/watch esperado"),
            };
            let intent =
                compile_intent(args, HtmlSerialization::Crystalline, false, None, Locale::En);
            assert!(intent.features.contains(Feature::Bundle), "{command}");
            assert!(intent.features.contains(Feature::Html), "{command}");
            assert!(intent.features.contains(Feature::A11yExtras), "{command}");
        }
        let parsed = Args::try_parse_from([
            "typst",
            "eval",
            "type(asset)",
            "--features",
            "bundle",
        ])
        .expect("eval --features bundle deve parsear");
        let Command::Eval(args) = parsed.command else { panic!("eval esperado") };
        let features = resolve_features(&args.features);
        assert!(features.contains(Feature::Bundle));
        assert!(!features.contains(Feature::Html));
        assert!(!features.contains(Feature::A11yExtras));
        assert!(!resolve_features(&[]).contains(Feature::Bundle));
        assert!(Args::try_parse_from([
            "typst",
            "eval",
            "type(asset)",
            "--features",
            "unknown",
        ])
        .is_err());
    }
}

#[cfg(test)]
mod argument_stderr_tests {
    use super::write_argument_error_to;
    use std::io::{self, Write};

    struct Sink {
        bytes: Vec<u8>,
        limit: usize,
        write_error: Option<i32>,
        flush_error: Option<i32>,
        flushes: usize,
    }

    impl Write for Sink {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if let Some(code) = self.write_error {
                return Err(io::Error::from_raw_os_error(code));
            }
            let count = bytes.len().min(self.limit);
            self.bytes.extend_from_slice(&bytes[..count]);
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            match self.flush_error {
                Some(code) => Err(io::Error::from_raw_os_error(code)),
                None => Ok(()),
            }
        }
    }

    fn sink() -> Sink {
        Sink {
            bytes: Vec::new(),
            limit: 3,
            write_error: None,
            flush_error: None,
            flushes: 0,
        }
    }

    #[test]
    fn argument_stderr_completes_partial_writes_and_preserves_literal_bytes() {
        for message in [
            "error: invalid document ID: expected a UUID (e.g., f81d4fae-7dec-11d0-a765-00a0c91e6bf6)\n",
            "error: invalid input 'bad': expected the form key=value\n",
        ] {
            let mut out = sink();
            write_argument_error_to(&mut out, message).expect("healthy test sink");
            assert_eq!(out.bytes, message.as_bytes());
            assert_eq!(out.flushes, 1);
        }
    }

    #[test]
    fn argument_stderr_retains_actual_write_failure_without_flush() {
        let mut out = sink();
        out.write_error = Some(28);
        let error = write_argument_error_to(&mut out, "error: invalid input\n")
            .expect_err("injected write failure");
        assert_eq!(error.raw_os_error(), Some(28));
        assert!(out.bytes.is_empty());
        assert_eq!(out.flushes, 0);
    }

    #[test]
    fn argument_stderr_retains_actual_flush_failure_after_original_bytes() {
        let mut out = sink();
        out.flush_error = Some(5);
        let message = "error: invalid input\n";
        let error = write_argument_error_to(&mut out, message)
            .expect_err("injected flush failure");
        assert_eq!(error.raw_os_error(), Some(5));
        assert_eq!(out.bytes, message.as_bytes());
        assert_eq!(out.flushes, 1);
    }
}

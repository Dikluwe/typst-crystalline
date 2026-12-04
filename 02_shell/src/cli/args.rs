//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/args.md
//! @prompt-hash 31c3e77c
//! @layer L2
//! @updated 2026-12-03
//!
//! Clap argument structs and value enums of the CLI (ADR-0109 atomization of `shell/cli.md`).

use std::path::PathBuf;

use clap::builder::TypedValueParser;

use crate::catalog::Locale;

use super::page_range::PageRangeArg;
use super::pdf_standard::PdfStandardArg;

/// Separador de paths em env vars estilo `PATH` (Passo 123).
///
/// Alinhado com vanilla typst-cli: `':'` em Unix, `';'` em Windows.
/// Usado por `--font-path` para suportar `TYPST_FONT_PATHS=/a:/b`.
pub(super) const ENV_PATH_SEP: char = if cfg!(windows) { ';' } else { ':' };

/// P1500: aceita valores vazios sem os transformar em diretórios de fontes.
fn font_path_value_parser() -> impl TypedValueParser<Value = Option<PathBuf>> {
    clap::builder::OsStringValueParser::new()
        .map(|value| (!value.is_empty()).then(|| value.into()))
}

/// Modo de coloração para diagnostics (ADR-0048).
///
/// Enum dedicada a *diagnóstico do compilador*; não confundir com
/// `clap::ColorChoice` (que controla o output do próprio clap).
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ColorWhen {
    /// Cores activas se stderr é terminal e `NO_COLOR` ausente.
    Auto,
    /// Cores sempre activas, mesmo em pipe.
    Always,
    /// Cores sempre desactivadas.
    Never,
}

/// Formato de saída do compilador (P866).
///
/// Alinhado com o vanilla (`typst-cli/src/args.rs::OutputFormat`) mas
/// restrito aos formatos paginados suportados pelo subset actual do
/// cristalino. `Html` e `Bundle` ficam fora de escopo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum OutputFormat {
    /// PDF — formato principal, implementado.
    Pdf,
    /// PNG — requer rasterização (não implementada no cristalino).
    Png,
    /// SVG — requer exporter SVG (não implementado no cristalino).
    Svg,
    /// HTML semântico — backend experimental, sem layout paginado.
    Html,
    /// Directory containing bundle documents and assets.
    Bundle,
}

/// How diagnostics are printed (`--diagnostic-format`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum DiagnosticFormat {
    #[default]
    Human,
    Short,
}

/// The language of the compiler's messages (`--locale`; ADR-0133 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum LocaleArg {
    /// The vanilla text.
    #[default]
    #[value(name = "en")]
    En,
    /// Brazilian Portuguese.
    #[value(name = "pt-BR")]
    PtBr,
}

impl From<LocaleArg> for Locale {
    fn from(value: LocaleArg) -> Self {
        match value {
            LocaleArg::En => Locale::En,
            LocaleArg::PtBr => Locale::PtBr,
        }
    }
}

/// Format of the `--deps` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum DepsFormat {
    #[default]
    Json,
    Zero,
    Make,
}

/// Target of `eval` (`--target`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum EvalTarget {
    #[default]
    Paged,
    Html,
}

/// Options shared by commands that build a world, as in the language's CLI.
#[derive(Debug, clap::Args)]
pub(super) struct WorldOptionArgs {
    /// How to print diagnostics.
    #[arg(
        long = "diagnostic-format",
        env = "TYPST_DIAGNOSTIC_FORMAT",
        value_enum,
        default_value_t
    )]
    pub(super) diagnostic_format: DiagnosticFormat,
    /// Ensures system fonts won't be searched.
    #[arg(long = "ignore-system-fonts", env = "TYPST_IGNORE_SYSTEM_FONTS")]
    pub(super) ignore_system_fonts: bool,
    /// Ensures fonts embedded into Typst won't be considered.
    #[arg(long = "ignore-embedded-fonts", env = "TYPST_IGNORE_EMBEDDED_FONTS")]
    pub(super) ignore_embedded_fonts: bool,
    /// The document's creation date as a UNIX timestamp.
    #[arg(
        long = "creation-timestamp",
        env = "SOURCE_DATE_EPOCH",
        value_name = "UNIX_TIMESTAMP"
    )]
    pub(super) creation_timestamp: Option<i64>,
    /// Number of parallel jobs; accepted for compatibility.
    #[arg(long = "jobs", short = 'j', value_name = "JOBS")]
    pub(super) jobs: Option<std::num::NonZeroUsize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub(super) enum FeatureArg {
    Html,
    A11yExtras,
    Bundle,
}

pub(super) fn resolve_features(
    values: &[FeatureArg],
) -> typst_core::entities::compiler_features::Features {
    use typst_core::entities::compiler_features::{Feature, Features};
    let mut features = Features::default();
    for value in values {
        match value {
            FeatureArg::Html => features.enable(Feature::Html),
            FeatureArg::A11yExtras => features.enable(Feature::A11yExtras),
            FeatureArg::Bundle => features.enable(Feature::Bundle),
        }
    }
    features
}

#[derive(Debug, clap::Args)]
pub(super) struct CompileArgs {
    /// Enables in-development compiler features.
    #[arg(long = "features", env = "TYPST_FEATURES", value_enum, value_delimiter = ',', action = clap::ArgAction::Append)]
    pub(super) features: Vec<FeatureArg>,
    #[command(flatten)]
    pub(super) world: WorldOptionArgs,
    /// File path to which a list of current compilation's dependencies will be written.
    #[arg(long = "deps", value_name = "PATH")]
    pub(super) deps: Option<PathBuf>,
    /// File format to use for dependencies.
    #[arg(long = "deps-format", value_enum, default_value_t)]
    pub(super) deps_format: DepsFormat,
    /// Deprecated: Makefile dependencies.
    #[arg(long = "make-deps", value_name = "PATH", hide = true)]
    pub(super) make_deps: Option<PathBuf>,
    /// Input .typ file.
    pub(super) input: Option<PathBuf>,

    /// Output PDF file (positional). Defaults to input with `.pdf`
    /// extension if omitted. `-o/--output` flag takes precedence.
    pub(super) output: Option<PathBuf>,

    /// Output PDF file. Alternative to the positional argument;
    /// wins if both are provided.
    #[arg(short = 'o', long = "output", value_name = "FILE")]
    pub(super) output_flag: Option<PathBuf>,

    /// Project root directory. Used to locate the main file and
    /// (in future) virtualize imports. Defaults to the parent
    /// directory of `input`, or `.` if input has no parent.
    #[arg(long = "root", env = "TYPST_ROOT", value_name = "DIR")]
    pub(super) root: Option<PathBuf>,

    /// Additional directories to search for fonts. May be repeated.
    /// Also accepts a single value with `:` (Unix) / `;` (Windows)
    /// as separator, e.g. via `TYPST_FONT_PATHS=/a:/b`.
    /// Invalid paths are silently skipped by the font discoverer.
    #[arg(
        long = "font-path",
        env = "TYPST_FONT_PATHS",
        value_name = "DIR",
        value_delimiter = ENV_PATH_SEP,
        value_parser = font_path_value_parser(),
        action = clap::ArgAction::Append,
    )]
    pub(super) font_paths: Vec<Option<PathBuf>>,

    /// Show an extended third hint for show-rule recursion errors.
    #[arg(long = "full-error", action = clap::ArgAction::SetTrue)]
    pub(super) full_error: bool,

    /// P507 — escreve tempos das fases do pipeline em JSON.
    #[arg(long = "timings-json", value_name = "FILE")]
    pub(super) timings_json: Option<PathBuf>,

    /// P617 — UUID externo para fixar o `DocumentID` do pacote XMP entre
    /// compilações. `InstanceID` continua aleatório.
    #[arg(long = "document-id", env = "CRYSTALLINE_DOCUMENT_ID", value_name = "UUID")]
    pub(super) document_id: Option<String>,

    /// P694 — par `chave=valor` exposto em `sys.inputs`. Repetível. Os valores
    /// são sempre strings (paridade vanilla: `--input n=42` → `sys.inputs.n == "42"`).
    #[arg(long = "input", value_name = "chave=valor", action = clap::ArgAction::Append)]
    pub(super) inputs: Vec<String>,

    /// P866 — formato de saída explícito. Vence a detecção por extensão.
    #[arg(long = "format", short = 'f', value_enum, value_name = "FORMAT")]
    pub(super) format: Option<OutputFormat>,

    /// P956 — Emitir content streams no formato compacto (operadores mínimos,
    /// PDF menor). Por omissão emite-se o modo verbose, com a semântica de
    /// operadores do vanilla. Sem efeito em `--format png|svg`.
    #[arg(long = "compact", action = clap::ArgAction::SetTrue)]
    pub(super) compact: bool,

    /// Pretty-print the selected output format when supported.
    /// An omitted value is equivalent to `--pretty=true`; an explicit value
    /// must use `=` so the absent state remains distinguishable in L4.
    #[arg(
        long = "pretty",
        num_args = 0..=1,
        default_missing_value = "true",
        require_equals = true
    )]
    pub(super) pretty: Option<bool>,

    /// The PPI (pixels per inch) to use for PNG export.
    #[arg(long = "ppi")]
    pub(super) ppi: Option<f64>,

    /// Define explicitamente se PDFs devem conter estrutura lógica tagueada.
    /// Sem valor, `--pdf-tagged` equivale a `--pdf-tagged=true`.
    #[arg(
        long = "pdf-tagged",
        num_args = 0..=1,
        default_missing_value = "true",
        require_equals = true
    )]
    pub(super) pdf_tagged: Option<bool>,

    /// Desativar a estrutura lógica PDF. Por omissão, PDFs são tagueados.
    #[arg(long = "no-pdf-tags", action = clap::ArgAction::SetTrue)]
    pub(super) no_pdf_tags: bool,

    /// **P1469** (escopo reduzido — contrato de linguagem; retificação de
    /// P1286, que a mantinha oculta/descartada) — conjunto de standards
    /// PDF. Ausente = delega ao documento/default. Lista crua, **não**
    /// validada como `PdfStandards` em L2 (a validação de conflitos entre
    /// nomes pertence a `entities::document_format_options::PdfStandards`,
    /// consumida por `infra/pipeline.md`/`wiring.md`).
    #[arg(long = "pdf-standard", value_enum, value_delimiter = ',')]
    pub(super) pdf_standard: Vec<PdfStandardArg>,

    /// P980 — FERRAMENTA DE DIAGNÓSTICO: emite o PDF do oráculo de
    /// paridade de operador (transformações `Tj`/`TJ` e futuras checks de
    /// paridade) em vez do PDF normal. Não é um formato de produção.
    #[arg(long = "oracle-pdf", action = clap::ArgAction::SetTrue)]
    pub(super) oracle_pdf: bool,

    /// **P1468** — quais páginas exportar no PDF. Ausente = todas. Tokens
    /// separados por vírgula, cada um `N`, `A-B`, `A-` ou `-B` (números
    /// físicos, 1-indexed, não afetados pelo contador de página da
    /// linguagem). Só afeta o export PDF (ver scope-out medido em
    /// `shell/cli.md` P1468: PNG/SVG multi-ficheiro não existe ainda).
    #[arg(long = "pages", value_delimiter = ',')]
    pub(super) pages: Option<Vec<PageRangeArg>>,
}

#[derive(Debug, clap::Args)]
pub(super) struct CompileCommandArgs {
    #[command(flatten)]
    pub(super) compile: CompileArgs,

    /// Select the HTML escaping profile. This only affects HTML output.
    #[arg(long = "html-serialization", value_enum, default_value_t)]
    pub(super) html_serialization: HtmlSerialization,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, Default)]
pub enum HtmlSerialization {
    #[default]
    Crystalline,
    Vanilla,
}

#[derive(Debug, clap::Args)]
pub(super) struct WatchArgs {
    #[command(flatten)]
    pub(super) compile: CompileArgs,
    #[arg(long = "no-serve")]
    pub(super) no_serve: bool,
    #[arg(long = "no-reload")]
    pub(super) no_reload: bool,
    #[arg(long = "port")]
    pub(super) port: Option<u16>,
}

/// Shells aceites pelo subcomando público `completions` (P1501).
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
#[clap(rename_all = "lowercase")]
pub enum CompletionShell {
    Bash,
    Elvish,
    Fish,
    Nushell,
    PowerShell,
    Zsh,
}

#[derive(Debug, clap::Args)]
pub(super) struct CompletionsArgs {
    /// Shell to generate completions for.
    #[arg(value_enum)]
    pub(super) shell: CompletionShell,
}

#[derive(Debug, clap::Args)]
pub(super) struct InfoArgs {
    /// Machine-readable output format.
    #[arg(long, short = 'f', value_enum)]
    pub(super) format: Option<InfoFormat>,
    /// Pretty-print JSON output.
    #[arg(long, requires = "format")]
    pub(super) pretty: bool,
}

#[derive(Debug, clap::Args)]
pub(super) struct InitArgs {
    /// Template package, with an optional explicit version.
    pub(super) template: String,
    /// Directory to create. Defaults to the package name.
    pub(super) directory: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum InfoFormat {
    Json,
}

#[derive(Debug, clap::Args)]
pub(super) struct FontsArgs {
    /// Additional directories to search recursively for fonts.
    #[arg(
        long = "font-path",
        env = "TYPST_FONT_PATHS",
        value_name = "DIR",
        value_delimiter = ENV_PATH_SEP,
        value_parser = font_path_value_parser(),
        action = clap::ArgAction::Append,
    )]
    pub(super) font_paths: Vec<Option<PathBuf>>,
    /// Do not discover fonts installed in the operating system.
    #[arg(long)]
    pub(super) ignore_system_fonts: bool,
    /// Ensures fonts embedded into Typst won't be considered.
    #[arg(long, env = "TYPST_IGNORE_EMBEDDED_FONTS")]
    pub(super) ignore_embedded_fonts: bool,
    /// Also list style variants of each font family.
    #[arg(long)]
    pub(super) variants: bool,
}

#[derive(Debug, clap::Args)]
pub(super) struct QueryArgs {
    pub(super) input: PathBuf,
    pub(super) selector: String,
    #[arg(long)]
    pub(super) field: Option<String>,
    #[arg(long)]
    pub(super) one: bool,
    #[arg(long, default_value = "json")]
    pub(super) format: QueryFormat,
    #[arg(long)]
    pub(super) pretty: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, Default)]
pub enum QueryFormat {
    #[default]
    Json,
    Yaml,
}

#[derive(Debug, clap::Args)]
pub(super) struct EvalArgs {
    /// The piece of Typst code to evaluate.
    pub(super) expression: String,
    /// Evaluate with context from this input document (`-` reads stdin).
    #[arg(long = "in", value_name = "INPUT")]
    pub(super) input: Option<PathBuf>,
    /// Output serialization format.
    #[arg(long, default_value = "json")]
    pub(super) format: EvalFormat,
    /// Pretty-print JSON output.
    #[arg(long)]
    pub(super) pretty: bool,
    /// Enables in-development compiler features.
    #[arg(long = "features", env = "TYPST_FEATURES", value_enum, value_delimiter = ',', action = clap::ArgAction::Append)]
    pub(super) features: Vec<FeatureArg>,
    #[command(flatten)]
    pub(super) world: WorldOptionArgs,
    /// Configures the project root (for absolute paths).
    #[arg(long = "root", env = "TYPST_ROOT", value_name = "DIR")]
    pub(super) root: Option<PathBuf>,
    /// Add a string key-value pair visible through `sys.inputs`.
    #[arg(long = "input", value_name = "key=value", action = clap::ArgAction::Append)]
    pub(super) inputs: Vec<String>,
    /// Adds additional directories that are recursively searched for fonts.
    #[arg(
        long = "font-path",
        env = "TYPST_FONT_PATHS",
        value_name = "DIR",
        value_delimiter = ENV_PATH_SEP,
        value_parser = font_path_value_parser(),
        action = clap::ArgAction::Append,
    )]
    pub(super) font_paths: Vec<Option<PathBuf>>,
    /// The target to compile for.
    #[arg(long = "target", value_enum, default_value_t)]
    pub(super) target: EvalTarget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, Default)]
pub enum EvalFormat {
    #[default]
    Json,
    Yaml,
    Raw,
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use clap::Parser;

    use crate::catalog::Locale;

    use super::super::intent::compile_intent;
    use super::super::{Args, Command};
    use super::{
        resolve_features, EvalFormat, HtmlSerialization, QueryFormat, ENV_PATH_SEP,
    };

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
        let intent = compile_intent(
            args.compile,
            HtmlSerialization::Crystalline,
            false,
            None,
            Locale::En,
        );
        assert_eq!(
            intent.font_paths,
            vec![PathBuf::from(first), PathBuf::from(second), PathBuf::from(first)]
        );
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
            let intent = compile_intent(
                compile,
                HtmlSerialization::Crystalline,
                false,
                None,
                Locale::En,
            );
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
            let intent = compile_intent(
                args,
                HtmlSerialization::Crystalline,
                false,
                None,
                Locale::En,
            );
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

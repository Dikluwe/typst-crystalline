//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/intent.md
//! @prompt-hash 19f57744
//! @layer L2
//! @updated 2026-12-03
//!
//! Intent carriers and the translation of arguments into intents (ADR-0109 atomization of `shell/cli.md`).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::CommandFactory;
use typst_core::entities::document_format_options::{PageRanges, PdfStandard};
use typst_core::entities::source_result::{Message, MessageArg, MessageKey};

use crate::catalog::Locale;

use super::args::{
    CompileArgs, CompletionShell, DepsFormat, DiagnosticFormat, EvalFormat, EvalTarget,
    HtmlSerialization, InfoFormat, OutputFormat, QueryFormat, resolve_features,
};
use super::resolve::{resolve_output_format_with, resolve_output_with, resolve_root_with};
use super::{exit_argument_error, Args};

/// Intenção de execução — output puro de L2 para L4 (ADR-0049).
///
/// L2 traduz argumentos + env vars + isatty para este struct.
/// L4 consome directamente sem conhecer clap ou env vars.
#[derive(Debug, Clone)]
pub struct CompileIntent {
    /// The language of the compiler's messages (`--locale`).
    pub locale: Locale,
    pub features: typst_core::entities::compiler_features::Features,
    pub input: PathBuf,
    pub output: PathBuf,
    /// P866 — formato de saída resolvido pela extensão ou `--format`.
    pub output_format: OutputFormat,
    /// Raw L2 choice; L4 maps it to the L3 serializer mode.
    pub html_serialization: HtmlSerialization,
    pub root: PathBuf,
    pub font_paths: Vec<PathBuf>,
    pub colored: bool,
    /// **P350c — flag de "erro completo"** (capacidade interna; origem desta flag).
    /// Quando ligada, o erro de recursão de `#show` ganha um 3º hint classificando
    /// cíclico/não-convergente (a capacidade vive em L1, `EvalContext::full_error`).
    /// **Débito P350c**: (1) o parsing CLI (`--full-error` em `Args` → aqui — hoje
    /// `parse()` fixa `false`); (2) o fio desta flag até L1 pelo caminho **interno**
    /// de L3 (a assinatura pública de `compile_to_pdf_bytes` **não** muda). Até o
    /// débito, este campo é a **casa** da origem (ao lado de `colored`), default `false`.
    pub full_error: bool,
    /// P507 — path opcional para JSON com tempos das fases do pipeline.
    pub timings_json: Option<PathBuf>,
    /// **P617** — `DocumentID` externo de 16 bytes (UUID validado), ou `None`.
    pub document_id: Option<[u8; 16]>,
    /// **P694** — pares `--input chave=valor` validados (raw strings). L3
    /// converte para `SysInputs` em `SystemWorld::with_inputs`. Vazio por
    /// omissão → `sys.inputs == (:)`.
    pub inputs: Vec<(String, String)>,
    /// **P956** — dado cru da flag `--compact` (L2 não importa `StreamMode`
    /// de L3; a tradução bool → modo é em L4, `wiring.md` §P956). Ausente →
    /// verbose (padrão); presente → compacto. Sem efeito em PNG/SVG.
    pub compact: bool,
    /// Raw tri-state selected by `compile --pretty`; L4 resolves `None` to
    /// `false` and forwards the result only to the selected encoder.
    pub pretty: Option<bool>,
    /// Raw PNG override. Absence remains distinguishable for document options.
    pub ppi: Option<f64>,
    /// Escolha moderna tri-state; `None` delega ao legado `no_pdf_tags`.
    pub pdf_tagged: Option<bool>,
    /// Polaridade pública do CLI; L4 traduz para `PdfTags`.
    pub no_pdf_tags: bool,
    /// **P980** — dado cru da flag `--oracle-pdf` (diagnóstico). L4 chama
    /// `compile_to_pdf_bytes_oracle` quando presente (só PDF).
    pub oracle_pdf: bool,
    pub cert_path: Option<PathBuf>,
    /// **P1468** — seleção de páginas de `--pages`, já convertida ao
    /// carrier tipado de L1. `None` = todas as páginas. L4 decide a
    /// precedência face a `#set format.pdf(pages: ...)` e a interação com
    /// `tagged` (`wiring.md`/`infra/pipeline.md` P1468).
    pub pages: Option<PageRanges>,
    /// **P1469** (escopo reduzido — contrato de linguagem) — lista **crua**
    /// de `--pdf-standard`, não validada como `PdfStandards` em L2 (a
    /// validação de conflitos entre nomes pertence a `entities::
    /// document_format_options::PdfStandards::new`, consumida por
    /// `wiring.md`/`infra/pipeline.md` P1469). Vazio = ausente, delega ao
    /// documento/default.
    pub pdf_standard: Vec<PdfStandard>,
    /// Raw `--diagnostic-format`.
    pub diagnostic_format: DiagnosticFormat,
    /// Whether system and embedded fonts are searched.
    pub include_system_fonts: bool,
    pub include_embedded_fonts: bool,
    /// Raw `--creation-timestamp` in UNIX seconds.
    pub creation_timestamp: Option<i64>,
    /// `--deps` destination and format; `--make-deps` maps to make.
    pub deps: Option<(PathBuf, DepsFormat)>,
    /// Whether the deprecated `--make-deps` was used.
    pub make_deps_deprecated: bool,
}

#[derive(Debug)]
pub struct EvalIntent {
    pub locale: Locale,
    pub expression: String,
    pub input: Option<PathBuf>,
    pub format: EvalFormat,
    pub pretty: bool,
    pub colored: bool,
    pub cert_path: Option<PathBuf>,
    pub features: typst_core::entities::compiler_features::Features,
    pub diagnostic_format: DiagnosticFormat,
    pub include_system_fonts: bool,
    pub include_embedded_fonts: bool,
    pub creation_timestamp: Option<i64>,
    pub root: Option<PathBuf>,
    pub inputs: Vec<(String, String)>,
    pub font_paths: Vec<PathBuf>,
    pub target: EvalTarget,
}

#[derive(Debug)]
pub struct QueryIntent {
    pub locale: Locale,
    pub input: PathBuf,
    pub selector: String,
    pub field: Option<String>,
    pub one: bool,
    pub pretty: bool,
    pub format: QueryFormat,
    pub colored: bool,
    pub cert_path: Option<PathBuf>,
}

/// Specific, pure migration hint for the deprecated query command.
pub fn query_deprecation_hint(intent: &QueryIntent) -> Message {
    let mut expression = format!("query({})", intent.selector);
    let access = intent.field.as_deref().map(|field| {
        if typst_core::compiler::lexer::is_ident(field) {
            format!(".{field}")
        } else {
            let repr = typst_core::compiler::eval::repr_value_for_serialization(
                &typst_core::entities::value::Value::Str(field.into()),
            );
            format!(".at({repr})")
        }
    });
    if intent.one {
        expression.push_str(".first()");
        if let Some(access) = access {
            expression.push_str(&access);
        }
    } else if let Some(access) = access {
        expression.push_str(&format!(".map(it => it{access})"));
    }
    #[cfg(unix)]
    let escaped = shell_escape::unix::escape(expression.into());
    #[cfg(not(unix))]
    let escaped = shell_escape::windows::escape(expression.into());
    let input = if intent.input == std::path::Path::new("-") {
        String::new()
    } else {
        format!(" --in {}", intent.input.display())
    };
    Message::new(
        MessageKey::UseCommandInstead,
        vec![MessageArg::Text(format!("typst eval {escaped}{input}"))],
    )
}

#[derive(Debug)]
pub struct FontsIntent {
    pub locale: Locale,
    pub font_paths: Vec<PathBuf>,
    pub include_system: bool,
    pub include_embedded: bool,
    pub variants: bool,
}

#[derive(Debug)]
pub struct CompletionsIntent {
    pub locale: Locale,
    pub shell: CompletionShell,
}

#[derive(Debug)]
pub struct InfoIntent {
    pub locale: Locale,
    pub format: Option<InfoFormat>,
    pub pretty: bool,
    pub cert_path: Option<PathBuf>,
}

#[derive(Debug)]
pub struct InitIntent {
    pub locale: Locale,
    pub template: String,
    pub directory: Option<PathBuf>,
    pub cert_path: Option<PathBuf>,
}

#[derive(Debug)]
pub struct WatchIntent {
    pub compile: CompileIntent,
    pub no_serve: bool,
    pub no_reload: bool,
    pub port: Option<u16>,
}

pub(super) fn compile_intent(
    args: CompileArgs,
    html_serialization: HtmlSerialization,
    colored: bool,
    cert_path: Option<PathBuf>,
    locale: Locale,
) -> CompileIntent {
    let input = args.input.unwrap_or_else(|| {
        Args::command()
            .error(
                clap::error::ErrorKind::MissingRequiredArgument,
                "the following required argument was not provided: <INPUT>",
            )
            .exit()
    });
    if input == Path::new("-") && args.output.is_none() && args.output_flag.is_none() {
        Args::command()
            .find_subcommand_mut("compile")
            .expect("compile belongs to the CLI command tree")
            .clone()
            .bin_name("typst compile")
            .mut_arg("input", |arg| arg.required(true))
            .mut_arg("output", |arg| arg.required(true))
            .error(
                clap::error::ErrorKind::MissingRequiredArgument,
                "the following required arguments were not provided:\n  <OUTPUT>",
            )
            .exit();
    }
    // P866 — resolver formato antes de validações dependentes de caminho.
    let output_format = resolve_output_format_with(
        args.format.as_ref(),
        args.output_flag.as_ref().or(args.output.as_ref()),
        OutputFormat::Pdf,
    );
    let output = if output_format == OutputFormat::Bundle
        && args.output.is_none()
        && args.output_flag.is_none()
    {
        input.with_extension("")
    } else {
        resolve_output_with(&input, args.output.as_ref(), args.output_flag.as_ref())
    };
    let root = resolve_root_with(args.root.as_ref(), &input);

    // P617 — validar UUID antes de converter para bytes; erro claro em L2.
    let document_id = args.document_id.as_deref().and_then(parse_uuid_bytes);
    if args.document_id.is_some() && document_id.is_none() {
        exit_argument_error(&Message::plain(MessageKey::InvalidDocumentId), locale);
    }

    // P694 — validar `--input chave=valor` (split no primeiro `=`; chave não
    // vazia). Erro claro em L2 (exit 2) em entrada mal formada.
    let inputs = parse_inputs(&args.inputs, locale);
    let make_deps_deprecated = args.make_deps.is_some();
    let deps = args
        .deps
        .map(|path| (path, args.deps_format))
        .or_else(|| args.make_deps.map(|path| (path, DepsFormat::Make)));

    CompileIntent {
        locale,
        features: resolve_features(&args.features),
        input,
        output,
        output_format,
        html_serialization,
        root,
        font_paths: args.font_paths.into_iter().flatten().collect(),
        colored,
        // P350c → P428 (DEBT-59): a flag CLI é parseada e fiada a L4/L1.
        // Default `false` preserva comportamento byte-idêntico ao vanilla.
        full_error: args.full_error,
        timings_json: args.timings_json,
        document_id,
        inputs,
        compact: args.compact,
        pretty: args.pretty,
        ppi: args.ppi,
        pdf_tagged: args.pdf_tagged,
        no_pdf_tags: args.no_pdf_tags,
        oracle_pdf: args.oracle_pdf,
        cert_path,
        pages: args
            .pages
            .map(|ranges| PageRanges::new(ranges.into_iter().map(|r| r.0).collect())),
        pdf_standard: args.pdf_standard.into_iter().map(PdfStandard::from).collect(),
        diagnostic_format: args.world.diagnostic_format,
        include_system_fonts: !args.world.ignore_system_fonts,
        include_embedded_fonts: !args.world.ignore_embedded_fonts,
        creation_timestamp: args.world.creation_timestamp,
        deps,
        make_deps_deprecated,
    }
}

/// P694 — validates `--input key=value` (split at the first `=`; the key is
/// not empty). A malformed entry exits 2 in L2.
pub(super) fn parse_inputs(raw: &[String], locale: Locale) -> Vec<(String, String)> {
    let mut inputs: Vec<(String, String)> = Vec::with_capacity(raw.len());
    for entry in raw {
        match parse_input_entry(entry) {
            Some(pair) => inputs.push(pair),
            None => {
                exit_argument_error(
                    &Message::new(
                        MessageKey::InvalidInputEntry,
                        vec![MessageArg::Text(entry.clone())],
                    ),
                    locale,
                );
            }
        }
    }
    inputs
}

pub(super) fn resolve_cert_path(flag: Option<PathBuf>, env: Option<OsString>) -> Option<PathBuf> {
    flag.or_else(|| env.map(PathBuf::from))
}

/// **P694** — valida e divide uma entrada `--input` no primeiro `=`. Aceita
/// `=` no valor (`k=a=b` → `("k", "a=b")`). Rejeita ausência de `=` e chave
/// vazia (`"=v"`). O valor pode ser vazio (`"k="` → `("k", "")`).
fn parse_input_entry(s: &str) -> Option<(String, String)> {
    let eq = s.find('=')?;
    if eq == 0 {
        return None;
    }
    let key = s[..eq].to_string();
    let value = s[eq + 1..].to_string();
    Some((key, value))
}

/// **P617** — converte uma string UUID textual nos 16 bytes correspondentes.
/// Aceita o formato canónico `8-4-4-4-12` ou 32 hex sem hífenes.
/// Devolve `None` se o formato ou os dígitos hex forem inválidos.
fn parse_uuid_bytes(s: &str) -> Option<[u8; 16]> {
    let hex: String = s.chars().filter(|&c| c != '-').collect();
    if hex.len() != 32 {
        return None;
    }
    let mut bytes = [0u8; 16];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── P617 — parsing de UUID para DocumentID ───────────────────────────

    #[test]
    fn p617_parse_uuid_canonico() {
        let bytes = parse_uuid_bytes("f81d4fae-7dec-11d0-a765-00a0c91e6bf6").unwrap();
        assert_eq!(
            bytes,
            [
                0xf8, 0x1d, 0x4f, 0xae, 0x7d, 0xec, 0x11, 0xd0, 0xa7, 0x65, 0x00, 0xa0,
                0xc9, 0x1e, 0x6b, 0xf6,
            ]
        );
    }

    #[test]
    fn p617_parse_uuid_sem_hifens() {
        let bytes = parse_uuid_bytes("f81d4fae7dec11d0a76500a0c91e6bf6").unwrap();
        assert_eq!(
            bytes,
            [
                0xf8, 0x1d, 0x4f, 0xae, 0x7d, 0xec, 0x11, 0xd0, 0xa7, 0x65, 0x00, 0xa0,
                0xc9, 0x1e, 0x6b, 0xf6,
            ]
        );
    }

    #[test]
    fn p617_parse_uuid_maiusculas() {
        let bytes = parse_uuid_bytes("F81D4FAE-7DEC-11D0-A765-00A0C91E6BF6").unwrap();
        assert_eq!(
            bytes,
            [
                0xf8, 0x1d, 0x4f, 0xae, 0x7d, 0xec, 0x11, 0xd0, 0xa7, 0x65, 0x00, 0xa0,
                0xc9, 0x1e, 0x6b, 0xf6,
            ]
        );
    }

    #[test]
    fn p617_parse_uuid_invalido_devolve_none() {
        assert!(parse_uuid_bytes("not-a-uuid").is_none());
        assert!(parse_uuid_bytes("f81d4fae-7dec-11d0-a765").is_none());
        assert!(parse_uuid_bytes("f81d4fae-7dec-11d0-a765-00a0c91e6bf6-EXTRA").is_none());
        assert!(parse_uuid_bytes("f81d4fae-7dec-11d0-a765-00a0c91e6bg6").is_none());
    }

    // ── P694 — parsing de `--input chave=valor` ────────────────────────────

    #[test]
    fn p694_parse_input_simples() {
        assert_eq!(
            parse_input_entry("chave=valor"),
            Some(("chave".to_string(), "valor".to_string()))
        );
    }

    #[test]
    fn p694_parse_input_valor_numerico_e_string() {
        // Paridade vanilla: `--input n=42` → valor é a string "42".
        assert_eq!(parse_input_entry("n=42"), Some(("n".to_string(), "42".to_string())));
    }

    #[test]
    fn p694_parse_input_permite_igual_no_valor() {
        // Split no primeiro `=`; o resto (incluindo `=`) é o valor.
        assert_eq!(
            parse_input_entry("k=a=b"),
            Some(("k".to_string(), "a=b".to_string()))
        );
    }

    #[test]
    fn p694_parse_input_valor_vazio_e_valido() {
        assert_eq!(parse_input_entry("k="), Some(("k".to_string(), String::new())));
    }

    #[test]
    fn p694_parse_input_rejeita_sem_igual_ou_chave_vazia() {
        assert!(parse_input_entry("semigual").is_none());
        assert!(parse_input_entry("=valor").is_none());
        assert!(parse_input_entry("").is_none());
    }
}

#[cfg(all(test, unix))]
mod warnings_cli_hint_tests {
    use super::*;
    fn intent() -> QueryIntent {
        QueryIntent {
            input: PathBuf::from("-"),
            selector: "heading".into(),
            field: None,
            one: false,
            pretty: false,
            format: QueryFormat::Json,
            colored: false,
            cert_path: None,
            locale: Locale::En,
        }
    }
    fn hint_text(query: &QueryIntent) -> String {
        crate::catalog::render_message(&query_deprecation_hint(query), Locale::En)
    }

    #[test]
    fn specific_hint_covers_cardinality_field_repr_and_shell_quotes() {
        let mut query = intent();
        assert_eq!(
            hint_text(&query),
            "use `typst eval 'query(heading)'` instead"
        );
        query.one = true;
        assert_eq!(
            hint_text(&query),
            "use `typst eval 'query(heading).first()'` instead"
        );
        query.field = Some("body".into());
        assert_eq!(
            hint_text(&query),
            "use `typst eval 'query(heading).first().body'` instead"
        );
        query.one = false;
        assert_eq!(
            hint_text(&query),
            "use `typst eval 'query(heading).map(it => it.body)'` instead"
        );
        query.field = Some("a b".into());
        assert_eq!(
            hint_text(&query),
            "use `typst eval 'query(heading).map(it => it.at(\"a b\"))'` instead"
        );
        query.selector = "heading.where(body: [it's Ω])".into();
        query.field = None;
        query.input = PathBuf::from("pasta Ω/a b.typ");
        assert_eq!(hint_text(&query), "use `typst eval 'query(heading.where(body: [it'\\''s Ω]))' --in pasta Ω/a b.typ` instead");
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
}

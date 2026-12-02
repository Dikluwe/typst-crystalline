//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/diagnostic.md
//! @prompt-hash 76fadf3a
//! @layer L2
//! @updated 2026-08-23
//!
//! Formatter humano vanilla-espelhado (P1139; adendo à ADR-0045).
//! L4 materializa as fontes; L2 limita-se à apresentação em memória.

use typst_core::entities::file_id::FileId;
use typst_core::entities::source::Source;
use typst_core::entities::source_result::{
    Message, MessageArg, Severity, SourceDiagnostic,
};

/// The language a diagnostic message is rendered in (ADR-0133). English is the
/// canonical text, equal to the pinned vanilla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    /// The vanilla text.
    #[default]
    En,
    /// Brazilian Portuguese, a translation of the English text.
    PtBr,
}

/// One locale's catalog, read from its embedded JSON file.
struct Catalog {
    messages: std::collections::HashMap<String, String>,
    types: std::collections::HashMap<String, String>,
    conjunction: String,
    conjunction_and: String,
    oxford_comma: bool,
}

impl Catalog {
    fn parse(json: &str) -> Self {
        let root: serde_json::Value =
            serde_json::from_str(json).expect("embedded locale catalog is valid JSON");
        let table = |name: &str| -> std::collections::HashMap<String, String> {
            root.get(name)
                .and_then(serde_json::Value::as_object)
                .map(|object| {
                    object
                        .iter()
                        .filter_map(|(key, value)| Some((key.clone(), value.as_str()?.to_string())))
                        .collect()
                })
                .unwrap_or_default()
        };
        Self {
            messages: table("messages"),
            types: table("types"),
            conjunction: root
                .get("conjunction")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("or")
                .to_string(),
            conjunction_and: root
                .get("conjunction_and")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("and")
                .to_string(),
            oxford_comma: root
                .get("oxford_comma")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(true),
        }
    }

    fn type_name(&self, name: &str) -> String {
        self.types.get(name).cloned().unwrap_or_else(|| name.to_string())
    }

    /// `a`; `a or b`; `a, b, or c` (the comma before the conjunction is the
    /// locale's rule).
    fn list(&self, items: &[String]) -> String {
        let items: Vec<String> = items.iter().map(|item| self.type_name(item)).collect();
        self.join(&items, &self.conjunction)
    }

    /// `"a"`; `"a" and "b"`; `"a", "b", and "c"`: quoted words joined with
    /// the locale's "and".
    fn quoted_and(&self, items: &[String]) -> String {
        let items: Vec<String> = items.iter().map(|item| format!("\"{item}\"")).collect();
        self.join(&items, &self.conjunction_and)
    }

    fn join(&self, items: &[String], conjunction: &str) -> String {
        match items {
            [] => String::new(),
            [only] => only.clone(),
            [first, second] => format!("{first} {conjunction} {second}"),
            [init @ .., last] => {
                let comma = if self.oxford_comma { "," } else { "" };
                format!("{}{comma} {conjunction} {last}", init.join(", "))
            }
        }
    }
}

const EN_CATALOG: &str = include_str!("../locales/en.json");
const PT_BR_CATALOG: &str = include_str!("../locales/pt-BR.json");

fn catalog(locale: Locale) -> &'static Catalog {
    static EN: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    static PT_BR: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    match locale {
        Locale::En => EN.get_or_init(|| Catalog::parse(EN_CATALOG)),
        Locale::PtBr => PT_BR.get_or_init(|| Catalog::parse(PT_BR_CATALOG)),
    }
}

fn render_arg(arg: &MessageArg, catalog: &Catalog, locale: Locale) -> String {
    match arg {
        MessageArg::Nested(message) => render_message(message, locale),
        MessageArg::Joined(messages) => messages
            .iter()
            .map(|message| render_message(message, locale))
            .collect::<Vec<_>>()
            .join(", "),
        MessageArg::Name(text)
        | MessageArg::Repr(text)
        | MessageArg::Text(text)
        | MessageArg::External(text) => text.clone(),
        MessageArg::Type(name) => catalog.type_name(name),
        MessageArg::Types(items) => catalog.list(items),
        MessageArg::QuotedAnd(items) => catalog.quoted_and(items),
        MessageArg::Int(number) => number.to_string(),
    }
}

/// Fill `{0}`, `{1}`, … of `template` from `args`, in one pass (inserted
/// text is never scanned again).
fn fill(template: &str, args: &[String]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open..];
        let index = tail.find('}').and_then(|close| {
            let value = tail[1..close].parse::<usize>().ok()?;
            Some((value, close))
        });
        match index {
            Some((value, close)) => {
                if let Some(arg) = args.get(value) {
                    out.push_str(arg);
                }
                rest = &tail[close + 1..];
            }
            None => {
                out.push('{');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Render a keyed message for `locale`; a key missing from the locale falls
/// back to English.
pub fn render_message(message: &Message, locale: Locale) -> String {
    let name = message.key.name();
    let catalog_for_locale = catalog(locale);
    let template = catalog_for_locale
        .messages
        .get(name)
        .or_else(|| catalog(Locale::En).messages.get(name));
    let Some(template) = template else { return name.to_string() };
    let args: Vec<String> =
        message.args.iter().map(|arg| render_arg(arg, catalog_for_locale, locale)).collect();
    fill(template, &args)
}

/// A bare report line of the command line itself, without a source:
/// `error: <message>` or `warning: <message>`, then one ` = hint: <hint>`
/// line per hint, all in English and each ending in a newline (ADR-0133).
pub fn format_cli_report(severity: Severity, message: &Message, hints: &[Message]) -> String {
    let label = match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    let mut out = format!("{label}: {}\n", render_message(message, Locale::En));
    for hint in hints {
        out.push_str(&format!(" = hint: {}\n", render_message(hint, Locale::En)));
    }
    out
}

/// A diagnostic's hints rendered in order, for the English output.
fn rendered_hints(diag: &SourceDiagnostic) -> Vec<String> {
    diag.hints.iter().map(|hint| render_message(hint, Locale::En)).collect()
}

struct DiagnosticFiles<'a> {
    sources: &'a [DiagnosticSource],
}

impl<'a> codespan_reporting::files::Files<'a> for DiagnosticFiles<'a> {
    type FileId = FileId;
    type Name = String;
    type Source = String;

    fn name(&self, id: FileId) -> Result<Self::Name, codespan_reporting::files::Error> {
        self.sources
            .iter()
            .find(|item| item.source.id() == id)
            .map(|item| item.name.clone())
            .ok_or(codespan_reporting::files::Error::FileMissing)
    }

    fn source(
        &self,
        id: FileId,
    ) -> Result<Self::Source, codespan_reporting::files::Error> {
        self.sources
            .iter()
            .find(|item| item.source.id() == id)
            .map(|item| item.source.text().to_owned())
            .ok_or(codespan_reporting::files::Error::FileMissing)
    }

    fn line_index(
        &self,
        id: FileId,
        byte_index: usize,
    ) -> Result<usize, codespan_reporting::files::Error> {
        let source = self.source(id)?;
        if byte_index > source.len() {
            return Err(codespan_reporting::files::Error::IndexTooLarge {
                given: byte_index,
                max: source.len(),
            });
        }
        let starts = codespan_reporting::files::line_starts(&source).collect::<Vec<_>>();
        Ok(match starts.binary_search(&byte_index) {
            Ok(line) => line,
            Err(next) => next.saturating_sub(1),
        })
    }

    fn line_range(
        &self,
        id: FileId,
        line_index: usize,
    ) -> Result<std::ops::Range<usize>, codespan_reporting::files::Error> {
        let source = self.source(id)?;
        let starts = codespan_reporting::files::line_starts(&source).collect::<Vec<_>>();
        let Some(&start) = starts.get(line_index) else {
            return Err(codespan_reporting::files::Error::LineTooLarge {
                given: line_index,
                max: starts.len().saturating_sub(1),
            });
        };
        let end = starts.get(line_index + 1).copied().unwrap_or(source.len());
        Ok(start..end)
    }

    fn column_number(
        &self,
        id: FileId,
        line_index: usize,
        byte_index: usize,
    ) -> Result<usize, codespan_reporting::files::Error> {
        let source = self.source(id)?;
        let range = self.line_range(id, line_index)?;
        Ok(codespan_reporting::files::column_index(&source, range, byte_index))
    }
}

/// Fonte já materializada por L4 para apresentação em L2.
#[derive(Debug, Clone)]
pub struct DiagnosticSource {
    source: Source,
    name: String,
}

impl DiagnosticSource {
    pub fn new(source: Source, name: impl Into<String>) -> Self {
        Self { source, name: name.into() }
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Formata um `SourceDiagnostic` no formato humano do vanilla ratificado.
pub fn format_diagnostic(
    diag: &SourceDiagnostic,
    sources: &[DiagnosticSource],
    colored: bool,
) -> String {
    format_diagnostic_impl(diag, sources, colored, false)
}

/// The language's short form: `path:line:column: severity: message`.
/// Hints and traces are not printed; a diagnostic without a resolvable span
/// keeps the human form.
pub fn format_diagnostic_short(
    diag: &SourceDiagnostic,
    sources: &[DiagnosticSource],
    colored: bool,
) -> String {
    use codespan_reporting::diagnostic::{Diagnostic, Label};
    use codespan_reporting::term;
    use codespan_reporting::term::termcolor::Buffer;

    let files = DiagnosticFiles { sources };
    let label = diag.span.id().and_then(|id| {
        let item = sources.iter().find(|item| item.source.id() == id)?;
        let range = item.source.span_byte_range(diag.span)?;
        let text = item.source.text();
        (range.start <= range.end
            && range.end <= text.len()
            && text.is_char_boundary(range.start)
            && text.is_char_boundary(range.end))
        .then(|| Label::primary(id, range))
    });
    let Some(label) = label else {
        return format_diagnostic(diag, sources, colored);
    };
    let diagnostic = match diag.severity {
        Severity::Error => Diagnostic::error(),
        Severity::Warning => Diagnostic::warning(),
    }
    .with_message(render_message(&diag.message, Locale::En))
    .with_labels(vec![label]);
    let mut buffer = if colored { Buffer::ansi() } else { Buffer::no_color() };
    let config = term::Config {
        display_style: term::DisplayStyle::Short,
        tab_width: 2,
        ..Default::default()
    };
    match term::emit(&mut buffer, &config, &files, &diagnostic) {
        Ok(()) => String::from_utf8_lossy(&buffer.into_inner()).into_owned(),
        Err(_) => fallback_diagnostic(diag),
    }
}

/// Format a diagnostic while retaining traces whose source is unavailable.
pub fn format_diagnostic_with_unresolved_traces(
    diag: &SourceDiagnostic,
    sources: &[DiagnosticSource],
    colored: bool,
) -> String {
    format_diagnostic_impl(diag, sources, colored, true)
}

fn format_diagnostic_impl(
    diag: &SourceDiagnostic,
    sources: &[DiagnosticSource],
    colored: bool,
    retain_unresolved: bool,
) -> String {
    use codespan_reporting::diagnostic::{Diagnostic, Label};
    use codespan_reporting::term;
    use codespan_reporting::term::termcolor::Buffer;

    let files = DiagnosticFiles { sources };
    let find = |id: FileId| sources.iter().find(|item| item.source.id() == id);

    let label = diag.span.id().and_then(|id| {
        let item = find(id)?;
        let range = item.source.span_byte_range(diag.span)?;
        let text = item.source.text();
        (range.start <= range.end
            && range.end <= text.len()
            && text.is_char_boundary(range.start)
            && text.is_char_boundary(range.end))
        .then(|| Label::primary(id, range))
    });
    let diagnostic = match diag.severity {
        Severity::Error => Diagnostic::error(),
        Severity::Warning => Diagnostic::warning(),
    }
    .with_message(render_message(&diag.message, Locale::En))
    .with_notes(rendered_hints(diag).iter().map(|hint| format!("hint: {hint}")).collect())
    .with_labels(label.into_iter().collect());

    let mut buffer = if colored { Buffer::ansi() } else { Buffer::no_color() };
    let config = term::Config { tab_width: 2, ..Default::default() };
    let mut out = match term::emit(&mut buffer, &config, &files, &diagnostic) {
        Ok(()) => match String::from_utf8(buffer.into_inner()) {
            Ok(rendered) => rendered,
            Err(invalid) => String::from_utf8_lossy(invalid.as_bytes()).into_owned(),
        },
        Err(_) => fallback_diagnostic(diag),
    };

    let mut traced = false;
    for point in &diag.trace {
        let kind = match &point.v {
            typst_core::entities::source_result::Tracepoint::Call(Some(name)) => {
                format!("while calling `{name}`")
            }
            typst_core::entities::source_result::Tracepoint::Call(None) => {
                "while calling function".to_string()
            }
            typst_core::entities::source_result::Tracepoint::Show(name) => {
                format!("while showing {name} element")
            }
            typst_core::entities::source_result::Tracepoint::Import(name) => {
                format!("while importing `{name}`")
            }
            typst_core::entities::source_result::Tracepoint::Include(name) => {
                format!("while including `{name}`")
            }
        };
        let resolved = point.span.id().and_then(&find).and_then(|item| {
            item.source
                .span_to_line_col(point.span)
                .map(|position| (item, position))
        });
        let Some((item, (line, col))) = resolved else {
            if retain_unresolved {
                out.push_str(&format!("  {kind} (source unavailable)\n"));
                traced = true;
            }
            continue;
        };
        let source = &item.source;
        out.push_str(&format!("  {kind} at {}:{line}:{col}\n", item.name));

        let Some(range) = source.span_byte_range(point.span) else { continue };
        let Some(text) = source.text().get(range) else { continue };
        let mut lines = text.lines();
        let first = lines.next().unwrap_or("");
        let mut snippet = first.to_string();
        if let Some(last) = lines.next_back() {
            if let Some(last_char) = last.chars().next_back() {
                if !last_char.is_whitespace() {
                    snippet = format!("{first}…{last_char}");
                }
            }
        }
        out.push_str(&format!("    {snippet}\n"));
        traced = true;
    }
    if traced {
        out.push('\n');
    }

    out
}

fn fallback_diagnostic(diag: &SourceDiagnostic) -> String {
    let severity = match diag.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    let mut out = format!("{severity}: {}\n", render_message(&diag.message, Locale::En));
    for hint in &rendered_hints(diag) {
        out.push_str(&format!(" = hint: {hint}\n"));
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use super::*;
    use typst_core::entities::file_id::FileId;
    use typst_core::entities::source_result::{MessageKey, Tracepoint};
    use typst_core::entities::span::{Span, Spanned};

    fn source(id: u16, text: &str) -> Source {
        Source::new(FileId::from_raw(NonZeroU16::new(id).unwrap()), text.to_string())
            .expect("valid Source test fixture")
    }

    fn strip_ansi(input: &str) -> String {
        let mut output = String::new();
        let mut chars = input.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' && chars.peek() == Some(&'[') {
                chars.next();
                for control in chars.by_ref() {
                    if control.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else {
                output.push(ch);
            }
        }
        output
    }

    fn msg(key: MessageKey, args: Vec<MessageArg>) -> Message {
        Message::new(key, args)
    }

    fn placeholders(template: &str) -> Vec<usize> {
        let mut found = Vec::new();
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            let close = rest[open..].find('}').expect("closed placeholder") + open;
            found.push(rest[open + 1..close].parse().expect("numeric placeholder"));
            rest = &rest[close + 1..];
        }
        found.sort_unstable();
        found.dedup();
        found
    }

    fn arity_table() -> std::collections::HashMap<String, usize> {
        let root: serde_json::Value = serde_json::from_str(EN_CATALOG).unwrap();
        root["arity"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(key, value)| (key.clone(), value.as_u64().unwrap() as usize))
            .collect()
    }

    #[test]
    fn adr0133_every_key_has_an_english_template_and_arity() {
        let en = catalog(Locale::En);
        let arity = arity_table();
        for key in MessageKey::ALL {
            assert!(en.messages.contains_key(key.name()), "en lacks {}", key.name());
            assert!(arity.contains_key(key.name()), "arity lacks {}", key.name());
        }
        assert_eq!(en.messages.len(), MessageKey::ALL.len(), "en has unknown keys");
        assert_eq!(arity.len(), MessageKey::ALL.len(), "arity has unknown keys");
    }

    #[test]
    fn adr0133_placeholders_match_arity_in_both_locales() {
        let arity = arity_table();
        for locale in [Locale::En, Locale::PtBr] {
            for (name, template) in &catalog(locale).messages {
                let expected: Vec<usize> = (0..arity[name]).collect();
                assert_eq!(placeholders(template), expected, "{locale:?} {name}");
            }
        }
    }

    #[test]
    fn adr0133_english_golden() {
        use MessageArg::*;
        let render = |m: Message| render_message(&m, Locale::En);
        assert_eq!(
            render(msg(MessageKey::MissingArgument, vec![Name("value".into())])),
            "missing argument: value"
        );
        assert_eq!(
            render(msg(
                MessageKey::ExpectedFound,
                vec![
                    Types(vec!["integer".into(), "boolean".into(), "string".into()]),
                    Type("length".into())
                ]
            )),
            "expected integer, boolean, or string, found length"
        );
        assert_eq!(
            render(msg(MessageKey::ExpectedFound, vec![Types(vec!["integer".into()]), Type("none".into())])),
            "expected integer, found none"
        );
        assert_eq!(
            render(msg(
                MessageKey::ExpectedFound,
                vec![Types(vec!["float".into(), "string".into()]), Type("none".into())]
            )),
            "expected float or string, found none"
        );
        assert_eq!(
            render(msg(MessageKey::BaseOutOfRange, vec![Int(2), Int(36)])),
            "base must be between 2 and 36"
        );
        assert_eq!(
            render(msg(MessageKey::InvalidFloat, vec![Text("{0}".into())])),
            "invalid float: {0}",
            "inserted text is never scanned again"
        );
        assert_eq!(
            render(msg(MessageKey::PositionalNamed, vec![Name("value".into())])),
            "the argument `value` is positional"
        );
    }

    #[test]
    fn adr0133_portuguese_golden() {
        use MessageArg::*;
        let render = |m: Message| render_message(&m, Locale::PtBr);
        assert_eq!(
            render(msg(
                MessageKey::ExpectedFound,
                vec![
                    Types(vec!["integer".into(), "boolean".into(), "string".into()]),
                    Type("relative length".into())
                ]
            )),
            "esperado inteiro, booleano ou texto, encontrado comprimento relativo"
        );
        assert_eq!(
            render(msg(
                MessageKey::ExpectedFound,
                vec![Types(vec!["integer".into(), "float".into()]), Type("string".into())]
            )),
            "esperado inteiro ou float, encontrado texto"
        );
        assert_eq!(
            render(msg(MessageKey::InvalidFloat, vec![External("x".into())])),
            "número de ponto flutuante inválido: x"
        );
        assert_eq!(
            render(msg(MessageKey::NumberMustNotBeZero, vec![])),
            "o número não pode ser zero"
        );
    }

    #[test]
    fn adr0133_quoted_and_lists_follow_the_vanilla_and_the_locale() {
        use MessageArg::*;
        let keys = |items: &[&str]| {
            QuotedAnd(items.iter().map(|item| item.to_string()).collect())
        };
        let message = |items: &[&str]| {
            msg(MessageKey::UnexpectedKeyValid, vec![Repr("\"x\"".into()), keys(items)])
        };
        assert_eq!(
            render_message(&message(&["a"]), Locale::En),
            "unexpected key \"x\", valid keys are \"a\""
        );
        assert_eq!(
            render_message(&message(&["a", "b"]), Locale::En),
            "unexpected key \"x\", valid keys are \"a\" and \"b\""
        );
        assert_eq!(
            render_message(&message(&["a", "b", "c"]), Locale::En),
            "unexpected key \"x\", valid keys are \"a\", \"b\", and \"c\""
        );
        assert_eq!(
            render_message(&message(&["a", "b", "c"]), Locale::PtBr),
            "chave inesperada \"x\", as chaves válidas são \"a\", \"b\" e \"c\""
        );
    }

    #[test]
    fn adr0133_missing_portuguese_key_falls_back_to_english() {
        let mut pt = Catalog::parse(PT_BR_CATALOG);
        pt.messages.remove("TryUsingFloat");
        assert!(!pt.messages.contains_key("TryUsingFloat"));
        let en = catalog(Locale::En);
        let name = MessageKey::TryUsingFloat.name();
        let template = pt.messages.get(name).or_else(|| en.messages.get(name));
        assert_eq!(template.map(String::as_str), Some("try using a floating point number"));
    }

    #[test]
    fn adr0133_diagnostic_is_formatted_with_hints_in_order() {
        let diag = SourceDiagnostic::error(
            Span::detached(),
            msg(MessageKey::IntegerTooLarge, vec![]),
        )
        .with_hint(Message::external("external"))
        .with_hint(msg(MessageKey::ValueDoesNotFitI64, vec![]))
        .with_hint(msg(MessageKey::TryUsingFloat, vec![]));
        let out = format_diagnostic(&diag, &[], false);
        assert!(out.starts_with("error: integer value is too large\n"), "{out}");
        let external = out.find("hint: external").unwrap();
        let first = out.find("hint: value does not fit").unwrap();
        let second = out.find("hint: try using a floating point number").unwrap();
        assert!(external < first && first < second, "{out}");
    }

    #[test]
    fn p1139_human_source_and_caret() {
        let src = source(2, "#let x = (");
        let diag = SourceDiagnostic::error(
            Span::from_range(src.id(), 9..10),
            Message::external("unclosed delimiter"),
        );
        let out =
            format_diagnostic(&diag, &[DiagnosticSource::new(src, "input.typ")], false);
        assert_eq!(
            out,
            "error: unclosed delimiter\n  ┌─ input.typ:1:9\n  │\n1 │ #let x = (\n  │          ^\n\n"
        );
    }

    #[test]
    fn p1139_hints_are_notes() {
        let diag = SourceDiagnostic::warning(Span::detached(), Message::external("careful"))
            .with_hint(Message::external("first"))
            .with_hint(Message::external("second"));
        let out = format_diagnostic(&diag, &[], false);
        assert_eq!(out, "warning: careful\n = hint: first\n = hint: second\n\n");
    }

    #[test]
    fn p1139_trace_resolves_second_source() {
        let broken = source(2, "#unknown");
        let caller = source(3, "#include \"broken.typ\"");
        let mut diag = SourceDiagnostic::error(
            Span::from_range(broken.id(), 1..8),
            Message::external("unknown variable `unknown`"),
        );
        diag.trace.push(Spanned::new(
            Tracepoint::Include("broken.typ".into()),
            Span::from_range(caller.id(), 1..21),
        ));
        let out = format_diagnostic(
            &diag,
            &[
                DiagnosticSource::new(broken, "broken.typ"),
                DiagnosticSource::new(caller, "main.typ"),
            ],
            false,
        );
        assert!(out.contains("┌─ broken.typ:1:1"), "{out}");
        assert!(out.contains("while including `broken.typ` at main.typ:1:1"), "{out}");
    }

    #[test]
    fn p1139_detached_does_not_invent_location() {
        let diag = SourceDiagnostic::error(Span::detached(), Message::external("boom"));
        assert_eq!(format_diagnostic(&diag, &[], false), "error: boom\n\n");
    }

    #[test]
    fn p1139_missing_source_is_omitted_without_panic() {
        let src = source(2, "x");
        let diag = SourceDiagnostic::error(Span::from_range(src.id(), 0..1), Message::external("boom"));
        assert_eq!(format_diagnostic(&diag, &[], false), "error: boom\n\n");
    }

    #[test]
    fn invalid_principal_ranges_retain_diagnostic_without_location_or_panic() {
        let src = source(2, "áx");
        let expected = "error: boom\n = hint: keep\n\n";
        for (start, end) in [(9, 1), (2, 1), (1, 2), (0, 1)] {
            let diag =
                SourceDiagnostic::error(Span::from_range(src.id(), start..end), Message::external("boom"))
                    .with_hint(Message::external("keep"));
            let source = DiagnosticSource::new(src.clone(), "input.typ");
            assert_eq!(
                format_diagnostic(&diag, std::slice::from_ref(&source), false),
                expected
            );
            assert_eq!(strip_ansi(&format_diagnostic(&diag, &[source], true)), expected);
        }
    }

    #[test]
    fn p1139_colored_preserves_semantics() {
        let src = source(2, "x");
        let diag = SourceDiagnostic::warning(Span::from_range(src.id(), 0..1), Message::external("careful"));
        let source = DiagnosticSource::new(src, "input.typ");
        let colored = format_diagnostic(&diag, std::slice::from_ref(&source), true);
        let plain = format_diagnostic(&diag, &[source], false);
        assert!(colored.contains("\x1b["));
        assert_eq!(strip_ansi(&colored), plain);
    }

    #[test]
    fn p1139_tab_and_unicode_keep_public_column_and_caret() {
        let src = source(2, "\táx");
        let diag = SourceDiagnostic::error(Span::from_range(src.id(), 3..4), Message::external("boom"));
        let out =
            format_diagnostic(&diag, &[DiagnosticSource::new(src, "input.typ")], false);
        assert!(out.contains("input.typ:1:2"), "{out}");
        assert!(out.contains("1 │   áx\n  │    ^"), "{out}");
    }

    #[test]
    fn p1139_trace_multiline_uses_ellipsis() {
        let src = source(2, "#f(\n  1\n)\n");
        let mut diag = SourceDiagnostic::error(Span::detached(), Message::external("boom"));
        diag.trace.push(Spanned::new(
            Tracepoint::Call(Some("f".into())),
            Span::from_range(src.id(), 1..9),
        ));
        let out =
            format_diagnostic(&diag, &[DiagnosticSource::new(src, "input.typ")], false);
        assert!(out.contains("  while calling `f` at input.typ:1:1\n    f(…)\n"));
    }
    #[test]
    fn unresolved_traces_preserve_every_kind_order_and_color() {
        let src = source(2, "x");
        let missing = Span::from_range(src.id(), 0..1);
        let mut diag =
            SourceDiagnostic::error(Span::detached(), Message::external("boom")).with_hint(Message::external("keep"));
        for (kind, span) in [
            (Tracepoint::Call(Some("f".into())), missing),
            (Tracepoint::Call(None), Span::detached()),
            (Tracepoint::Show("heading".into()), missing),
            (Tracepoint::Import("a.typ".into()), missing),
            (Tracepoint::Include("b.typ".into()), missing),
        ] {
            diag.trace.push(Spanned::new(kind, span));
        }
        let expected = "error: boom\n = hint: keep\n\n  while calling `f` (source unavailable)\n  while calling function (source unavailable)\n  while showing heading element (source unavailable)\n  while importing `a.typ` (source unavailable)\n  while including `b.typ` (source unavailable)\n\n";
        assert_eq!(format_diagnostic_with_unresolved_traces(&diag, &[], false), expected);
        assert_eq!(
            strip_ansi(&format_diagnostic_with_unresolved_traces(&diag, &[], true)),
            expected
        );
        assert_eq!(
            format_diagnostic(&diag, &[], false),
            "error: boom\n = hint: keep\n\n"
        );
    }

    #[test]
    fn unresolved_traces_preserve_mixed_and_invalid_positions() {
        let src = source(2, "x");
        let absent = source(3, "y");
        let mut diag = SourceDiagnostic::error(Span::detached(), Message::external("boom"));
        diag.trace
            .push(Spanned::new(Tracepoint::Call(None), Span::from_range(src.id(), 0..1)));
        let sources = [DiagnosticSource::new(src.clone(), "real.typ")];
        for colored in [false, true] {
            assert_eq!(
                format_diagnostic_with_unresolved_traces(&diag, &sources, colored),
                format_diagnostic(&diag, &sources, colored)
            );
        }
        diag.trace.push(Spanned::new(
            Tracepoint::Import("missing".into()),
            Span::from_range(absent.id(), 0..1),
        ));
        diag.trace.push(Spanned::new(
            Tracepoint::Include("invalid".into()),
            Span::from_range(src.id(), 100..101),
        ));
        let out = format_diagnostic_with_unresolved_traces(&diag, &sources, false);
        assert_eq!(out, "error: boom\n\n  while calling function at real.typ:1:0\n    x\n  while importing `missing` (source unavailable)\n  while including `invalid` (source unavailable)\n\n");
        assert_eq!(
            strip_ansi(&format_diagnostic_with_unresolved_traces(&diag, &sources, true)),
            out
        );
        assert!(!format_diagnostic(&diag, &sources, false).contains("source unavailable"));
    }
}

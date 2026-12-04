//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/diagnostic.md
//! @prompt-hash c736e9c3
//! @layer L2
//! @updated 2026-08-23
//!
//! Formatter humano vanilla-espelhado (P1139; adendo à ADR-0045).
//! L4 materializa as fontes; L2 limita-se à apresentação em memória.

use typst_core::entities::file_id::FileId;
use typst_core::entities::source::Source;
use typst_core::entities::source_result::{Message, Severity, SourceDiagnostic};

use crate::catalog::{render_label, render_message, LabelKey, Locale};

/// A bare report line of the command line itself, without a source:
/// `error: <message>` or `warning: <message>`, then one ` = hint: <hint>`
/// line per hint, each ending in a newline, rendered in `locale` (ADR-0133).
pub fn format_cli_report(
    severity: Severity,
    message: &Message,
    hints: &[Message],
    locale: Locale,
) -> String {
    let mut out = format!(
        "{}: {}\n",
        render_label(severity_label(&severity), &[], locale),
        render_message(message, locale)
    );
    for hint in hints {
        out.push_str(&format!(
            " = {}: {}\n",
            render_label(LabelKey::Hint, &[], locale),
            render_message(hint, locale)
        ));
    }
    out
}

/// The catalog label naming a severity.
fn severity_label(severity: &Severity) -> LabelKey {
    match severity {
        Severity::Error => LabelKey::Error,
        Severity::Warning => LabelKey::Warning,
    }
}

/// Replace the English severity name codespan prints, searching from byte
/// `from`, with the one of `locale`. The English output is returned as is.
fn localize_severity(
    mut output: String,
    from: usize,
    severity: &Severity,
    locale: Locale,
) -> String {
    let english = render_label(severity_label(severity), &[], Locale::En);
    let local = render_label(severity_label(severity), &[], locale);
    if english == local {
        return output;
    }
    if let Some(offset) = output.get(from..).and_then(|rest| rest.find(&english)) {
        let start = from + offset;
        output.replace_range(start..start + english.len(), &local);
    }
    output
}

/// A diagnostic's hints rendered in order.
fn rendered_hints(diag: &SourceDiagnostic, locale: Locale) -> Vec<String> {
    diag.hints.iter().map(|hint| render_message(hint, locale)).collect()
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
    locale: Locale,
) -> String {
    format_diagnostic_impl(diag, sources, colored, false, locale)
}

/// The language's short form: `path:line:column: severity: message`.
/// Hints and traces are not printed; a diagnostic without a resolvable span
/// keeps the human form.
pub fn format_diagnostic_short(
    diag: &SourceDiagnostic,
    sources: &[DiagnosticSource],
    colored: bool,
    locale: Locale,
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
        return format_diagnostic(diag, sources, colored, locale);
    };
    let diagnostic = match diag.severity {
        Severity::Error => Diagnostic::error(),
        Severity::Warning => Diagnostic::warning(),
    }
    .with_message(render_message(&diag.message, locale))
    .with_labels(vec![label]);
    let mut buffer = if colored { Buffer::ansi() } else { Buffer::no_color() };
    let config = term::Config {
        display_style: term::DisplayStyle::Short,
        tab_width: 2,
        ..Default::default()
    };
    match term::emit(&mut buffer, &config, &files, &diagnostic) {
        Ok(()) => {
            let rendered = String::from_utf8_lossy(&buffer.into_inner()).into_owned();
            // The severity name is codespan's own text; find it after the
            // `path:line:column: ` prefix, which the header alone lacks.
            let mut header_buffer =
                if colored { Buffer::ansi() } else { Buffer::no_color() };
            let header = diagnostic.clone().with_labels(Vec::new());
            let header_len =
                match term::emit(&mut header_buffer, &config, &files, &header) {
                    Ok(()) => String::from_utf8_lossy(&header_buffer.into_inner()).len(),
                    Err(_) => return rendered,
                };
            match rendered.len().checked_sub(header_len) {
                Some(from) => localize_severity(rendered, from, &diag.severity, locale),
                None => rendered,
            }
        }
        Err(_) => fallback_diagnostic(diag, locale),
    }
}

/// Format a diagnostic while retaining traces whose source is unavailable.
pub fn format_diagnostic_with_unresolved_traces(
    diag: &SourceDiagnostic,
    sources: &[DiagnosticSource],
    colored: bool,
    locale: Locale,
) -> String {
    format_diagnostic_impl(diag, sources, colored, true, locale)
}

fn format_diagnostic_impl(
    diag: &SourceDiagnostic,
    sources: &[DiagnosticSource],
    colored: bool,
    retain_unresolved: bool,
    locale: Locale,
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
    .with_message(render_message(&diag.message, locale))
    .with_notes(
        rendered_hints(diag, locale)
            .iter()
            .map(|hint| format!("{}: {hint}", render_label(LabelKey::Hint, &[], locale)))
            .collect(),
    )
    .with_labels(label.into_iter().collect());

    let mut buffer = if colored { Buffer::ansi() } else { Buffer::no_color() };
    let config = term::Config { tab_width: 2, ..Default::default() };
    let mut out = match term::emit(&mut buffer, &config, &files, &diagnostic) {
        Ok(()) => {
            let rendered = match String::from_utf8(buffer.into_inner()) {
                Ok(rendered) => rendered,
                Err(invalid) => String::from_utf8_lossy(invalid.as_bytes()).into_owned(),
            };
            localize_severity(rendered, 0, &diag.severity, locale)
        }
        Err(_) => fallback_diagnostic(diag, locale),
    };

    let mut traced = false;
    for point in &diag.trace {
        let kind = match &point.v {
            typst_core::entities::source_result::Tracepoint::Call(Some(name)) => {
                render_label(LabelKey::TraceCallNamed, &[name.as_str()], locale)
            }
            typst_core::entities::source_result::Tracepoint::Call(None) => {
                render_label(LabelKey::TraceCall, &[], locale)
            }
            typst_core::entities::source_result::Tracepoint::Show(name) => {
                render_label(LabelKey::TraceShow, &[name.as_str()], locale)
            }
            typst_core::entities::source_result::Tracepoint::Import(name) => {
                render_label(LabelKey::TraceImport, &[name.as_str()], locale)
            }
            typst_core::entities::source_result::Tracepoint::Include(name) => {
                render_label(LabelKey::TraceInclude, &[name.as_str()], locale)
            }
        };
        let resolved = point.span.id().and_then(&find).and_then(|item| {
            item.source
                .span_to_line_col(point.span)
                .map(|position| (item, position))
        });
        let Some((item, (line, col))) = resolved else {
            if retain_unresolved {
                out.push_str(&format!(
                    "  {}\n",
                    render_label(LabelKey::TraceUnavailable, &[&kind], locale)
                ));
                traced = true;
            }
            continue;
        };
        let source = &item.source;
        out.push_str(&format!(
            "  {}\n",
            render_label(
                LabelKey::TraceAt,
                &[&kind, &item.name, &line.to_string(), &col.to_string()],
                locale
            )
        ));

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

fn fallback_diagnostic(diag: &SourceDiagnostic, locale: Locale) -> String {
    let mut out = format!(
        "{}: {}\n",
        render_label(severity_label(&diag.severity), &[], locale),
        render_message(&diag.message, locale)
    );
    for hint in &rendered_hints(diag, locale) {
        out.push_str(&format!(
            " = {}: {hint}\n",
            render_label(LabelKey::Hint, &[], locale)
        ));
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use super::*;
    use typst_core::entities::file_id::FileId;
    use typst_core::entities::source_result::MessageArg;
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

    #[test]
    fn adr0133_diagnostic_is_formatted_with_hints_in_order() {
        let diag = SourceDiagnostic::error(
            Span::detached(),
            msg(MessageKey::IntegerTooLarge, vec![]),
        )
        .with_hint(Message::external("external"))
        .with_hint(msg(MessageKey::ValueDoesNotFitI64, vec![]))
        .with_hint(msg(MessageKey::TryUsingFloat, vec![]));
        let out = format_diagnostic(&diag, &[], false, Locale::En);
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
        let out = format_diagnostic(
            &diag,
            &[DiagnosticSource::new(src, "input.typ")],
            false,
            Locale::En,
        );
        assert_eq!(
            out,
            "error: unclosed delimiter\n  ┌─ input.typ:1:9\n  │\n1 │ #let x = (\n  │          ^\n\n"
        );
    }

    #[test]
    fn p1139_hints_are_notes() {
        let diag =
            SourceDiagnostic::warning(Span::detached(), Message::external("careful"))
                .with_hint(Message::external("first"))
                .with_hint(Message::external("second"));
        let out = format_diagnostic(&diag, &[], false, Locale::En);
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
            Locale::En,
        );
        assert!(out.contains("┌─ broken.typ:1:1"), "{out}");
        assert!(out.contains("while including `broken.typ` at main.typ:1:1"), "{out}");
    }

    #[test]
    fn p1139_detached_does_not_invent_location() {
        let diag = SourceDiagnostic::error(Span::detached(), Message::external("boom"));
        assert_eq!(format_diagnostic(&diag, &[], false, Locale::En), "error: boom\n\n");
    }

    #[test]
    fn p1139_missing_source_is_omitted_without_panic() {
        let src = source(2, "x");
        let diag = SourceDiagnostic::error(
            Span::from_range(src.id(), 0..1),
            Message::external("boom"),
        );
        assert_eq!(format_diagnostic(&diag, &[], false, Locale::En), "error: boom\n\n");
    }

    #[test]
    fn invalid_principal_ranges_retain_diagnostic_without_location_or_panic() {
        let src = source(2, "áx");
        let expected = "error: boom\n = hint: keep\n\n";
        for (start, end) in [(9, 1), (2, 1), (1, 2), (0, 1)] {
            let diag = SourceDiagnostic::error(
                Span::from_range(src.id(), start..end),
                Message::external("boom"),
            )
            .with_hint(Message::external("keep"));
            let source = DiagnosticSource::new(src.clone(), "input.typ");
            assert_eq!(
                format_diagnostic(
                    &diag,
                    std::slice::from_ref(&source),
                    false,
                    Locale::En
                ),
                expected
            );
            assert_eq!(
                strip_ansi(&format_diagnostic(&diag, &[source], true, Locale::En)),
                expected
            );
        }
    }

    #[test]
    fn p1139_colored_preserves_semantics() {
        let src = source(2, "x");
        let diag = SourceDiagnostic::warning(
            Span::from_range(src.id(), 0..1),
            Message::external("careful"),
        );
        let source = DiagnosticSource::new(src, "input.typ");
        let colored =
            format_diagnostic(&diag, std::slice::from_ref(&source), true, Locale::En);
        let plain = format_diagnostic(&diag, &[source], false, Locale::En);
        assert!(colored.contains("\x1b["));
        assert_eq!(strip_ansi(&colored), plain);
    }

    #[test]
    fn p1139_tab_and_unicode_keep_public_column_and_caret() {
        let src = source(2, "\táx");
        let diag = SourceDiagnostic::error(
            Span::from_range(src.id(), 3..4),
            Message::external("boom"),
        );
        let out = format_diagnostic(
            &diag,
            &[DiagnosticSource::new(src, "input.typ")],
            false,
            Locale::En,
        );
        assert!(out.contains("input.typ:1:2"), "{out}");
        assert!(out.contains("1 │   áx\n  │    ^"), "{out}");
    }

    #[test]
    fn p1139_trace_multiline_uses_ellipsis() {
        let src = source(2, "#f(\n  1\n)\n");
        let mut diag =
            SourceDiagnostic::error(Span::detached(), Message::external("boom"));
        diag.trace.push(Spanned::new(
            Tracepoint::Call(Some("f".into())),
            Span::from_range(src.id(), 1..9),
        ));
        let out = format_diagnostic(
            &diag,
            &[DiagnosticSource::new(src, "input.typ")],
            false,
            Locale::En,
        );
        assert!(out.contains("  while calling `f` at input.typ:1:1\n    f(…)\n"));
    }
    #[test]
    fn unresolved_traces_preserve_every_kind_order_and_color() {
        let src = source(2, "x");
        let missing = Span::from_range(src.id(), 0..1);
        let mut diag =
            SourceDiagnostic::error(Span::detached(), Message::external("boom"))
                .with_hint(Message::external("keep"));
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
        assert_eq!(
            format_diagnostic_with_unresolved_traces(&diag, &[], false, Locale::En),
            expected
        );
        assert_eq!(
            strip_ansi(&format_diagnostic_with_unresolved_traces(
                &diag,
                &[],
                true,
                Locale::En
            )),
            expected
        );
        assert_eq!(
            format_diagnostic(&diag, &[], false, Locale::En),
            "error: boom\n = hint: keep\n\n"
        );
    }

    #[test]
    fn unresolved_traces_preserve_mixed_and_invalid_positions() {
        let src = source(2, "x");
        let absent = source(3, "y");
        let mut diag =
            SourceDiagnostic::error(Span::detached(), Message::external("boom"));
        diag.trace
            .push(Spanned::new(Tracepoint::Call(None), Span::from_range(src.id(), 0..1)));
        let sources = [DiagnosticSource::new(src.clone(), "real.typ")];
        for colored in [false, true] {
            assert_eq!(
                format_diagnostic_with_unresolved_traces(
                    &diag,
                    &sources,
                    colored,
                    Locale::En
                ),
                format_diagnostic(&diag, &sources, colored, Locale::En)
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
        let out =
            format_diagnostic_with_unresolved_traces(&diag, &sources, false, Locale::En);
        assert_eq!(out, "error: boom\n\n  while calling function at real.typ:1:0\n    x\n  while importing `missing` (source unavailable)\n  while including `invalid` (source unavailable)\n\n");
        assert_eq!(
            strip_ansi(&format_diagnostic_with_unresolved_traces(
                &diag,
                &sources,
                true,
                Locale::En
            )),
            out
        );
        assert!(!format_diagnostic(&diag, &sources, false, Locale::En)
            .contains("source unavailable"));
    }

    #[test]
    fn adr0133_labels_and_traces_follow_the_locale() {
        let src = source(2, "#f()");
        let sources = [DiagnosticSource::new(src.clone(), "a.typ")];
        let mut diag = SourceDiagnostic::error(
            Span::from_range(src.id(), 1..2),
            Message::external("boom"),
        )
        .with_hint(Message::external("keep"));
        diag.trace.push(Spanned::new(
            Tracepoint::Call(Some("f".into())),
            Span::from_range(src.id(), 0..4),
        ));
        diag.trace
            .push(Spanned::new(Tracepoint::Call(None), Span::from_range(src.id(), 0..4)));
        diag.trace.push(Spanned::new(
            Tracepoint::Show("heading".into()),
            Span::from_range(src.id(), 0..4),
        ));
        let pt = format_diagnostic(&diag, &sources, false, Locale::PtBr);
        assert!(pt.starts_with("erro: boom\n"), "{pt}");
        assert!(pt.contains("= dica: keep"), "{pt}");
        assert!(pt.contains("  ao chamar `f` em a.typ:1:0\n"), "{pt}");
        assert!(pt.contains("  ao chamar a função em a.typ:1:0\n"), "{pt}");
        assert!(pt.contains("  ao mostrar o elemento heading em a.typ:1:0\n"), "{pt}");
        assert!(!pt.contains("while") && !pt.contains("hint"), "{pt}");
        let colored = format_diagnostic(&diag, &sources, true, Locale::PtBr);
        assert!(strip_ansi(&colored).starts_with("erro: boom\n"));
        assert_eq!(strip_ansi(&colored), pt);
        let short = format_diagnostic_short(&diag, &sources, false, Locale::PtBr);
        assert_eq!(short, "a.typ:1:1: erro: boom\n");
        assert_eq!(
            strip_ansi(&format_diagnostic_short(&diag, &sources, true, Locale::PtBr)),
            short
        );
        let english_short = format_diagnostic_short(&diag, &sources, false, Locale::En);
        assert_eq!(english_short, "a.typ:1:1: error: boom\n");
        let warning =
            SourceDiagnostic::warning(Span::detached(), Message::external("careful"))
                .with_hint(Message::external("first"));
        assert_eq!(
            format_diagnostic(&warning, &[], false, Locale::PtBr),
            "aviso: careful\n = dica: first\n\n"
        );
        assert_eq!(
            format_cli_report(
                Severity::Error,
                &Message::external("x"),
                &[Message::external("y")],
                Locale::PtBr
            ),
            "erro: x\n = dica: y\n"
        );
        let unresolved =
            format_diagnostic_with_unresolved_traces(&diag, &[], false, Locale::PtBr);
        assert!(
            unresolved.contains("  ao chamar `f` (fonte indisponível)\n"),
            "{unresolved}"
        );
    }
}

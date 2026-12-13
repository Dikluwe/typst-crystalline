//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/par.md
//! @prompt-hash 90c47eef
//! @layer L1
//! @updated 2026-12-12
//!
//! `par` e `parbreak` — elemento e fronteira de parágrafo no fluxo.
//!
//! Separado de `structural/flow.rs` em 2026-08-13: a fronteira anterior
//! estava sustentada por um cluster de co-mudança que não existia (artefacto
//! de atribuição da ferramenta). Fronteira nova medida no L0 deste nó.

use crate::compiler::eval::rules::expected_length_error;
use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{
    expected_diag, found_diag, found_length_diags, key_diag, key_diags, missing_arg_diag,
    unexpected_arg_diag, unexpected_keys_diag, unexpected_named_diag,
};
use crate::entities::args::{ArgOccurrence, Args};
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::layout_types::Length;
use crate::entities::rel::Rel;
use crate::entities::source_result::{Message, MessageArg, MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::value::Value;

/// `par.line` is a settable element-like value, but cannot be constructed.
///
/// Line numbers are materialized by the physical line closer. Calling this
/// function directly must therefore fail before producing any `Content`.
pub fn native_par_line(
    _ctx: &mut EvalContext,
    _args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    Err(vec![key_diag(Span::detached(), MessageKey::CannotBeConstructedManually, vec![])])
}

/// `parbreak()` → marker de quebra de parágrafo já usado pela sintaxe markup.
///
/// P1140.17 restaura somente a superfície chamável ratificada. A realização e
/// o colapso de quebras consecutivas permanecem nos consumers existentes.
pub fn native_parbreak(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if !args.items.is_empty() {
        return Err(vec![unexpected_arg_diag(args.span)]);
    }

    if let Some(name) = args.named.keys().next() {
        return Err(vec![unexpected_named_diag(args.span, name)]);
    }

    Ok(Value::Content(Content::Parbreak))
}

/// Build a paragraph element with validated lexical paragraph options.
/// Global optimized breaking remains incomplete.
pub fn native_par(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some(value) = args.named.get("hanging-indent") {
        if !matches!(value, Value::Length(_)) {
            let span = args
                .occurrences
                .as_ref()
                .and_then(|items| {
                    items
                        .iter()
                        .rev()
                        .find(|item| item.name.as_deref() == Some("hanging-indent"))
                })
                .map_or(args.span, |item| item.value_span);
            return Err(vec![expected_length_error(value, span)]);
        }
    }
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["content"], other)])
        }
        None => {
            // Literal vanilla (`typst-library/src/model/par.rs` — medido:
            // `#par()` → "MissingArgument(body)").
            return Err(vec![missing_arg_diag(Span::detached(), "body")]);
        }
    };

    let mut leading: Option<Length> = None;
    let mut styles = crate::entities::style::Styles::new();
    for (key, value) in args.named.iter() {
        match key.as_str() {
            "leading" => match value {
                Value::Length(l) => leading = Some(*l),
                other => {
                    return Err(vec![expected_length_error(other, Span::detached())])
                }
            },
            "justify" => {
                let span = args
                    .occurrences
                    .as_ref()
                    .and_then(|items| {
                        items
                            .iter()
                            .rev()
                            .find(|item| item.name.as_deref() == Some("justify"))
                    })
                    .map_or(args.span, |item| item.value_span);
                match value {
                    Value::Bool(_) => {
                        styles = styles.push_custom("par.justify", value.clone())
                    }
                    other => return Err(vec![found_diag(span, &["boolean"], other)]),
                }
            }
            "linebreaks" => {
                let span = args
                    .occurrences
                    .as_ref()
                    .and_then(|items| {
                        items
                            .iter()
                            .rev()
                            .find(|item| item.name.as_deref() == Some("linebreaks"))
                    })
                    .map_or(args.span, |item| item.value_span);
                let expected = ["\"simple\"", "\"optimized\"", "auto"];
                match value {
                    Value::Auto => {}
                    Value::Str(name)
                        if matches!(name.as_str(), "simple" | "optimized") => {}
                    Value::Str(_) => return Err(vec![expected_diag(span, &expected)]),
                    other => return Err(vec![found_diag(span, &expected, other)]),
                }
                styles = styles.push_custom("par.linebreaks", value.clone());
            }
            "spacing" => {
                let span = args
                    .occurrences
                    .as_ref()
                    .and_then(|items| {
                        items
                            .iter()
                            .rev()
                            .find(|item| item.name.as_deref() == Some("spacing"))
                    })
                    .map_or(args.span, |item| item.value_span);
                match value {
                    Value::Length(length) => {
                        styles =
                            styles.push_custom("par.spacing", Value::Length(*length));
                    }
                    other => return Err(vec![expected_length_error(other, span)]),
                }
            }
            // Known properties awaiting their own consumers.
            "hanging-indent" => {
                if let Value::Length(length) = value {
                    styles =
                        styles.push_custom("par.hanging-indent", Value::Length(*length));
                }
            }
            "first-line-indent" | "justification-limits" => {
                let span = crate::compiler::stdlib::layout::named_value_span(args, key);
                let single = Args::from_occurrences(
                    args.span,
                    vec![ArgOccurrence {
                        name: Some(key.clone()),
                        value: value.clone(),
                        span,
                        value_span: span,
                    }],
                );
                crate::compiler::eval::rules::check_declaration("par", &single)?;
                // The field of this paragraph, folded over set rules by layout.
                if key == "first-line-indent" {
                    styles = styles.push_custom("par.first-line-indent", value.clone());
                }
            }
            other => return Err(vec![unexpected_named_diag(Span::detached(), other)]),
        }
    }

    if let Some(l) = leading {
        styles = styles.push_custom("par.leading", Value::Length(l));
    }
    let body = Content::par(body);
    Ok(Value::Content(if styles.is_empty() {
        body
    } else {
        Content::styled(Box::new(body), styles)
    }))
}

fn finish<'a>(
    keys: impl Iterator<Item = &'a ecow::EcoString>,
    valid: &[&str],
    span: Span,
) -> SourceResult<()> {
    let unknown: Vec<String> = keys
        .filter(|key| !valid.contains(&key.as_str()))
        .map(|key| key.to_string())
        .collect();
    if unknown.is_empty() {
        Ok(())
    } else {
        Err(vec![unexpected_keys_diag(span, &unknown, valid)])
    }
}

/// The entries of a `first-line-indent` dictionary.
pub(in crate::compiler) fn check_first_line_indent(
    value: &Value,
    span: Span,
) -> SourceResult<()> {
    let Value::Dict(dict) = value else { return Ok(()) };
    if let Some(amount) = dict.get("amount") {
        if !matches!(amount, Value::Length(_)) {
            return Err(found_length_diags(span, &["length"], amount));
        }
    }
    if let Some(all) = dict.get("all") {
        if !matches!(all, Value::Bool(_)) {
            return Err(vec![found_diag(span, &["boolean"], all)]);
        }
    }
    finish(dict.keys(), &["amount", "all"], span)
}

/// The entries and bounds of `justification-limits`.
pub(in crate::compiler) fn check_justification_limits(
    value: &Value,
    span: Span,
) -> SourceResult<()> {
    let Value::Dict(dict) = value else { return Ok(()) };
    for field in ["spacing", "tracking"] {
        let Some(limits) = dict.get(field) else { continue };
        let Value::Dict(limits) = limits else {
            return Err(vec![found_diag(span, &["dictionary"], limits)]);
        };
        for key in ["min", "max"] {
            let Some(bound) = limits.get(key) else {
                return Err(key_diags(
                    span,
                    MessageKey::DictMissingKey,
                    vec![MessageArg::Repr(format!("{key:?}"))],
                ));
            };
            let checked = if field == "spacing" {
                check_spacing_bound(bound, key, span)
            } else {
                check_tracking_bound(bound, key, span)
            };
            checked.map_err(|reason| {
                key_diags(
                    span,
                    MessageKey::LimitValueInvalid,
                    vec![
                        MessageArg::Name(key.to_string()),
                        MessageArg::Name(field.to_string()),
                        MessageArg::Nested(Box::new(reason)),
                    ],
                )
            })?;
        }
        finish(limits.keys(), &["min", "max"], span)?;
    }
    finish(dict.keys(), &["spacing", "tracking"], span)
}

fn check_spacing_bound(value: &Value, key: &str, span: Span) -> Result<(), Message> {
    let bound = if let Value::Relative(relative) = value {
        *relative
    } else if let Value::Ratio(ratio) = value {
        Rel { rel: ratio.get(), abs: Length::ZERO }
    } else if let Value::Length(length) = value {
        Rel { rel: 0.0, abs: *length }
    } else {
        return Err(found_diag(span, &["relative length"], value).message);
    };
    if bound.rel <= 0.0 {
        return Err(Message::new(MessageKey::RatioMustBePositive, vec![]));
    }
    check_bound_sign(bound.abs, key)
}

fn check_tracking_bound(value: &Value, key: &str, span: Span) -> Result<(), Message> {
    let Value::Length(length) = value else {
        return Err(found_diag(span, &["length"], value).message);
    };
    check_bound_sign(*length, key)
}

fn check_bound_sign(length: Length, key: &str) -> Result<(), Message> {
    if key == "min" && (length.abs.0 > 0.0 || length.em > 0.0) {
        return Err(Message::new(MessageKey::LengthMustBeNegativeOrZero, vec![]));
    }
    if key == "max" && (length.abs.0 < 0.0 || length.em < 0.0) {
        return Err(Message::new(MessageKey::LengthMustBePositiveOrZero, vec![]));
    }
    Ok(())
}

#[cfg(test)]
mod v16_paragraph_spacing_tests {
    use super::*;
    use crate::contracts::world::World;
    use crate::entities::{
        args::ArgOccurrence,
        font_book::FontBook,
        source::Source,
        world_types::{Bytes, Datetime, FileError, FileResult, Font, Library},
    };
    use std::num::NonZeroU16;

    #[derive(Default)]
    struct TestWorld {
        library: Library,
        book: FontBook,
    }
    impl World for TestWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            FileId::from_raw(NonZeroU16::new(1).unwrap())
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Err(FileError::NotFound(Default::default()))
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
    }
    fn invoke(args: &Args) -> SourceResult<Value> {
        let world = TestWorld::default();
        native_par(&mut EvalContext::new(), args, &world, world.main())
    }

    #[test]
    fn v16_paragraph_spacing_rejects_invalid_types() {
        for value in [
            Value::None,
            Value::Auto,
            Value::Bool(true),
            Value::Int(1),
            Value::Float(1.5),
            Value::Str("x".into()),
            Value::Ratio(crate::entities::layout_types::Ratio(0.5)),
        ] {
            let mut args = Args::positional(vec![Value::Content(Content::Empty)]);
            args.named.insert("spacing".into(), value);
            assert!(invoke(&args).unwrap_err()[0]
                .described()
                .starts_with("ExpectedFound(length"));
        }
    }

    #[test]
    fn v16_paragraph_spacing_integer_hint_and_last_origin() {
        let file = TestWorld::default().main();
        let whole = Span::from_range(file, 0..30);
        let first = Span::from_range(file, 5..9);
        let last = Span::from_range(file, 25..26);
        let args = Args::from_occurrences(
            whole,
            vec![
                ArgOccurrence {
                    name: None,
                    value: Value::Content(Content::Empty),
                    span: whole,
                    value_span: whole,
                },
                ArgOccurrence {
                    name: Some("spacing".into()),
                    value: Value::Length(Length::pt(30.0)),
                    span: first,
                    value_span: first,
                },
                ArgOccurrence {
                    name: Some("spacing".into()),
                    value: Value::Int(1),
                    span: last,
                    value_span: last,
                },
            ],
        );
        let diagnostics = invoke(&args).unwrap_err();
        assert_eq!(diagnostics[0].described(), "ExpectedFound(length, integer)");
        assert_eq!(diagnostics[0].span, last);
        assert_eq!(diagnostics[0].described_hints(), ["TryLengthUnit(1)"]);
    }

    #[test]
    fn v16_paragraph_spacing_synthetic_arguments_use_aggregate_span() {
        let mut args = Args::positional(vec![Value::Content(Content::Empty)]);
        args.span = Span::from_range(TestWorld::default().main(), 10..20);
        args.named.insert("spacing".into(), Value::Auto);
        assert_eq!(invoke(&args).unwrap_err()[0].span, args.span);
    }

    #[test]
    fn v16_paragraph_spacing_body_error_precedes_option_error() {
        let mut args = Args::positional(vec![Value::Bool(true)]);
        args.named.insert("spacing".into(), Value::None);
        assert!(crate::entities::source_result::described(
            &invoke(&args).unwrap_err()[0]
        )
        .starts_with("ExpectedFound(content"));
    }
}

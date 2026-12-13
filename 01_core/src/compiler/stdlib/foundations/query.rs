//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/foundations/query.md
//! @prompt-hash 1c1fe80f
//! @layer L1
//! @updated 2026-10-06
//!
//! Query, localização, metadados e selectors: metadata, query, locate, here,
//! target, selector. Fatiado de `foundations.rs` no Passo 1032.

use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::file_id::FileId;
use crate::entities::introspector::Introspector;
use crate::entities::selector::Selector;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::value::Value;

use super::selector::parse_selector_arg;
use crate::compiler::stdlib::expect_no_named;

/// The language's report of a wrong number of positional arguments: the
/// first parameter not given when too few, otherwise an unexpected argument.
fn arity_error(given: usize, names: &[&str]) -> Vec<SourceDiagnostic> {
    let message = match names.get(given) {
        Some(name) => Message::new(
            MessageKey::MissingArgument,
            vec![MessageArg::Name((*name).into())],
        ),
        None => Message::new(MessageKey::UnexpectedArgument, vec![]),
    };
    vec![SourceDiagnostic::error(Span::detached(), message)]
}

/// The language's error for a function that needs `context`, with its hints.
fn context_required(span: Span) -> Vec<SourceDiagnostic> {
    vec![SourceDiagnostic::error(span, Message::new(MessageKey::ContextRequired, vec![]))
        .with_hint(Message::new(MessageKey::TryWrappingInContext, vec![]))
        .with_hint(Message::new(MessageKey::ContextShouldWrapDependents, vec![]))]
}

fn selector_value_span(args: &Args) -> Span {
    args.occurrences
        .as_ref()
        .and_then(|items| items.iter().find(|item| item.name.is_none()))
        .map(|item| item.value_span)
        .filter(|span| !span.is_detached())
        .unwrap_or(args.span)
}

/// `metadata(value)` — embeber valor opaco no documento para query
/// via `Introspector::query_metadata`. P169 (M9 sub-passo 1).
///
/// Vanilla: `metadata(value)` em `introspection/metadata.rs`. Cristalino
/// minimal: 1 argumento posicional; sem named args; produz
/// `Content::metadata(Box<Value>)` que é zero-size em layout.
pub fn native_metadata(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [v] => Ok(Value::Content(crate::entities::content::Content::metadata(v.clone()))),
        _ => Err(arity_error(args.items.len(), &["value"])),
    }
}

/// `query(target)` — the elements of the document that match a locatable
/// selector, in document order.
pub fn native_query(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let selector = locatable_selector(args, "target")?;
    if !ctx.styles_known() {
        return Err(context_required(args.span));
    }
    let locations = ctx.introspector.query(&selector);
    let values: Vec<Value> = locations
        .into_iter()
        .map(|loc| match ctx.introspector.elements.get(&loc) {
            Some(c) => Value::LocatedContent(c.clone(), loc),
            None => Value::Location(loc),
        })
        .collect();
    ctx.observe_context_read(
        crate::compiler::eval::ContextReadRequest::Query { selector },
        args.span,
        Ok(Value::Array(values)),
    )
}

/// `locate(selector)` — the location of the only element that matches.
pub fn native_locate(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let selector = locatable_selector(args, "selector")?;
    if let Selector::Location(location) = selector {
        return Ok(Value::Location(location));
    }
    if !ctx.styles_known() {
        return Err(context_required(args.span));
    }
    let result = unique_location(ctx, &selector, args.span).map(Value::Location);
    ctx.observe_context_read(
        crate::compiler::eval::ContextReadRequest::Locate { selector },
        args.span,
        result,
    )
}

/// The only element a selector matches, or why there is not exactly one.
fn unique_location(
    ctx: &EvalContext,
    selector: &Selector,
    span: Span,
) -> SourceResult<crate::entities::location::Location> {
    let fail = |key: MessageKey, args: Vec<MessageArg>| {
        Err(vec![SourceDiagnostic::error(span, Message::new(key, args))])
    };
    if let Selector::Label(label) = selector {
        let name = || vec![MessageArg::Name(label.0.to_string())];
        return match (
            ctx.introspector.label_count(label),
            ctx.introspector.query_by_label(label),
        ) {
            (1, Some(location)) => Ok(location),
            (0 | 1, _) => fail(MessageKey::LabelDoesNotExist, name()),
            _ => fail(MessageKey::LabelOccursMultiple, name()),
        };
    }
    match ctx.introspector.query(selector).as_slice() {
        [location] => Ok(*location),
        [] => fail(MessageKey::SelectorMatchesNothing, vec![]),
        [_, _, ..] => fail(MessageKey::SelectorMatchesMultiple, vec![]),
    }
}

/// Casts the only positional argument to a locatable selector.
fn locatable_selector(args: &Args, missing: &str) -> SourceResult<Selector> {
    let occurrences = args.occurrences.as_deref().unwrap_or_default();
    if let Some(named) = occurrences.iter().find(|item| item.name.is_some()) {
        let name = named.name.as_deref().unwrap_or_default();
        return Err(crate::compiler::stdlib::unexpected_named_diags(named.span, name));
    }
    expect_no_named(&args.named)?;
    if args.items.len() > 1 {
        let span = crate::compiler::stdlib::layout::positional_value_span(args, 1);
        return Err(vec![SourceDiagnostic::error(
            span,
            Message::new(MessageKey::UnexpectedArgument, vec![]),
        )]);
    }
    let span = selector_value_span(args);
    let selector = parse_selector_arg(&args.items, missing).map_err(|errors| {
        errors
            .into_iter()
            .map(|mut error| {
                if error.span.is_detached() {
                    error.span = span;
                }
                error
            })
            .collect::<Vec<_>>()
    })?;
    crate::compiler::eval::call_dispatch::validate_contextual_selector(&selector, span)?;
    Ok(selector)
}

/// **P208B (M9c)** — `here()` — retorna a Location "actual" disponível
/// no `EvalContext`.
pub fn native_here(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    if !args.items.is_empty() {
        return Err(arity_error(0, &[]));
    }
    let result = match ctx.current_location {
        Some(loc) => Ok(Value::Location(loc)),
        None => Err(context_required(Span::detached())),
    };
    ctx.observe_context_read(
        crate::compiler::eval::ContextReadRequest::Here,
        args.span,
        result,
    )
}

/// **P772w** — `target()` — devolve o alvo de exportação actual.
///
/// Paridade vanilla: devolve `"paged"`, `"html"` ou `"bundle"`. Cristalino
/// só produz PDF via layout paginado — devolve sempre `"paged"`.
///
/// **P821** — gate de contexto: fora de `#context` falha com
/// `can only be used when context is known` + hints.
pub fn native_target(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some((name, _)) = args.named.iter().next() {
        return Err(vec![SourceDiagnostic::error(
            args.span,
            Message::new(
                MessageKey::UnexpectedNamedArgument,
                vec![MessageArg::Name(name.to_string())],
            ),
        )]);
    }
    if !args.items.is_empty() {
        return Err(vec![SourceDiagnostic::error(
            args.span,
            Message::new(MessageKey::UnexpectedArgument, vec![]),
        )]);
    }
    if !ctx.styles_known() {
        return Err(context_required(args.span));
    }
    Ok(Value::Str(match ctx.target {
        crate::compiler::eval::EvalTarget::Paged => "paged".into(),
        crate::compiler::eval::EvalTarget::Html => "html".into(),
        crate::compiler::eval::EvalTarget::Bundle => "bundle".into(),
    }))
}

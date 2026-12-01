//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/foundations/query.md
//! @prompt-hash 422afcbd
//! @layer L1
//! @updated 2026-10-06
//!
//! Query, localização, metadados e selectors: metadata, query, locate, here,
//! target, selector. Fatiado de `foundations.rs` no Passo 1032.

use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::file_id::FileId;
use crate::entities::introspector::Introspector;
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
        Some(name) => {
            Message::new(MessageKey::MissingArgument, vec![MessageArg::Name((*name).into())])
        }
        None => Message::new(MessageKey::UnexpectedArgument, vec![]),
    };
    vec![SourceDiagnostic::error_key(Span::detached(), message)]
}

/// The language's error for a function that needs `context`, with its hints.
fn context_required(span: Span) -> Vec<SourceDiagnostic> {
    vec![SourceDiagnostic::error_key(span, Message::new(MessageKey::ContextRequired, vec![]))
        .with_hint_key(Message::new(MessageKey::TryWrappingInContext, vec![]))
        .with_hint_key(Message::new(MessageKey::ContextShouldWrapDependents, vec![]))]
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

/// `query(kind_str)` — consulta o `Introspector` da iteração de fixpoint
/// anterior por elementos do kind indicado.
///
/// **P175 (M9 sub-passo 5)**: forma original retornava `Value::Int(count)`.
/// **P179 upgrade**: retorna `Value::Array(Vec<Value::Location>)` com
/// as Locations dos elementos matched, em ordem de aparecimento.
pub fn native_query(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    let selector = parse_selector_arg(&args.items)?;
    crate::compiler::eval::bindings::validate_element_locatability(
        &selector,
        selector_value_span(args),
    )?;
    let locations = ctx.introspector.query(&selector);
    // **P844** — devolve o `Content` do elemento encontrado (paridade
    // vanilla `query() -> array<content>`). Fallback para `Value::Location`
    // quando o introspector não tem o elemento registado.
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

/// **P208C (M9c)** — `locate(kind)` — retorna a **primeira** Location
/// de um elemento do `kind` indicado.
pub fn native_locate(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    let selector = parse_selector_arg(&args.items)?;
    crate::compiler::eval::bindings::validate_element_locatability(
        &selector,
        selector_value_span(args),
    )?;
    let first = ctx.introspector.query(&selector).first().copied();
    let result = Ok(match first {
        Some(loc) => Value::Location(loc),
        None => Value::None,
    });
    ctx.observe_context_read(
        crate::compiler::eval::ContextReadRequest::Locate { selector },
        args.span,
        result,
    )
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
        return Err(vec![SourceDiagnostic::error_key(
            args.span,
            Message::new(
                MessageKey::UnexpectedNamedArgument,
                vec![MessageArg::Name(name.to_string())],
            ),
        )]);
    }
    if !args.items.is_empty() {
        return Err(vec![SourceDiagnostic::error_key(
            args.span,
            Message::new(MessageKey::UnexpectedArgument, vec![]),
        )]);
    }
    if !ctx.in_context {
        return Err(context_required(args.span));
    }
    Ok(Value::Str(match ctx.target {
        crate::compiler::eval::EvalTarget::Paged => "paged".into(),
        crate::compiler::eval::EvalTarget::Html => "html".into(),
        crate::compiler::eval::EvalTarget::Bundle => "bundle".into(),
    }))
}

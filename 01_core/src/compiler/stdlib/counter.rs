//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/counter.md
//! @prompt-hash 2c936f3c
//! @layer L1
//! @updated 2026-10-06
//!
//! `counter(selector)` como valor de primeira classe + métodos `.update()`,
//! `.step()`, `.get()`, `.display()` e `.at()`. P506 — runtime state via
//! `context`.
//! **P1018** — `CounterKey` enum (`Page | Selector | Str`); conversão de
//! strings/selectors/funções nativas para a chave canónica.

use crate::compiler::eval::call_dispatch::apply_func;
use crate::compiler::eval::EvalContext;
use crate::compiler::scopes::Scopes;
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::counter::Counter;
use crate::entities::counter::CounterKey;
use crate::entities::counter_update::CounterUpdate as CounterAction;
use crate::entities::engine::Engine;
use crate::entities::file_id::FileId;
use crate::entities::func::Func;
use crate::entities::introspector::Introspector;
use crate::entities::label::Label;
use crate::entities::selector::Selector;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::value::Value;
use std::num::NonZeroUsize;

use crate::compiler::eval::operators::error_formatting::vanilla_type_name;

/// One keyed error (ADR-0133) at `span`.
fn fail<T>(span: Span, key: MessageKey, args: Vec<MessageArg>) -> SourceResult<T> {
    Err(vec![SourceDiagnostic::error(span, Message::new(key, args))])
}

/// `expected {accepted}, found {type of found}` at `span`.
fn expected_found<T>(span: Span, accepted: &[&str], found: &Value) -> SourceResult<T> {
    fail(
        span,
        MessageKey::ExpectedFound,
        vec![
            MessageArg::Types(accepted.iter().map(|name| name.to_string()).collect()),
            MessageArg::Type(vanilla_type_name(found).to_string()),
        ],
    )
}

/// The language's report of a wrong number of positional arguments: the
/// first parameter not given when too few, otherwise an unexpected argument.
fn arity_fail<T>(span: Span, given: usize, names: &[&str]) -> SourceResult<T> {
    match names.get(given) {
        Some(name) => fail(
            span,
            MessageKey::MissingArgument,
            vec![MessageArg::Name((*name).into())],
        ),
        None => fail(span, MessageKey::UnexpectedArgument, vec![]),
    }
}

/// The language's error for reading a counter outside `context`, with its hints.
fn context_required(span: Span) -> Vec<SourceDiagnostic> {
    vec![SourceDiagnostic::error(span, Message::new(MessageKey::ContextRequired, vec![]))
        .with_hint(Message::new(MessageKey::TryWrappingInContext, vec![]))
        .with_hint(Message::new(MessageKey::ContextShouldWrapDependents, vec![]))]
}

/// The types a counter key accepts, in the language's order.
const COUNTER_KEY_TYPES: &[&str] =
    &["string", "label", "function", "location", "selector"];

/// `counter(selector)` → `Value::Counter`.
pub fn native_counter(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    super::expect_no_named(&args.named)?;
    let value_span = args
        .occurrences
        .as_ref()
        .and_then(|items| items.iter().find(|item| item.name.is_none()))
        .map(|item| item.value_span)
        .filter(|span| !span.is_detached())
        .unwrap_or(args.span);
    match args.items.as_slice() {
        [Value::Str(key)] => {
            Ok(Value::Counter(Counter { key: CounterKey::Str(key.clone()) }))
        }
        [Value::Label(label)] => Ok(Value::Counter(Counter {
            key: CounterKey::Selector(Selector::Label(label.clone())),
        })),
        [Value::Selector(selector)] => {
            crate::compiler::eval::bindings::validate_element_locatability(
                selector, value_span,
            )?;
            let key = selector_to_key(selector)?;
            Ok(Value::Counter(Counter { key }))
        }
        [Value::Func(f)] => {
            let metadata = crate::compiler::eval::bindings::native_element_fields(f);
            if metadata.is_some() && !matches!(metadata, Some(("page", _, _))) {
                crate::compiler::eval::bindings::validate_element_locatability(
                    &Selector::NativeElement(f.clone()),
                    value_span,
                )?;
            }
            let key = if matches!(metadata, Some(("page", _, _))) {
                Some(CounterKey::Page)
            } else if metadata.is_some() {
                let Value::Selector(selector) =
                    super::native_selector(_ctx, args, _world, _current_file)?
                else {
                    unreachable!("native_selector must produce a selector");
                };
                Some(selector_to_key(&selector)?)
            } else {
                None
            };
            match key {
                Some(k) => Ok(Value::Counter(Counter { key: k })),
                None => fail(value_span, MessageKey::ExpectedElement, vec![]),
            }
        }
        [other] => expected_found(value_span, COUNTER_KEY_TYPES, other),
        _ => arity_fail(args.span, args.items.len(), &["key"]),
    }
}

fn selector_to_key(selector: &Selector) -> SourceResult<CounterKey> {
    if crate::compiler::eval::operators::equality::selector_contains_element(selector) {
        crate::compiler::eval::bindings::validate_element_locatability(
            selector,
            Span::detached(),
        )?;
        return Ok(CounterKey::Selector(selector.clone()));
    }
    match selector {
        Selector::NativeElement(_) | Selector::Element { .. } => {
            unreachable!("Element handled without reducing its key")
        }
        Selector::Kind(kind) => Ok(CounterKey::Selector(Selector::Kind(*kind))),
        Selector::Label(_) | Selector::Location(_) | Selector::Regex(_) => {
            fail(Span::detached(), MessageKey::CounterSelectorUnsupported, vec![])
        }
        Selector::And(sels) | Selector::Or(sels) => {
            // Fallback: tenta extrair kind do primeiro selector.
            selector_to_key(sels.first().ok_or_else(|| {
                vec![SourceDiagnostic::error(
                    Span::detached(),
                    Message::new(MessageKey::CounterSelectorEmpty, vec![]),
                )]
            })?)
        }
        Selector::Within { base, .. } => selector_to_key(base),
        Selector::Where { base, .. } => selector_to_key(base),
        Selector::Before { base, .. } | Selector::After { base, .. } => {
            selector_to_key(base)?;
            Ok(CounterKey::Selector(selector.clone()))
        }
    }
}

/// Resolve `.update(value)` num `Content::CounterUpdate`.
pub fn counter_update(key: CounterKey, value: Value) -> SourceResult<Value> {
    let action = match value {
        Value::Int(i) if i >= 0 => CounterAction::Set(vec![i as usize]),
        Value::Int(_) => {
            return fail(Span::detached(), MessageKey::NumberMustBeAtLeastZero, vec![])
        }
        Value::Array(values) => {
            let mut state = Vec::with_capacity(values.len());
            for value in values {
                match value {
                    Value::Int(i) if i >= 0 => state.push(i as usize),
                    Value::Int(_) => {
                        return fail(
                            Span::detached(),
                            MessageKey::NumberMustBeAtLeastZero,
                            vec![],
                        )
                    }
                    other => {
                        return expected_found(Span::detached(), &["integer"], &other)
                    }
                }
            }
            CounterAction::Set(state)
        }
        Value::Func(func) => CounterAction::Func(func),
        other => {
            return expected_found(
                Span::detached(),
                &["integer", "array", "function"],
                &other,
            )
        }
    };
    Ok(Value::Content(Content::counter_update(key, action)))
}

/// Resolve `.step(level:)` num `Content::CounterUpdate`.
pub fn counter_step(key: CounterKey, level: NonZeroUsize) -> Value {
    Value::Content(Content::counter_update(key, CounterAction::Step(level)))
}

fn static_counter_receiver(args: &Args) -> SourceResult<(Counter, Args)> {
    let counter = match args.items.first() {
        Some(Value::Counter(counter)) => counter,
        Some(other) => return expected_found(args.span, &["counter"], other),
        None => {
            return fail(
                args.span,
                MessageKey::MissingArgument,
                vec![MessageArg::Name("self".into())],
            )
        }
    };
    let mut rest = args.clone();
    rest.remove_positional(0);
    Ok((counter.clone(), rest))
}

/// Fields públicos do valor-tipo `counter`.
pub fn counter_type_field(field: &str) -> Option<Value> {
    let (name, call) = match field {
        "get" => ("counter.get", native_counter_get_static as _),
        "display" => ("counter.display", native_counter_display_static as _),
        "at" => ("counter.at", native_counter_at_static as _),
        "final" => ("counter.final", native_counter_final_static as _),
        "step" => ("counter.step", native_counter_step_static as _),
        "update" => ("counter.update", native_counter_update_static as _),
        _ => return None,
    };
    Some(Value::Func(Func::native_with_engine(name, call)))
}

fn native_counter_get_static(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: FileId,
    scopes: &mut Scopes<'_>,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let (counter, rest) = static_counter_receiver(args)?;
    if !rest.is_empty() {
        return fail(args.span, MessageKey::UnexpectedArgument, vec![]);
    }
    counter_get_owned(&counter, ctx, scopes, engine, args.span)
}

fn native_counter_final_static(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: FileId,
    scopes: &mut Scopes<'_>,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let (counter, rest) = static_counter_receiver(args)?;
    if !rest.is_empty() {
        return fail(args.span, MessageKey::UnexpectedArgument, vec![]);
    }
    counter_final_owned(&counter, ctx, scopes, engine, args.span)
}

fn native_counter_step_static(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: FileId,
    _scopes: &mut Scopes<'_>,
    _engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let (counter, mut rest) = static_counter_receiver(args)?;
    let level = rest.remove_named("level").or_else(|| rest.remove_positional(0));
    if !rest.is_empty() {
        return fail(args.span, MessageKey::UnexpectedArgument, vec![]);
    }
    let level = match level.unwrap_or(Value::Int(1)) {
        Value::Int(i) if i > 0 => NonZeroUsize::new(i as usize).unwrap(),
        Value::Int(_) => {
            return fail(args.span, MessageKey::NumberMustBePositive, vec![])
        }
        other => return expected_found(args.span, &["integer"], &other),
    };
    Ok(counter_step(counter.key, level))
}

fn native_counter_update_static(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: FileId,
    _scopes: &mut Scopes<'_>,
    _engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let (counter, rest) = static_counter_receiver(args)?;
    if let Some(name) = rest.named.keys().next() {
        return fail(
            args.span,
            MessageKey::UnexpectedNamedArgument,
            vec![MessageArg::Name(name.to_string())],
        );
    }
    if rest.items.len() != 1 {
        return arity_fail(args.span, rest.items.len(), &["update"]);
    }
    counter_update(counter.key, rest.items[0].clone())
}

fn native_counter_at_static(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: FileId,
    scopes: &mut Scopes<'_>,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let (counter, rest) = static_counter_receiver(args)?;
    if let Some(name) = rest.named.keys().next() {
        return fail(
            args.span,
            MessageKey::UnexpectedNamedArgument,
            vec![MessageArg::Name(name.to_string())],
        );
    }
    if rest.items.len() != 1 {
        return arity_fail(args.span, rest.items.len(), &["selector"]);
    }
    match &rest.items[0] {
        Value::Label(label) => {
            counter_at_owned(&counter, label.clone(), ctx, scopes, engine, args.span)
        }
        Value::Str(label) => counter_at_owned(
            &counter,
            Label(label.to_string()),
            ctx,
            scopes,
            engine,
            args.span,
        ),
        Value::Location(location) => {
            counter_at_location_owned(&counter, *location, ctx, scopes, engine, args.span)
        }
        other => expected_found(
            args.span,
            &["label", "function", "location", "selector"],
            other,
        ),
    }
}

fn native_counter_display_static(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _file: FileId,
    scopes: &mut Scopes<'_>,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let (counter, rest) = static_counter_receiver(args)?;
    counter_display(&counter, &rest, scopes, ctx, engine, args.span)
}

mod display;
mod filtered_reads;

use self::filtered_reads::{resolve_counter_location, state_value};

pub(crate) fn is_filtered_key(key: &CounterKey) -> bool {
    filtered_reads::is_filtered_key(key)
}

pub(crate) fn counter_get_owned(
    counter: &Counter,
    ctx: &mut EvalContext,
    scopes: &mut Scopes<'_>,
    engine: &mut Engine<'_>,
    span: Span,
) -> SourceResult<Value> {
    filtered_reads::counter_get_owned(counter, ctx, scopes, engine, span)
}

pub(crate) fn counter_at_location_owned(
    counter: &Counter,
    location: crate::entities::location::Location,
    ctx: &mut EvalContext,
    scopes: &mut Scopes<'_>,
    engine: &mut Engine<'_>,
    span: Span,
) -> SourceResult<Value> {
    filtered_reads::counter_at_location_owned(
        counter, location, ctx, scopes, engine, span,
    )
}

pub(crate) fn counter_at_owned(
    counter: &Counter,
    label: Label,
    ctx: &mut EvalContext,
    scopes: &mut Scopes<'_>,
    engine: &mut Engine<'_>,
    span: Span,
) -> SourceResult<Value> {
    filtered_reads::counter_at_owned(counter, label, ctx, scopes, engine, span)
}

pub(crate) fn counter_final_owned(
    counter: &Counter,
    ctx: &mut EvalContext,
    scopes: &mut Scopes<'_>,
    engine: &mut Engine<'_>,
    span: Span,
) -> SourceResult<Value> {
    filtered_reads::counter_final_owned(counter, ctx, scopes, engine, span)
}

pub(crate) fn replay_context_read(
    request: &crate::compiler::eval::ContextReadRequest,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    span: Span,
) -> SourceResult<Value> {
    filtered_reads::replay_context_read(request, ctx, engine, span)
}

fn page_counter_value(
    counter: &Counter,
    location: crate::entities::location::Location,
    ctx: &EvalContext,
) -> Option<Vec<usize>> {
    if !matches!(counter.key, CounterKey::Page) {
        return None;
    }
    if let Some(values) = ctx.introspector.page_counter_values.get(&location) {
        return Some(values.clone());
    }
    let physical = ctx.introspector.page(location)?;
    let logical = ctx.introspector.page_store.logical_number_for_page(physical)?;
    Some(vec![logical])
}

fn page_counter_final_value(counter: &Counter, ctx: &EvalContext) -> Option<Vec<usize>> {
    if !matches!(counter.key, CounterKey::Page) {
        return None;
    }
    ctx.current_location.and_then(|location| {
        ctx.introspector.page_counter_final_values.get(&location).cloned()
    })
}

pub fn counter_get(
    counter: &Counter,
    ctx: &EvalContext,
    span: Span,
) -> SourceResult<Value> {
    if !ctx.in_context {
        return Err(context_required(span));
    }
    let Some(location) = ctx.current_location else {
        return Err(context_required(span));
    };
    counter_at_location_recorded(counter, location, ctx, span)
}

/// Resolve `.display([pattern|callback])` dentro ou fora de context.
pub fn counter_display(
    counter: &Counter,
    args: &Args,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    span: Span,
) -> SourceResult<Value> {
    display::render(counter, args, scopes, ctx, engine, span)
}

/// Resolve `.at(label)` — pode ser usado dentro ou fora de context.
pub fn counter_at(
    counter: &Counter,
    label: Label,
    ctx: &EvalContext,
    span: Span,
) -> SourceResult<Value> {
    resolve_counter_location(&Value::Label(label.clone()), ctx, span)?;
    let location = ctx.introspector.query_by_label(&label);
    let page_value = location.and_then(|loc| page_counter_value(counter, loc, ctx));
    let values = page_value
        .as_deref()
        .or_else(|| {
            location.and_then(|loc| ctx.introspector.counter_values_at(&counter.key, loc))
        })
        .unwrap_or(&[]);

    ctx.observe_context_read(
        crate::compiler::eval::ContextReadRequest::CounterLabelAt {
            key: counter.key.clone(),
            label,
        },
        span,
        Ok(state_value(values)),
    )
}

fn counter_at_location_recorded(
    counter: &Counter,
    location: crate::entities::location::Location,
    ctx: &EvalContext,
    span: Span,
) -> SourceResult<Value> {
    let page_value = page_counter_value(counter, location, ctx);
    let values = page_value
        .as_deref()
        .or_else(|| ctx.introspector.counter_values_at(&counter.key, location))
        .unwrap_or(&[0]);
    ctx.observe_context_read(
        crate::compiler::eval::ContextReadRequest::CounterAt {
            key: counter.key.clone(),
            location,
        },
        span,
        Ok(state_value(values)),
    )
}

/// **P844** (achado #49 de P831) — Resolve `.final()` dentro de
/// context — paridade vanilla `Counter::final`: array de inteiros com
/// os valores no fim do documento; counter nunca tocado → `(0,)`
/// (medido no vanilla 0.15.0: `counter(heading).final()` num documento
/// sem headings com numbering → `(0,)`).
pub fn counter_final(
    counter: &Counter,
    ctx: &EvalContext,
    span: Span,
) -> SourceResult<Value> {
    if !ctx.in_context {
        return Err(context_required(span));
    }
    let page_values = page_counter_final_value(counter, ctx);
    let values = page_values
        .as_deref()
        .or_else(|| ctx.introspector.counter_final_values(&counter.key))
        .unwrap_or(&[0]);
    ctx.observe_context_read(
        crate::compiler::eval::ContextReadRequest::CounterFinal {
            key: counter.key.clone(),
        },
        span,
        Ok(state_value(values)),
    )
}

// Aplica um pattern simples de numbering ao slice de counters.
//
// **P844** — removido o stub "Pattern minimal" que aqui existia:
// `counter.display(pattern)` usa agora
// `super::numbering::format_pattern` (P793), partilhado com
// `numbering()`.

// ── Nativas globais absorvidas de `foundations.rs` no Passo 1032 ────────────

/// `counter_display(key, [callback])` — render-mediated counter display. P241.
pub fn native_counter_display(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    super::expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [Value::Str(key)] => Ok(Value::Content(
            crate::entities::content::Content::counter_display_callback(
                key.to_string(),
                None,
            ),
        )),
        [Value::Str(key), Value::Func(callback)] => Ok(Value::Content(
            crate::entities::content::Content::counter_display_callback(
                key.to_string(),
                Some(callback.clone()),
            ),
        )),
        [Value::Str(_), other] => expected_found(args.span, &["function"], other),
        [other, ..] => expected_found(args.span, &["string"], other),
        _ => arity_fail(args.span, args.items.len(), &["key"]),
    }
}

/// `counter_at(key_str, label_str)` — valor do counter `key` na
/// `Location` associada à `label_str`. P177.
pub fn native_counter_at(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    use crate::entities::introspector::Introspector;
    use crate::entities::label::Label;

    super::expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [Value::Str(key), Value::Str(label_str)] => {
            let label = Label(label_str.to_string());
            let counter_key = CounterKey::Str(key.clone());
            let formatted = ctx
                .introspector
                .query_by_label(&label)
                .and_then(|loc| ctx.introspector.formatted_counter_at(&counter_key, loc))
                .unwrap_or_default();
            ctx.observe_context_read(
                crate::compiler::eval::ContextReadRequest::CounterLegacyAt {
                    key: key.to_string(),
                    label,
                },
                args.span,
                Ok(Value::Str(formatted.into())),
            )
        }
        [_, other] => expected_found(args.span, &["string"], other),
        _ => arity_fail(args.span, args.items.len(), &["key", "label"]),
    }
}

/// `counter_final(key_str)` — consulta o valor final do counter `key`
/// no `Introspector` da iteração de fixpoint anterior. P176.
pub fn native_counter_final(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    use crate::entities::introspector::Introspector;

    super::expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [Value::Str(key)] => {
            let counter_key = CounterKey::Str(key.clone());
            let formatted =
                ctx.introspector.formatted_counter(&counter_key).unwrap_or_default();
            ctx.observe_context_read(
                crate::compiler::eval::ContextReadRequest::CounterLegacyFinal {
                    key: key.to_string(),
                },
                args.span,
                Ok(Value::Str(formatted.into())),
            )
        }
        [other] => expected_found(args.span, &["string"], other),
        _ => arity_fail(args.span, args.items.len(), &["key"]),
    }
}

/// `counter_step(key)` — emite `Content::CounterUpdate` com ação Step. P210B.
pub fn native_counter_step(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    use crate::entities::content::Content;
    use crate::entities::counter_update::CounterUpdate as CounterAction;

    super::expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [Value::Str(key)] => {
            let content = Content::counter_update(key.to_string(), CounterAction::step());
            Ok(Value::Content(content))
        }
        [other] => expected_found(args.span, &["string"], other),
        _ => arity_fail(args.span, args.items.len(), &["key"]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::world::World;
    use crate::entities::element_kind::ElementKind;
    use crate::entities::font_book::FontBook;
    use crate::entities::source::Source;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    use std::num::NonZeroU16;

    struct NullWorld {
        library: Library,
        book: FontBook,
    }
    impl World for NullWorld {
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
    fn null_world() -> NullWorld {
        NullWorld { library: Library::new(), book: FontBook::new() }
    }
    fn test_file_id() -> FileId {
        FileId::from_raw(NonZeroU16::new(1).unwrap())
    }

    #[test]
    fn native_counter_aceita_string() {
        let c = native_counter(
            &mut EvalContext::new(),
            &Args::positional(vec![Value::Str("heading".into())]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert!(matches!(c, Value::Counter(_)));
    }

    /// **P1016** — `counter(footnote)` resolve para `CounterKey::Selector(Kind(Footnote))`.
    /// Antes deste passo errava com *"requer string, selector ou função de
    /// elemento"*; o vanilla devolve o contador
    /// (`#context counter(footnote).get()` → `(2,)` com duas notas).
    #[test]
    fn native_counter_accepts_a_label() {
        let c = native_counter(
            &mut EvalContext::new(),
            &Args::positional(vec![Value::Label(Label("x".into()))]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        assert!(matches!(
            c,
            Value::Counter(Counter { key: CounterKey::Selector(Selector::Label(_)) })
        ));
    }

    #[test]
    fn p1016_native_counter_aceita_funcao_footnote() {
        use crate::compiler::stdlib::native_footnote;
        use crate::entities::func::Func;

        let c = native_counter(
            &mut EvalContext::new(),
            &Args::positional(vec![Value::Func(Func::native(
                "footnote",
                native_footnote,
            ))]),
            &null_world(),
            test_file_id(),
        )
        .unwrap();
        match c {
            Value::Counter(counter) => {
                assert_eq!(
                    counter.key,
                    CounterKey::Selector(Selector::Kind(ElementKind::Footnote))
                );
            }
            other => panic!("esperado Value::Counter, recebido {other:?}"),
        }
    }

    #[test]
    fn native_counter_rejeita_inteiro() {
        let r = native_counter(
            &mut EvalContext::new(),
            &Args::positional(vec![Value::Int(1)]),
            &null_world(),
            test_file_id(),
        );
        assert!(r.is_err());
    }
}

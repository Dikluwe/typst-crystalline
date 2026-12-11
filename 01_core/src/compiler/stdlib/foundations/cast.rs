//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/foundations/cast.md
//! @prompt-hash 839bc5e4
//! @layer L1
//! @updated 2026-08-13
//!
//! Conversões de tipo e constructors primitivos: int, float, range, bytes,
//! datetime, symbol. Fatiado de `foundations.rs` no Passo 1032.

use ecow::EcoString;

use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::bytes::Bytes;
use crate::entities::file_id::FileId;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::symbol::{Symbol, SymbolVariant};
use crate::entities::value::Value;
use crate::entities::world_types::Datetime;

use crate::compiler::eval::repr::repr_value;
use crate::compiler::lexer::is_ident;
use crate::compiler::stdlib::layout::positional_value_span;
use crate::compiler::stdlib::{expect_no_named, found_diags, key_diag, key_diags};

/// One keyed error (ADR-0133) at the call's arguments.
fn fail<T>(
    args: &Args,
    key: MessageKey,
    message_args: Vec<MessageArg>,
) -> SourceResult<T> {
    Err(vec![SourceDiagnostic::error(args.span, Message::new(key, message_args))])
}

/// `expected {types}, found {type of value}`.
fn expected_found<T>(args: &Args, accepted: &[&str], found: &Value) -> SourceResult<T> {
    fail(
        args,
        MessageKey::ExpectedFound,
        vec![
            MessageArg::Types(accepted.iter().map(|name| name.to_string()).collect()),
            MessageArg::Type(vanilla_type_name(found).to_string()),
        ],
    )
}

/// The error for a symbol variant value that is not one grapheme cluster.
fn invalid_variant_value(value: &str, span: Span) -> SourceDiagnostic {
    key_diag(
        span,
        MessageKey::InvalidVariantValue,
        vec![MessageArg::Repr(repr_value(&Value::Str(value.into())))],
    )
    .with_hint(Message::new(MessageKey::VariantValueOneGrapheme, vec![]))
}

/// The types `int` accepts, in the language's order.
const INT_TYPES: &[&str] = &["integer", "boolean", "float", "decimal", "string"];
/// The types `float` accepts, in the language's order.
const FLOAT_TYPES: &[&str] =
    &["float", "boolean", "integer", "decimal", "ratio", "string"];

/// A positional parameter given by name, as the language reports it.
fn positional_named(args: &Args, names: &[&str]) -> SourceResult<()> {
    match names.iter().find(|name| args.named.contains_key(**name)) {
        Some(name) => Err(vec![SourceDiagnostic::error(
            args.span,
            Message::new(
                MessageKey::PositionalNamed,
                vec![MessageArg::Name(name.to_string())],
            ),
        )
        .with_hint(Message::new(
            MessageKey::TryRemovingName,
            vec![MessageArg::Name(name.to_string())],
        ))]),
        None => Ok(()),
    }
}

/// The first argument left over, in source order: an extra positional value
/// or a name outside `allowed`.
fn leftover(args: &Args, positional: usize, allowed: &[&str]) -> SourceResult<()> {
    let mut seen = 0;
    for occurrence in args.occurrence_sequence() {
        match occurrence.name.as_deref() {
            None if seen < positional => seen += 1,
            None => return fail(args, MessageKey::UnexpectedArgument, vec![]),
            Some(name) if allowed.contains(&name) => {}
            Some(name) => {
                return fail(
                    args,
                    MessageKey::UnexpectedNamedArgument,
                    vec![MessageArg::Name(name.to_string())],
                )
            }
        }
    }
    Ok(())
}

/// The first positional value, or `missing argument: NAME`.
fn first_value<'a>(args: &'a Args, name: &str) -> SourceResult<&'a Value> {
    match args.items.first() {
        Some(value) => Ok(value),
        None => fail(
            args,
            MessageKey::MissingArgument,
            vec![MessageArg::Name(name.to_string())],
        ),
    }
}

/// `int(value, base: auto)`, as the `int` contract of the owner L0 states.
pub fn native_int(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    positional_named(args, &["value"])?;
    let value = first_value(args, "value")?;
    if !matches!(
        value,
        Value::Int(_)
            | Value::Bool(_)
            | Value::Float(_)
            | Value::Decimal(_)
            | Value::Str(_)
    ) {
        return expected_found(args, INT_TYPES, value);
    }
    let base = match args.named.get("base") {
        None => None,
        Some(Value::Int(base)) => Some(*base),
        Some(other) => return expected_found(args, &["integer"], other),
    };
    leftover(args, 1, &["base"])?;
    if let (Some(_), false) = (base, matches!(value, Value::Str(_))) {
        return fail(args, MessageKey::BaseOnlyForStrings, vec![]);
    }
    if base.is_some_and(|base| !(2..=36).contains(&base)) {
        return fail(
            args,
            MessageKey::BaseOutOfRange,
            vec![MessageArg::Int(2), MessageArg::Int(36)],
        );
    }
    match value {
        Value::Int(n) => Ok(Value::Int(*n)),
        Value::Bool(b) => Ok(Value::Int(i64::from(*b))),
        Value::Float(f) => float_to_int(args, *f),
        Value::Decimal(decimal) => match decimal.trunc().to_i64() {
            Some(n) => Ok(Value::Int(n)),
            None => fail(args, MessageKey::NumberTooLarge, vec![]),
        },
        Value::Str(text) => parse_int(args, text, base),
        other => expected_found(args, INT_TYPES, other),
    }
}

/// A float truncated toward zero; NaN is zero; outside (-2^63, 2^63) is too large.
fn float_to_int(args: &Args, f: f64) -> SourceResult<Value> {
    if f.is_nan() {
        return Ok(Value::Int(0));
    }
    // The open interval (-2^63, 2^63): the float -2^63 cannot be told from a
    // smaller literal, so the language rejects it too.
    if f <= -9_223_372_036_854_775_808.0 || f >= 9_223_372_036_854_775_808.0 {
        return fail(args, MessageKey::NumberTooLarge, vec![]);
    }
    Ok(Value::Int(f.trunc() as i64))
}

/// An optional sign (`+`, `-` or U+2212) and digits of the base.
fn parse_int(args: &Args, text: &str, base: Option<i64>) -> SourceResult<Value> {
    if text.is_empty() {
        return fail(args, MessageKey::StringMustNotBeEmpty, vec![]);
    }
    let radix = base.unwrap_or(10) as u32;
    let (negative, digits) = if let Some(rest) = text.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = text.strip_prefix('\u{2212}') {
        (true, rest)
    } else {
        (false, text.strip_prefix('+').unwrap_or(text))
    };
    let invalid = || match base {
        Some(base) => {
            fail(args, MessageKey::StringInvalidDigitsBase, vec![MessageArg::Int(base)])
        }
        None => fail(args, MessageKey::StringInvalidDigits, vec![]),
    };
    if digits.is_empty() {
        return invalid();
    }
    let mut magnitude: u128 = 0;
    for c in digits.chars() {
        let Some(digit) = c.to_digit(radix) else { return invalid() };
        magnitude = (magnitude * u128::from(radix) + u128::from(digit))
            .min(u128::from(u64::MAX) + 1);
    }
    let overflow = |key: MessageKey| {
        Err(vec![SourceDiagnostic::error(args.span, Message::new(key, vec![]))
            .with_hint(Message::new(MessageKey::ValueDoesNotFitI64, vec![]))
            .with_hint(Message::new(MessageKey::TryUsingFloat, vec![]))])
    };
    if negative {
        if magnitude > u128::from(i64::MIN.unsigned_abs()) {
            return overflow(MessageKey::IntegerTooSmall);
        }
        Ok(Value::Int((magnitude as u64).wrapping_neg() as i64))
    } else {
        if magnitude > i64::MAX as u128 {
            return overflow(MessageKey::IntegerTooLarge);
        }
        Ok(Value::Int(magnitude as i64))
    }
}

/// `float(value)`, as the `float` contract of the owner L0 states.
pub fn native_float(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    positional_named(args, &["value"])?;
    let value = first_value(args, "value")?;
    if !matches!(
        value,
        Value::Float(_)
            | Value::Int(_)
            | Value::Bool(_)
            | Value::Decimal(_)
            | Value::Ratio(_)
            | Value::Str(_)
    ) {
        return expected_found(args, FLOAT_TYPES, value);
    }
    leftover(args, 1, &[])?;
    match value {
        Value::Float(f) => Ok(Value::Float(*f)),
        Value::Int(n) => Ok(Value::Float(*n as f64)),
        Value::Bool(b) => Ok(Value::Float(if *b { 1.0 } else { 0.0 })),
        // The decimal's exact digits, read as the nearest float.
        Value::Decimal(decimal) => match decimal.to_string().parse::<f64>() {
            Ok(f) => Ok(Value::Float(f)),
            Err(_) => fail(
                args,
                MessageKey::InvalidFloat,
                vec![MessageArg::Text(decimal.to_string())],
            ),
        },
        Value::Ratio(ratio) => Ok(Value::Float(ratio.0)),
        Value::Str(text) => {
            let ascii = text.as_str().replace('\u{2212}', "-");
            match ascii.parse::<f64>() {
                Ok(f) => Ok(Value::Float(f)),
                Err(_) => fail(
                    args,
                    MessageKey::InvalidFloat,
                    vec![MessageArg::Text(text.to_string())],
                ),
            }
        }
        other => expected_found(args, FLOAT_TYPES, other),
    }
}

/// `range(n)` → Array de 0..n; `range(start, end)` → Array de start..end.
/// P504: `inclusive: true` inclui o `end`. P704: `step: n` (não-zero,
/// default 1, aceita negativo) — algoritmo verbatim do vanilla
/// (`foundations/array.rs:384-430`, `Array::range`).
pub fn native_range(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    positional_named(args, &["end", "start"])?;
    let integer = |value: &Value| match value {
        Value::Int(n) => Ok(*n),
        other => expected_found(args, &["integer"], other),
    };
    let first = integer(first_value(args, "end")?)?;
    let (start, end) = match args.items.get(1) {
        Some(end) => (first, integer(end)?),
        None => (0, first),
    };
    let inclusive = match args.named.get("inclusive") {
        Some(Value::Bool(b)) => *b,
        Some(other) => return expected_found(args, &["boolean"], other),
        None => false,
    };
    let step = match args.named.get("step") {
        Some(value) => integer(value)?,
        None => 1,
    };
    if step == 0 {
        return fail(args, MessageKey::NumberMustNotBeZero, vec![]);
    }
    leftover(args, 2, &["inclusive", "step"])?;
    Ok(Value::Array(stepped_range(start, end, step, inclusive)))
}

fn stepped_range(start: i64, end: i64, step: i64, inclusive: bool) -> Vec<Value> {
    let step_dir = 0i64.cmp(&step);
    let in_bounds = |x: i64| {
        if inclusive {
            x.cmp(&end) != step_dir.reverse()
        } else {
            x.cmp(&end) == step_dir
        }
    };
    let mut out = Vec::new();
    let mut x = start;
    while in_bounds(x) {
        out.push(Value::Int(x));
        // The language stops before a step would overflow `int`.
        match x.checked_add(step) {
            Some(next) => x = next,
            None => break,
        }
    }
    out
}

/// `bytes(value)` → Bytes. Aceita Str (bytes UTF-8), Array de ints 0–255
/// e Bytes (passthrough) — paridade vanilla `ToBytes`
/// (foundations/bytes.rs:425-441). Int não é aceite nesta versão do
/// vanilla (medido: `bytes(3)` → erro).
pub fn native_bytes(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [] => fail(
            args,
            MessageKey::MissingArgument,
            vec![MessageArg::Name("value".into())],
        ),
        [Value::Str(s)] => Ok(Value::Bytes(Bytes::from(s.as_str().as_bytes().to_vec()))),
        [Value::Array(arr)] => {
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                match item {
                    Value::Int(i) if (0..=255).contains(i) => out.push(*i as u8),
                    Value::Int(_) => {
                        return fail(
                            args,
                            MessageKey::NumberOutOfRange,
                            vec![MessageArg::Int(0), MessageArg::Int(255)],
                        )
                    }
                    other => return expected_found(args, &["integer"], other),
                }
            }
            Ok(Value::Bytes(Bytes::from(out)))
        }
        [Value::Bytes(b)] => Ok(Value::Bytes(b.clone())),
        [other] => expected_found(args, &["string", "array", "bytes"], other),
        _ => fail(args, MessageKey::UnexpectedArgument, vec![]),
    }
}

/// The hint that names the arguments still needed for a valid time or date.
fn add_arguments_hint(date: bool, names: &[&str]) -> Message {
    let key = match (date, names.len()) {
        (false, 1) => MessageKey::AddTimeArguments1,
        (false, 2) => MessageKey::AddTimeArguments2,
        (false, _) => MessageKey::AddTimeArguments3,
        (true, 1) => MessageKey::AddDateArguments1,
        (true, 2) => MessageKey::AddDateArguments2,
        (true, _) => MessageKey::AddDateArguments3,
    };
    Message::new(key, names.iter().map(|name| MessageArg::Name((*name).into())).collect())
}

/// `datetime(year:, month:, day:, hour:, minute:, second:)` → Datetime.
///
/// Paridade vanilla `Datetime::construct` (foundations/datetime.rs:265-352):
/// os 6 argumentos são nomeados e opcionais; data completa (year+month+day),
/// hora completa (hour+minute+second) ou ambas. Mensagens e hints medidos
/// no vanilla (`temp/p843/f5_*.typ`).
pub fn native_datetime(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    const FIELDS: [&str; 6] = ["year", "month", "day", "hour", "minute", "second"];

    if !args.items.is_empty() {
        return fail(args, MessageKey::UnexpectedArgument, vec![]);
    }
    for key in args.named.keys() {
        if !FIELDS.contains(&key.as_str()) {
            return fail(
                args,
                MessageKey::UnexpectedNamedArgument,
                vec![MessageArg::Name(key.as_str().to_string())],
            );
        }
    }

    let get_int = |name: &str| -> SourceResult<Option<i64>> {
        match args.named.get(name) {
            None => Ok(None),
            Some(Value::Int(i)) => Ok(Some(*i)),
            Some(other) => expected_found(args, &["integer"], other),
        }
    };

    let year = get_int("year")?;
    let month = get_int("month")?;
    let day = get_int("day")?;
    let hour = get_int("hour")?;
    let minute = get_int("minute")?;
    let second = get_int("second")?;

    let time = match (hour, minute, second) {
        (Some(h), Some(m), Some(s)) => {
            let (Ok(h), Ok(m), Ok(s)) =
                (u8::try_from(h), u8::try_from(m), u8::try_from(s))
            else {
                return fail(args, MessageKey::TimeInvalid, vec![]);
            };
            match time::Time::from_hms(h, m, s) {
                Ok(t) => Some(t),
                Err(_) => return fail(args, MessageKey::TimeInvalid, vec![]),
            }
        }
        (None, None, None) => None,
        (h, m, s) => {
            let mut missing = Vec::new();
            if h.is_none() {
                missing.push("hour");
            }
            if m.is_none() {
                missing.push("minute");
            }
            if s.is_none() {
                missing.push("second");
            }
            return Err(vec![SourceDiagnostic::error(
                args.span,
                Message::new(MessageKey::TimeIncomplete, vec![]),
            )
            .with_hint(add_arguments_hint(false, &missing))]);
        }
    };

    let date = match (year, month, day) {
        (Some(y), Some(mo), Some(d)) => {
            let month =
                match u8::try_from(mo).ok().and_then(|m| time::Month::try_from(m).ok()) {
                    Some(m) => m,
                    None => return fail(args, MessageKey::MonthInvalid, vec![]),
                };
            let (Ok(y), Ok(d)) = (i32::try_from(y), u8::try_from(d)) else {
                return fail(args, MessageKey::DateInvalid, vec![]);
            };
            match time::Date::from_calendar_date(y, month, d) {
                Ok(date) => Some(date),
                Err(_) => return fail(args, MessageKey::DateInvalid, vec![]),
            }
        }
        (None, None, None) => None,
        (y, mo, d) => {
            let mut missing = Vec::new();
            if y.is_none() {
                missing.push("year");
            }
            if mo.is_none() {
                missing.push("month");
            }
            if d.is_none() {
                missing.push("day");
            }
            return Err(vec![SourceDiagnostic::error(
                args.span,
                Message::new(MessageKey::DateIncomplete, vec![]),
            )
            .with_hint(add_arguments_hint(true, &missing))]);
        }
    };

    match Datetime::from_parts(date, time) {
        Some(dt) => Ok(Value::Datetime(dt)),
        None => Err(vec![SourceDiagnostic::error(
            args.span,
            Message::new(MessageKey::DateOrTimeMustBeComplete, vec![]),
        )
        .with_hint(add_arguments_hint(false, &["hour", "minute", "second"]))
        .with_hint(add_arguments_hint(true, &["year", "month", "day"]))]),
    }
}

/// `symbol(...)` — constrói um símbolo Unicode nomeado com variantes.
///
/// **P765a**: paridade com vanilla CLI 0.15.0. Cada argumento posicional é
/// uma variante:
/// - string de um só grapheme → variante base;
/// - array `(modifiers, char)` → variante nomeada.
///
/// Ex.: `symbol("🖂", ("stamped", "🖃"))`.
pub fn native_symbol(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    use unicode_segmentation::UnicodeSegmentation;

    expect_no_named(&args.named)?;
    if args.items.is_empty() {
        return Err(key_diags(args.span, MessageKey::ExpectedAtLeastOneVariant, vec![]));
    }

    let variants = args
        .items
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let span = positional_value_span(args, index);
            symbol_variant(value, span).map(|variant| (variant, span))
        })
        .collect::<SourceResult<Vec<_>>>()?;

    let mut seen: Vec<(Vec<&str>, &str)> = Vec::new();
    let mut errors = Vec::new();
    for ((modifiers, text), span) in &variants {
        if text.graphemes(true).count() != 1 {
            errors.push(invalid_variant_value(text, *span));
        }
        match variant_modifiers(modifiers, &seen, *span) {
            Ok(sorted) => seen.push((sorted, modifiers)),
            Err(error) => errors.push(error),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    let variants = variants.into_iter().map(|(variant, _)| variant).collect();
    Ok(Value::Symbol(Symbol::runtime(variants)))
}

/// Casts a string, or an array of modifiers and text, to a variant.
fn symbol_variant(value: &Value, span: Span) -> SourceResult<SymbolVariant> {
    let is_text = |value: &Value| matches!(value, Value::Str(_) | Value::Symbol(_));
    if is_text(value) {
        return Ok((EcoString::default(), symbol_variant_text(value)));
    }
    let Value::Array(entries) = value else {
        return Err(found_diags(span, &["string", "array"], value));
    };
    let [modifiers, text] = entries.as_slice() else {
        return Err(key_diags(span, MessageKey::VariantArrayTwoEntries, vec![]));
    };
    for entry in [modifiers, text] {
        if !is_text(entry) {
            return Err(found_diags(span, &["string"], entry));
        }
    }
    Ok((symbol_variant_text(modifiers), symbol_variant_text(text)))
}

/// The sorted modifiers of a variant, distinct from those already `seen`.
fn variant_modifiers<'a>(
    modifiers: &'a str,
    seen: &[(Vec<&str>, &str)],
    span: Span,
) -> Result<Vec<&'a str>, SourceDiagnostic> {
    let named = |key: MessageKey, text: &str| {
        key_diag(span, key, vec![MessageArg::Repr(repr_value(&Value::Str(text.into())))])
    };
    let hint = |key: MessageKey| Message::new(key, vec![]);
    let mut sorted: Vec<&str> =
        if modifiers.is_empty() { Vec::new() } else { modifiers.split('.').collect() };
    if let Some(invalid) = sorted.iter().find(|modifier| !is_ident(modifier)) {
        return Err(named(MessageKey::InvalidSymbolModifier, invalid));
    }
    sorted.sort_unstable();
    if let Some(pair) = sorted.windows(2).find(|pair| pair[0] == pair[1]) {
        return Err(named(MessageKey::DuplicateVariantModifier, pair[0])
            .with_hint(hint(MessageKey::ModifiersUnordered)));
    }
    let Some((_, written)) = seen.iter().find(|(other, _)| *other == sorted) else {
        return Ok(sorted);
    };
    if modifiers.is_empty() {
        return Err(key_diag(span, MessageKey::DuplicateDefaultVariant, vec![]));
    }
    let error = named(MessageKey::DuplicateVariant, modifiers);
    Err(if *written == modifiers {
        error
    } else {
        error.with_hint(hint(MessageKey::VariantsOrderIrrelevant))
    })
}

fn symbol_variant_text(value: &Value) -> EcoString {
    if let Value::Symbol(symbol) = value {
        symbol.value.clone()
    } else if let Value::Str(s) = value {
        s.clone()
    } else {
        EcoString::new()
    }
}
#[cfg(test)]
mod tests_p704_range_step {
    use super::*;

    fn ctx() -> EvalContext {
        EvalContext::new()
    }
    fn tfid() -> FileId {
        FileId::from_raw(std::num::NonZeroU16::new(1).unwrap())
    }

    #[derive(Default)]
    pub(super) struct NullWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
    }
    impl crate::contracts::world::World for NullWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            tfid()
        }
        fn source(
            &self,
            _: FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn file(
            &self,
            _: FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::world_types::Bytes>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<crate::entities::world_types::Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<crate::entities::world_types::Datetime> {
            None
        }
        fn read_bytes(
            &self,
            _current_file: FileId,
            path: &str,
        ) -> Result<std::sync::Arc<Vec<u8>>, crate::entities::source_result::Message>
        {
            Err(crate::entities::source_result::Message::external(format!(
                "ficheiro não encontrado: {}",
                path
            )))
        }
    }

    pub(super) fn null_world() -> NullWorld {
        NullWorld::default()
    }

    fn r(items: Vec<Value>, named: &[(&str, Value)]) -> Value {
        let mut args = Args::positional(items);
        for (k, v) in named {
            args.named.insert((*k).into(), v.clone());
        }
        native_range(&mut ctx(), &args, &NullWorld::default(), tfid()).unwrap()
    }

    fn arr(items: &[i64]) -> Value {
        Value::Array(items.iter().map(|i| Value::Int(*i)).collect())
    }

    #[test]
    fn sem_step_sem_regressao() {
        assert_eq!(r(vec![Value::Int(3)], &[]), arr(&[0, 1, 2]));
        assert_eq!(r(vec![Value::Int(2), Value::Int(5)], &[]), arr(&[2, 3, 4]));
        assert_eq!(r(vec![Value::Int(5), Value::Int(2)], &[]), arr(&[]));
    }

    #[test]
    fn range_stops_before_a_step_overflows() {
        let max = Value::Int(i64::MAX);
        let min = Value::Int(i64::MIN);
        let incl = [("inclusive", Value::Bool(true))];
        assert_eq!(
            r(vec![Value::Int(2), Value::Int(3)], &[("step", max.clone())]),
            arr(&[2])
        );
        assert_eq!(
            r(vec![Value::Int(-2), Value::Int(-3)], &[("step", min.clone())]),
            arr(&[-2])
        );
        let mut named = incl.to_vec();
        named.push(("step", Value::Int(2)));
        assert_eq!(
            r(vec![Value::Int(i64::MAX - 1), max.clone()], &named),
            arr(&[i64::MAX - 1])
        );
        assert_eq!(
            r(vec![Value::Int(i64::MAX - 2), max.clone()], &incl),
            arr(&[i64::MAX - 2, i64::MAX - 1, i64::MAX])
        );
        assert_eq!(
            r(vec![Value::Int(i64::MIN + 2), min], &[("step", Value::Int(-1))]),
            arr(&[i64::MIN + 2, i64::MIN + 1])
        );
    }

    #[test]
    fn negativo_devolve_vazio_nao_erro() {
        // P704 — corrige divergência: o vanilla devolve `()`, não Err.
        assert_eq!(r(vec![Value::Int(-5)], &[]), arr(&[]));
    }

    #[test]
    fn step_positivo_e_negativo() {
        assert_eq!(
            r(vec![Value::Int(90), Value::Int(40)], &[("step", Value::Int(-12))]),
            arr(&[90, 78, 66, 54, 42])
        );
        assert_eq!(
            r(vec![Value::Int(0), Value::Int(10)], &[("step", Value::Int(2))]),
            arr(&[0, 2, 4, 6, 8])
        );
        assert_eq!(
            r(vec![Value::Int(10), Value::Int(0)], &[("step", Value::Int(-1))]),
            arr(&[10, 9, 8, 7, 6, 5, 4, 3, 2, 1])
        );
    }

    #[test]
    fn step_com_1_argumento() {
        assert_eq!(
            r(vec![Value::Int(20)], &[("step", Value::Int(4))]),
            arr(&[0, 4, 8, 12, 16])
        );
        assert_eq!(
            r(vec![Value::Int(21)], &[("step", Value::Int(4))]),
            arr(&[0, 4, 8, 12, 16, 20])
        );
    }

    #[test]
    fn direcao_incompativel_devolve_vazio() {
        assert_eq!(
            r(vec![Value::Int(0), Value::Int(10)], &[("step", Value::Int(-1))]),
            arr(&[])
        );
    }

    #[test]
    fn step_com_inclusive() {
        assert_eq!(
            r(
                vec![Value::Int(-6)],
                &[("step", Value::Int(-2)), ("inclusive", Value::Bool(true))]
            ),
            arr(&[0, -2, -4, -6])
        );
        assert_eq!(
            r(vec![Value::Int(0)], &[("inclusive", Value::Bool(true))]),
            arr(&[0])
        );
        assert_eq!(
            r(vec![Value::Int(7), Value::Int(10)], &[("inclusive", Value::Bool(true))]),
            arr(&[7, 8, 9, 10])
        );
    }

    #[test]
    fn step_zero_erro_verbatim() {
        let mut args = Args::positional(vec![Value::Int(0), Value::Int(10)]);
        args.named.insert("step".into(), Value::Int(0));
        let e =
            native_range(&mut ctx(), &args, &NullWorld::default(), tfid()).unwrap_err();
        assert_eq!(
            Some(e[0].message.clone()),
            Some(Message::new(MessageKey::NumberMustNotBeZero, vec![])),
            "{:?}",
            e[0]
        );
    }
}

/// Property tests for the `domain` clauses of the `int`, `float` and `range`
/// contracts in the owner L0 (domain contracts pilot).
#[cfg(test)]
mod contract_domain_properties {
    use super::*;

    /// A small deterministic generator; no external crate.
    struct Gen(u64);
    impl Gen {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 11
        }
        fn int(&mut self) -> i64 {
            match self.next() % 4 {
                0 => (self.next() % 2001) as i64 - 1000,
                1 => self.next() as i64,
                2 => -(self.next() as i64),
                _ => [i64::MIN, i64::MAX, 0, -1, 1][(self.next() % 5) as usize],
            }
        }
    }

    fn call(
        f: fn(
            &mut EvalContext,
            &Args,
            &dyn crate::contracts::world::World,
            FileId,
        ) -> SourceResult<Value>,
        value: Value,
        named: &[(&str, Value)],
    ) -> SourceResult<Value> {
        let mut args = Args::positional(vec![value]);
        for (k, v) in named {
            args.named.insert((*k).into(), v.clone());
        }
        let world = super::tests_p704_range_step::null_world();
        let file = FileId::from_raw(std::num::NonZeroU16::new(1).unwrap());
        f(&mut EvalContext::new(), &args, &world, file)
    }

    /// The language writes a negative number with U+2212.
    fn language_str(text: String) -> String {
        match text.strip_prefix('-') {
            Some(rest) => format!("\u{2212}{rest}"),
            None => text,
        }
    }

    fn in_base(n: i64, base: u32) -> String {
        let digits = "0123456789abcdefghijklmnopqrstuvwxyz".as_bytes();
        let mut magnitude = n.unsigned_abs();
        let mut out = Vec::new();
        loop {
            out.push(digits[(magnitude % base as u64) as usize]);
            magnitude /= base as u64;
            if magnitude == 0 {
                break;
            }
        }
        if n < 0 {
            out.push(b'-');
        }
        out.reverse();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn int_integer_identity_and_round_trip() {
        let mut gen = Gen(1);
        for _ in 0..2000 {
            let n = gen.int();
            assert_eq!(call(native_int, Value::Int(n), &[]).unwrap(), Value::Int(n));
            let text = language_str(n.to_string());
            assert_eq!(
                call(native_int, Value::Str(text.as_str().into()), &[]).unwrap(),
                Value::Int(n),
                "int(str({n}))"
            );
        }
    }

    #[test]
    fn int_string_value_in_every_base() {
        let mut gen = Gen(2);
        for _ in 0..2000 {
            let n = gen.int();
            let base = 2 + (gen.next() % 35) as u32;
            let text = in_base(n, base);
            assert_eq!(
                call(
                    native_int,
                    Value::Str(text.as_str().into()),
                    &[("base", Value::Int(base as i64))]
                )
                .unwrap(),
                Value::Int(n),
                "int({text:?}, base: {base})"
            );
        }
    }

    #[test]
    fn float_identity_integer_and_round_trip() {
        let mut gen = Gen(3);
        for _ in 0..2000 {
            let x = f64::from_bits(gen.next() << 11 | gen.next() & 0x7ff);
            if x.is_finite() {
                assert_eq!(
                    call(native_float, Value::Float(x), &[]).unwrap(),
                    Value::Float(x)
                );
                let text = language_str(format!("{x}"));
                assert_eq!(
                    call(native_float, Value::Str(text.as_str().into()), &[]).unwrap(),
                    Value::Float(x),
                    "float(str({x}))"
                );
            }
            let n = gen.int();
            assert_eq!(
                call(native_float, Value::Int(n), &[]).unwrap(),
                Value::Float(n as f64)
            );
        }
    }

    #[test]
    fn float_decimal_is_the_nearest_float() {
        let mut gen = Gen(4);
        for _ in 0..2000 {
            let text =
                format!("{}.{}", gen.int() % 1_000_000_000, gen.next() % 1_000_000);
            let decimal = crate::entities::decimal::Decimal::from_str(&text).unwrap();
            let expected: f64 = text.parse().unwrap();
            assert_eq!(
                call(native_float, Value::Decimal(decimal), &[]).unwrap(),
                Value::Float(expected),
                "float(decimal({text:?}))"
            );
        }
    }

    #[test]
    fn range_is_the_progression_without_overflow() {
        let mut gen = Gen(5);
        for _ in 0..500 {
            let start = (gen.next() % 41) as i64 - 20;
            let end = (gen.next() % 41) as i64 - 20;
            let step = match (gen.next() % 9) as i64 - 4 {
                0 => 1,
                other => other,
            };
            let inclusive = gen.next().is_multiple_of(2);
            let mut expected = Vec::new();
            let mut k = start;
            while (step > 0 && (k < end || inclusive && k == end))
                || (step < 0 && (k > end || inclusive && k == end))
            {
                expected.push(Value::Int(k));
                k += step;
            }
            let mut args = Args::positional(vec![Value::Int(start), Value::Int(end)]);
            args.named.insert("step".into(), Value::Int(step));
            args.named.insert("inclusive".into(), Value::Bool(inclusive));
            let world = super::tests_p704_range_step::null_world();
            let file = FileId::from_raw(std::num::NonZeroU16::new(1).unwrap());
            assert_eq!(
                native_range(&mut EvalContext::new(), &args, &world, file).unwrap(),
                Value::Array(expected),
                "range({start}, {end}, step: {step}, inclusive: {inclusive})"
            );
        }
    }
}

#[cfg(test)]
mod value_cast_parity_tests {
    use crate::entities::value::Value;

    #[derive(Default)]
    struct TestWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
    }
    impl crate::contracts::world::World for TestWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> crate::entities::file_id::FileId {
            crate::entities::file_id::FileId::from_raw(
                std::num::NonZeroU16::new(1).unwrap(),
            )
        }
        fn source(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn file(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::world_types::Bytes>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<crate::entities::world_types::Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<crate::entities::world_types::Datetime> {
            None
        }
    }

    fn evaluate(expression: &str) -> Value {
        crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
            .0
            .unwrap_or_else(|errors| panic!("{expression}: {errors:?}"))
    }

    fn holds(expression: &str) {
        assert_eq!(evaluate(expression), Value::Bool(true), "{expression}");
    }

    #[test]
    fn symbol_variants_accept_symbols() {
        holds("str(symbol(\"m\", (\"method\", sym.tilde)).method) == \"∼\"");
        holds("str(symbol(sym.arrow)) == \"→\"");
    }

    #[test]
    fn script_evaluation_float_minus_sign_in_exponent() {
        holds(r#"float("31.4e\u{2212}1") == 3.14"#);
    }
}

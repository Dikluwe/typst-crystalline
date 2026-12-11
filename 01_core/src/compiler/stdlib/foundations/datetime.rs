//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/foundations/datetime.md
//! @prompt-hash 79b63e8f
//! @layer L1
//! @updated 2026-08-24

use ecow::EcoString;
use time::error::{Format, InvalidFormatDescription};

use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::duration::Duration;
use crate::entities::file_id::FileId;
use crate::entities::func::Func;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::value::Value;
use crate::entities::world_types::Datetime;

type NativeResult = SourceResult<Value>;

pub fn datetime_type_field(field: &str) -> Option<Value> {
    Some(Value::Func(match field {
        "today" => Func::native("today", native_datetime_today),
        "display" => Func::native("display", native_datetime_display),
        "year" => Func::native("year", native_datetime_year),
        "month" => Func::native("month", native_datetime_month),
        "weekday" => Func::native("weekday", native_datetime_weekday),
        "day" => Func::native("day", native_datetime_day),
        "hour" => Func::native("hour", native_datetime_hour),
        "minute" => Func::native("minute", native_datetime_minute),
        "second" => Func::native("second", native_datetime_second),
        "ordinal" => Func::native("ordinal", native_datetime_ordinal),
        _ => return None,
    }))
}

/// One keyed error (ADR-0133) at the call's arguments.
fn error(args: &Args, key: MessageKey, margs: Vec<MessageArg>) -> Vec<SourceDiagnostic> {
    vec![SourceDiagnostic::error(args.span, Message::new(key, margs))]
}

/// `unexpected argument`.
fn unexpected(args: &Args) -> Vec<SourceDiagnostic> {
    error(args, MessageKey::UnexpectedArgument, vec![])
}

/// `missing argument: {name}`.
fn missing(args: &Args, name: &str) -> Vec<SourceDiagnostic> {
    error(args, MessageKey::MissingArgument, vec![MessageArg::Name(name.into())])
}

/// `expected {accepted}, found {type of found}`.
fn expected(args: &Args, accepted: &[&str], found: &Value) -> Vec<SourceDiagnostic> {
    error(
        args,
        MessageKey::ExpectedFound,
        vec![
            MessageArg::Types(accepted.iter().map(|name| name.to_string()).collect()),
            MessageArg::Type(vanilla_type_name(found).to_string()),
        ],
    )
}

fn self_only(args: &Args) -> Result<Datetime, Vec<SourceDiagnostic>> {
    if !args.named.is_empty() {
        return Err(error(
            args,
            MessageKey::PositionalNamed,
            vec![MessageArg::Name("self".into())],
        ));
    }
    match args.items.as_slice() {
        [Value::Datetime(value)] => Ok(*value),
        [] => Err(missing(args, "self")),
        [other] => Err(expected(args, &["datetime"], other)),
        _ => Err(unexpected(args)),
    }
}

fn optional_int(value: Option<impl Into<i64>>) -> Value {
    value.map(|v| Value::Int(v.into())).unwrap_or(Value::None)
}

macro_rules! accessor {
    ($name:ident, $method:ident) => {
        fn $name(
            _ctx: &mut EvalContext,
            args: &Args,
            _world: &dyn crate::contracts::world::World,
            _current_file: FileId,
        ) -> NativeResult {
            Ok(optional_int(self_only(args)?.$method()))
        }
    };
}

accessor!(native_datetime_year, year);
accessor!(native_datetime_month, month);
accessor!(native_datetime_weekday, weekday);
accessor!(native_datetime_day, day);
accessor!(native_datetime_hour, hour);
accessor!(native_datetime_minute, minute);
accessor!(native_datetime_second, second);
accessor!(native_datetime_ordinal, ordinal);

fn native_datetime_today(
    _ctx: &mut EvalContext,
    args: &Args,
    world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> NativeResult {
    if !args.items.is_empty() {
        return Err(error(
            args,
            MessageKey::ArgumentIsNamed,
            vec![MessageArg::Name("offset".into())],
        ));
    }
    if args.named.keys().any(|name| name.as_str() != "offset") {
        return Err(unexpected(args));
    }
    let offset = match args.named.get("offset") {
        None | Some(Value::Auto) => None,
        Some(Value::Int(hours)) => Some(Duration::from_hours(*hours)),
        Some(Value::Duration(duration)) => Some(*duration),
        Some(other) => {
            return Err(crate::compiler::stdlib::found_diags(
                crate::compiler::stdlib::layout::named_value_span(args, "offset"),
                &["duration", "integer", "auto"],
                other,
            ))
        }
    };
    if offset.is_some_and(|offset| offset.as_days() != 0) {
        return Err(error(args, MessageKey::UnableToGetCurrentDate, vec![]));
    }
    world
        .today(offset)
        .map(Value::Datetime)
        .ok_or_else(|| error(args, MessageKey::UnableToGetCurrentDate, vec![]))
}

fn native_datetime_display(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> NativeResult {
    if !args.named.is_empty() {
        return Err(error(
            args,
            MessageKey::PositionalNamedPair,
            vec![MessageArg::Name("self".into()), MessageArg::Name("pattern".into())],
        ));
    }
    let (value, pattern) = match args.items.as_slice() {
        [Value::Datetime(value)] => (*value, None),
        [Value::Datetime(value), Value::Auto] => (*value, None),
        [Value::Datetime(value), Value::Str(pattern)] => (*value, Some(pattern.as_str())),
        [] => return Err(missing(args, "self")),
        [other, ..] if !matches!(other, Value::Datetime(_)) => {
            return Err(expected(args, &["datetime"], other))
        }
        [Value::Datetime(_), other] => {
            return Err(expected(args, &["string", "auto"], other))
        }
        _ => return Err(unexpected(args)),
    };

    let pattern = pattern.unwrap_or_else(|| match (value.year(), value.hour()) {
        (Some(_), Some(_)) => "[year]-[month]-[day] [hour]:[minute]:[second]",
        (Some(_), None) => "[year]-[month]-[day]",
        (None, Some(_)) => "[hour]:[minute]:[second]",
        (None, None) => unreachable!("Datetime invariant"),
    });
    let format = time::format_description::parse_owned::<2>(pattern)
        .map_err(|e| invalid_description_error(args, e))?;
    let rendered = match (
        value.year(),
        value.month(),
        value.day(),
        value.hour(),
        value.minute(),
        value.second(),
    ) {
        (Some(y), Some(m), Some(d), Some(h), Some(min), Some(s)) => {
            let date =
                time::Date::from_calendar_date(y, time::Month::try_from(m).unwrap(), d)
                    .unwrap();
            let time = time::Time::from_hms(h, min, s).unwrap();
            time::PrimitiveDateTime::new(date, time).format(&format)
        }
        (Some(y), Some(m), Some(d), None, None, None) => {
            time::Date::from_calendar_date(y, time::Month::try_from(m).unwrap(), d)
                .unwrap()
                .format(&format)
        }
        (None, None, None, Some(h), Some(min), Some(s)) => {
            time::Time::from_hms(h, min, s).unwrap().format(&format)
        }
        _ => unreachable!("Datetime invariant"),
    }
    .map_err(|e| format_failure(args, e))?;
    Ok(Value::Str(EcoString::from(rendered)))
}

fn format_failure(args: &Args, failure: Format) -> Vec<SourceDiagnostic> {
    match failure {
        Format::InvalidComponent(name) => error(
            args,
            MessageKey::DatetimeFormatInvalidComponent,
            vec![MessageArg::Text(name.to_string())],
        ),
        Format::InsufficientTypeInformation { .. } => {
            error(args, MessageKey::DatetimeFormatInsufficientInformation, vec![])
        }
        err => error(
            args,
            MessageKey::DatetimeFormatFailed,
            vec![MessageArg::External(err.to_string())],
        ),
    }
}

fn invalid_description_error(
    args: &Args,
    failure: InvalidFormatDescription,
) -> Vec<SourceDiagnostic> {
    let index = |index: usize| MessageArg::Int(index as i64);
    match failure {
        InvalidFormatDescription::UnclosedOpeningBracket { index: at, .. } => {
            error(args, MessageKey::DatetimeParseUnclosedBracket, vec![index(at)])
        }
        InvalidFormatDescription::InvalidComponentName { name, index: at, .. } => error(
            args,
            MessageKey::DatetimeParseInvalidComponentName,
            vec![MessageArg::Text(name.to_string()), index(at)],
        ),
        InvalidFormatDescription::InvalidModifier { value, index: at, .. } => error(
            args,
            MessageKey::DatetimeParseInvalidModifier,
            vec![MessageArg::Text(value.to_string()), index(at)],
        ),
        InvalidFormatDescription::Expected { what, index: at, .. } => error(
            args,
            MessageKey::DatetimeParseExpected,
            vec![MessageArg::External(what.to_string()), index(at)],
        ),
        InvalidFormatDescription::MissingComponentName { index: at, .. } => {
            error(args, MessageKey::DatetimeParseMissingComponentName, vec![index(at)])
        }
        InvalidFormatDescription::MissingRequiredModifier { name, index: at, .. } => {
            error(
                args,
                MessageKey::DatetimeParseMissingRequiredModifier,
                vec![MessageArg::External(name.to_string()), index(at)],
            )
        }
        InvalidFormatDescription::NotSupported { context, what, index: at, .. } => error(
            args,
            MessageKey::DatetimeParseNotSupported,
            vec![
                MessageArg::External(what.to_string()),
                MessageArg::External(context.to_string()),
                index(at),
            ],
        ),
        err => error(
            args,
            MessageKey::DatetimeParseFailed,
            vec![MessageArg::External(err.to_string())],
        ),
    }
}

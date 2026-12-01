//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/calc/abs.md
//! @prompt-hash 1fc21db1
//! @layer L1
//! @updated 2026-10-17

use super::*;

pub(crate) fn calc_abs(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let value = match args.items.as_slice() {
        [Value::Int(i), ..] => i.checked_abs().map(Value::Int).ok_or_else(|| {
            let span = args
                .occurrences
                .as_ref()
                .and_then(|occurrences| occurrences.iter().find(|arg| arg.name.is_none()))
                .map(|arg| arg.value_span)
                .unwrap_or_else(Span::detached);
            too_large(span)
        }),
        [Value::Float(f), ..] => Ok(Value::Float(f.abs())),
        // P817-D — paridade vanilla `calc.abs(decimal)` → decimal.
        [Value::Decimal(d), ..] => Ok(Value::Decimal(d.abs())),
        [Value::Length(v), ..] => {
            if v.abs.is_zero() || v.em == 0.0 {
                Ok(Value::Length(Length {
                    abs: Abs::pt(v.abs.to_pt().abs()),
                    em: v.em.abs(),
                }))
            } else {
                let span = args
                    .occurrences
                    .as_ref()
                    .and_then(|occurrences| {
                        occurrences.iter().find(|arg| arg.name.is_none())
                    })
                    .map(|arg| arg.value_span)
                    .unwrap_or_else(Span::detached);
                Err(keyed_list(span, MessageKey::CannotTakeAbsoluteLength))
            }
        }
        [Value::Angle(v), ..] => Ok(Value::Angle(Angle::rad(v.to_rad().abs()))),
        [Value::Ratio(v), ..] => Ok(Value::Ratio(Ratio(v.get().abs()))),
        [Value::Fraction(v), ..] => Ok(Value::Fraction(v.abs())),
        [other, ..] => {
            let span = positional_span(args, 0);
            Err(expected_found(span, ABS_TYPES, other))
        }
        [] => {
            let named_value = match &args.occurrences {
                Some(occurrences) => occurrences
                    .iter()
                    .find(|arg| arg.name.as_deref() == Some("value"))
                    .map(|arg| arg.span),
                None => args.named.contains_key("value").then(Span::detached),
            };
            return Err(vec![match named_value {
                Some(span) => keyed(
                    span,
                    MessageKey::PositionalNamed,
                    vec![MessageArg::Name("value".into())],
                )
                .with_hint_key(Message::new(
                    MessageKey::TryRemovingName,
                    vec![MessageArg::Name("value".into())],
                )),
                None => keyed(
                    args.span,
                    MessageKey::MissingArgument,
                    vec![MessageArg::Name("value".into())],
                ),
            }]);
        }
    }?;
    let remainder = match &args.occurrences {
        Some(occurrences) => {
            let mut consumed = false;
            occurrences
                .iter()
                .find(|arg| {
                    if !consumed && arg.name.is_none() {
                        consumed = true;
                        false
                    } else {
                        true
                    }
                })
                .map(|arg| (arg.name.as_deref(), arg.span))
        }
        None if args.items.len() > 1 => Some((None, Span::detached())),
        None => args
            .named
            .keys()
            .next()
            .map(|name| (Some(name.as_str()), Span::detached())),
    };
    if let Some((name, span)) = remainder {
        return Err(vec![match name {
            Some(name) => keyed(
                span,
                MessageKey::UnexpectedNamedArgument,
                vec![MessageArg::Name(name.into())],
            ),
            None => keyed(span, MessageKey::UnexpectedArgument, vec![]),
        }]);
    }
    Ok(value)
}

/// The types `calc.abs` accepts, in the language's order.
const ABS_TYPES: &[&str] =
    &["integer", "float", "length", "angle", "ratio", "fraction", "decimal"];

#[cfg(test)]
mod tests {
    use super::super::calc_test_support::call;
    use super::*;

    #[test]
    fn preserves_modeled_result() {
        assert_eq!(call(calc_abs, vec![Value::Int(-7)]).unwrap(), Value::Int(7));
    }

    #[test]
    fn v16_abs_language_aliases_keep_complete_error_and_detached_origin() {
        for (value, name) in
            [(Value::Str("x".into()), "string"), (Value::Bool(false), "boolean")]
        {
            let errors = call(calc_abs, vec![value]).unwrap_err();
            assert_eq!(errors.len(), 1);
            assert_eq!(
                super::super::described(&errors[0]),
                format!("ExpectedFound(integer|float|length|angle|ratio|fraction|decimal, {name})")
            );
            assert_eq!(errors[0].span, Span::detached());
        }
    }
    #[test]
    fn v16_abs_nominal_families_keep_canonical_error_names() {
        for (value, name) in [
            (Value::None, "none"),
            (Value::Auto, "auto"),
            (Value::Array(vec![]), "array"),
            (Value::Dict(Default::default()), "dictionary"),
            (Value::Color(crate::entities::layout_types::Color::rgb(255, 0, 0)), "color"),
            (Value::Type(crate::entities::value::Type::Int), "type"),
        ] {
            let errors = call(calc_abs, vec![value]).unwrap_err();
            assert_eq!(
                super::super::described(&errors[0]),
                format!("ExpectedFound(integer|float|length|angle|ratio|fraction|decimal, {name})")
            );
        }
    }
    #[test]
    fn v16_abs_invalid_value_and_overflow_precede_leftovers() {
        for (value,message) in [
            (Value::Bool(false),"ExpectedFound(integer|float|length|angle|ratio|fraction|decimal, boolean)"),
            (Value::Int(i64::MIN),"ResultTooLarge"),
        ] {
            let errors=call(calc_abs,vec![value,Value::Int(2)]).unwrap_err();
            assert_eq!(super::super::described(&errors[0]),message);
        }
    }
    #[test]
    fn v16_abs_kinds_zero_sign_and_length_domain_remain() {
        use crate::entities::decimal::Decimal;
        for (value, expected) in [
            (Value::Int(-3), Value::Int(3)),
            (
                Value::Decimal(Decimal::from_str("-2.5").unwrap()),
                Value::Decimal(Decimal::from_str("2.5").unwrap()),
            ),
            (Value::Length(Length::pt(-3.0)), Value::Length(Length::pt(3.0))),
            (Value::Length(Length::em(-2.0)), Value::Length(Length::em(2.0))),
        ] {
            assert_eq!(call(calc_abs, vec![value]).unwrap(), expected);
        }
        let Value::Float(zero) = call(calc_abs, vec![Value::Float(-0.0)]).unwrap() else {
            panic!("kind changed")
        };
        assert_eq!(zero, 0.0);
        assert!(zero.is_sign_positive());
        let errors =
            call(calc_abs, vec![Value::Length(Length { abs: Abs::pt(-3.0), em: -2.0 })])
                .unwrap_err();
        assert_eq!(super::super::described(&errors[0]), "CannotTakeAbsoluteLength");
    }
}

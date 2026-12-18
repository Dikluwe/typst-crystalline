//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/calc/numeric.md
//! @prompt-hash 501b12dd
//! @layer L1
//! @updated 2026-09-30

use super::*;
use crate::compiler::eval::operators::error_formatting::vanilla_type_name;
use crate::entities::decimal::Decimal;

/// The types of a `float` parameter in the language, as `expected` lists them.
pub(super) const FLOAT_ARG: &[&str] = &["float"];
/// The types of a `Num` parameter in the language.
pub(super) const NUM_ARG: &[&str] = &["integer", "float"];
/// The types of a `DecNum` parameter in the language.
pub(super) const DEC_NUM_ARG: &[&str] = &["integer", "float", "decimal"];
/// The types of an `int` parameter in the language.
pub(super) const INT_ARG: &[&str] = &["integer"];

/// A keyed error (ADR-0133) at `span`.
pub(super) fn keyed(
    span: Span,
    key: MessageKey,
    args: Vec<MessageArg>,
) -> SourceDiagnostic {
    SourceDiagnostic::error(span, Message::new(key, args))
}

/// A keyed error without arguments, as the diagnostics list of a result.
pub(super) fn keyed_list(span: Span, key: MessageKey) -> Vec<SourceDiagnostic> {
    vec![keyed(span, key, vec![])]
}

/// A keyed error without arguments, at no particular span.
pub(super) fn keyed_err<T>(key: MessageKey) -> SourceResult<T> {
    Err(keyed_list(Span::detached(), key))
}

/// A keyed error of `key` with `args`, at no particular span.
pub(super) fn keyed_err_args<T>(
    key: MessageKey,
    args: Vec<MessageArg>,
) -> SourceResult<T> {
    Err(vec![keyed(Span::detached(), key, args)])
}

/// `unexpected argument: {name}` for a named argument the function does not take.
pub(super) fn unexpected_named<T>(name: &str) -> SourceResult<T> {
    keyed_err_args(
        MessageKey::UnexpectedNamedArgument,
        vec![MessageArg::Name(name.into())],
    )
}

/// `expected {accepted}, found {type of found}` at `span`.
pub(super) fn expected_found(
    span: Span,
    accepted: &[&str],
    found: &Value,
) -> Vec<SourceDiagnostic> {
    vec![keyed(
        span,
        MessageKey::ExpectedFound,
        vec![
            MessageArg::Types(accepted.iter().map(|name| name.to_string()).collect()),
            MessageArg::Type(vanilla_type_name(found).to_string()),
        ],
    )]
}

/// A wrong number of positional arguments, as the language reports it:
/// the first parameter not given when too few, otherwise an unexpected argument.
pub(super) fn arity_error(args: &Args, names: &[&str]) -> Vec<SourceDiagnostic> {
    match names.get(args.items.len()) {
        Some(name) => vec![keyed(
            Span::detached(),
            MessageKey::MissingArgument,
            vec![MessageArg::Name((*name).into())],
        )],
        None => keyed_list(Span::detached(), MessageKey::UnexpectedArgument),
    }
}

/// [`arity_error`] as a result.
pub(super) fn arity_err<T>(args: &Args, names: &[&str]) -> SourceResult<T> {
    Err(arity_error(args, names))
}

/// The error for integer parameters given something else: the first
/// non-integer positional argument, in `expected integer, found {type}`.
pub(super) fn expected_integers<T>(args: &Args) -> SourceResult<T> {
    match args.items.iter().position(|value| !matches!(value, Value::Int(_))) {
        Some(index) => {
            Err(expected_found(positional_span(args, index), INT_ARG, &args.items[index]))
        }
        None => arity_err(args, &[]),
    }
}

pub(super) fn coerce_to_f64(v: &Value, accepted: &[&str]) -> SourceResult<f64> {
    match v {
        Value::Int(i) => Ok(*i as f64),
        Value::Float(f) => Ok(*f),
        other => Err(expected_found(Span::detached(), accepted, other)),
    }
}

/// Rejeita NaN; o infinito é um resultado válido para quem chama.
pub(super) fn reject_nan(f: f64, span: Span) -> SourceResult<Value> {
    if f.is_nan() {
        Err(not_a_real_number(span))
    } else {
        Ok(Value::Float(f))
    }
}

pub(super) fn not_a_real_number(span: Span) -> Vec<SourceDiagnostic> {
    keyed_list(span, MessageKey::ResultNotReal)
}

pub(super) fn too_large(span: Span) -> Vec<SourceDiagnostic> {
    keyed_list(span, MessageKey::ResultTooLarge)
}

/// Converte um valor já arredondado. NaN e valores fora de (-2^63, 2^63) falham.
pub(super) fn float_to_int(f: f64, span: Span) -> SourceResult<Value> {
    if f.is_nan() {
        return Err(not_a_real_number(span));
    }
    // The open interval (-2^63, 2^63): the float -2^63 cannot be told from a
    // smaller literal, so the language rejects it too.
    if f > -9_223_372_036_854_775_808.0 && f < 9_223_372_036_854_775_808.0 {
        Ok(Value::Int(f as i64))
    } else {
        Err(too_large(span))
    }
}

/// Span do valor do n-ésimo argumento posicional, quando há origens.
pub(super) fn positional_span(args: &Args, positional: usize) -> Span {
    args.occurrences
        .as_ref()
        .and_then(|items| items.iter().filter(|arg| arg.name.is_none()).nth(positional))
        .map(|arg| arg.value_span)
        .unwrap_or_else(Span::detached)
}

#[derive(Clone, Copy)]
pub(super) enum DecNum {
    Int(i64),
    Float(f64),
    Decimal(Decimal),
}

/// Dois operandos trazidos a um tipo comum.
pub(super) enum DecNumPair {
    Int(i64, i64),
    Float(f64, f64),
    Decimal(Decimal, Decimal),
}

impl DecNum {
    pub(super) fn from_arg(args: &Args, positional: usize) -> SourceResult<Self> {
        match &args.items[positional] {
            Value::Int(i) => Ok(Self::Int(*i)),
            Value::Float(f) => Ok(Self::Float(*f)),
            Value::Decimal(d) => Ok(Self::Decimal(*d)),
            other => {
                Err(expected_found(positional_span(args, positional), DEC_NUM_ARG, other))
            }
        }
    }

    pub(super) fn is_zero(self) -> bool {
        match self {
            Self::Int(i) => i == 0,
            Self::Float(f) => f == 0.0,
            Self::Decimal(d) => d.0.is_zero(),
        }
    }

    pub(super) fn is_nan(self) -> bool {
        match self {
            Self::Float(f) => f.is_nan(),
            Self::Int(_) | Self::Decimal(_) => false,
        }
    }

    pub(super) fn decimal(self) -> Option<Decimal> {
        match self {
            Self::Int(i) => Some(Decimal::from_i64(i)),
            Self::Decimal(d) => Some(d),
            Self::Float(_) => None,
        }
    }

    pub(super) fn float(self) -> Option<f64> {
        match self {
            Self::Int(i) => Some(i as f64),
            Self::Float(f) => Some(f),
            Self::Decimal(_) => None,
        }
    }

    /// `None` quando um é Decimal e o outro é Float.
    pub(super) fn pair(self, other: Self) -> Option<DecNumPair> {
        Some(match (self, other) {
            (Self::Int(a), Self::Int(b)) => DecNumPair::Int(a, b),
            (Self::Decimal(a), Self::Decimal(b)) => DecNumPair::Decimal(a, b),
            (Self::Decimal(a), Self::Int(b)) => {
                DecNumPair::Decimal(a, Decimal::from_i64(b))
            }
            (Self::Int(a), Self::Decimal(b)) => {
                DecNumPair::Decimal(Decimal::from_i64(a), b)
            }
            (Self::Float(a), Self::Float(b)) => DecNumPair::Float(a, b),
            (Self::Float(a), Self::Int(b)) => DecNumPair::Float(a, b as f64),
            (Self::Int(a), Self::Float(b)) => DecNumPair::Float(a as f64, b),
            (Self::Decimal(_), Self::Float(_)) | (Self::Float(_), Self::Decimal(_)) => {
                return None
            }
        })
    }
}

pub(super) fn decimal_and_float(span: Span) -> Vec<SourceDiagnostic> {
    vec![keyed(span, MessageKey::CannotApplyDecimalFloat, vec![])
        .with_hint(Message::new(MessageKey::TryCastingDecimalToFloat, vec![]))]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_modeled_result() {
        assert!(reject_nan(f64::NAN, Span::detached()).is_err());
        assert_eq!(reject_nan(1.0, Span::detached()).unwrap(), Value::Float(1.0));
        assert_eq!(
            reject_nan(f64::INFINITY, Span::detached()).unwrap(),
            Value::Float(f64::INFINITY)
        );
    }

    #[test]
    fn float_to_int_rejects_instead_of_saturating() {
        let span = Span::detached();
        assert_eq!(
            float_to_int(-9_223_372_036_854_774_784.0, span).unwrap(),
            Value::Int(-9_223_372_036_854_774_784)
        );
        assert_eq!(
            float_to_int(9_223_372_036_854_774_784.0, span).unwrap(),
            Value::Int(9_223_372_036_854_774_784)
        );
        for value in [
            9_223_372_036_854_775_808.0,
            -9_223_372_036_854_775_808.0,
            -9_223_372_036_854_777_856.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ] {
            assert!(float_to_int(value, span).is_err());
        }
    }

    #[test]
    fn decimal_and_float_never_pair() {
        let decimal = DecNum::Decimal(Decimal::from_i64(1));
        assert!(decimal.pair(DecNum::Float(1.0)).is_none());
        assert!(DecNum::Float(1.0).pair(decimal).is_none());
        for (a, b) in [(decimal, DecNum::Int(2)), (DecNum::Int(2), decimal)] {
            assert!(matches!(a.pair(b), Some(DecNumPair::Decimal(..))));
        }
        for (a, b) in
            [(DecNum::Float(1.0), DecNum::Int(2)), (DecNum::Int(2), DecNum::Float(1.0))]
        {
            assert!(matches!(a.pair(b), Some(DecNumPair::Float(..))));
        }
    }
}

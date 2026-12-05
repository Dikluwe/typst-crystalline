//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/calc/power.md
//! @prompt-hash 75cc25bc
//! @layer L1
//! @updated 2026-09-30

use super::*;

/// P817-C/D — paridade vanilla (`calc.rs:108-156`):
/// - `0^0` → Err ("zero to the power of zero is undefined");
/// - expoente `Int` que não cabe em `i32` → Err ("exponent is too large");
/// - expoente `Float` não-normal (inf/subnormal/NaN) → Err;
/// - `(Int, Int≥0)` → `Int` (`checked_pow`; overflow → Err "too large");
/// - `(Int, Int<0)` → `Float` via `powi` (`calc.pow(2, -1) = 0.5`);
/// - `(Decimal, Int)` → `Decimal` via `checked_powi`;
/// - `(Decimal, Float)` → erro dedicado decimal×float + hint (verbatim vanilla);
/// - resto → `Float` via `powf` (NaN → Err).
pub(crate) fn calc_pow(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    let [base, exp] = args.items.as_slice() else {
        return arity_err(args, &["base", "exponent"]);
    };

    let base = power_base(base, DEC_NUM_ARG)?;
    let exp = match power_base(exp, NUM_ARG)? {
        PowerBase::Int(i) => PowerExponent::Int(i),
        PowerBase::Float(f) => PowerExponent::Float(f),
        PowerBase::Decimal(_) => {
            return Err(vec![keyed(
                args.span,
                MessageKey::ExpectedFound,
                vec![
                    MessageArg::Types(vec!["integer".into(), "float".into()]),
                    MessageArg::Type("decimal".into()),
                ],
            )
            .with_hint(Message::new(MessageKey::TryCastingDecimalToFloat, vec![]))]);
        }
    };
    let base_zero = match base {
        PowerBase::Int(i) => i == 0,
        PowerBase::Float(f) => f == 0.0,
        PowerBase::Decimal(d) => d.0.is_zero(),
    };
    let exp_zero = match exp {
        PowerExponent::Int(i) => i == 0,
        PowerExponent::Float(f) => f == 0.0,
    };
    if base_zero && exp_zero {
        return keyed_err(MessageKey::ZeroPowZero);
    }
    match exp {
        PowerExponent::Int(i) => {
            if i32::try_from(i).is_err() {
                return keyed_err(MessageKey::ExponentTooLarge);
            }
        }
        PowerExponent::Float(f) => {
            if !f.is_normal() && f != 0.0 {
                return keyed_err(MessageKey::ExponentNotNormal);
            }
        }
    }

    match (base, exp) {
        (PowerBase::Int(a), PowerExponent::Int(b)) if b >= 0 => a
            .checked_pow(b as u32)
            .map(Value::Int)
            .ok_or_else(|| too_large(args.span)),
        (PowerBase::Int(a), exponent) => {
            reject_nan(float_power(a as f64, exponent), args.span)
        }
        (PowerBase::Decimal(d), PowerExponent::Int(b)) => d
            .checked_powi(b)
            .map(Value::Decimal)
            .ok_or_else(|| too_large(args.span)),
        (PowerBase::Decimal(_), PowerExponent::Float(_)) => {
            Err(decimal_and_float(args.span))
        }
        (PowerBase::Float(b), exponent) => {
            reject_nan(float_power(b, exponent), args.span)
        }
    }
}

fn float_power(base: f64, exponent: PowerExponent) -> f64 {
    if base == std::f64::consts::E {
        libm::exp(exponent.float())
    } else if base == 2.0 {
        libm::exp2(exponent.float())
    } else if let PowerExponent::Int(e) = exponent {
        #[allow(clippy::disallowed_methods)]
        base.powi(e as i32)
    } else {
        libm::pow(base, exponent.float())
    }
}

impl PowerExponent {
    fn float(self) -> f64 {
        match self {
            PowerExponent::Int(i) => i as f64,
            PowerExponent::Float(f) => f,
        }
    }
}

#[derive(Clone, Copy)]
enum PowerBase {
    Int(i64),
    Float(f64),
    Decimal(crate::entities::decimal::Decimal),
}

#[derive(Clone, Copy)]
enum PowerExponent {
    Int(i64),
    Float(f64),
}

fn power_base(value: &Value, accepted: &[&str]) -> SourceResult<PowerBase> {
    match value {
        Value::Int(i) => Ok(PowerBase::Int(*i)),
        Value::Float(f) => Ok(PowerBase::Float(*f)),
        Value::Decimal(d) => Ok(PowerBase::Decimal(*d)),
        Value::None
        | Value::Bool(_)
        | Value::Str(_)
        | Value::Array(_)
        | Value::Dict(_)
        | Value::Module(_)
        | Value::Datetime(_)
        | Value::Func(_)
        | Value::Content(_)
        | Value::LocatedContent(..)
        | Value::Auto
        | Value::Length(_)
        | Value::Relative(_)
        | Value::Ratio(_)
        | Value::Angle(_)
        | Value::Color(_)
        | Value::Stroke(_)
        | Value::Fraction(_)
        | Value::Align(_)
        | Value::Location(_)
        | Value::Gradient(_)
        | Value::Regex(_)
        | Value::Tiling(_)
        | Value::Bytes(_)
        | Value::Duration(_)
        | Value::Version(_)
        | Value::Selector(_)
        | Value::Symbol(_)
        | Value::Args(_)
        | Value::State(_)
        | Value::Counter(_)
        | Value::Label(_)
        | Value::Dir(_)
        | Value::Path(_)
        | Value::Type(_)
        | Value::SpotColorant(_) => {
            Err(expected_found(Span::detached(), accepted, value))
        }
    }
}

pub(crate) fn calc_sqrt(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [v] => {
            let f = coerce_to_f64(v, NUM_ARG)?;
            if f < 0.0 {
                return keyed_err(MessageKey::CannotTakeSquareRootOfNegative);
            }
            Ok(Value::Float(f.sqrt()))
        }
        _ => arity_err(args, &["value"]),
    }
}

/// Raiz n-ésima: `root(radicand, index)` — **ordem vanilla** (radicando
/// primeiro, índice depois; medido em P817: vanilla `calc.root(27.0, 3) = 3`,
/// `calc.root(-8, 3) = -2`). Preserva sinal para `index` ímpar com radicando
/// negativo; índice negativo equivale a `x^(1/index)` (float).
pub(crate) fn calc_root(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [x, Value::Int(index)] => {
            if *index == 0 {
                return keyed_err(MessageKey::CannotTakeZerothRoot);
            }
            let xf = coerce_to_f64(x, NUM_ARG)?;
            let inv = 1.0 / (*index as f64);
            let r = if xf < 0.0 {
                if index.rem_euclid(2) == 0 {
                    return keyed_err(MessageKey::NoRealEvenRootOfNegative);
                }
                // DEBT-libm: f64::powf banido — partilhado com calc_pow / calc_norm.
                #[allow(clippy::disallowed_methods)]
                let v = (-xf).powf(inv);
                -v
            } else {
                #[allow(clippy::disallowed_methods)]
                let v = xf.powf(inv);
                v
            };
            Ok(Value::Float(r))
        }
        [_, other] => Err(expected_found(positional_span(args, 1), INT_ARG, other)),
        _ => arity_err(args, &["radicand", "index"]),
    }
}

#[cfg(test)]
mod tests {
    use super::super::calc_test_support::call;
    use super::*;

    #[test]
    fn script_evaluation_power_of_e_and_two() {
        let e = Value::Float(std::f64::consts::E);
        assert_eq!(
            call(calc_pow, vec![e, Value::Int(2)]).unwrap(),
            Value::Float(libm::exp(2.0))
        );
        assert_eq!(
            call(calc_pow, vec![Value::Int(2), Value::Float(0.5)]).unwrap(),
            Value::Float(libm::exp2(0.5))
        );
    }

    #[test]
    fn preserves_modeled_result() {
        assert_eq!(
            call(calc_pow, vec![Value::Int(2), Value::Int(-1)]).unwrap(),
            Value::Float(0.5)
        );
    }
}

#[cfg(test)]
mod v16_power_tests {
    use super::super::calc_test_support::call;
    use super::*;
    use crate::entities::decimal::Decimal;

    #[test]
    fn v16_power_invalid_base_before_large_exponent() {
        let diagnostics =
            call(calc_pow, vec![Value::None, Value::Int(2_147_483_648)]).unwrap_err();
        assert_eq!(
            super::super::described(&diagnostics[0]),
            "ExpectedFound(integer|float|decimal, none)"
        );
    }

    #[test]
    fn v16_power_invalid_base_before_non_normal_exponent() {
        let diagnostics =
            call(calc_pow, vec![Value::None, Value::Float(f64::NAN)]).unwrap_err();
        assert_eq!(
            super::super::described(&diagnostics[0]),
            "ExpectedFound(integer|float|decimal, none)"
        );
    }

    #[test]
    fn v16_power_decimal_exponent_has_conversion_hint() {
        let diagnostics =
            call(calc_pow, vec![Value::Int(2), Value::Decimal(Decimal::new(0, 0))])
                .unwrap_err();
        assert_eq!(
            super::super::described(&diagnostics[0]),
            "ExpectedFound(integer|float, decimal)"
        );
        assert_eq!(
            diagnostics[0].hints,
            vec![Message::new(MessageKey::TryCastingDecimalToFloat, vec![])]
        );
    }

    #[test]
    fn v16_power_numeric_kinds() {
        for (base, exponent, expected) in [
            (Value::Int(2), Value::Int(3), Value::Int(8)),
            (Value::Int(2), Value::Int(-1), Value::Float(0.5)),
            (Value::Int(2), Value::Float(3.0), Value::Float(8.0)),
            (Value::Float(2.0), Value::Int(3), Value::Float(8.0)),
            (Value::Float(2.0), Value::Float(3.0), Value::Float(8.0)),
            (
                Value::Decimal(Decimal::new(25, 1)),
                Value::Int(3),
                Value::Decimal(Decimal::new(15625, 3)),
            ),
            (
                Value::Decimal(Decimal::new(2, 0)),
                Value::Int(-1),
                Value::Decimal(Decimal::new(5, 1)),
            ),
        ] {
            assert_eq!(call(calc_pow, vec![base, exponent]).unwrap(), expected);
        }
    }

    #[test]
    fn v16_power_zero_and_overflow() {
        for base in [Value::Int(0), Value::Float(0.0), Value::Decimal(Decimal::new(0, 0))]
        {
            for exponent in [Value::Int(0), Value::Float(0.0)] {
                let diagnostics =
                    call(calc_pow, vec![base.clone(), exponent]).unwrap_err();
                assert_eq!(super::super::described(&diagnostics[0]), "ZeroPowZero");
            }
        }
        for exponent in [63, 2_147_483_648] {
            assert!(call(calc_pow, vec![Value::Int(2), Value::Int(exponent)]).is_err());
        }
    }

    #[test]
    fn v16_power_decimal_float_diagnostic() {
        let diagnostics =
            call(calc_pow, vec![Value::Decimal(Decimal::new(2, 0)), Value::Float(2.0)])
                .unwrap_err();
        assert_eq!(super::super::described(&diagnostics[0]), "CannotApplyDecimalFloat");
        assert_eq!(diagnostics[0].hints.len(), 1);
    }

    #[test]
    fn v16_power_invalid_arguments() {
        assert!(call(calc_pow, vec![Value::Int(2), Value::None]).is_err());
        assert_eq!(
            super::super::described(
                &call(calc_pow, vec![Value::None, Value::None]).unwrap_err()[0]
            ),
            "ExpectedFound(integer|float|decimal, none)"
        );
        assert!(call(calc_pow, vec![Value::Int(2)]).is_err());
    }

    #[test]
    fn v16_power_root_and_sqrt_controls() {
        assert_eq!(
            call(calc_root, vec![Value::Int(-8), Value::Int(3)]).unwrap(),
            Value::Float(-2.0)
        );
        assert_eq!(call(calc_sqrt, vec![Value::Int(4)]).unwrap(), Value::Float(2.0));
    }
}

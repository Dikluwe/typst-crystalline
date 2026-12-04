//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/calc/logarithms.md
//! @prompt-hash b8e41265
//! @layer L1
//! @updated 2026-09-30

use super::*;

pub(crate) fn calc_exp(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [v] => {
            let x = coerce_to_f64(v, NUM_ARG)?;
            if x.is_nan() || x == f64::INFINITY {
                return Err(keyed_list(
                    positional_span(args, 0),
                    MessageKey::ExponentNotNormal,
                ));
            }
            Ok(Value::Float(libm::exp(x)))
        }
        _ => arity_err(args, &["exponent"]),
    }
}

pub(crate) fn calc_ln(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [v] => {
            let x = coerce_to_f64(v, NUM_ARG)?;
            if x <= 0.0 {
                return keyed_err(MessageKey::ValueMustBePositive);
            }
            let r = libm::log(x);
            if r.is_infinite() {
                return Err(not_a_real_number(args.span));
            }
            Ok(Value::Float(r))
        }
        _ => arity_err(args, &["value"]),
    }
}

/// `calc.log(x)` (base 10), `calc.log(x, base)` ou `calc.log(x, base: base)`.
/// P491: suporte ao arg nomeado `base:` (default 10), preservando a forma
/// posicional legada.
pub(crate) fn calc_log(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // P491 — arg nomeado `base` (default 10). Apenas `base` é aceite como named arg.
    let base_from_named = args
        .named
        .get("base")
        .map(|v| coerce_to_f64(v, FLOAT_ARG))
        .transpose()?;
    if args.named.len() > 1 || (args.named.len() == 1 && !args.named.contains_key("base"))
    {
        let bad = args
            .named
            .keys()
            .find(|k| k.as_str() != "base")
            .map(|k| k.as_str())
            .unwrap_or("?");
        return unexpected_named(bad);
    }

    let (x, base) = match args.items.as_slice() {
        [v] => (coerce_to_f64(v, NUM_ARG)?, base_from_named.unwrap_or(10.0_f64)),
        [v, b] => {
            if base_from_named.is_some() {
                return keyed_err(MessageKey::UnexpectedArgument);
            }
            (coerce_to_f64(v, NUM_ARG)?, coerce_to_f64(b, FLOAT_ARG)?)
        }
        _ => return arity_err(args, &["value"]),
    };
    if x <= 0.0 {
        return keyed_err(MessageKey::ValueMustBePositive);
    }
    let base = base_from_named.unwrap_or(base);
    if !base.is_normal() {
        return keyed_err(MessageKey::BaseNotNormal);
    }
    if base < 0.0 || base == 1.0 {
        return Err(not_a_real_number(args.span));
    }
    // P817-F — paridade vanilla (`calc.rs:506-515`): despacho por base
    // exacta. `ln(x)/ln(10)` dava `log(1000) = 2.9999999999999996`; o
    // vanilla despacha base 10 para `libm::log10` (resultado `3`).
    let r = if base == std::f64::consts::E {
        libm::log(x)
    } else if base == 2.0 {
        libm::log2(x)
    } else if base == 10.0 {
        libm::log10(x)
    } else {
        libm::log(x) / libm::log(base)
    };
    finite_log(r, args.span)
}

fn finite_log(r: f64, span: Span) -> SourceResult<Value> {
    if r.is_finite() {
        Ok(Value::Float(r))
    } else {
        Err(not_a_real_number(span))
    }
}

/// `calc.log10(x)` — logaritmo base 10.
pub(crate) fn calc_log10(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [v] => {
            let x = coerce_to_f64(v, NUM_ARG)?;
            if x <= 0.0 {
                return keyed_err(MessageKey::ValueMustBePositive);
            }
            finite_log(libm::log10(x), args.span)
        }
        _ => arity_err(args, &["value"]),
    }
}

/// `calc.deg(rad)` — converte radianos para graus.
pub(crate) fn calc_deg(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    unary_f64("value", FLOAT_ARG, args, f64::to_degrees)
}

/// `calc.rad(deg)` — converte graus para radianos.
pub(crate) fn calc_rad(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    unary_f64("value", FLOAT_ARG, args, f64::to_radians)
}

#[cfg(test)]
mod tests {
    use super::super::calc_test_support::call;
    use super::*;

    #[test]
    fn preserves_modeled_result() {
        assert_eq!(call(calc_log, vec![Value::Int(100)]).unwrap(), Value::Float(2.0));
    }

    #[test]
    fn transcendental_log_bases_and_domains() {
        for (number, base, expected) in [(1000, 10, 3.0), (8, 2, 3.0), (81, 3, 4.0)] {
            let Value::Float(value) =
                call(calc_log, vec![Value::Int(number), Value::Int(base)]).unwrap()
            else {
                panic!("log must return float");
            };
            assert!((value - expected).abs() < 1e-14);
        }
        let Value::Float(value) = call(calc_exp, vec![Value::Int(1)]).unwrap() else {
            panic!("exp must return float");
        };
        assert!((value - std::f64::consts::E).abs() < 1e-14);
        for number in [0, -1] {
            assert!(call(calc_ln, vec![Value::Int(number)]).is_err());
            assert!(call(calc_log, vec![Value::Int(number)]).is_err());
        }
        for base in [0, 1, -1] {
            assert!(call(calc_log, vec![Value::Int(8), Value::Int(base)]).is_err());
        }
        assert_eq!(
            call(calc_exp, vec![Value::Int(1000)]).unwrap(),
            Value::Float(f64::INFINITY)
        );
    }
}

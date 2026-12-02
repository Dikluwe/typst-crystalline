//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/color/transform.md
//! @prompt-hash da087be6
//! @layer L1
//! @updated 2026-09-30

use super::*;

/// `color.negate(col, space: auto)` — negação no espaço indicado (default
/// Oklab) com conversão de volta ao espaço original (P744).
pub(crate) fn native_color_negate(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let space = match args.named.get("space") {
        Some(v) => Some(extract_color_space_arg(v, "color.negate", "space")?),
        None => None,
    };
    for key in args.named.keys() {
        if key.as_str() != "space" {
            return Err(unexpected_named_diags(Span::detached(), key));
        }
    }
    match args.items.as_slice() {
        [col] => {
            let c = extract_color_arg(col, "color.negate", "col")?;
            if let Some(target) = &space {
                check_space(&c, target)?;
                if matches!(&c, Color::Spot(_)) && !matches!(target, ColorSpace::Spot(_))
                {
                    return Err(key_diags(
                        Span::detached(),
                        MessageKey::CannotConvertProcessToSpot,
                        vec![],
                    ));
                }
            }
            Ok(Value::Color(c.negate(space)))
        }
        _ => Err(arity_diags(
            Span::detached(),
            args.items.len(),
            &["self"],
        )),
    }
}

/// `color.saturate(col, amount)` — aumenta a saturação por `amount`
/// (**P742**: semântica vanilla via HSV; Luma → erro verbatim medido).
pub(crate) fn native_color_saturate(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some(key) = args.named.keys().next() {
        return Err(unexpected_named_diags(Span::detached(), key));
    }
    match args.items.as_slice() {
        [col, amount] => {
            let c = extract_color_arg(col, "color.saturate", "col")?;
            let a = extract_ratio_arg(amount, "color.saturate", "amount")?;
            if matches!(&c, Color::Spot(_)) {
                return Err(vec![key_diag(
                    Span::detached(),
                    MessageKey::CannotSaturateSpot,
                    vec![],
                )
                .with_hint_key(Message::new(MessageKey::TryUsingFallbackColor, vec![]))]);
            }
            match c.saturate(a) {
                Some(sat) => Ok(Value::Color(sat)),
                // Verbatim vanilla (medido P742) + hint.
                None => Err(vec![key_diag(
                    Span::detached(),
                    MessageKey::CannotSaturateGrayscale,
                    vec![],
                )
                .with_hint_key(Message::new(MessageKey::TryConvertingToRgb, vec![]))]),
            }
        }
        _ => Err(arity_diags(
            Span::detached(),
            args.items.len(),
            &["self", "factor"],
        )),
    }
}

/// `color.desaturate(col, amount)` — diminui a saturação por `amount`
/// (**P742**: semântica vanilla via HSV; Luma → erro verbatim medido).
pub(crate) fn native_color_desaturate(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some(key) = args.named.keys().next() {
        return Err(unexpected_named_diags(Span::detached(), key));
    }
    match args.items.as_slice() {
        [col, amount] => {
            let c = extract_color_arg(col, "color.desaturate", "col")?;
            let a = extract_ratio_arg(amount, "color.desaturate", "amount")?;
            if matches!(&c, Color::Spot(_)) {
                return Err(vec![key_diag(
                    Span::detached(),
                    MessageKey::CannotDesaturateSpot,
                    vec![],
                )
                .with_hint_key(Message::new(MessageKey::TryUsingFallbackColor, vec![]))]);
            }
            match c.desaturate(a) {
                Some(desat) => Ok(Value::Color(desat)),
                // Verbatim vanilla (medido P742) + hint.
                None => Err(vec![key_diag(
                    Span::detached(),
                    MessageKey::CannotDesaturateGrayscale,
                    vec![],
                )
                .with_hint_key(Message::new(MessageKey::TryConvertingToRgb, vec![]))]),
            }
        }
        _ => Err(arity_diags(
            Span::detached(),
            args.items.len(),
            &["self", "factor"],
        )),
    }
}

/// **P744** — `color.rotate(col, angle, space: auto)` — rotação de hue no
/// espaço indicado (default Oklch). Só espaços com hue são válidos.
pub(crate) fn native_color_rotate(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if matches!(args.named.get("space"), Some(Value::SpotColorant(_))) {
        return Err(vec![found_name_diag(
            Span::detached(),
            &[
                "`rgb`",
                "`luma`",
                "`cmyk`",
                "`oklab`",
                "`oklch`",
                "`color.linear-rgb`",
                "`color.hsl`",
                "`color.hsv`",
            ],
            "spot colorant",
        )]);
    }
    let space = match args.named.get("space") {
        Some(v) => Some(extract_color_space_arg(v, "color.rotate", "space")?),
        None => None,
    };
    for key in args.named.keys() {
        if key.as_str() != "space" {
            return Err(unexpected_named_diags(Span::detached(), key));
        }
    }
    match args.items.as_slice() {
        [col, angle] => {
            let c = extract_color_arg(col, "color.rotate", "col")?;
            if matches!(&c, Color::Spot(_)) {
                return Err(key_diags(
                    Span::detached(),
                    MessageKey::CannotConvertProcessToSpot,
                    vec![],
                ));
            }
            let deg = match angle {
                Value::Angle(a) => a.to_deg() as f32,
                other => {
                    return Err(found_diags(Span::detached(), &["angle"], other))
                }
            };
            match c.rotate(deg, space) {
                Some(rot) => Ok(Value::Color(rot)),
                None => Err(key_diags(
                    Span::detached(),
                    MessageKey::HueRotationUnsupported,
                    vec![],
                )),
            }
        }
        _ => Err(arity_diags(
            Span::detached(),
            args.items.len(),
            &["self", "angle"],
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::super::atomization_test_support::call;
    use super::*;

    #[test]
    fn preserves_color_behavior() {
        let args = Args::positional(vec![Value::Color(Color::rgb(255, 0, 0))]);
        assert!(matches!(call(native_color_negate, args).unwrap(), Value::Color(_)));
    }
}

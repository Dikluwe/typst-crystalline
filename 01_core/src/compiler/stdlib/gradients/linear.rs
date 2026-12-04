//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/gradients/linear.md
//! @prompt-hash 5ddb2d17
//! @layer L1
//! @updated 2026-09-30

use super::*;

/// `gradient.linear(stops..., angle: ?)` → `Value::Gradient(Gradient::Linear)`.
pub fn native_gradient_linear(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let mut stops = parse_stops(&args.items)?;
    if stops.len() < 2 {
        return Err(vec![key_diag(
            Span::detached(),
            MessageKey::GradientTwoStops,
            vec![],
        )
        .with_hint(Message::new(MessageKey::TryFillingSingleColor, vec![]))]);
    }

    let angle = match args.named.get("angle") {
        Some(Value::Angle(a)) => *a,
        Some(Value::Float(f)) => Angle::rad(*f),
        Some(other) => return Err(found_diags(Span::detached(), &["angle"], other)),
        None => match args.named.get("dir") {
            Some(Value::Dir(Dir::LTR)) | None => Angle::rad(0.0),
            Some(Value::Dir(Dir::RTL)) => Angle::deg(180.0),
            Some(Value::Dir(Dir::TTB)) => Angle::deg(90.0),
            Some(Value::Dir(Dir::BTT)) => Angle::deg(270.0),
            Some(other) => {
                return Err(found_diags(Span::detached(), &["direction"], other))
            }
        },
    };

    // P270 — named arg `space` (ADR-0091 EM VIGOR).
    let space = select_space(args, "gradient.linear", &stops)?;
    convert_stops_to_space(&mut stops, &space, args)?;

    // P273 — named arg `relative` cross-variant.
    let relative = parse_relative_named(args, "gradient.linear")?;

    for key in args.named.keys() {
        if key != "angle"
            && key != "space"
            && key != "relative"
            && (key != "dir" || args.named.contains_key("angle"))
        {
            return Err(unexpected_named_diags(Span::detached(), key));
        }
    }

    use crate::entities::gradient::Linear;
    use std::sync::Arc;
    Ok(Value::Gradient(Gradient::Linear(Arc::new(Linear {
        stops: Arc::from(stops),
        angle,
        space,
        relative,
        anti_alias: true,
    }))))
}

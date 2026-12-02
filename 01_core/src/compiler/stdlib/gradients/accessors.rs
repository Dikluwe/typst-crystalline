//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/gradients/accessors.md
//! @prompt-hash 3461915d
//! @layer L1
//! @updated 2026-09-30

use super::*;

pub(super) fn gradient_self<'a>(
    args: &'a Args,
    _name: &str,
) -> SourceResult<&'a Gradient> {
    if let Some(key) = args.named.keys().next() {
        return Err(unexpected_named_diags(Span::detached(), key));
    }
    match args.items.as_slice() {
        [Value::Gradient(g)] => Ok(g),
        [Value::Gradient(_), ..] => Err(unexpected_arg_diags(Span::detached())),
        [other, ..] => Err(found_diags(Span::detached(), &["gradient"], other)),
        [] => Err(missing_arg_diags(Span::detached(), "self")),
    }
}

macro_rules! gradient_accessor {
    ($fn_name:ident, $label:literal, $body:expr) => {
        pub(crate) fn $fn_name(
            _ctx: &mut EvalContext,
            args: &Args,
            _world: &dyn crate::contracts::world::World,
            _current_file: FileId,
        ) -> SourceResult<Value> {
            let gradient = gradient_self(args, $label)?;
            Ok(($body)(gradient))
        }
    };
}

gradient_accessor!(native_gradient_kind, "gradient.kind", |g: &Gradient| {
    gradient_type_field(match g {
        Gradient::Linear(_) => "linear",
        Gradient::Radial(_) => "radial",
        Gradient::Conic(_) => "conic",
    })
    .unwrap()
});

gradient_accessor!(native_gradient_stops, "gradient.stops", |g: &Gradient| {
    let (stops, offsets): (&[GradientStop], Vec<f64>) = match g {
        Gradient::Linear(v) => (&v.stops, v.effective_offsets_precise()),
        Gradient::Radial(v) => (&v.stops, v.effective_offsets_precise()),
        Gradient::Conic(v) => (&v.stops, v.effective_offsets_precise()),
    };
    Value::Array(
        stops
            .iter()
            .zip(offsets)
            .map(|(stop, offset)| {
                Value::Array(vec![
                    Value::Color(stop.color.clone()),
                    Value::Ratio(Ratio(offset)),
                ])
            })
            .collect(),
    )
});

gradient_accessor!(native_gradient_space, "gradient.space", |g: &Gradient| {
    let space = match g {
        Gradient::Linear(v) => v.space.clone(),
        Gradient::Radial(v) => v.space.clone(),
        Gradient::Conic(v) => v.space.clone(),
    };
    let name = match space {
        ColorSpace::Spot(colorant) => return Value::SpotColorant(colorant),
        ColorSpace::Srgb => "rgb",
        ColorSpace::Luma => "luma",
        ColorSpace::LinearRgb => "linear-rgb",
        ColorSpace::Oklab => "oklab",
        ColorSpace::Oklch => "oklch",
        ColorSpace::Cmyk => "cmyk",
        ColorSpace::Hsl => "hsl",
        ColorSpace::Hsv => "hsv",
    };
    crate::compiler::stdlib::color::color_type_field(name).unwrap()
});

gradient_accessor!(native_gradient_relative, "gradient.relative", |g: &Gradient| {
    let relative = match g {
        Gradient::Linear(v) => v.relative,
        Gradient::Radial(v) => v.relative,
        Gradient::Conic(v) => v.relative,
    };
    match relative {
        None => Value::Auto,
        Some(crate::entities::gradient::RelativeTo::Self_) => Value::Str("self".into()),
        Some(crate::entities::gradient::RelativeTo::Parent) => {
            Value::Str("parent".into())
        }
    }
});

gradient_accessor!(native_gradient_angle, "gradient.angle", |g: &Gradient| match g {
    Gradient::Linear(v) => Value::Angle(v.angle),
    Gradient::Radial(_) => Value::None,
    Gradient::Conic(v) => Value::Angle(v.angle),
});
gradient_accessor!(native_gradient_center, "gradient.center", |g: &Gradient| match g {
    Gradient::Linear(_) => Value::None,
    Gradient::Radial(v) =>
        Value::Array(vec![Value::Ratio(v.center.x), Value::Ratio(v.center.y)]),
    Gradient::Conic(v) =>
        Value::Array(vec![Value::Ratio(v.center.x), Value::Ratio(v.center.y)]),
});
gradient_accessor!(native_gradient_radius, "gradient.radius", |g: &Gradient| match g {
    Gradient::Radial(v) => Value::Ratio(v.radius),
    _ => Value::None,
});
gradient_accessor!(
    native_gradient_focal_center,
    "gradient.focal-center",
    |g: &Gradient| match g {
        Gradient::Radial(v) => Value::Array(vec![
            Value::Ratio(v.focal_center.x),
            Value::Ratio(v.focal_center.y)
        ]),
        _ => Value::None,
    }
);
gradient_accessor!(
    native_gradient_focal_radius,
    "gradient.focal-radius",
    |g: &Gradient| match g {
        Gradient::Radial(v) => Value::Ratio(v.focal_radius),
        _ => Value::None,
    }
);

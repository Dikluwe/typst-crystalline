//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/repr/paint.md
//! @prompt-hash 72aa756a
//! @layer L1
//! @updated 2026-09-30

use super::*;

/// Representação de uma `Color` — paridade vanilla `ProcessColor::repr`
/// (visualize/color.rs:1918). sRGB imprime-se em hex (`rgb("#rrggbb")`,
/// com sufixo alpha quando != 255); os restantes espaços imprimem-se como
/// chamada de construtor. Alpha diferente de 1.0 aparece como argumento
/// extra (excepto CMYK, que não tem alpha).
pub(super) fn repr_color(c: &Color) -> String {
    let pct = |v: f32| format_float_with_unit(v as f64 * 100.0, "%");
    let comp = |v: f32| format_float_component(v as f64);
    let hue = |h: f32| format_float_with_unit((h as f64).rem_euclid(360.0), "deg");
    match c.clone() {
        Color::Srgb { r, g, b, a } => {
            let to_u8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            let (r, g, b, a) = (to_u8(r), to_u8(g), to_u8(b), to_u8(a));
            if a == 255 {
                format!("rgb(\"#{r:02x}{g:02x}{b:02x}\")")
            } else {
                format!("rgb(\"#{r:02x}{g:02x}{b:02x}{a:02x}\")")
            }
        }
        Color::Luma { l, a } => {
            if a == 1.0 {
                format!("luma({})", pct(l))
            } else {
                format!("luma({}, {})", pct(l), pct(a))
            }
        }
        Color::LinearRgb { r, g, b, a } => {
            if a == 1.0 {
                format!("color.linear-rgb({}, {}, {})", pct(r), pct(g), pct(b))
            } else {
                format!(
                    "color.linear-rgb({}, {}, {}, {})",
                    pct(r),
                    pct(g),
                    pct(b),
                    pct(a)
                )
            }
        }
        Color::Oklab { l, a, b, alpha } => {
            if alpha == 1.0 {
                format!("oklab({}, {}, {})", pct(l), comp(a), comp(b))
            } else {
                format!("oklab({}, {}, {}, {})", pct(l), comp(a), comp(b), pct(alpha))
            }
        }
        Color::Oklch { l, c: chroma, h, alpha } => {
            if alpha == 1.0 {
                format!("oklch({}, {}, {})", pct(l), comp(chroma), hue(h))
            } else {
                format!("oklch({}, {}, {}, {})", pct(l), comp(chroma), hue(h), pct(alpha))
            }
        }
        Color::Hsl { h, s, l, a } => {
            if a == 1.0 {
                format!("color.hsl({}, {}, {})", hue(h), pct(s), pct(l))
            } else {
                format!("color.hsl({}, {}, {}, {})", hue(h), pct(s), pct(l), pct(a))
            }
        }
        Color::Hsv { h, s, v, a } => {
            if a == 1.0 {
                format!("color.hsv({}, {}, {})", hue(h), pct(s), pct(v))
            } else {
                format!("color.hsv({}, {}, {}, {})", hue(h), pct(s), pct(v), pct(a))
            }
        }
        Color::Cmyk { c, m, y, k } => {
            format!("cmyk({}, {}, {}, {})", pct(c), pct(m), pct(y), pct(k))
        }
        Color::Spot(spot) => {
            let name = match &spot.colorant.name {
                Some(n) => format!("\"{}\"", n.as_str().escape_debug()),
                None => "none".to_string(),
            };
            format!(
                "color.spot({name}, {}).tint({})",
                repr_color(&spot.colorant.fallback),
                format_float_with_unit(spot.tint.get() * 100.0, "%")
            )
        }
    }
}

/// Representação de um `Stroke` — paridade vanilla `Stroke::repr`
/// (`visualize/stroke.rs:306-320`). `StrokeFields` preserva os slots
/// automáticos mesmo depois de os valores resolvidos terem sido preenchidos.
pub(in crate::compiler::eval) fn repr_stroke(s: &Stroke) -> String {
    use crate::entities::geometry::{LineCap, LineJoin};
    let complex = s.specified.cap
        || s.specified.join
        || s.specified.dash
        || s.specified.miter_limit;
    if !complex {
        if !s.specified.paint
            && !s.specified.thickness
            && s.paint == Stroke::default().paint
            && s.thickness == crate::entities::layout_types::Length::pt(1.0)
        {
            return "stroke()".to_string();
        }
        return match (s.specified.paint, s.specified.thickness) {
            (true, false) => repr_paint(&s.paint),
            (false, true) => super::measure::repr_length(&s.thickness),
            _ => format!(
                "{} + {}",
                super::measure::repr_length(&s.thickness),
                repr_paint(&s.paint)
            ),
        };
    }
    let mut fields = Vec::new();
    if s.specified.paint {
        fields.push(format!("paint: {}", repr_paint(&s.paint)));
    }
    if s.specified.thickness {
        fields.push(format!("thickness: {}", super::measure::repr_length(&s.thickness)));
    }
    if s.specified.cap {
        fields.push(format!(
            "cap: {:?}",
            match s.cap {
                LineCap::Butt => "butt",
                LineCap::Round => "round",
                LineCap::Square => "square",
            }
        ));
    }
    if s.specified.join {
        fields.push(format!(
            "join: {:?}",
            match s.join {
                LineJoin::Miter => "miter",
                LineJoin::Round => "round",
                LineJoin::Bevel => "bevel",
            }
        ));
    }
    if s.specified.dash {
        if let Some((array, phase)) = s.declared_dash() {
            let array = array
                .iter()
                .map(|value| match value {
                    Some(length) => super::measure::repr_length(length),
                    None => "\"dot\"".to_string(),
                })
                .collect::<Vec<_>>()
                .join(", ");
            fields.push(format!(
                "dash: (array: ({array}), phase: {})",
                super::measure::repr_length(&phase)
            ));
        } else {
            fields.push("dash: none".to_string());
        }
    }
    if s.specified.miter_limit {
        let value = if s.miter_limit.fract() == 0.0 {
            format!("{:.1}", s.miter_limit)
        } else {
            format_float_component(s.miter_limit)
        };
        fields.push(format!("miter-limit: {value}"));
    }
    format!("({})", fields.join(", "))
}

/// Representação de um gradient — paridade vanilla `LinearGradient::repr`,
/// `RadialGradient::repr` e `ConicGradient::repr` (visualize/gradient.rs:1096,
/// 1164, 1242): argumentos não-default antes das stops, stops já convertidas
/// para o espaço de interpolação e offsets automáticos resolvidos.
pub(super) fn repr_gradient(gradient: &Gradient) -> String {
    use crate::entities::axes::Axes;
    use crate::entities::gradient::GradientStop;
    let center_arg = |center: &Axes<Ratio>| {
        format!("center: ({}, {}), ", repr_ratio(center.x), repr_ratio(center.y))
    };
    let stops = |stops: &[GradientStop],
                 offsets: Vec<f32>,
                 space: &crate::entities::layout_types::ColorSpace,
                 offset: &dyn Fn(f32) -> String| {
        stops
            .iter()
            .zip(offsets)
            .map(|(stop, value)| {
                format!(
                    "({}, {})",
                    repr_color(
                        &stop
                            .color
                            .clone()
                            .to_space(space.clone())
                            .unwrap_or_else(|_| stop.color.to_process())
                    ),
                    offset(value)
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let ratio_offset = |value: f32| repr_ratio(Ratio(value as f64));
    match gradient {
        Gradient::Linear(linear) => {
            let mut args = linear_direction_arg(linear.angle);
            args.push_str(&space_and_relative_args(&linear.space, linear.relative));
            let stops = stops(
                &linear.stops,
                linear.effective_offsets(),
                &linear.space,
                &ratio_offset,
            );
            format!("gradient.linear({args}{stops})")
        }
        Gradient::Radial(radial) => {
            let mut args = String::new();
            if radial.center != (Axes { x: Ratio(0.5), y: Ratio(0.5) }) {
                args.push_str(&center_arg(&radial.center));
            }
            if radial.radius != Ratio(0.5) {
                args.push_str(&format!("radius: {}, ", repr_ratio(radial.radius)));
            }
            if radial.focal_center != radial.center {
                args.push_str(&format!(
                    "focal-center: ({}, {}), ",
                    repr_ratio(radial.focal_center.x),
                    repr_ratio(radial.focal_center.y)
                ));
            }
            if radial.focal_radius != Ratio(0.0) {
                args.push_str(&format!(
                    "focal-radius: {}, ",
                    repr_ratio(radial.focal_radius)
                ));
            }
            args.push_str(&space_and_relative_args(&radial.space, radial.relative));
            let stops = stops(
                &radial.stops,
                radial.effective_offsets(),
                &radial.space,
                &ratio_offset,
            );
            format!("gradient.radial({args}{stops})")
        }
        Gradient::Conic(conic) => {
            let mut args = String::new();
            if conic.angle.to_rad().rem_euclid(std::f64::consts::TAU).abs() > f64::EPSILON
            {
                args.push_str(&format!("angle: {}, ", repr_angle(conic.angle)));
            }
            if conic.center != (Axes { x: Ratio(0.5), y: Ratio(0.5) }) {
                args.push_str(&center_arg(&conic.center));
            }
            args.push_str(&space_and_relative_args(&conic.space, conic.relative));
            let angle_offset = |value: f32| repr_angle(Angle::deg(value as f64 * 360.0));
            let stops = stops(
                &conic.stops,
                conic.effective_offsets(),
                &conic.space,
                &angle_offset,
            );
            format!("gradient.conic({args}{stops})")
        }
    }
}

fn linear_direction_arg(angle: Angle) -> String {
    use std::f64::consts::{FRAC_PI_2, PI, TAU};
    let turn = angle.to_rad().rem_euclid(TAU);
    if turn.abs() < f64::EPSILON {
        String::new()
    } else if (turn - FRAC_PI_2).abs() < f64::EPSILON {
        "dir: ttb, ".to_string()
    } else if (turn - PI).abs() < f64::EPSILON {
        "dir: rtl, ".to_string()
    } else if (turn - 3.0 * FRAC_PI_2).abs() < f64::EPSILON {
        "dir: btt, ".to_string()
    } else {
        format!("angle: {}, ", repr_angle(angle))
    }
}

fn space_and_relative_args(
    space: &crate::entities::layout_types::ColorSpace,
    relative: Option<crate::entities::gradient::RelativeTo>,
) -> String {
    use crate::entities::gradient::RelativeTo;
    use crate::entities::layout_types::ColorSpace;
    let mut args = String::new();
    let name = match space {
        ColorSpace::Oklab => None,
        ColorSpace::Oklch => Some("oklch".to_string()),
        ColorSpace::Srgb => Some("rgb".to_string()),
        ColorSpace::Luma => Some("luma".to_string()),
        ColorSpace::LinearRgb => Some("linear-rgb".to_string()),
        ColorSpace::Hsl => Some("hsl".to_string()),
        ColorSpace::Hsv => Some("hsv".to_string()),
        ColorSpace::Cmyk => Some("cmyk".to_string()),
        ColorSpace::Spot(colorant) => {
            Some(repr_value(&Value::SpotColorant(colorant.clone())))
        }
    };
    if let Some(name) = name {
        args.push_str(&format!("space: {name}, "));
    }
    if let Some(relative) = relative {
        args.push_str(match relative {
            RelativeTo::Self_ => "relative: \"self\", ",
            RelativeTo::Parent => "relative: \"parent\", ",
        });
    }
    args
}

/// Representação pública mínima de tiling: a dimensão explícita é observável;
/// o corpo declarativo permanece representado pelo spread morfológico.
pub(super) fn repr_tiling(tiling: &Tiling) -> String {
    match tiling.size {
        Some(size) => format!(
            "tiling(({}, {}), ..)",
            format_float_with_unit(size.width.val(), "pt"),
            format_float_with_unit(size.height.val(), "pt")
        ),
        None => "tiling(...)".to_string(),
    }
}

/// Representação de um `Paint` delegada às mesmas formas públicas de `Value`.
pub(super) fn repr_paint(p: &Paint) -> String {
    match p {
        Paint::Solid(c) => repr_color(c),
        Paint::Gradient(gradient) => repr_gradient(gradient),
        Paint::Tiling(tiling) => repr_tiling(tiling),
    }
}

/// Representação de um `Align2D` — paridade vanilla `Alignment::repr`
/// (layout/align.rs:250): componente horizontal primeiro (`"{h} + {v}"`).
pub(super) fn repr_align(a: &Align2D) -> String {
    let h = a.h.map(|h| match h {
        HAlign::Start => "start",
        HAlign::Left => "left",
        HAlign::Center => "center",
        HAlign::Right => "right",
        HAlign::End => "end",
    });
    let v = a.v.map(|v| match v {
        VAlign::Top => "top",
        VAlign::Horizon => "horizon",
        VAlign::Bottom => "bottom",
    });
    match (h, v) {
        (Some(h), Some(v)) => format!("{h} + {v}"),
        (Some(h), None) => h.to_string(),
        (None, Some(v)) => v.to_string(),
        // `Align2D { None, None }` comporta-se como `left + top`
        // (entities/layout_types.rs:359-361).
        (None, None) => "left + top".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_color_uses_hex_morphology() {
        assert_eq!(
            repr_color(&Color::Srgb { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }),
            "rgb(\"#ff0000\")"
        );
    }

    fn blue_red() -> Vec<crate::entities::gradient::GradientStop> {
        use crate::entities::gradient::GradientStop;
        vec![
            GradientStop::new(Color::rgb(0x00, 0x74, 0xd9), Ratio(0.0)),
            GradientStop::new(Color::rgb(0xff, 0x41, 0x36), Ratio(1.0)),
        ]
    }

    fn axes(x: f64, y: f64) -> crate::entities::axes::Axes<Ratio> {
        crate::entities::axes::Axes { x: Ratio(x), y: Ratio(y) }
    }

    #[test]
    fn linear_gradient_repr_prints_direction_space_and_relative() {
        use crate::entities::gradient::{Linear, RelativeTo};
        use crate::entities::layout_types::ColorSpace;
        let stops = "(rgb(\"#0074d9\"), 0%), (rgb(\"#ff4136\"), 100%)";
        let linear = |deg: f64, relative: Option<RelativeTo>| {
            Gradient::Linear(std::sync::Arc::new(Linear {
                stops: blue_red().into(),
                angle: Angle::deg(deg),
                space: ColorSpace::Srgb,
                relative,
                anti_alias: true,
            }))
        };
        assert_eq!(
            repr_gradient(&linear(0.0, None)),
            format!("gradient.linear(space: rgb, {stops})")
        );
        assert_eq!(
            repr_gradient(&linear(360.0, None)),
            format!("gradient.linear(space: rgb, {stops})")
        );
        assert_eq!(
            repr_gradient(&linear(90.0, None)),
            format!("gradient.linear(dir: ttb, space: rgb, {stops})")
        );
        assert_eq!(
            repr_gradient(&linear(180.0, None)),
            format!("gradient.linear(dir: rtl, space: rgb, {stops})")
        );
        assert_eq!(
            repr_gradient(&linear(270.0, None)),
            format!("gradient.linear(dir: btt, space: rgb, {stops})")
        );
        assert_eq!(
            repr_gradient(&linear(-45.0, Some(RelativeTo::Self_))),
            format!(
                "gradient.linear(angle: -45deg, space: rgb, relative: \"self\", {stops})"
            )
        );
    }

    #[test]
    fn gradient_space_repr_uses_constructor_names() {
        use crate::entities::layout_types::ColorSpace;
        let space = |space: ColorSpace| {
            let text = repr_gradient(&Gradient::linear_with_space(
                blue_red(),
                Angle::deg(0.0),
                space,
            ));
            text.strip_prefix("gradient.linear(")
                .and_then(|rest| rest.split(", (").next())
                .unwrap_or_default()
                .to_string()
        };
        assert_eq!(space(ColorSpace::Luma), "space: luma");
        assert_eq!(space(ColorSpace::LinearRgb), "space: linear-rgb");
        assert_eq!(space(ColorSpace::Oklch), "space: oklch");
        assert_eq!(space(ColorSpace::Cmyk), "space: cmyk");
        assert_eq!(space(ColorSpace::Hsl), "space: hsl");
        assert_eq!(space(ColorSpace::Hsv), "space: hsv");
        assert_eq!(space(ColorSpace::Oklab), "(oklab(56.22%, -0.05, -0.17), 0%)");
    }

    #[test]
    fn radial_gradient_repr_prints_non_default_geometry() {
        use crate::entities::gradient::{Radial, RelativeTo};
        use crate::entities::layout_types::ColorSpace;
        let radial = Gradient::Radial(std::sync::Arc::new(Radial {
            stops: blue_red().into(),
            center: axes(0.2, 0.3),
            radius: Ratio(0.4),
            focal_center: axes(0.25, 0.35),
            focal_radius: Ratio(0.05),
            space: ColorSpace::Srgb,
            relative: Some(RelativeTo::Self_),
            anti_alias: true,
        }));
        assert_eq!(
            repr_gradient(&radial),
            "gradient.radial(center: (20%, 30%), radius: 40%, focal-center: (25%, 35%), \
             focal-radius: 5%, space: rgb, relative: \"self\", (rgb(\"#0074d9\"), 0%), \
             (rgb(\"#ff4136\"), 100%))"
        );
        let plain = Gradient::radial_with_space(
            blue_red(),
            axes(0.5, 0.5),
            Ratio(0.5),
            ColorSpace::Srgb,
        );
        assert_eq!(
            repr_gradient(&plain),
            "gradient.radial(space: rgb, (rgb(\"#0074d9\"), 0%), (rgb(\"#ff4136\"), 100%))"
        );
    }

    #[test]
    fn conic_gradient_repr_prints_offsets_as_angles() {
        use crate::entities::gradient::{Conic, RelativeTo};
        use crate::entities::layout_types::ColorSpace;
        let conic = Gradient::Conic(std::sync::Arc::new(Conic {
            stops: blue_red().into(),
            center: axes(0.1, 0.2),
            angle: Angle::deg(30.0),
            space: ColorSpace::Srgb,
            relative: Some(RelativeTo::Parent),
            anti_alias: true,
        }));
        assert_eq!(
            repr_gradient(&conic),
            "gradient.conic(angle: 30deg, center: (10%, 20%), space: rgb, \
             relative: \"parent\", (rgb(\"#0074d9\"), 0deg), (rgb(\"#ff4136\"), 360deg))"
        );
        let full_turn = Gradient::conic_with_space(
            blue_red(),
            axes(0.5, 0.5),
            Angle::deg(360.0),
            ColorSpace::Srgb,
        );
        assert_eq!(
            repr_gradient(&full_turn),
            "gradient.conic(space: rgb, (rgb(\"#0074d9\"), 0deg), (rgb(\"#ff4136\"), 360deg))"
        );
    }
}

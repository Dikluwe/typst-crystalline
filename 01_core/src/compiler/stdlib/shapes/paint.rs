//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/shapes/paint.md
//! @prompt-hash a55cc5bc
//! @layer L1
//! @updated 2026-09-30

use super::*;

// ── Primitivas geométricas (Passo 76) ────────────────────────────────────────

/// Extrai somente uma cor já tipada pelo avaliador.
pub(in crate::compiler::stdlib) fn parse_color(val: &Value) -> Option<Color> {
    match val {
        Value::Color(c) => Some(c.clone()),
        _ => None,
    }
}

/// What a stroke accepts, in the language's order.
pub(crate) const STROKE_ACCEPTED: [&str; 8] =
    ["length", "color", "gradient", "tiling", "dictionary", "stroke", "none", "auto"];

/// Converte um `Value` em `Paint` (fill de shape).
pub(in crate::compiler::stdlib) fn parse_paint(
    val: &Value,
    span: Span,
) -> SourceResult<Option<Paint>> {
    match val {
        Value::Color(c) => Ok(Some(Paint::Solid(c.clone()))),
        Value::Tiling(t) => Ok(Some(Paint::Tiling((**t).clone()))),
        Value::Gradient(g) => Ok(Some(Paint::Gradient(g.clone()))),
        Value::None => Ok(None),
        other => Err(found_diags(span, &["color", "gradient", "tiling", "none"], other)),
    }
}

/// Preserva o stroke rico já produzido pelo avaliador.
pub(super) fn parse_shape_stroke(val: &Value, fn_name: &str) -> SourceResult<Stroke> {
    if matches!(val, Value::Gradient(_) | Value::Tiling(_) | Value::Dict(_)) {
        return crate::compiler::stdlib::layout::positional_stroke(val, Span::detached());
    }
    if let Some(color) = parse_color(val) {
        return Ok(Stroke {
            paint: Paint::Solid(color),
            thickness: crate::entities::layout_types::Length::pt(1.0),
            overhang: true,
            ..Stroke::default()
        });
    }
    if matches!(val, Value::Str(_)) {
        return Err(found_diags(Span::detached(), &STROKE_ACCEPTED, val));
    }
    crate::compiler::stdlib::layout::extract_stroke(val, fn_name, "stroke")
}

/// Preenchimento, regra e traço de um caminho.
pub(super) fn path_paint(
    named: &super::frame::Named,
    element: &str,
    span: &dyn Fn(&str) -> Span,
) -> SourceResult<(Option<Paint>, FillRule, Option<Stroke>)> {
    let fill = named
        .get("fill")
        .map(|value| parse_paint(value, span("fill")))
        .transpose()?
        .flatten();
    let fill_rule = match named.get("fill-rule") {
        None => FillRule::NonZero,
        Some(Value::Str(value)) if value.as_str() == "non-zero" => FillRule::NonZero,
        Some(Value::Str(value)) if value.as_str() == "even-odd" => FillRule::EvenOdd,
        Some(other) => {
            let _ = element;
            return Err(match other {
                Value::Str(_) => key_diags(
                    span("fill-rule"),
                    MessageKey::Expected,
                    vec![MessageArg::Types(vec![
                        "\"non-zero\"".into(),
                        "\"even-odd\"".into(),
                    ])],
                ),
                _ => found_diags(
                    span("fill-rule"),
                    &["\"non-zero\"", "\"even-odd\""],
                    other,
                ),
            });
        }
    };
    let stroke =
        super::frame::stroke_or_default(named.get("stroke"), fill.is_some(), element)?;
    Ok((fill, fill_rule, stroke))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_shape_behavior() {
        assert_eq!(parse_color(&Value::Str("red".into())), None);
        assert!(parse_paint(&Value::Color(Color::rgb(1, 2, 3)), Span::detached())
            .unwrap()
            .is_some());
    }
}

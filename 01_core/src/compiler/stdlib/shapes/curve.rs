//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/shapes/curve.md
//! @prompt-hash 584b91e9
//! @layer L1
//! @updated 2026-09-30

use super::*;

// ── Passo 293-294 — `curve(...)` constructor stdlib ─────────────────────
//
// **P293 H6 (descoberta empírica A.0.0)**: activação posterior de
// `PathItem::CubicTo` via stdlib novo `native_curve` (variant existia
// inerte desde P277).
//
// **P294 H1' (descoberta empírica A.0.0 N=2)**: vanilla typst NÃO tem
// variant `QuadraticTo` interno; converte q→c em construct-time via
// `control_q2c(p, c) = (p + 2c) / 3` em `lab/.../shapes.rs:215-220`.
// Cristalino adopta o mesmo padrão — sem variant novo, sem alteração
// de emit, hash `export.rs 66cb8ac3` preservado (11º passo consecutivo).
//
// Conversão exacta em `f64`: dado Bézier quadrática Q(t) com control
// único C, a Bézier cúbica equivalente B(t) usa control points:
//   C₁ = (P₀ + 2·C) / 3        // start + 2/3 do vector start→control
//   C₂ = (P₂ + 2·C) / 3        // end + 2/3 do vector end→control
// As duas curvas paramétricas são pointwise idênticas.

/// Converte segmentos de `CurveElem` para `PathItem` absolutos.
///
/// P513: componente `em` em `Length` não é resolvível em tempo de eval
/// (sem font-size). Usa-se apenas a componente absoluta `abs` — paridade
/// vanilla para coordenadas puramente absolutas; `em` é scope-out deste
/// passo (pode ser adicionado quando `CurveElem` passar a transportar
/// font-size ou quando `native_curve` for convertido para layout-time).
fn close_path(path_items: &mut Vec<PathItem>, last_point: &mut Point, mode: CloseMode) {
    let Some(move_index) = path_items
        .iter()
        .rposition(|item| matches!(item, PathItem::MoveTo(_)))
    else {
        return;
    };
    let PathItem::MoveTo(start) = path_items[move_index] else { unreachable!() };
    let segments = &path_items[move_index + 1..];
    if segments.is_empty() {
        return;
    }
    if mode == CloseMode::Smooth {
        let start_control = match segments.first() {
            Some(PathItem::CubicTo(c1, _, _)) => Point {
                x: Pt(2.0 * start.x.0 - c1.x.0),
                y: Pt(2.0 * start.y.0 - c1.y.0),
            },
            _ => start,
        };
        let last_control = match segments.last() {
            Some(PathItem::CubicTo(_, c2, end)) => Point {
                x: Pt(2.0 * end.x.0 - c2.x.0),
                y: Pt(2.0 * end.y.0 - c2.y.0),
            },
            _ => *last_point,
        };
        path_items.push(PathItem::CubicTo(last_control, start_control, start));
    }
    path_items.push(PathItem::ClosePath);
    *last_point = start;
}

fn curve_segments_to_path_items(
    segments: &[CurveSegment],
    last_point: &mut Point,
    path_items: &mut Vec<PathItem>,
) {
    for seg in segments {
        match seg {
            CurveSegment::Move(p) => {
                let target = Point { x: Pt(p.x.abs.to_pt()), y: Pt(p.y.abs.to_pt()) };
                path_items.push(PathItem::MoveTo(target));
                *last_point = target;
            }
            CurveSegment::Line(p) => {
                let target = Point { x: Pt(p.x.abs.to_pt()), y: Pt(p.y.abs.to_pt()) };
                path_items.push(PathItem::LineTo(target));
                *last_point = target;
            }
            CurveSegment::Cubic(c1, c2, end) => {
                let target = Point { x: Pt(end.x.abs.to_pt()), y: Pt(end.y.abs.to_pt()) };
                path_items.push(PathItem::CubicTo(
                    Point { x: Pt(c1.x.abs.to_pt()), y: Pt(c1.y.abs.to_pt()) },
                    Point { x: Pt(c2.x.abs.to_pt()), y: Pt(c2.y.abs.to_pt()) },
                    target,
                ));
                *last_point = target;
            }
            CurveSegment::Quad(c, end) => {
                let p0x = last_point.x.0;
                let p0y = last_point.y.0;
                let qx = c.x.abs.to_pt();
                let qy = c.y.abs.to_pt();
                let ex = end.x.abs.to_pt();
                let ey = end.y.abs.to_pt();
                let c1x = (p0x + 2.0 * qx) / 3.0;
                let c1y = (p0y + 2.0 * qy) / 3.0;
                let c2x = (ex + 2.0 * qx) / 3.0;
                let c2y = (ey + 2.0 * qy) / 3.0;
                let target = Point { x: Pt(ex), y: Pt(ey) };
                path_items.push(PathItem::CubicTo(
                    Point { x: Pt(c1x), y: Pt(c1y) },
                    Point { x: Pt(c2x), y: Pt(c2y) },
                    target,
                ));
                *last_point = target;
            }
            CurveSegment::CubicDerived(..) | CurveSegment::QuadDerived(..) => {
                if let Some(item) = crate::compiler::layout::curve::derived_segment(
                    seg,
                    path_items,
                    *last_point,
                    0.0,
                ) {
                    if let PathItem::CubicTo(_, _, end) = item {
                        *last_point = end;
                    }
                    path_items.push(item);
                }
            }
            CurveSegment::Close(mode) => {
                close_path(path_items, last_point, *mode);
            }
        }
    }
}

/// Segmento dentro dos invólucros que uma regra `show` activa acrescenta.
fn segment(value: &Value) -> Option<&crate::entities::elements::curve::CurveElem> {
    let Value::Content(content) = value else { return None };
    let mut content = content.source_body();
    loop {
        if let Content::Curve(curve) = content {
            return Some(curve.as_ref());
        } else if let Content::ShowRecipe(recipe) = content {
            content = recipe.body.source_body();
        } else if let Content::Located(located) = content {
            content = located.body.source_body();
        } else if let Content::Realized(realized) = content {
            content = realized.visual.source_body();
        } else if let Content::Styled(styled) = content {
            content = styled.body.source_body();
        } else {
            return None;
        }
    }
}

/// `curve(seg1, seg2, ...; fill?, stroke?)` → `Content::Shape { kind: Path }`
///
/// Cada segmento posicional é um array com tipo + coordenadas:
/// - `("move", [x, y])` → `PathItem::MoveTo`
/// - `("line", [x, y])` → `PathItem::LineTo`
/// - `("cubic", [c1x, c1y], [c2x, c2y], [ex, ey])` → `PathItem::CubicTo`
/// - `("quadratic", [cx, cy], [ex, ey])` → `PathItem::CubicTo` via
///   conversão q→c paridade vanilla (P294 H1').
/// - `("close",)` → `PathItem::ClosePath`
///
/// P513: também aceita `Content::Curve(...)` como argumentos posicionais,
/// concatenando os seus segmentos ao path final.
pub fn native_curve(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let mut path_items: Vec<PathItem> = Vec::new();
    // P294: tracking de last_point para conversão q→c em "quadratic"
    // (paridade vanilla `Curve::last_point`). Arranca em (0,0) — caso
    // fronteira de quadratic sem move anterior é tratado consistentemente.
    let mut last_point: Point = Point::ZERO;

    for (i, val) in args.items.iter().enumerate() {
        if let Some(e) = segment(val) {
            curve_segments_to_path_items(&e.segments, &mut last_point, &mut path_items);
            continue;
        }

        // P803 — erro de tipo paridade vanilla: argumento que não é
        // `Content::Curve` nem tuplo legado (array com 1º elemento string)
        // → `expected content, found {type}` (vanilla medido:
        // `#curve((0pt, 0pt))` → "expected content, found array").
        let arr = match val {
            Value::Array(a)
                if matches!((a.is_empty(), a.first()), (false, Some(Value::Str(_)))) =>
            {
                a
            }
            _ => return Err(found_diags(args.span, &["content"], val)),
        };

        let kind = match &arr[0] {
            Value::Str(s) => s.as_str(),
            _ => unreachable!("guard acima garante arr[0] string"),
        };

        match kind {
            "move" => {
                if arr.len() != 2 {
                    return Err(segment_points(args.span, i, "move", 1));
                }
                let (x, y) = extract_coordinate(&arr[1])
                    .ok_or_else(|| segment_point(args.span, i, "move", "point"))?;
                let target = Point { x: Pt(x), y: Pt(y) };
                path_items.push(PathItem::MoveTo(target));
                last_point = target;
            }
            "line" => {
                if arr.len() != 2 {
                    return Err(segment_points(args.span, i, "line", 1));
                }
                let (x, y) = extract_coordinate(&arr[1])
                    .ok_or_else(|| segment_point(args.span, i, "line", "point"))?;
                let target = Point { x: Pt(x), y: Pt(y) };
                path_items.push(PathItem::LineTo(target));
                last_point = target;
            }
            "cubic" => {
                if arr.len() != 4 {
                    return Err(segment_points(args.span, i, "cubic", 3));
                }
                let (c1x, c1y) = extract_coordinate(&arr[1]).ok_or_else(|| {
                    segment_point(args.span, i, "cubic", "control-start")
                })?;
                let (c2x, c2y) = extract_coordinate(&arr[2])
                    .ok_or_else(|| segment_point(args.span, i, "cubic", "control-end"))?;
                let (ex, ey) = extract_coordinate(&arr[3])
                    .ok_or_else(|| segment_point(args.span, i, "cubic", "end"))?;
                let end = Point { x: Pt(ex), y: Pt(ey) };
                path_items.push(PathItem::CubicTo(
                    Point { x: Pt(c1x), y: Pt(c1y) },
                    Point { x: Pt(c2x), y: Pt(c2y) },
                    end,
                ));
                last_point = end;
            }
            "close" => {
                // O tuple legado P293 representa apenas `ClosePath`; o
                // default Smooth de P1226 pertence a `curve.close()`.
                close_path(&mut path_items, &mut last_point, CloseMode::Straight);
            }
            // P294 H1' (descoberta empírica A.0.0 N=2): paridade vanilla
            // — converte quadratic→cubic em construct-time, sem variant
            // novo. Fórmula `control_q2c(p, c) = (p + 2c) / 3` aplicada a
            // start e end (`lab/.../typst-layout/src/shapes.rs:215-220`).
            "quadratic" => {
                if arr.len() != 3 {
                    return Err(segment_points(args.span, i, "quadratic", 2));
                }
                let (qx, qy) = extract_coordinate(&arr[1])
                    .ok_or_else(|| segment_point(args.span, i, "quadratic", "control"))?;
                let (ex, ey) = extract_coordinate(&arr[2])
                    .ok_or_else(|| segment_point(args.span, i, "quadratic", "end"))?;
                let p0x = last_point.x.0;
                let p0y = last_point.y.0;
                let c1x = (p0x + 2.0 * qx) / 3.0;
                let c1y = (p0y + 2.0 * qy) / 3.0;
                let c2x = (ex + 2.0 * qx) / 3.0;
                let c2y = (ey + 2.0 * qy) / 3.0;
                let end = Point { x: Pt(ex), y: Pt(ey) };
                path_items.push(PathItem::CubicTo(
                    Point { x: Pt(c1x), y: Pt(c1y) },
                    Point { x: Pt(c2x), y: Pt(c2y) },
                    end,
                ));
                last_point = end;
            }
            other => {
                return Err(key_diags(
                    args.span,
                    MessageKey::CurveUnknownSegmentKind,
                    vec![MessageArg::Name(other.to_string())],
                ));
            }
        }
    }

    if path_items.is_empty() {
        return Err(key_diags(args.span, MessageKey::CurveNeedsSegment, vec![]));
    }

    let (fill, fill_rule, stroke) =
        super::paint::path_paint(&args.named, "curve", &|_| args.span)?;

    // P277 — `path_bbox` analítica reusada sem alteração.
    let (_, _, max_x, max_y) = crate::entities::geometry::path_bbox(&path_items);
    if !max_x.is_finite() || !max_y.is_finite() {
        return Err(key_diags(args.span, MessageKey::CurveInfiniteSize, vec![]));
    }
    // ref: lab/typst-original/crates/typst-layout/src/shapes.rs:186-271
    // The language measures a curve from the origin: its size is the largest
    // point, never negative, even when the curve has a single point.
    let width = Some(Box::new(Value::Float(max_x.max(0.0))));
    let height = Some(Box::new(Value::Float(max_y.max(0.0))));

    Ok(Value::Content(Content::Shape(Arc::new(ShapeElem {
        origin: crate::entities::elements::shape::ShapeOrigin::Curve,
        rect_radius: None,
        rect_stroke: None,
        relative_line: None,
        kind: ShapeKind::Path(path_items),
        width,
        height,
        fill,
        stroke,
        fill_rule,
        extra: crate::entities::elements::shape::ShapeExtra {
            named: Some(Arc::new(args.named.clone())),
            items: Some(Arc::new(args.items.clone())),
            ..Default::default()
        },
    }))))
}

/// Crystalline-only: a legacy tuple segment with the wrong number of points.
fn segment_points(
    span: Span,
    index: usize,
    kind: &str,
    points: i64,
) -> Vec<SourceDiagnostic> {
    key_diags(
        span,
        MessageKey::CurveSegmentPoints,
        vec![
            MessageArg::Int(index as i64),
            MessageArg::Name(kind.to_string()),
            MessageArg::Int(points),
        ],
    )
}

/// Crystalline-only: a legacy tuple segment with a point that is not a
/// coordinate.
fn segment_point(
    span: Span,
    index: usize,
    kind: &str,
    point: &str,
) -> Vec<SourceDiagnostic> {
    key_diags(
        span,
        MessageKey::CurveSegmentPoint,
        vec![
            MessageArg::Int(index as i64),
            MessageArg::Name(kind.to_string()),
            MessageArg::Name(point.to_string()),
        ],
    )
}

/// `curve.move(point)` → `Content::Curve` com segmento `Move`.
pub fn native_curve_move(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if args.items.is_empty() {
        return Err(missing_arg_diags(Span::detached(), "start"));
    }
    let p = extract_curve_point(&args.items[0], "curve.move", "point")?;
    Ok(Value::Content(Content::curve_move(p.x, p.y)))
}

/// `curve.line(point)` → `Content::Curve` com segmento `Line`.
pub fn native_curve_line(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if args.items.is_empty() {
        return Err(missing_arg_diags(Span::detached(), "end"));
    }
    let p = extract_curve_point(&args.items[0], "curve.line", "point")?;
    Ok(Value::Content(Content::curve_line(p.x, p.y)))
}

/// `curve.cubic(c1, c2, end)` → `Content::Curve` com segmento `Cubic`.
pub fn native_curve_cubic(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if args.items.len() != 3 {
        return Err(crate::compiler::stdlib::arity_diags(
            Span::detached(),
            args.items.len(),
            &["control-start", "control-end", "end"],
        ));
    }
    let e = extract_curve_point(&args.items[2], "curve.cubic", "end")?;
    let start = derived_control(&args.items[0]);
    let c2 = match &args.items[1] {
        Value::None => None,
        other => Some(extract_curve_point(other, "curve.cubic", "control2")?),
    };
    if let (None, Some(c2)) = (start, &c2) {
        let c1 = extract_curve_point(&args.items[0], "curve.cubic", "control1")?;
        return Ok(Value::Content(Content::curve_cubic(
            c1.x, c1.y, c2.x, c2.y, e.x, e.y,
        )));
    }
    let start = match start {
        Some(start) => start,
        None => {
            let c1 = extract_curve_point(&args.items[0], "curve.cubic", "control1")?;
            return Ok(Value::Content(Content::Curve(Arc::new(CurveElem {
                segments: vec![CurveSegment::Cubic(c1, e.clone(), e)],
            }))));
        }
    };
    Ok(Value::Content(Content::Curve(Arc::new(CurveElem {
        segments: vec![CurveSegment::CubicDerived(start, c2, e)],
    }))))
}

/// `curve.quad(control, end)` → `Content::Curve` com segmento `Quad`.
pub fn native_curve_quad(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if args.items.len() != 2 {
        return Err(crate::compiler::stdlib::arity_diags(
            Span::detached(),
            args.items.len(),
            &["control", "end"],
        ));
    }
    let e = extract_curve_point(&args.items[1], "curve.quad", "end")?;
    let Some(control) = derived_control(&args.items[0]) else {
        let c = extract_curve_point(&args.items[0], "curve.quad", "control")?;
        return Ok(Value::Content(Content::curve_quad(c.x, c.y, e.x, e.y)));
    };
    Ok(Value::Content(Content::Curve(Arc::new(CurveElem {
        segments: vec![CurveSegment::QuadDerived(control, e)],
    }))))
}

/// The control `auto` (mirrored) or `none` (omitted) stands for.
fn derived_control(value: &Value) -> Option<CurveControl> {
    if matches!(value, Value::Auto) {
        Some(CurveControl::Mirror)
    } else if matches!(value, Value::None) {
        Some(CurveControl::Omitted)
    } else {
        None
    }
}

/// `curve.close()` → `Content::Curve` com segmento `Close`.
pub fn native_curve_close(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if !args.items.is_empty() {
        return Err(unexpected_arg_diags(Span::detached()));
    }
    let mode = match args.named.get("mode") {
        None => CloseMode::Smooth,
        Some(Value::Str(value)) if value.as_str() == "smooth" => CloseMode::Smooth,
        Some(Value::Str(value)) if value.as_str() == "straight" => CloseMode::Straight,
        Some(Value::Str(_)) => {
            return Err(key_diags(
                args.span,
                MessageKey::Expected,
                vec![MessageArg::Types(vec!["\"smooth\"".into(), "\"straight\"".into()])],
            ));
        }
        Some(other) => {
            return Err(found_diags(args.span, &["\"smooth\"", "\"straight\""], other));
        }
    };
    Ok(Value::Content(Content::curve_close(mode)))
}

#[cfg(test)]
mod tests {
    use super::super::atomization_test_support::call;
    use super::*;

    #[test]
    fn curve_rejects_an_infinite_size() {
        let point = Value::Array(vec![
            Value::Length(crate::entities::layout_types::Length::pt(0.0)),
            Value::Length(crate::entities::layout_types::Length::pt(f64::INFINITY)),
        ]);
        let segment = call(native_curve_line, Args::positional(vec![point])).unwrap();
        let error = call(native_curve, Args::positional(vec![segment])).unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&error[0]),
            "CurveInfiniteSize"
        );
    }

    #[test]
    fn preserves_shape_behavior() {
        let point = Value::Array(vec![Value::Int(1), Value::Int(2)]);
        assert!(matches!(
            call(native_curve_move, Args::positional(vec![point])).unwrap(),
            Value::Content(Content::Curve(_))
        ));
    }
}

#[cfg(test)]
mod value_cast_parity_tests {
    use crate::entities::value::Value;

    #[derive(Default)]
    struct TestWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
    }
    impl crate::contracts::world::World for TestWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> crate::entities::file_id::FileId {
            crate::entities::file_id::FileId::from_raw(
                std::num::NonZeroU16::new(1).unwrap(),
            )
        }
        fn source(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn file(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::world_types::Bytes>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<crate::entities::world_types::Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<crate::entities::world_types::Datetime> {
            None
        }
    }

    fn evaluate(expression: &str) -> Value {
        crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
            .0
            .unwrap_or_else(|errors| panic!("{expression}: {errors:?}"))
    }

    fn holds(expression: &str) {
        assert_eq!(evaluate(expression), Value::Bool(true), "{expression}");
    }

    #[test]
    fn curve_controls_accept_auto_none_and_ratio_points() {
        holds("type(curve(curve.move((0pt, 0pt)), curve.cubic(none, (10pt, 10pt), (20pt, 0pt)), curve.cubic(auto, (30pt, 10pt), (40pt, 0pt)))) == content");
        holds("type(curve(curve.move((0%, 0pt)), curve.quad(auto, (10pt, 10pt)), curve.quad(none, (20pt, 0pt)))) == content");
        holds("type(curve.cubic(auto, none, (1pt, 1pt))) == content");
    }
}

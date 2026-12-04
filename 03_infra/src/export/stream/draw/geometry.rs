//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/export/stream/draw/geometry.md
//! @prompt-hash a2eab68a
//! @layer L3
//! @updated 2026-12-04

use super::super::{
    emit_fill_paint, emit_rounded_rect_ops, emit_stroke_paint, line_cap_prefix,
    line_rg_prefix, paint_effective_bbox, pdf_defaults, PageContext,
};
use typst_core::entities::frame_paint::{FramePaint, FrameStroke};
use typst_core::entities::geometry::{LineCap, PathItem, ShapeKind};
use typst_core::entities::layout_types::{FrameItem, Point, Pt, Rect};
use typst_core::entities::paint::Paint;

/// Strokes a Line item at page coordinates.
pub(super) fn top_line(
    ops: &mut String,
    start: &Point,
    end: &Point,
    thickness: f64,
    color: &Option<Paint>,
    cap: LineCap,
    page_height: f64,
) {
    let x1 = start.x.val();
    let y1 = page_height - start.y.val();
    let x2 = end.x.val();
    let y2 = page_height - end.y.val();
    let rg = line_rg_prefix(color);
    let cap = line_cap_prefix(cap);
    ops.push_str(&format!(
        "q {}{:.3} w {}{:.5} {:.5} m {:.5} {:.5} l S Q\n",
        rg, thickness, cap, x1, y1, x2, y2
    ));
}

/// Strokes a Line item in group-local space.
pub(super) fn local_line(
    ops: &mut String,
    start: &Point,
    end: &Point,
    thickness: f64,
    color: &Option<Paint>,
    cap: LineCap,
) {
    let rg = line_rg_prefix(color);
    let cap = line_cap_prefix(cap);
    ops.push_str(&format!(
        "q {}{:.3} w {}{:.1} {:.1} m {:.1} {:.1} l S Q\n",
        rg, thickness, cap, start.x.0, start.y.0, end.x.0, end.y.0
    ));
}

/// Paints a Shape item at page coordinates inside its own q/Q scope.
pub(super) fn top_shape(
    ops: &mut String,
    item: &FrameItem,
    page_height: f64,
    ctx: &PageContext,
) {
    let FrameItem::Shape {
        pos,
        kind,
        width,
        height,
        fill,
        stroke,
        parent_bbox_at_emit,
        ..
    } = item
    else {
        unreachable!()
    };
    let pdf_y = page_height - pos.y.val() - height;

    ops.push_str("q\n");

    if let Some(c) = fill {
        emit_fill_paint(
            ops,
            item,
            c,
            paint_effective_bbox(c, *pos, *width, *height, *parent_bbox_at_emit),
            ctx,
        );
    }

    if let Some(s) = stroke {
        emit_shape_stroke_style(ops, s);
        emit_stroke_paint(
            ops,
            item,
            &s.paint,
            s.thickness,
            paint_effective_bbox(&s.paint, *pos, *width, *height, *parent_bbox_at_emit),
            ctx,
        );
    }

    match kind {
        ShapeKind::Rect => {
            ops.push_str(&format!(
                "{:.2} {:.2} {:.2} {:.2} re\n",
                pos.x.val(),
                pdf_y,
                width,
                height
            ));
        }
        ShapeKind::RoundedRect { radii } => {
            emit_rounded_rect_ops(ops, pos.x.val(), pdf_y, *width, *height, radii);
        }
        ShapeKind::Ellipse => {
            let cx = pos.x.val() + width / 2.0;
            let cy = pdf_y + height / 2.0;
            let rx = width / 2.0;
            let ry = height / 2.0;
            let ox = rx * pdf_defaults::BEZIER_CIRCLE_KAPPA;
            let oy = ry * pdf_defaults::BEZIER_CIRCLE_KAPPA;
            ops.push_str(&format!("{:.3} {:.3} m\n", cx, cy + ry));
            ops.push_str(&format!(
                "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c\n",
                cx + ox,
                cy + ry,
                cx + rx,
                cy + oy,
                cx + rx,
                cy
            ));
            ops.push_str(&format!(
                "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c\n",
                cx + rx,
                cy - oy,
                cx + ox,
                cy - ry,
                cx,
                cy - ry
            ));
            ops.push_str(&format!(
                "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c\n",
                cx - ox,
                cy - ry,
                cx - rx,
                cy - oy,
                cx - rx,
                cy
            ));
            ops.push_str(&format!(
                "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c\n",
                cx - rx,
                cy + oy,
                cx - ox,
                cy + ry,
                cx,
                cy + ry
            ));
        }
        ShapeKind::Line { dx, dy } => {
            emit_shape_line(ops, *pos, *width, *height, (*dx, *dy), Some(page_height));
        }
        ShapeKind::Path(items) => {
            if !emit_straight_path(
                ops,
                *pos,
                items,
                fill.as_ref(),
                stroke.as_ref(),
                Some(page_height),
            ) {
                for item in items {
                    match item {
                        PathItem::MoveTo(p) => ops.push_str(&format!(
                            "{:.2} {:.2} m\n",
                            pos.x.val() + p.x.0,
                            page_height - (pos.y.val() + p.y.0),
                        )),
                        PathItem::LineTo(p) => ops.push_str(&format!(
                            "{:.2} {:.2} l\n",
                            pos.x.val() + p.x.0,
                            page_height - (pos.y.val() + p.y.0),
                        )),
                        PathItem::CubicTo(p1, p2, p3) => ops.push_str(&format!(
                            "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n",
                            pos.x.val() + p1.x.0,
                            page_height - (pos.y.val() + p1.y.0),
                            pos.x.val() + p2.x.0,
                            page_height - (pos.y.val() + p2.y.0),
                            pos.x.val() + p3.x.0,
                            page_height - (pos.y.val() + p3.y.0),
                        )),
                        PathItem::ClosePath => ops.push_str("h\n"),
                    }
                }
            }
        }
    }

    match (fill.is_some(), stroke.is_some()) {
        (true, true) => ops.push_str("B\n"),
        (true, false) => ops.push_str("f\n"),
        (false, true) => ops.push_str("S\n"),
        (false, false) => ops.push_str("n\n"),
    }

    ops.push_str("Q\n");
}

/// Paints a Shape item in group-local space inside its own q/Q scope.
pub(super) fn local_shape(
    ops: &mut String,
    item: &FrameItem,
    parent_bbox_override: Option<Rect>,
    ctx: &PageContext,
) {
    let FrameItem::Shape {
        pos,
        kind,
        width,
        height,
        fill,
        stroke,
        parent_bbox_at_emit,
        ..
    } = item
    else {
        unreachable!()
    };
    let local_y = pos.y.0;
    ops.push_str("q\n");
    if let Some(c) = fill {
        let parent = parent_bbox_at_emit.or(parent_bbox_override);
        let effective_bbox = paint_effective_bbox(c, *pos, *width, *height, parent);
        emit_fill_paint(ops, item, c, effective_bbox, ctx);
    }
    if let Some(s) = stroke {
        let parent = parent_bbox_at_emit.or(parent_bbox_override);
        let effective_bbox =
            paint_effective_bbox(&s.paint, *pos, *width, *height, parent);
        emit_shape_stroke_style(ops, s);
        emit_stroke_paint(ops, item, &s.paint, s.thickness, effective_bbox, ctx);
    }
    match kind {
        ShapeKind::Rect => {
            ops.push_str(&format!(
                "{:.2} {:.2} {:.2} {:.2} re\n",
                pos.x.0, local_y, width, height
            ));
        }
        ShapeKind::RoundedRect { radii } => {
            emit_rounded_rect_ops(&mut *ops, pos.x.0, local_y, *width, *height, radii);
        }
        ShapeKind::Ellipse => {
            let cx = pos.x.0 + width / 2.0;
            let cy = local_y + height / 2.0;
            let rx = width / 2.0;
            let ry = height / 2.0;
            let ox = rx * pdf_defaults::BEZIER_CIRCLE_KAPPA;
            let oy = ry * pdf_defaults::BEZIER_CIRCLE_KAPPA;
            ops.push_str(&format!("{:.3} {:.3} m\n", cx, cy + ry));
            ops.push_str(&format!(
                "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c\n",
                cx + ox,
                cy + ry,
                cx + rx,
                cy + oy,
                cx + rx,
                cy
            ));
            ops.push_str(&format!(
                "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c\n",
                cx + rx,
                cy - oy,
                cx + ox,
                cy - ry,
                cx,
                cy - ry
            ));
            ops.push_str(&format!(
                "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c\n",
                cx - ox,
                cy - ry,
                cx - rx,
                cy - oy,
                cx - rx,
                cy
            ));
            ops.push_str(&format!(
                "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c\n",
                cx - rx,
                cy + oy,
                cx - ox,
                cy + ry,
                cx,
                cy + ry
            ));
        }
        ShapeKind::Line { dx, dy } => {
            emit_shape_line(ops, *pos, *width, *height, (*dx, *dy), None);
        }
        ShapeKind::Path(items) => {
            if !emit_straight_path(ops, *pos, items, fill.as_ref(), stroke.as_ref(), None)
            {
                for item in items {
                    match item {
                        PathItem::MoveTo(p) => ops.push_str(&format!(
                            "{:.2} {:.2} m\n",
                            pos.x.0 + p.x.0,
                            local_y + p.y.0,
                        )),
                        PathItem::LineTo(p) => ops.push_str(&format!(
                            "{:.2} {:.2} l\n",
                            pos.x.0 + p.x.0,
                            local_y + p.y.0,
                        )),
                        PathItem::CubicTo(p1, p2, p3) => ops.push_str(&format!(
                            "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c\n",
                            pos.x.0 + p1.x.0,
                            local_y + p1.y.0,
                            pos.x.0 + p2.x.0,
                            local_y + p2.y.0,
                            pos.x.0 + p3.x.0,
                            local_y + p3.y.0,
                        )),
                        PathItem::ClosePath => ops.push_str("h\n"),
                    }
                }
            }
        }
    }
    match (fill.is_some(), stroke.is_some()) {
        (true, true) => ops.push_str("B\n"),
        (true, false) => ops.push_str("f\n"),
        (false, true) => ops.push_str("S\n"),
        (false, false) => ops.push_str("n\n"),
    }
    ops.push_str("Q\n");
}

/// Establish the line's own Y-down space inside its existing graphics scope.
fn emit_shape_line(
    ops: &mut String,
    pos: Point,
    width: f64,
    height: f64,
    direction: (f64, f64),
    page_height: Option<f64>,
) {
    let sx = pos.x.0 + if direction.0 < 0.0 { width } else { 0.0 };
    let sy = pos.y.0 + if direction.1 < 0.0 { height } else { 0.0 };
    let dx = if direction.0 < 0.0 { -width } else { width };
    let dy = if direction.1 < 0.0 { -height } else { height };
    emit_positioned_line(ops, Point { x: Pt(sx), y: Pt(sy) }, (dx, dy), page_height);
}

fn emit_positioned_line(
    ops: &mut String,
    start: Point,
    delta: (f64, f64),
    page_height: Option<f64>,
) {
    let (flip, y) = match page_height {
        Some(height) => (-1, height - start.y.0),
        None => (1, start.y.0),
    };
    let (x, dx, dy) = (start.x.0, delta.0, delta.1);
    ops.push_str(&format!("1 0 0 {flip} {x:.5} {y:.5} cm\n0 0 m\n{dx:.5} {dy:.5} l\n"));
}

fn emit_straight_path(
    ops: &mut String,
    pos: Point,
    items: &[PathItem],
    fill: Option<&FramePaint>,
    stroke: Option<&FrameStroke>,
    page_height: Option<f64>,
) -> bool {
    if fill
        .into_iter()
        .chain(stroke.map(|s| &s.paint))
        .any(|p| matches!(p, FramePaint::Tiling(_)))
    {
        return false;
    }
    let [PathItem::MoveTo(start), PathItem::LineTo(end)] = items else {
        return false;
    };
    emit_positioned_line(
        ops,
        Point {
            x: Pt(pos.x.0 + start.x.0),
            y: Pt(pos.y.0 + start.y.0),
        },
        (end.x.0 - start.x.0, end.y.0 - start.y.0),
        page_height,
    );
    true
}

fn emit_shape_stroke_style(ops: &mut String, stroke: &FrameStroke) {
    use typst_core::entities::geometry::{DashLength, LineJoin};
    ops.push_str(line_cap_prefix(stroke.cap));
    match stroke.join {
        LineJoin::Miter => {}
        LineJoin::Round => ops.push_str("1 j\n"),
        LineJoin::Bevel => ops.push_str("2 j\n"),
    }
    if stroke.miter_limit != 4.0 {
        ops.push_str(&format!("{:.5} M\n", stroke.miter_limit));
    }
    if let Some(dash) = &stroke.dash {
        let lengths = dash
            .array
            .iter()
            .map(|v| match v {
                DashLength::Length(v) => *v,
                DashLength::LineWidth => stroke.thickness,
            })
            .map(|v| format!("{v:.5}"))
            .collect::<Vec<_>>()
            .join(" ");
        ops.push_str(&format!("[{lengths}] {:.5} d\n", dash.phase));
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::StreamMode;
    use super::super::tests::observed_geometry;
    use super::super::{draw_item_local, draw_item_top};
    use super::*;

    #[test]
    fn r5_shape_line_endpoints_keep_fractional_geometry_and_local_direction() {
        use typst_core::entities::geometry::ShapeKind;
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            let images = std::collections::HashMap::new();
            let patterns = std::collections::HashMap::new();
            let ctx = PageContext::type1(&images, &[], &patterns, &[], mode);
            for dx in [-13.12345f64, 13.12345] {
                for dy in [-7.67891f64, 7.67891] {
                    let item = FrameItem::Shape {
                        pos: Point { x: Pt(19.12345), y: Pt(23.54321) },
                        kind: ShapeKind::Line { dx, dy },
                        width: dx.abs(),
                        height: dy.abs(),
                        fill: None,
                        stroke: None,
                        fill_rule: Default::default(),
                        parent_bbox_at_emit: None,
                    };
                    let sx = 19.12345 + if dx < 0.0 { dx.abs() } else { 0.0 };
                    let sy = 23.54321 + if dy < 0.0 { dy.abs() } else { 0.0 };
                    for local in [false, true] {
                        let stream = if local {
                            let mut ops = String::new();
                            draw_item_local(&mut ops, &item, None, &ctx);
                            ops
                        } else {
                            draw_item_top(String::new(), &item, 200.0, &ctx)
                        };
                        let expected = if local {
                            [[sx, sy], [sx + dx, sy + dy]]
                        } else {
                            [[sx, 200.0 - sy], [sx + dx, 200.0 - sy - dy]]
                        };
                        let observed = observed_geometry(&stream);
                        assert_eq!(observed.points.len(), 2);
                        for ((point, _), expected) in observed.points.iter().zip(expected)
                        {
                            for axis in 0..2 {
                                assert!((point[axis] - expected[axis]).abs() < 0.000011,
                                    "endpoint moved: {point:?} versus {expected:?}; local={local}: {stream}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn r5_straight_path_keeps_its_start_and_fractional_signed_endpoint() {
        use typst_core::entities::geometry::{PathItem, ShapeKind};
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            let images = std::collections::HashMap::new();
            let patterns = std::collections::HashMap::new();
            let ctx = PageContext::type1(&images, &[], &patterns, &[], mode);
            for sign in [-1.0, 1.0] {
                let item = FrameItem::Shape {
                    pos: Point { x: Pt(19.12345), y: Pt(23.54321) },
                    kind: ShapeKind::Path(vec![
                        PathItem::MoveTo(Point { x: Pt(2.34567), y: Pt(3.45678) }),
                        PathItem::LineTo(Point {
                            x: Pt(13.12345 * sign),
                            y: Pt(7.67891 * sign),
                        }),
                    ]),
                    width: 40.0,
                    height: 40.0,
                    fill: None,
                    stroke: None,
                    fill_rule: Default::default(),
                    parent_bbox_at_emit: None,
                };
                for local in [false, true] {
                    let stream = if local {
                        let mut s = String::new();
                        draw_item_local(&mut s, &item, None, &ctx);
                        s
                    } else {
                        draw_item_top(String::new(), &item, 200.0, &ctx)
                    };
                    let expected = [
                        [21.46912, 26.99999],
                        [19.12345 + 13.12345 * sign, 23.54321 + 7.67891 * sign],
                    ];
                    let observed = observed_geometry(&stream);
                    assert_eq!(observed.points.len(), 2);
                    for ((point, _), mut expected) in observed.points.iter().zip(expected)
                    {
                        if !local {
                            expected[1] = 200.0 - expected[1];
                        }
                        for axis in 0..2 {
                            assert!(
                                (point[axis] - expected[axis]).abs() < 0.000011,
                                "path endpoint {point:?} versus {expected:?}: {stream}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod issue8894_cap_regressions {
    use super::super::super::StreamMode;
    use super::super::{draw_item_local, draw_item_top};
    use super::*;
    use typst_core::entities::geometry::{LineCap, ShapeKind};

    #[test]
    fn issue8894_shape_keeps_cap_in_top_and_local_pdf() {
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            let images = std::collections::HashMap::new();
            let patterns = std::collections::HashMap::new();
            let ctx = PageContext::type1(&images, &[], &patterns, &[], mode);
            for (cap, expected) in
                [(LineCap::Round, 1), (LineCap::Square, 2), (LineCap::Butt, 0)]
            {
                for end in [20.0, 40.0] {
                    let shape = FrameItem::Shape {
                        pos: Point { x: Pt(60.0), y: Pt(60.0) },
                        kind: ShapeKind::Path(vec![
                            PathItem::MoveTo(Point { x: Pt(20.0), y: Pt(20.0) }),
                            PathItem::LineTo(Point { x: Pt(end), y: Pt(20.0) }),
                        ]),
                        width: end - 20.0,
                        height: 0.0,
                        fill: None,
                        stroke: Some(FrameStroke {
                            thickness: 110.0,
                            cap,
                            ..Default::default()
                        }),
                        fill_rule: Default::default(),
                        parent_bbox_at_emit: None,
                    };
                    for local in [false, true] {
                        let mut stream = String::new();
                        if local {
                            draw_item_local(&mut stream, &shape, None, &ctx);
                        } else {
                            stream = draw_item_top(stream, &shape, 200.0, &ctx);
                        }
                        // PDF defaults to Butt. Interpret the explicit J state used by S.
                        let tokens: Vec<_> = stream.split_whitespace().collect();
                        let observed = tokens
                            .windows(2)
                            .filter(|pair| pair[1] == "J")
                            .map(|pair| pair[0].parse::<i32>().unwrap())
                            .next_back()
                            .unwrap_or(0);
                        assert_eq!(
                            observed, expected,
                            "cap lost; local={local}: {stream}"
                        );
                        assert!(tokens.contains(&"S"), "stroke must be painted");
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod issue8583_style_tests {
    use super::super::super::StreamMode;
    use super::super::{draw_item_local, draw_item_top};
    use super::*;
    #[test]
    fn issue8583_pdf_preserves_prepared_side_stroke_styles() {
        use typst_core::entities::geometry::{
            DashLength, DashPattern, LineJoin, ShapeKind,
        };
        let images = std::collections::HashMap::new();
        let patterns = std::collections::HashMap::new();
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            let ctx = PageContext::type1(&images, &[], &patterns, &[], mode);
            let shape = FrameItem::Shape {
                pos: Point { x: Pt(10.0), y: Pt(10.0) },
                kind: ShapeKind::Line { dx: 20.0, dy: 0.0 },
                width: 20.0,
                height: 0.0,
                fill: None,
                stroke: Some(FrameStroke {
                    thickness: 4.0,
                    join: LineJoin::Bevel,
                    miter_limit: 2.5,
                    dash: Some(DashPattern {
                        array: vec![DashLength::Length(3.0), DashLength::LineWidth],
                        phase: 2.0,
                    }),
                    ..Default::default()
                }),
                fill_rule: Default::default(),
                parent_bbox_at_emit: None,
            };
            for local in [false, true] {
                let mut ops = String::new();
                if local {
                    draw_item_local(&mut ops, &shape, None, &ctx);
                } else {
                    ops = draw_item_top(ops, &shape, 100.0, &ctx);
                }
                let tokens: Vec<_> = ops.split_whitespace().collect();
                let field = |op: &str| {
                    tokens
                        .windows(2)
                        .find(|p| p[1] == op)
                        .map(|p| p[0].parse::<f64>().unwrap())
                };
                assert_eq!(field("j"), Some(2.0), "bevel join lost: {ops}");
                assert_eq!(field("M"), Some(2.5), "miter limit lost: {ops}");
                assert_eq!(field("d"), Some(2.0), "dash phase lost: {ops}");
            }
        }
    }
}

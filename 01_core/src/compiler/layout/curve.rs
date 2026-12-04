//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/curve.md
//! @prompt-hash 69fea9a0
//! @layer L1
//! @updated 2026-06-30
//!
//! Atomização (ADR-0109, P513): o layout de `Content::Curve` move-se para o
//! arquivo da feature. Converte `CurveSegment` (com `Length`) para `PathItem`
//! absoluto e emite um `FrameItem::Shape` equivalente.

use crate::entities::elements::curve::{
    CloseMode, CurveControl, CurveElem, CurveSegment,
};
use crate::entities::frame_paint::{FramePaint as Paint, FrameStroke as Stroke};
use crate::entities::geometry::{PathItem, ShapeKind};
use crate::entities::layout_types::{Color, FrameItem, Point, Pt};

use super::{FontMetrics, ImageSizer, Layouter};

/// Converte segmentos de curva para `PathItem` absolutos, resolvendo
/// `Length` com o font-size actual.
pub(super) fn path_items_from_curve(
    segments: &[CurveSegment],
    size_pt: f64,
) -> Vec<PathItem> {
    let mut items = Vec::new();
    let mut last_point = Point::ZERO;

    for seg in segments {
        match seg {
            CurveSegment::Move(p) => {
                let target = Point {
                    x: Pt(p.x.resolve_pt(size_pt)),
                    y: Pt(p.y.resolve_pt(size_pt)),
                };
                items.push(PathItem::MoveTo(target));
                last_point = target;
            }
            CurveSegment::Line(p) => {
                let target = Point {
                    x: Pt(p.x.resolve_pt(size_pt)),
                    y: Pt(p.y.resolve_pt(size_pt)),
                };
                items.push(PathItem::LineTo(target));
                last_point = target;
            }
            CurveSegment::Cubic(c1, c2, end) => {
                let target = Point {
                    x: Pt(end.x.resolve_pt(size_pt)),
                    y: Pt(end.y.resolve_pt(size_pt)),
                };
                items.push(PathItem::CubicTo(
                    Point {
                        x: Pt(c1.x.resolve_pt(size_pt)),
                        y: Pt(c1.y.resolve_pt(size_pt)),
                    },
                    Point {
                        x: Pt(c2.x.resolve_pt(size_pt)),
                        y: Pt(c2.y.resolve_pt(size_pt)),
                    },
                    target,
                ));
                last_point = target;
            }
            CurveSegment::Quad(c, end) => {
                let p0x = last_point.x.0;
                let p0y = last_point.y.0;
                let qx = c.x.resolve_pt(size_pt);
                let qy = c.y.resolve_pt(size_pt);
                let ex = end.x.resolve_pt(size_pt);
                let ey = end.y.resolve_pt(size_pt);
                let c1x = (p0x + 2.0 * qx) / 3.0;
                let c1y = (p0y + 2.0 * qy) / 3.0;
                let c2x = (ex + 2.0 * qx) / 3.0;
                let c2y = (ey + 2.0 * qy) / 3.0;
                let target = Point { x: Pt(ex), y: Pt(ey) };
                items.push(PathItem::CubicTo(
                    Point { x: Pt(c1x), y: Pt(c1y) },
                    Point { x: Pt(c2x), y: Pt(c2y) },
                    target,
                ));
                last_point = target;
            }
            CurveSegment::CubicDerived(..) | CurveSegment::QuadDerived(..) => {
                if let Some(item) = derived_segment(seg, &items, last_point, size_pt) {
                    if let PathItem::CubicTo(_, _, end) = item {
                        last_point = end;
                    }
                    items.push(item);
                }
            }
            CurveSegment::Close(mode) => {
                if *mode == CloseMode::Smooth {
                    if let Some(move_index) =
                        items.iter().rposition(|item| matches!(item, PathItem::MoveTo(_)))
                    {
                        let start = match items[move_index] {
                            PathItem::MoveTo(point) => point,
                            _ => unreachable!(),
                        };
                        let segments = &items[move_index + 1..];
                        if !segments.is_empty() {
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
                                _ => last_point,
                            };
                            items.push(PathItem::CubicTo(
                                last_control,
                                start_control,
                                start,
                            ));
                            last_point = start;
                        }
                    }
                }
                items.push(PathItem::ClosePath);
            }
        }
    }

    items
}

/// The cubic of a segment whose controls derive from the curve so far.
pub(crate) fn derived_segment(
    segment: &CurveSegment,
    items: &[PathItem],
    last_point: Point,
    size_pt: f64,
) -> Option<PathItem> {
    let point = |p: &crate::entities::elements::curve::CurvePoint| Point {
        x: Pt(p.x.resolve_pt(size_pt)),
        y: Pt(p.y.resolve_pt(size_pt)),
    };
    let mirrored = match items.last() {
        Some(PathItem::CubicTo(_, c2, end)) => Point {
            x: Pt(2.0 * end.x.0 - c2.x.0),
            y: Pt(2.0 * end.y.0 - c2.y.0),
        },
        _ => last_point,
    };
    match segment {
        CurveSegment::CubicDerived(start, end_control, end) => {
            let end = point(end);
            let c1 = match start {
                CurveControl::Mirror => mirrored,
                CurveControl::Omitted => last_point,
            };
            let c2 = end_control.as_ref().map_or(end, point);
            Some(PathItem::CubicTo(c1, c2, end))
        }
        CurveSegment::QuadDerived(control, end) => {
            let end = point(end);
            let q = match control {
                CurveControl::Mirror => Point {
                    x: Pt(1.5 * mirrored.x.0 - 0.5 * last_point.x.0),
                    y: Pt(1.5 * mirrored.y.0 - 0.5 * last_point.y.0),
                },
                CurveControl::Omitted => end,
            };
            Some(PathItem::CubicTo(
                Point {
                    x: Pt((last_point.x.0 + 2.0 * q.x.0) / 3.0),
                    y: Pt((last_point.y.0 + 2.0 * q.y.0) / 3.0),
                },
                Point {
                    x: Pt((end.x.0 + 2.0 * q.x.0) / 3.0),
                    y: Pt((end.y.0 + 2.0 * q.y.0) / 3.0),
                },
                end,
            ))
        }
        CurveSegment::Move(_)
        | CurveSegment::Line(_)
        | CurveSegment::Cubic(..)
        | CurveSegment::Quad(..)
        | CurveSegment::Close(_) => None,
    }
}

/// Layout de `Content::Curve`: resolve segmentos, calcula bbox e emite um
/// `FrameItem::Shape` com stroke preto por omissão (sem preenchimento).
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    e: &CurveElem,
) {
    let font = layouter.style.size.val();
    let path_items = path_items_from_curve(&e.segments, font);

    let (min_x, min_y, max_x, max_y) = crate::entities::geometry::path_bbox(&path_items);
    let width = (max_x - min_x).max(0.0);
    let height = (max_y - min_y).max(0.0);

    if layouter.regions.current.cursor_y.0 + height
        > layouter.regions.current.height - layouter.page_config.margin.bottom
    {
        layouter.new_page();
    }
    layouter.flush_line();

    let pos = Point {
        x: layouter.regions.current.cursor_x,
        y: layouter.regions.current.cursor_y,
    };

    let stroke = Stroke {
        paint: Paint::Solid(Color::rgb(0, 0, 0)),
        thickness: 1.0,
        overhang: false,
        ..Stroke::default()
    };

    layouter.regions.current.current_items.push(FrameItem::Shape {
        pos,
        kind: ShapeKind::Path(path_items),
        width,
        height,
        fill: None,
        stroke: Some(stroke),
        fill_rule: Default::default(),
        parent_bbox_at_emit: layouter.parent_bbox,
    });

    layouter.regions.current.cursor_y += Pt(height);
}

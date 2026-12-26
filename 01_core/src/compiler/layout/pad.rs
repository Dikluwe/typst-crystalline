//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/pad.md
//! @prompt-hash e0770e0a
//! @layer L1
//! @updated 2026-06-18
//!
//! Atomização (ADR-0109, P376): o layout de `Pad` movido do monólito
//! `layout_content` para o arquivo da feature. Content-preserving — a lógica
//! é idêntica; só o endereço mudou. O `match` no núcleo delega numa linha.

use crate::entities::elements::block::BlockElem;
use crate::entities::elements::pad::PadElem;
use crate::entities::layout_types::Pt;

use super::{FontMetrics, ImageSizer, Layouter};

/// Layout do container `Pad` (P156C/P156L/P243/P273.9).
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    e: &PadElem,
) {
    let body = &e.body;
    let sides = &e.sides;
    // P156L: cada side é Option<Length>; None ↔ default
    // vanilla zero (resolvido aqui em vez de em native_pad).
    // **P243**: `right` agora reduz `regions.current.width`
    // efectiva durante body layout via save/restore (paridade
    // mecânica vanilla).
    let font = layouter.style.size.val();
    // A side the call leaves out takes its `set pad` declaration.
    let side = |given: Option<crate::entities::layout_types::Length>, name: &str| {
        given
            .or_else(|| {
                crate::compiler::stdlib::declared_length(
                    &layouter.chain,
                    &format!("pad.{name}"),
                )
            })
            .map_or(0.0, |l| l.resolve_pt(font))
    };
    let left = side(sides.left, "left");
    let top = side(sides.top, "top");
    let right = side(sides.right, "right");
    let bottom = side(sides.bottom, "bottom");

    let mut plain = BlockElem::plain(body.clone());
    plain.omitted = u32::MAX;
    let spaced = super::block::effective(layouter, &plain).unwrap_or(plain);
    let flow = super::block::open_spaced(layouter, &spaced);
    layouter.regions.current.cursor_y += Pt(top);

    let saved_line_start = layouter.regions.current.line_start_x;
    let saved_width = layouter.regions.current.width;
    layouter.regions.current.line_start_x = saved_line_start + Pt(left);
    layouter.regions.current.cursor_x = layouter.regions.current.line_start_x;
    // P243 — reduz width útil por `right` (clamp a ≥ 0).
    layouter.regions.current.width = (saved_width - right).max(0.0);

    // P273.9 — save/restore parent_bbox INNER (body region;
    // paralela a Block semantic). Layout duplo via
    // measure_content_constrained pre-layout (sub-padrão
    // "Layout duplo arquitectural aceite" N=1 inaugural).
    // Defaults rigorosos: popular apenas se measured w/h > 0.
    let saved_parent_bbox_p273_9 = layouter.parent_bbox;
    let pad_avail_inner = layouter.available_width();
    let (pad_body_w, pad_body_h) =
        layouter.measure_content_constrained(body, pad_avail_inner);
    if pad_body_w > 0.0 && pad_body_h > 0.0 {
        layouter.parent_bbox = Some(crate::entities::layout_types::Rect {
            x: layouter.regions.current.cursor_x,
            y: layouter.regions.current.cursor_y,
            w: Pt(pad_body_w),
            h: Pt(pad_body_h),
        });
    }

    layouter.layout_planned_child(
        crate::compiler::introspect::page_running::PlanEdge::PadBody,
        body,
    );
    layouter.flush_line();

    // P273.9 — restore parent_bbox (LIFO).
    layouter.parent_bbox = saved_parent_bbox_p273_9;

    let content_end = layouter.flow_placement_y();
    layouter.regions.current.cursor_y += Pt(bottom);
    if flow {
        super::block::close_spaced(
            layouter,
            &spaced,
            content_end.map(|end| end + bottom),
        );
    }
    layouter.regions.current.line_start_x = saved_line_start;
    layouter.regions.current.cursor_x = saved_line_start;
    // P243 — restaurar width original.
    layouter.regions.current.width = saved_width;
}

#[cfg(test)]
mod block_spacing_tests {
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::content::Content;
    use crate::entities::image_sizer::NullImageSizer;
    use crate::entities::introspector::{Introspector, TagIntrospector};
    use crate::entities::layout_types::Length;
    use crate::entities::sides::Sides;
    use crate::entities::value::Value;
    use comemo::Track;
    use std::sync::Arc;

    fn end_of_follower(middle: Content, spacing: Option<f64>) -> f64 {
        let intr = TagIntrospector::empty();
        let mut layouter = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn Introspector).track(),
        );
        if let Some(points) = spacing {
            for name in ["block.above", "block.below"] {
                layouter.chain =
                    layouter.chain.push_custom(name, Value::Length(Length::pt(points)));
            }
        }
        layouter.layout_content(&Content::Sequence(Arc::from(vec![
            Content::text("A"),
            middle,
            Content::text("C"),
        ])));
        layouter.regions.current.cursor_y.0
    }

    fn pad() -> Content {
        Content::pad(Content::text("B"), Sides::new(None, None, None, None))
    }

    fn block() -> Content {
        Content::Block(Arc::new(crate::entities::elements::block::BlockElem::plain(
            Content::text("B"),
        )))
    }

    #[test]
    fn pad_is_spaced_as_a_block() {
        assert_eq!(end_of_follower(pad(), None), end_of_follower(block(), None));
    }

    #[test]
    fn pad_with_vertical_sides_adds_only_its_sides() {
        let side = Some(Length::pt(5.0));
        let padded = Content::pad(Content::text("B"), Sides::new(None, side, None, side));
        let grown = end_of_follower(padded, None) - end_of_follower(pad(), None);
        assert!((grown - 10.0).abs() < 1e-6, "{grown}");
    }

    #[test]
    fn pad_takes_the_declared_block_spacing() {
        let tight = end_of_follower(pad(), Some(1.0));
        let wide = end_of_follower(pad(), Some(30.0));
        assert!(wide - tight > 50.0, "{tight} {wide}");
    }
}

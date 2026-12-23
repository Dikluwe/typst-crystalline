//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/linebreak.md
//! @prompt-hash ed1d7575
//! @layer L1
//! @updated 2026-10-06
//!
//! Consumer atomizado de `LinebreakElem` (ADR-0109, forma B).

use crate::entities::elements::linebreak::LinebreakElem;
use crate::entities::layout_types::{
    FrameItem, Point, Pt, SemanticKind, SemanticPlacement,
};

use super::{FontMetrics, ImageSizer, Layouter};

pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    elem: &LinebreakElem,
) {
    layouter.smartquote_context.observe_text("\n");
    if let Some(cursor) = layouter.bidi_cursor.as_mut() {
        cursor.next();
    }
    // The trailing space hangs: the line it closed is the one this break ends.
    let space_wrap_line = layouter.space_wrap_line.take();
    if space_wrap_line
        == Some((layouter.pages.len(), layouter.regions.current.cursor_y.0))
        && !super::html_frame::items_have_causal_line(
            &layouter.regions.current.current_line,
        )
    {
        return;
    }
    let empty = !super::html_frame::items_have_causal_line(
        &layouter.regions.current.current_line,
    );
    if empty {
        super::text_baseline::admit(layouter);
    }
    // A line that ends in an explicit break takes the text height even when it
    // holds only boxes.
    if empty || super::line_commit::is_box_line(&layouter.regions.current.current_line) {
        layouter.regions.current.current_line.push(FrameItem::Text {
            pos: Point {
                x: layouter.regions.current.cursor_x,
                y: layouter.baseline_y(),
            },
            text: "".into(),
            style: layouter.style.clone(),
            bidi: None,
        });
    }
    if let Some((x, y)) = layouter
        .regions
        .current
        .current_line
        .iter()
        .find(|item| !super::html_frame::is_context_marker(item))
        .map(super::helpers::item_pos)
    {
        // P1140.12 — conserva a causa do flush para o reflow bidi. O filho
        // vazio fornece baseline sem produzir texto ou desenho.
        layouter.regions.current.current_line.push(FrameItem::Semantic {
            kind: SemanticKind::ExplicitLinebreakBoundary,
            placement: SemanticPlacement::Inline,
            alt: None,
            items: vec![FrameItem::Text {
                pos: Point { x: Pt(x), y: Pt(y) },
                text: "".into(),
                style: layouter.style.clone(),
                bidi: None,
            }],
        });
    }
    // Without `justify:` in the call, `set linebreak(justify:)` applies.
    let justify = if elem.justify_explicit {
        elem.justify
    } else {
        matches!(
            layouter.chain.custom("linebreak.justify"),
            Some(crate::entities::value::Value::Bool(true))
        )
    };
    if justify {
        layouter.justify_current_line();
    }
    layouter.flush_line();
    layouter.trailing_break =
        Some((layouter.pages.len(), layouter.regions.current.cursor_y.0));
}

#[cfg(test)]
mod empty_line_tests {
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        content::Content,
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::FrameItem,
    };
    use comemo::Track;
    fn br() -> Content {
        Content::Linebreak(std::sync::Arc::new(super::LinebreakElem {
            justify: false,
            justify_explicit: false,
        }))
    }
    #[test]
    fn authored_empty_lines_reserve_the_same_advance_as_material_lines() {
        let intr = TagIntrospector::empty();
        let make = || {
            Layouter::new(
                FixedMetrics,
                NullImageSizer,
                11.0,
                (&intr as &dyn Introspector).track(),
            )
        };
        let ys = |d: crate::entities::layout_types::PagedDocument| {
            d.pages[0]
                .items
                .iter()
                .filter_map(|it| {
                    if let FrameItem::Text { pos, text, .. } = it {
                        (!text.is_empty()).then_some(pos.y.0)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };
        let mut normal = make();
        normal.layout_content(&Content::sequence(vec![
            Content::text("A"),
            br(),
            Content::text("B"),
        ]));
        let y = ys(normal.finish());
        let advance = y[1] - y[0];
        for count in [1, 2] {
            let mut l = make();
            for _ in 0..count {
                l.layout_content(&br());
            }
            l.layout_content(&Content::text("B"));
            let actual = ys(l.finish());
            assert_eq!(actual.len(), 1);
            assert!(
                (actual[0] - (y[0] + count as f64 * advance)).abs() < 1e-6,
                "count={count} actual={actual:?} material={y:?}"
            );
        }
    }

    fn page_height(parts: Vec<Content>) -> f64 {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        l.page_config.height = f64::INFINITY;
        l.regions.current.height = f64::INFINITY;
        l.layout_content(&Content::sequence(parts));
        l.finish().pages[0].height
    }

    fn inline_box(body: Content, width: Option<f64>, height: Option<f64>) -> Content {
        use crate::entities::corners::Corners;
        use crate::entities::elements::boxed::BoxedElem;
        use crate::entities::layout_types::Length;
        use crate::entities::sides::Sides;
        Content::Boxed(std::sync::Arc::new(BoxedElem {
            extra: Default::default(),
            body,
            width: width.map(Length::pt),
            width_fraction: None,
            height: height.map(Length::pt),
            inset: Sides::uniform(Length::ZERO),
            baseline: Length::ZERO,
            outset: Sides::uniform(Length::ZERO),
            radius: Corners::uniform(Length::ZERO),
            clip: false,
            fill: None,
            stroke: None,
        }))
    }

    fn close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-6, "actual={actual} expected={expected}");
    }

    #[test]
    fn a_trailing_explicit_break_opens_no_further_line() {
        let a = || Content::text("A");
        close(page_height(vec![a(), br()]), page_height(vec![a()]));
        close(page_height(vec![br()]), page_height(vec![a()]));
        close(page_height(vec![a(), br(), br()]), page_height(vec![a(), br(), a()]));
        close(
            page_height(vec![inline_box(Content::sequence(vec![a(), br()]), None, None)]),
            page_height(vec![inline_box(a(), None, None)]),
        );
        let gap = || {
            Content::VSpace(std::sync::Arc::new(
                crate::entities::elements::v_space::VSpaceElem {
                    amount: crate::entities::layout_types::Length::pt(5.0),
                    weak: false,
                    weak_explicit: false,
                },
            ))
        };
        close(page_height(vec![a(), br(), gap()]), page_height(vec![a(), gap()]));
        let par = |parts| Content::par(Content::sequence(parts));
        close(
            page_height(vec![par(vec![a(), br()]), a()]),
            page_height(vec![par(vec![a()]), a()]),
        );
    }

    #[test]
    fn a_line_of_boxes_takes_the_text_height_only_before_an_explicit_break() {
        let a = || Content::text("A");
        let wide = |height| inline_box(Content::Empty, Some(10_000.0), Some(height));
        let two_lines = page_height(vec![a(), br(), a()]);
        let advance = two_lines - page_height(vec![a()]);
        let leading = 11.0 * super::super::vanilla_defaults::PAR_LEADING;
        for height in [0.0, 3.0] {
            close(
                page_height(vec![a(), Content::Space, wide(height), Content::Space, a()]),
                two_lines + leading + height,
            );
        }
        close(page_height(vec![wide(0.0), br(), a()]), page_height(vec![a()]) + advance);
    }
}

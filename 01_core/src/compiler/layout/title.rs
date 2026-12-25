//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/title.md
//! @prompt-hash a5e5f916
//! @layer L1
//! @updated 2026-07-15
//!
//! Atomização (ADR-0109): layout de `Title` no arquivo da feature.
//! P765a — paridade com vanilla CLI 0.15.0: tamanho 1.7em, negrito.

use crate::entities::elements::block::BlockElem;
use crate::entities::elements::title::TitleElem;
use crate::entities::layout_types::{Length, TextStyle};
use crate::entities::style_chain::StyleDelta;

use super::{FontMetrics, ImageSizer, Layouter};

/// A title is a block of bold text at 1.7 times the size, 1.125em above it and
/// 0.75em below, inheriting every other text property.
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    t: &TitleElem,
) {
    const SCALE: f64 = 1.7;

    let title_size = layouter.style.size * SCALE;
    let prev = layouter.style.clone();
    let prev_chain = layouter.chain.clone();
    layouter.chain = layouter.chain.push(StyleDelta {
        size: Some(Length::pt(title_size.val())),
        ..StyleDelta::empty()
    });
    layouter.style = TextStyle { bold: true, size: title_size, ..prev.clone() };

    super::paragraph_indent::end(layouter);
    let title_indent = std::mem::replace(
        &mut layouter.paragraph_indent,
        super::paragraph_indent::State::inline(),
    );
    let mut block = BlockElem::plain(t.body.clone());
    block.above = Some(Length::em(1.125));
    block.below = Some(Length::em(0.75));
    super::block::layout_frame(layouter, &block, 0.0, |layouter, body| {
        layouter.layout_planned_child(
            crate::compiler::introspect::page_running::PlanEdge::TitleBody,
            body,
        );
        layouter.place_break_pending = false;
        layouter.place_break_items = None;
    });
    layouter.paragraph_indent = title_indent;
    layouter.style = prev;
    layouter.chain = prev_chain;
}

#[cfg(test)]
mod title_block_tests {
    use crate::entities::content::Content;
    use crate::entities::elements::block::BlockElem;
    use crate::entities::layout_types::{FrameItem, Length, PagedDocument, TextStyle};
    use std::sync::Arc;

    fn words(doc: &PagedDocument) -> Vec<(String, f64, TextStyle)> {
        super::super::tests::frame_items_recursive(&doc.pages[0].items)
            .into_iter()
            .filter_map(|item| match item {
                FrameItem::Text { text, pos, style, .. } => {
                    Some((text.to_string(), pos.y.0, style.clone()))
                }
                _ => None,
            })
            .collect()
    }

    fn baseline(doc: &PagedDocument, wanted: &str) -> f64 {
        words(doc)
            .into_iter()
            .find(|(text, ..)| text == wanted)
            .expect(wanted)
            .1
    }

    #[test]
    fn a_title_is_spaced_as_a_block() {
        let titled = super::super::layout(&Content::sequence(vec![
            Content::text("A"),
            Content::title(Content::text("T")),
            Content::text("B"),
        ]));
        let mut block = BlockElem::plain(Content::text("T"));
        block.above = Some(Length::em(1.125));
        block.below = Some(Length::em(0.75));
        let size = words(&titled)
            .into_iter()
            .find(|(text, ..)| text == "T")
            .expect("title")
            .2
            .size;
        let base = words(&titled)[0].2.size;
        assert!((size.val() - base.val() * 1.7).abs() < 1e-9);
        let above = baseline(&titled, "T") - baseline(&titled, "A");
        assert!(above > 1.125 * size.val(), "{above}");
        let below = baseline(&titled, "B") - baseline(&titled, "T");
        assert!(below > 0.75 * size.val(), "{below}");
    }

    #[test]
    fn a_title_keeps_the_text_properties_it_does_not_set() {
        let mut outer = crate::entities::style::Styles::new();
        outer.push(crate::entities::style::Style::Italic {
            value: true,
            from_emph: false,
        });
        let doc = super::super::layout(&Content::Styled(Arc::new(
            crate::entities::content::StyledContent {
                body: Content::title(Content::text("T")),
                styles: outer,
            },
        )));
        let (_, _, style) = words(&doc).remove(0);
        assert!(style.bold);
        assert!(style.italic);
    }
}

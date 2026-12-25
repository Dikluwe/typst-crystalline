//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/hide.md
//! @prompt-hash 76be2976
//! @layer L1
//! @updated 2026-09-29
//!
//! Atomização (ADR-0109, P381): o layout de `Hide` movido do monólito
//! `layout_content` para o arquivo da feature (forma B). Content-preserving.

use crate::entities::content::Content;
use crate::entities::elements::hide::HideElem;

use super::{FontMetrics, ImageSizer, Layouter};

/// Layout de `hide(...)`: executa o body para avançar o cursor, mas descarta
/// os items gerados (mantém só o avanço — per ADR-0054 graded).
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    e: &HideElem,
) {
    if is_block(&e.body) && !layouter.is_sub_frame && layouter.hidden_exterior.is_none() {
        layout_in_flow(layouter, e);
        return;
    }
    let saved_items = std::mem::take(&mut layouter.regions.current.current_items);
    let saved_dividers = std::mem::take(&mut layouter.pending_dividers);
    let saved_optical_overhang = layouter.line_optical_overhang.take();
    let saved_line = std::mem::take(&mut layouter.regions.current.current_line);
    layouter.layout_planned_child(
        crate::compiler::introspect::page_running::PlanEdge::HideBody,
        &e.body,
    );
    if !layouter.is_sub_frame && !layouter.current_page_is_empty() {
        layouter.page_has_unpainted_material = true;
    }
    layouter.regions.current.current_items = saved_items;
    layouter.pending_dividers = saved_dividers;
    layouter.regions.current.current_line = saved_line;
    layouter.line_optical_overhang = saved_optical_overhang;
    layouter.text_tracking_state.interrupt();
}

/// A hidden block occupies the flow as the visible one does: the preceding line
/// closes first and only what the body paints is dropped.
fn layout_in_flow<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    e: &HideElem,
) {
    if !layouter.regions.current.current_line.is_empty() {
        let baseline = layouter.regions.current.cursor_y;
        layouter.flush_line();
        if starts_with_shape(&e.body)
            && layouter.regions.current.cursor_y.0 > baseline.0 + 1e-6
        {
            layouter.block_chain_active = true;
            layouter.prev_line_baseline = baseline.0;
            layouter.prev_block_below_pending = 0.0;
            layouter.prev_block_equation_descent = 0.0;
        }
    }
    let saved_dividers = std::mem::take(&mut layouter.pending_dividers);
    layouter.hidden_exterior =
        Some(std::mem::take(&mut layouter.regions.current.current_items));
    layouter.layout_planned_child(
        crate::compiler::introspect::page_running::PlanEdge::HideBody,
        &e.body,
    );
    layouter.flush_line();
    let material = !layouter.current_page_is_empty();
    if let Some(exterior) = layouter.hidden_exterior.take() {
        layouter.regions.current.current_items = exterior;
    }
    layouter.pending_dividers = saved_dividers;
    layouter.page_has_unpainted_material |= material;
    layouter.text_tracking_state.interrupt();
}

fn visual(content: &Content) -> &Content {
    match content {
        Content::Styled(s) => visual(&s.body),
        Content::Source(s) => visual(&s.body),
        Content::Located(s) => visual(&s.body),
        Content::ShowRecipe(s) => visual(&s.body),
        Content::Realized(s) => visual(&s.visual),
        other => other,
    }
}

fn is_blank(content: &Content) -> bool {
    matches!(
        visual(content),
        Content::Space | Content::SpaceFromNewline | Content::Parbreak | Content::Empty
    )
}

fn is_block(content: &Content) -> bool {
    match visual(content) {
        Content::Block(_)
        | Content::Grid(_)
        | Content::Table(_)
        | Content::Shape(_)
        | Content::ListItem(_)
        | Content::EnumItem(_) => true,
        Content::Sequence(parts) => {
            let mut painted = parts.iter().filter(|part| !is_blank(part)).peekable();
            painted.peek().is_some() && painted.all(is_block)
        }
        _other => false,
    }
}

fn starts_with_shape(content: &Content) -> bool {
    match visual(content) {
        Content::Shape(_) => true,
        Content::Sequence(parts) => parts
            .iter()
            .find(|part| !is_blank(part))
            .is_some_and(starts_with_shape),
        _other => false,
    }
}

#[cfg(test)]
mod hidden_block_tests {
    use crate::entities::content::Content;
    use crate::entities::content::SetPageDelta;
    use crate::entities::elements::block::BlockElem;
    use crate::entities::layout_types::{
        FrameItem, PageDimension, PageMarginSpec, PagedDocument,
    };
    use std::sync::Arc;

    fn document(height: f64, body: Vec<Content>) -> PagedDocument {
        let mut parts = vec![Content::SetPage(Arc::new(SetPageDelta {
            width: Some(PageDimension::Length(200.0)),
            height: Some(PageDimension::Length(height)),
            margin: Some(PageMarginSpec::uniform(10.0)),
            ..SetPageDelta::default()
        }))];
        parts.extend(body);
        super::super::layout(&Content::sequence(parts))
    }

    fn texts(doc: &PagedDocument) -> Vec<(usize, String, f64)> {
        doc.pages
            .iter()
            .enumerate()
            .flat_map(|(page, frame)| {
                super::super::tests::frame_items_recursive(&frame.items)
                    .into_iter()
                    .filter_map(move |item| match item {
                        FrameItem::Text { text, pos, .. } => {
                            Some((page, text.to_string(), pos.y.0))
                        }
                        _ => None,
                    })
            })
            .collect()
    }

    fn block(words: &[&str]) -> Content {
        let mut parts = Vec::new();
        for word in words {
            parts.push(Content::text(*word));
            parts.push(Content::Parbreak);
        }
        Content::Block(Arc::new(BlockElem::plain(Content::sequence(parts))))
    }

    fn compare(height: f64, middle: Content) {
        let visible = document(
            height,
            vec![Content::text("A"), middle.clone(), Content::text("B")],
        );
        let hidden = document(
            height,
            vec![Content::text("A"), Content::hide(middle), Content::text("B")],
        );
        assert_eq!(visible.pages.len(), hidden.pages.len());
        let expected: Vec<_> = texts(&visible)
            .into_iter()
            .filter(|(_, text, _)| text == "A" || text == "B")
            .collect();
        assert_eq!(texts(&hidden), expected);
    }

    #[test]
    fn a_hidden_block_takes_the_place_of_the_visible_one() {
        compare(400.0, block(&["x"]));
    }

    #[test]
    fn a_hidden_block_crosses_pages_without_painting() {
        compare(50.0, block(&["x", "y", "z", "w"]));
    }

    #[test]
    fn a_hidden_rule_keeps_its_place() {
        let rule = Content::shape(
            crate::entities::geometry::ShapeKind::Line { dx: 180.0, dy: 0.0 },
            None,
            None,
            None,
            None,
        );
        let visible =
            document(400.0, vec![Content::text("A"), rule.clone(), Content::text("B")]);
        let hidden = document(
            400.0,
            vec![Content::text("A"), Content::hide(rule), Content::text("B")],
        );
        assert_eq!(texts(&hidden), texts(&visible));
    }
}

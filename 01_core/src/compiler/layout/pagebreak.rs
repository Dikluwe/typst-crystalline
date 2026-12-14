//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/pagebreak.md
//! @prompt-hash 27dc3031
//! @layer L1
//! @updated 2026-10-24
//!
//! Atomização (ADR-0109, P380): o layout de `Pagebreak` movido do monólito
//! `layout_content` para o arquivo da feature (forma B). Content-preserving.

use crate::entities::elements::pagebreak::PagebreakElem;

use super::{FontMetrics, ImageSizer, Layouter};

/// Break intent controls whether the newly opened page is required.
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    e: &PagebreakElem,
) {
    if layouter.in_container() {
        use crate::entities::source_result::{Message, MessageKey, SourceDiagnostic};
        layouter.report_once(
            SourceDiagnostic::error(
                layouter.current_source_span,
                Message::new(MessageKey::PagebreakInContainer, vec![]),
            )
            .with_hint(Message::new(MessageKey::TryColbreak, vec![])),
        );
        return;
    }
    let empty = page_is_empty(layouter);
    if empty && !layouter.is_sub_frame {
        let origin = crate::entities::layout_types::Point::ZERO;
        let current = &mut layouter.regions.current;
        super::position_marker::rebase_markers(&mut current.current_line, origin);
        super::position_marker::rebase_markers(&mut current.current_items, origin);
    }
    let consume_boundary = empty
        && (layouter.page_run_boundary_empty
            || (!e.weak && layouter.weak_page_successor));
    // A skipped weak break preserves an initial/strong required successor.
    let optional_successor = if e.weak && empty && !consume_boundary {
        layouter.weak_page_successor
    } else {
        e.weak
    };
    if consume_boundary {
        layouter.page_run_boundary_empty = false;
        layouter.weak_page_successor = e.weak;
    } else if !e.weak || !empty {
        if layouter.regions.current.cursor_x.0 > layouter.regions.current.line_start_x.0
            || layouter
                .regions
                .current
                .current_line
                .iter()
                .any(super::position_marker::is_marker)
        {
            layouter.flush_line();
        }
        layouter.new_page();
        layouter.weak_page_successor = e.weak;
    }
    // Skipping a weak break does not waive its physical parity requirement.
    // Without `to:` in the call, `set pagebreak(to:)` applies.
    let declared = match layouter.chain.custom("pagebreak.to") {
        Some(crate::entities::value::Value::Str(to)) if to.as_str() == "odd" => {
            Some(crate::entities::parity::Parity::Odd)
        }
        Some(crate::entities::value::Value::Str(to)) if to.as_str() == "even" => {
            Some(crate::entities::parity::Parity::Even)
        }
        _ => None,
    };
    if let Some(parity) = e.to.or(declared) {
        if !parity.matches(layouter.pages.len() + 1) {
            layouter.new_page();
            layouter.weak_page_successor = optional_successor;
        }
    }
    if !layouter.is_sub_frame {
        layouter.footnote_entry_scope = None;
    }
}

/// Deferred insertions and closed columns also carry page material.
pub(super) fn page_is_empty<M: FontMetrics, S: ImageSizer>(
    layouter: &Layouter<M, S>,
) -> bool {
    !layouter.page_has_unpainted_material
        && layouter.current_page_is_empty()
        && !layouter
            .column_page_items
            .iter()
            .any(|items| super::html_frame::items_have_material(items))
        && layouter.floats_pending.is_empty()
        && layouter.pending_footnote_bodies.is_empty()
        && layouter.pending_cell_tails.is_empty()
}

#[cfg(test)]
mod tag_page_tests {
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        content::Content,
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::Point,
        locator::Locator,
        value::Value,
    };
    use comemo::Track;

    #[test]
    fn tags_alone_before_a_break_belong_to_the_start_of_the_next_page() {
        for weak in [true, false] {
            let intr = TagIntrospector::empty();
            let mut l = Layouter::new(
                FixedMetrics,
                NullImageSizer,
                11.0,
                (&intr as &dyn Introspector).track(),
            );
            l.layout_content(&Content::metadata(Value::None));
            l.layout_content(&Content::pagebreak(weak, None));
            l.layout_content(&Content::text("B"));
            let doc = l.finish();
            let position =
                doc.extracted_positions.position_of(Locator::new().next()).unwrap();
            assert_eq!(position.page.get(), 1);
            assert_eq!(position.point, Point::ZERO);
        }
    }
}

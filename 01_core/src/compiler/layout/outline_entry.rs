//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/outline_entry.md
//! @prompt-hash a41eefe7
//! @layer L1
//! @updated 2026-09-26

use super::{FontMetrics, ImageSizer, Layouter};
use crate::entities::elements::outline_entry::OutlineEntryElem;

pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    e: &OutlineEntryElem,
) {
    use crate::entities::content::Content;
    use crate::entities::source_result::{
        Message, MessageArg, MessageKey, SourceDiagnostic,
    };
    if e.element_location().is_none()
        && !matches!(e.element.source_body(), Content::Located(_))
    {
        let name = e.element.elem_name();
        let error = match name {
            "heading" | "figure" | "equation" => SourceDiagnostic::error(
                layouter.current_source_span,
                Message::new(
                    MessageKey::ElementMustHaveLocation,
                    vec![MessageArg::Name(name.to_string())],
                ),
            )
            .with_hint(Message::new(MessageKey::TryShowRuleOutlineEntry, vec![])),
            _ => SourceDiagnostic::error(
                layouter.current_source_span,
                Message::new(
                    MessageKey::CannotOutline,
                    vec![MessageArg::Text(name.to_string())],
                ),
            ),
        };
        layouter.layout_errors.push(error);
        return;
    }
    if let Ok(body) = e.body() {
        layouter.layout_planned_child(
            crate::compiler::introspect::page_running::PlanEdge::OutlineEntryBody,
            &body,
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::entities::content::Content;

    #[test]
    fn atomized_outline_entry_descends_only_into_valid_body() {
        use crate::entities::elements::outline_entry::OutlineEntryElem;
        for (body, expected) in [
            (Content::heading(1, Content::text("Title")), "Title"),
            (Content::text("Invalid"), ""),
        ] {
            let content =
                Content::OutlineEntry(std::sync::Arc::new(OutlineEntryElem::realized(
                    1,
                    body,
                    Some(Content::text("Fill")),
                    true,
                    None,
                    crate::entities::location::Location::from_raw(7),
                )));
            assert_eq!(crate::compiler::layout::layout(&content).plain_text(), expected);
        }
    }

    #[test]
    fn shown_entry_without_a_location_is_refused() {
        use crate::entities::elements::outline_entry::OutlineEntryElem;
        for (element, expected) in [
            (
                Content::heading(1, Content::text("Title")),
                "ElementMustHaveLocation(heading)",
            ),
            (Content::text("Invalid"), "CannotOutline(text)"),
        ] {
            let content = Content::OutlineEntry(std::sync::Arc::new(
                OutlineEntryElem::new(1, element, None, true),
            ));
            let doc = crate::compiler::layout::layout(&content);
            assert_eq!(doc.plain_text(), "");
            let errors: Vec<_> =
                doc.layout_errors.iter().map(|error| error.described()).collect();
            assert_eq!(errors, [expected]);
        }
    }
}

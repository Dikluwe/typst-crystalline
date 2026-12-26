//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/quote.md
//! @prompt-hash f2e433b4
//! @layer L1
//! @updated 2026-06-19
//!
//! Atomização (ADR-0109, P381): o layout de `Quote` movido do monólito
//! `layout_content` para o arquivo da feature (forma B). Content-preserving.

use crate::entities::content::Content;
use crate::entities::elements::quote::QuoteElem;
use crate::entities::layout_types::Pt;

use super::{FontMetrics, ImageSizer, Layouter};

/// Layout de `quote(...)`: aspas lang-aware (se `quotes`), body, e atribuição
/// (`— ...`). Modo bloco indenta e força nova linha; inline fica em-linha.
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    e: &QuoteElem,
) {
    use crate::compiler::lang::quotes::{localize_quotes, DEFAULT_QUOTES};
    let lang = layouter.chain.lang();
    // **P1055** — paridade vanilla `lab/typst-original/crates/typst-library/src/model/quote.rs:75-95`:
    // em modo bloco, aspas inteligentes padrão são suprimidas.
    // Quotes are automatic: on outside a block; a given or declared value wins.
    let quotes = if e.given & 2 != 0 { e.quotes } else { !e.block };
    let (open, close) = if quotes {
        match &lang {
            Some(l) => localize_quotes(l),
            None => DEFAULT_QUOTES,
        }
    } else {
        ("", "")
    };
    if e.block {
        let size = layouter.style.size.0;
        let side = crate::entities::layout_types::Length::pt(size);
        let zero = crate::entities::layout_types::Length::ZERO;
        let frame = crate::entities::elements::block::BlockElem {
            body: e.body.clone(),
            width: None,
            height: None,
            inset: crate::entities::sides::Sides {
                left: side,
                top: zero,
                right: side,
                bottom: zero,
            },
            breakable: true,
            outset: crate::entities::sides::Sides::uniform(zero),
            radius: crate::entities::corners::Corners::uniform(zero),
            clip: false,
            fill: None,
            stroke: None,
            spacing: None,
            above: Some(crate::entities::layout_types::Length::pt(2.4 * size)),
            below: Some(crate::entities::layout_types::Length::pt(1.8 * size)),
            sticky: false,
            omitted: 0,
            fractions: Default::default(),
            shape: None,
        };
        super::block::layout_frame(layouter, &frame, 0.0, |layouter, _| {
            if !open.is_empty() {
                layouter.layout_content(&Content::text(open));
            }
            layouter.layout_planned_child(
                crate::compiler::introspect::page_running::PlanEdge::QuoteBody,
                &e.body,
            );
            if !close.is_empty() {
                layouter.layout_content(&Content::text(close));
            }
            if let Some(a) = &e.attribution {
                layouter.flush_line();
                // The attribution sits 0.9em below, aligned to the end.
                // ref: lab/typst-original/crates/typst-layout/src/rules.rs:376
                let leading =
                    layouter.style.size.0 * super::vanilla_defaults::PAR_LEADING;
                layouter.regions.current.cursor_y +=
                    Pt(0.9 * layouter.style.size.0 - leading);
                layouter.regions.current.cursor_x = layouter.regions.current.line_start_x;
                let saved_alignment = layouter
                    .explicit_line_alignment
                    .replace(crate::entities::layout_types::HAlign::End);
                layouter.layout_content(&Content::text("— "));
                layouter.layout_planned_child(
                    crate::compiler::introspect::page_running::PlanEdge::QuoteAttribution,
                    a,
                );
                super::parbreak::layout(layouter);
                layouter.explicit_line_alignment = saved_alignment;
            }
        });
    } else {
        if !open.is_empty() {
            layouter.layout_content(&Content::text(open));
        }
        layouter.layout_planned_child(
            crate::compiler::introspect::page_running::PlanEdge::QuoteBody,
            &e.body,
        );
        if !close.is_empty() {
            layouter.layout_content(&Content::text(close));
        }
        // Outside a block the attribution is not shown, as in the language.
        let _ = &e.attribution;
    }
}

#[cfg(test)]
mod block_frame_regressions {
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        content::Content,
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::FrameItem,
    };
    use comemo::Track;

    fn equation_x(quoted: bool) -> f64 {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn Introspector).track(),
        );
        let equation = Content::equation(Content::text("x"), true);
        l.layout_content(&if quoted {
            Content::quote(equation, None, true, false)
        } else {
            equation
        });
        l.finish()
            .pages
            .iter()
            .flat_map(|page| {
                crate::compiler::layout::tests::frame_items_recursive(&page.items)
            })
            .find_map(|item| match item {
                FrameItem::Text { pos, .. } | FrameItem::Glyph { pos, .. } => {
                    Some(pos.x.0)
                }
                _other => None,
            })
            .unwrap()
    }

    #[test]
    fn a_block_quote_shrinks_its_equation_to_its_own_width() {
        let plain = equation_x(false);
        let quoted = equation_x(true);
        assert!(quoted < plain / 2.0, "{quoted} {plain}");
    }
}

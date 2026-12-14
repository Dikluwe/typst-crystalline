//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/realize/physical_content.md
//! @prompt-hash e33b20da
//! @layer L1
//! @updated 2026-12-04

use std::sync::Arc;

use crate::entities::content::Content;

/// Only the exact immutable outer capture proves unchanged execution inputs.
/// Producer-object continuity separately permits allocation-frame retention.
pub fn same_running_capture(left: &Content, right: &Content) -> bool {
    match left {
        Content::Source(a) => {
            if let Content::Source(b) = right {
                Arc::ptr_eq(a, b)
            } else {
                false
            }
        }
        Content::ShowRecipe(a) => {
            if let Content::ShowRecipe(b) = right {
                Arc::ptr_eq(a, b)
            } else {
                false
            }
        }
        Content::Realized(a) => {
            if let Content::Realized(b) = right {
                Arc::ptr_eq(a, b)
            } else {
                false
            }
        }
        Content::Located(a) => {
            if let Content::Located(b) = right {
                Arc::ptr_eq(a, b)
            } else {
                false
            }
        }
        Content::Styled(a) => {
            if let Content::Styled(b) = right {
                Arc::ptr_eq(a, b)
            } else {
                false
            }
        }
        Content::Sequence(a) => {
            if let Content::Sequence(b) = right {
                Arc::ptr_eq(a, b)
            } else {
                false
            }
        }
        Content::SetPage(..)
        | Content::PageRun(..)
        | Content::Empty
        | Content::Text(..)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::HtmlElem(..)
        | Content::HtmlFrame(..)
        | Content::Par { .. }
        | Content::Heading(..)
        | Content::Title(..)
        | Content::Strong(..)
        | Content::Emph(..)
        | Content::Raw(..)
        | Content::ListItem(..)
        | Content::EnumItem(..)
        | Content::Link(..)
        | Content::Equation(..)
        | Content::MathSequence(..)
        | Content::Symbol(..)
        | Content::MathIdent(..)
        | Content::MathText(..)
        | Content::MathFrac(..)
        | Content::MathAttach(..)
        | Content::MathPrimes(..)
        | Content::MathRoot(..)
        | Content::MathStretch(..)
        | Content::MathDelimited(..)
        | Content::MathLr(..)
        | Content::MathMid(..)
        | Content::MathOverbrace(..)
        | Content::MathUnderbrace(..)
        | Content::MathUnderbracket(..)
        | Content::MathUnderparen(..)
        | Content::MathUndershell(..)
        | Content::MathOverbracket(..)
        | Content::MathOverparen(..)
        | Content::MathOvershell(..)
        | Content::MathAlignPoint(..)
        | Content::Linebreak(..)
        | Content::MathMatrix(..)
        | Content::MathCases(..)
        | Content::MathAccent(..)
        | Content::MathCancel(..)
        | Content::MathUnderline(..)
        | Content::MathOverline(..)
        | Content::MathVec(..)
        | Content::MathClassOverride(..)
        | Content::MathLimitsOverride(..)
        | Content::MathUnderover(..)
        | Content::MathOp(..)
        | Content::MathStyled(..)
        | Content::Label(..)
        | Content::Ref(..)
        | Content::CounterDisplay(..)
        | Content::CounterUpdate(..)
        | Content::Outline(..)
        | Content::OutlineEntry(..)
        | Content::Figure(..)
        | Content::FigureCaption(..)
        | Content::Image(..)
        | Content::Shape(..)
        | Content::Curve(..)
        | Content::Transform(..)
        | Content::Grid(..)
        | Content::GridHeader(..)
        | Content::GridFooter(..)
        | Content::GridCell(..)
        | Content::Align(..)
        | Content::Place(..)
        | Content::Flush(..)
        | Content::Divider(..)
        | Content::Terms(..)
        | Content::TermItem(..)
        | Content::Quote(..)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::SmartQuote(..)
        | Content::PdfAttach(..)
        | Content::PdfArtifact(..)
        | Content::Underline(..)
        | Content::Strike(..)
        | Content::Overline(..)
        | Content::SmallCaps { .. }
        | Content::Pad(..)
        | Content::Hide(..)
        | Content::HSpace(..)
        | Content::VSpace(..)
        | Content::Pagebreak(..)
        | Content::Colbreak(..)
        | Content::Stack(..)
        | Content::Boxed(..)
        | Content::Block(..)
        | Content::TableCell(..)
        | Content::Bibliography(..)
        | Content::Cite(..)
        | Content::Footnote(..)
        | Content::FootnoteEntry(..)
        | Content::TableHeader(..)
        | Content::TableFooter(..)
        | Content::GridHLine(..)
        | Content::GridVLine(..)
        | Content::TableHLine(..)
        | Content::TableVLine(..)
        | Content::Table(..)
        | Content::Repeat(..)
        | Content::Columns(..)
        | Content::Metadata(..)
        | Content::State(..)
        | Content::StateUpdate(..)
        | Content::StateDisplay(..)
        | Content::CounterDisplayCallback(..)
        | Content::ContextBlock(..)
        | Content::Dynamic(..) => false,
    }
}

/// Inspect reached static visual members through the existing public surface.
/// Operational templates and Realized originals are not reached body work.
/// Plain numbering declarations and Outlines of any target join the approved channel.
pub fn has_reached_physical_content(content: &Content) -> bool {
    let mut found = false;
    match content {
        Content::Source(e) => {
            found |= has_reached_physical_content(&e.body);
        }
        Content::ShowRecipe(e) => {
            found |= has_reached_physical_content(&e.body);
        }
        Content::Located(e) => {
            found |= has_reached_physical_content(&e.body);
        }
        Content::Realized(e) => {
            found |= has_reached_physical_content(&e.visual);
        }
        Content::Sequence(parts) | Content::MathSequence(parts) => {
            for child in parts.iter() {
                found |= has_reached_physical_content(child);
            }
        }
        Content::Par { body } | Content::SmallCaps { body, .. } => {
            found |= has_reached_physical_content(body)
        }
        Content::HtmlElem(e) => {
            if let crate::entities::html::HtmlBody::Content(body) = &e.body {
                found |= has_reached_physical_content(body);
            }
        }
        Content::PageRun(e) => {
            found |= matches!(
                &e.numbering,
                Some(Some(crate::entities::numbering::Numbering::Pattern(_)))
            );
            found |= has_reached_physical_content(&e.body);
        }
        Content::SetPage(e) => {
            found |= matches!(
                &e.numbering,
                Some(Some(crate::entities::numbering::Numbering::Pattern(_)))
            );
        }
        Content::HtmlFrame(e) => found |= has_reached_physical_content(&e.body),
        Content::Heading(e) => found |= has_reached_physical_content(&e.body),
        Content::Title(e) => found |= has_reached_physical_content(&e.body),
        Content::Strong(e) => found |= has_reached_physical_content(&e.body),
        Content::Emph(e) => found |= has_reached_physical_content(&e.body),
        Content::ListItem(e) => found |= has_reached_physical_content(&e.body),
        Content::EnumItem(e) => found |= has_reached_physical_content(&e.body),
        Content::Link(e) => found |= has_reached_physical_content(&e.body),
        Content::Label(e) => found |= has_reached_physical_content(&e.body),
        Content::Equation(e) => found |= has_reached_physical_content(&e.body),
        Content::MathStretch(e) => found |= has_reached_physical_content(&e.body),
        Content::MathDelimited(e) => found |= has_reached_physical_content(&e.body),
        Content::MathLr(e) => found |= has_reached_physical_content(&e.body),
        Content::MathMid(e) => found |= has_reached_physical_content(&e.body),
        Content::MathCancel(e) => found |= has_reached_physical_content(&e.body),
        Content::MathUnderline(e) => found |= has_reached_physical_content(&e.body),
        Content::MathOverline(e) => found |= has_reached_physical_content(&e.body),
        Content::MathClassOverride(e) => found |= has_reached_physical_content(&e.body),
        Content::MathLimitsOverride(e) => found |= has_reached_physical_content(&e.body),
        Content::MathStyled(e) => found |= has_reached_physical_content(&e.body),
        Content::PdfArtifact(e) => found |= has_reached_physical_content(&e.body),
        Content::Underline(e) => found |= has_reached_physical_content(&e.body),
        Content::Strike(e) => found |= has_reached_physical_content(&e.body),
        Content::Overline(e) => found |= has_reached_physical_content(&e.body),
        Content::Pad(e) => found |= has_reached_physical_content(&e.body),
        Content::Hide(e) => found |= has_reached_physical_content(&e.body),
        Content::Block(e) => found |= has_reached_physical_content(&e.body),
        Content::Boxed(e) => found |= has_reached_physical_content(&e.body),
        Content::Repeat(_) => {
            found = true;
        }
        Content::Columns(e) => found |= has_reached_physical_content(&e.body),
        Content::Transform(e) => found |= has_reached_physical_content(&e.body),
        Content::GridHeader(e) => found |= has_reached_physical_content(&e.body),
        Content::GridFooter(e) => found |= has_reached_physical_content(&e.body),
        Content::GridCell(e) => found |= has_reached_physical_content(&e.body),
        Content::TableHeader(e) => found |= has_reached_physical_content(&e.body),
        Content::TableFooter(e) => found |= has_reached_physical_content(&e.body),
        Content::Footnote(e) => found |= has_reached_physical_content(&e.body),
        Content::Align(e) => found |= has_reached_physical_content(&e.body),
        Content::Place(e) => found |= has_reached_physical_content(&e.body),
        Content::Styled(e) => found |= has_reached_physical_content(&e.body),
        Content::Figure(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.caption {
                found |= has_reached_physical_content(c);
            }
        }
        Content::FigureCaption(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.separator {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathFrac(e) => {
            found |= has_reached_physical_content(&e.num);
            found |= has_reached_physical_content(&e.den);
        }
        Content::MathAttach(e) => {
            found |= has_reached_physical_content(&e.base);
            for slot in [&e.t, &e.b, &e.tl, &e.bl, &e.tr, &e.br] {
                if let crate::entities::elements::math_attach::MathAttachSlot::Present(
                    c,
                ) = slot
                {
                    found |= has_reached_physical_content(c);
                }
            }
        }
        Content::MathRoot(e) => {
            if let Some(c) = &e.index {
                found |= has_reached_physical_content(c);
            }
            found |= has_reached_physical_content(&e.radicand);
        }
        Content::MathOverbrace(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.annotation {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathUnderbrace(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.annotation {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathUnderbracket(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.annotation {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathUnderparen(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.annotation {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathUndershell(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.annotation {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathOverbracket(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.annotation {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathOverparen(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.annotation {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathOvershell(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.annotation {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathMatrix(e) => {
            for row in &e.rows {
                for c in row {
                    found |= has_reached_physical_content(c);
                }
            }
        }
        Content::MathCases(e) => {
            for c in &e.children {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathVec(e) => {
            for c in &e.children {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathAccent(e) => found |= has_reached_physical_content(&e.base),
        Content::MathUnderover(e) => {
            found |= has_reached_physical_content(&e.base);
            for c in [&e.under, &e.over].into_iter().flatten() {
                found |= has_reached_physical_content(c);
            }
        }
        Content::MathOp(e) => found |= has_reached_physical_content(&e.text),
        Content::Terms(e) => {
            for c in &e.items {
                found |= has_reached_physical_content(c);
            }
        }
        Content::TermItem(e) => {
            found |= has_reached_physical_content(&e.term);
            found |= has_reached_physical_content(&e.description);
        }
        Content::Quote(e) => {
            found |= has_reached_physical_content(&e.body);
            if let Some(c) = &e.attribution {
                found |= has_reached_physical_content(c);
            }
        }
        Content::Stack(e) => {
            for c in e.children.iter() {
                found |= has_reached_physical_content(c);
            }
        }
        Content::Outline(e) => {
            found = true;
            if let Some(c) = &e.title {
                found |= has_reached_physical_content(c);
            }
            if let Some(c) = e.realized_body() {
                found |= has_reached_physical_content(c);
            }
        }
        Content::OutlineEntry(e) => {
            found |= has_reached_physical_content(&e.element);
            if let Some(c) = &e.fill {
                found |= has_reached_physical_content(c);
            }
            if let Some(c) = e.prefix() {
                found |= has_reached_physical_content(&c);
            }
        }
        Content::Grid(e) => {
            for c in &e.cells {
                found |= has_reached_physical_content(c);
            }
            for c in [&e.header, &e.footer].into_iter().flatten() {
                found |= has_reached_physical_content(c);
            }
        }
        Content::Table(e) => {
            if let Some(plan) = &e.resolved {
                for c in &plan.cells {
                    found |= has_reached_physical_content(c);
                }
            } else if let Some(items) = &e.items {
                for c in items {
                    found |= has_reached_physical_content(c);
                }
            } else {
                for c in &e.children {
                    found |= has_reached_physical_content(c);
                }
                for c in [&e.header, &e.footer].into_iter().flatten() {
                    found |= has_reached_physical_content(c);
                }
            }
            if let Some(c) = &e.caption {
                found |= has_reached_physical_content(c);
            }
        }
        Content::TableCell(e) => {
            if let Some(resolved) = &e.resolved {
                found |= has_reached_physical_content(&resolved.visual);
            } else if let Some(standalone) = &e.standalone {
                found |= has_reached_physical_content(&standalone.visual);
            } else {
                found |= has_reached_physical_content(&e.body);
            }
        }
        Content::Bibliography(e) => {
            if let Some(c) = &e.title {
                found |= has_reached_physical_content(c);
            }
        }
        Content::Cite(e) => {
            if let Some(c) = &e.supplement {
                found |= has_reached_physical_content(c);
            }
        }
        Content::FootnoteEntry(e) => {
            found |= has_reached_physical_content(&e.note);
            if let Some(c) = &e.separator {
                found |= has_reached_physical_content(c);
            }
        }
        Content::Document { body, title, .. } => {
            found |= has_reached_physical_content(body);
            if let Some(c) = title {
                found |= has_reached_physical_content(c);
            }
        }
        Content::Empty
        | Content::Text(..)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Raw(..)
        | Content::Symbol(..)
        | Content::MathIdent(..)
        | Content::MathText(..)
        | Content::MathPrimes(..)
        | Content::MathAlignPoint(..)
        | Content::Linebreak(..)
        | Content::Ref(..)
        | Content::CounterDisplay(..)
        | Content::CounterUpdate(..)
        | Content::Image(..)
        | Content::Shape(..)
        | Content::Curve(..)
        | Content::Flush(..)
        | Content::Divider(..)
        | Content::Asset { .. }
        | Content::SmartQuote(..)
        | Content::PdfAttach(..)
        | Content::HSpace(..)
        | Content::VSpace(..)
        | Content::Pagebreak(..)
        | Content::Colbreak(..)
        | Content::GridHLine(..)
        | Content::GridVLine(..)
        | Content::TableHLine(..)
        | Content::TableVLine(..)
        | Content::Metadata(..)
        | Content::State(..)
        | Content::StateUpdate(..)
        | Content::StateDisplay(..)
        | Content::CounterDisplayCallback(..)
        | Content::ContextBlock(..)
        | Content::Dynamic(..) => {}
    }
    found
}

pub fn has_potential(content: &Content) -> bool {
    let mut found = false;
    let _ = content.map_content(&mut |node| {
        if let Content::Located(located) = node {
            found |= has_potential(&located.body);
        }
        if let Content::SetPage(page) = node {
            found |= matches!(
                &page.header,
                Some(crate::entities::page_running::PageMarginal::Content(_))
            ) || matches!(
                &page.footer,
                Some(crate::entities::page_running::PageMarginal::Content(_))
            ) || matches!(&page.background, Some(Some(_)))
                || matches!(&page.foreground, Some(Some(_)));
        }
        if let Content::PageRun(page) = node {
            found |= matches!(
                &page.header,
                Some(crate::entities::page_running::PageMarginal::Content(_))
            ) || matches!(
                &page.footer,
                Some(crate::entities::page_running::PageMarginal::Content(_))
            ) || matches!(&page.background, Some(Some(_)))
                || matches!(&page.foreground, Some(Some(_)));
        }
        Ok(None)
    });
    found || has_reached_physical_content(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{
        content::{RealizedContent, SetPageDelta},
        elements::outline::OutlineTarget,
        func::Func,
        numbering::Numbering,
    };

    #[test]
    fn readiness_physical_eligibility_is_reached_nominal_content() {
        let heading_outline = Content::outline();
        assert!(
            has_potential(&heading_outline),
            "reached heading Outline selects the approved protocol"
        );
        let pattern = Some(Some(Numbering::Pattern("1".into())));
        let set = Content::SetPage(Arc::new(SetPageDelta {
            numbering: pattern.clone(),
            ..Default::default()
        }));
        assert!(has_potential(&set));
        assert!(has_potential(&Content::page_run(
            None,
            None,
            None,
            pattern,
            None,
            Content::text("A")
        )));
        let Content::Outline(original) = heading_outline else { unreachable!() };
        let mut figures = original.as_ref().clone();
        figures.target = OutlineTarget::Figures;
        assert!(
            has_potential(&Content::Outline(Arc::new(figures))),
            "reached figure Outline selects the approved protocol"
        );
        let opaque = Func::native("inert-eligibility-function", |_, _, _, _| {
            panic!("eligibility must not execute opaque functions")
        });
        for content in [
            Content::Realized(Arc::new(RealizedContent {
                original: Content::Outline(original),
                visual: Content::Empty,
            })),
            Content::SetPage(Arc::new(SetPageDelta {
                numbering: Some(None),
                ..Default::default()
            })),
            Content::SetPage(Arc::new(SetPageDelta {
                numbering: Some(Some(Numbering::Func(opaque))),
                ..Default::default()
            })),
            Content::Empty,
        ] {
            assert!(
                !has_potential(&content),
                "unreached or opaque work is not eligibility proof"
            );
        }
    }
}

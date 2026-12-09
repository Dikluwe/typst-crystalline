//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/realize/context_substitution.md
//! @prompt-hash dd0d6a5d
//! @layer L1
//! @updated 2026-12-04

use std::collections::HashMap;
use std::sync::Arc;

use super::context_blocks::{figure_context_supplement, source_content_root};
use crate::entities::content::Content;
use crate::entities::style_chain::StyleChain;

fn page_run_at_callback(
    content: &Content,
) -> Option<&Arc<crate::entities::elements::page_run::PageRunElem>> {
    if let Content::PageRun(page) = source_content_root(content) {
        return Some(page);
    }
    if let Content::Located(located) = source_content_root(content) {
        if let Content::PageRun(page) = source_content_root(&located.body) {
            return Some(page);
        }
    }
    None
}

fn restore_page_run_templates(
    content: &Content,
    original: &crate::entities::elements::page_run::PageRunElem,
) -> Content {
    if let Content::Source(source) = content {
        let mut source = (**source).clone();
        source.body = restore_page_run_templates(&source.body, original);
        return Content::Source(Arc::new(source));
    }
    if let Content::Located(located) = content {
        let mut located = (**located).clone();
        located.body = restore_page_run_templates(&located.body, original);
        return Content::Located(Arc::new(located));
    }
    let Content::PageRun(page) = content else {
        unreachable!(
            "the paired callback identifies a PageRun through transparent wrappers"
        )
    };
    let mut page = (**page).clone();
    page.header = original.header.clone();
    page.footer = original.footer.clone();
    page.background = original.background.clone();
    page.foreground = original.foreground.clone();
    Content::PageRun(Arc::new(page))
}

// A closed subtree has no substitution operand. Preserve its actual source owner.
fn stable_heading_substitution_body(content: &crate::entities::content::Content) -> bool {
    use crate::entities::content::Content;
    fn visit(
        content: &Content,
        depth: usize,
        nodes: &mut usize,
        payload: &mut usize,
    ) -> bool {
        if depth > 8 || *nodes >= 128 {
            return false;
        }
        *nodes += 1;
        let Some(size) = payload.checked_add(std::mem::size_of::<Content>()) else {
            return false;
        };
        if size > 16 * 1024 {
            return false;
        }
        *payload = size;
        match content {
            Content::Text(text) => {
                let Some(size) = payload.checked_add(text.len()) else {
                    return false;
                };
                if size > 16 * 1024 {
                    return false;
                }
                *payload = size;
                true
            }
            Content::Empty
            | Content::Space
            | Content::SpaceFromNewline
            | Content::Parbreak => true,
            Content::Sequence(parts) => {
                parts.iter().all(|part| visit(part, depth + 1, nodes, payload))
            }
            Content::Strong(element) => visit(&element.body, depth + 1, nodes, payload),
            Content::Emph(element) => visit(&element.body, depth + 1, nodes, payload),
            Content::Source(..)
            | Content::ShowRecipe(..)
            | Content::Realized(..)
            | Content::Located(..)
            | Content::Symbol(..)
            | Content::HtmlElem(..)
            | Content::HtmlFrame(..)
            | Content::Par { .. }
            | Content::Heading(..)
            | Content::Title(..)
            | Content::Raw(..)
            | Content::ListItem(..)
            | Content::EnumItem(..)
            | Content::Link(..)
            | Content::Equation(..)
            | Content::MathSequence(..)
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
            | Content::SetPage(..)
            | Content::PageRun(..)
            | Content::Align(..)
            | Content::Place(..)
            | Content::Flush(..)
            | Content::Styled(..)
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
    visit(content, 0, &mut 0, &mut 0)
}

pub fn substitute_context_blocks(
    content: Content,
    resolved: &HashMap<u64, Content>,
) -> Content {
    substitute_context_blocks_in_chain(content, resolved, &StyleChain::default_chain())
}

fn substitute_context_blocks_in_chain(
    content: Content,
    resolved: &HashMap<u64, Content>,
    chain: &StyleChain,
) -> Content {
    substitute_context_blocks_if_changed(&content, resolved, chain).unwrap_or(content)
}

fn substitute_context_blocks_if_changed(
    content: &Content,
    resolved: &HashMap<u64, Content>,
    chain: &StyleChain,
) -> Option<Content> {
    use crate::compiler::realize::reference_supplements::{
        map_prepared_reference_supplement, prepared_reference_supplement,
    };

    macro_rules! body {
        ($variant:ident, $elem:expr, $chain:expr) => {{
            let body =
                substitute_context_blocks_if_changed(&$elem.body, resolved, $chain)?;
            let mut elem = (**$elem).clone();
            elem.body = body;
            return Some(Content::$variant(Arc::new(elem)));
        }};
        ($variant:ident, $elem:expr) => {
            body!($variant, $elem, chain)
        };
    }
    match content {
        Content::Source(e) => body!(Source, e),
        Content::Located(e) if !matches!(e.body, Content::ContextBlock(_)) => {
            body!(Located, e)
        }
        Content::Realized(e) => {
            let visual =
                substitute_context_blocks_if_changed(&e.visual, resolved, chain)?;
            let mut elem = (**e).clone();
            elem.visual = visual;
            return Some(Content::Realized(Arc::new(elem)));
        }
        Content::ShowRecipe(e) => body!(ShowRecipe, e, &e.styles),
        Content::Styled(e) => {
            if let Some(child) = prepared_reference_supplement(content) {
                let child = substitute_context_blocks_if_changed(child, resolved, chain)?;
                if let Ok(Some(rebuilt)) =
                    map_prepared_reference_supplement(content, |_| Ok(child))
                {
                    return Some(rebuilt);
                }
            }
            body!(Styled, e, &chain.push_styles(&e.styles))
        }
        Content::Sequence(parts) | Content::MathSequence(parts) => {
            let mut output = None;
            for (index, part) in parts.iter().enumerate() {
                if let Some(replacement) =
                    substitute_context_blocks_if_changed(part, resolved, chain)
                {
                    let output = output.get_or_insert_with(|| {
                        let mut output = Vec::with_capacity(parts.len());
                        output.extend_from_slice(&parts[..index]);
                        output
                    });
                    output.push(replacement);
                } else if let Some(output) = &mut output {
                    output.push(part.clone());
                }
            }
            let output = output?.into();
            return Some(if matches!(content, Content::Sequence(_)) {
                Content::Sequence(output)
            } else {
                Content::MathSequence(output)
            });
        }
        Content::Figure(e) => {
            let body = substitute_context_blocks_if_changed(&e.body, resolved, chain);
            let caption = e.caption.as_ref().and_then(|caption| {
                substitute_context_blocks_if_changed(caption, resolved, chain)
            });
            let supplement = figure_context_supplement(e, chain).map(|supplement| {
                substitute_context_blocks_in_chain(supplement.clone(), resolved, chain)
            });
            if body.is_none() && caption.is_none() && supplement.is_none() {
                return None;
            }
            let mut elem = (**e).clone();
            if let Some(body) = body {
                elem.body = body;
            }
            if let Some(caption) = caption {
                elem.caption = Some(caption);
            }
            if let Some(supplement) = supplement {
                elem.resolved_supplement = Some(Some(supplement));
            }
            return Some(Content::Figure(Arc::new(elem)));
        }
        Content::Strong(e) => body!(Strong, e),
        Content::Emph(e) => body!(Emph, e),
        Content::Block(e) => body!(Block, e),
        Content::Boxed(e) => body!(Boxed, e),
        Content::Heading(e) => {
            if stable_heading_substitution_body(&e.body) {
                return None;
            }
            let mut elem = (**e).clone();
            elem.body = substitute_context_blocks_in_chain(elem.body, resolved, chain);
            return Some(Content::Heading(Arc::new(elem)));
        }
        Content::Title(e) => body!(Title, e),
        Content::ListItem(e) => body!(ListItem, e),
        Content::EnumItem(e) => body!(EnumItem, e),
        Content::Link(e) => body!(Link, e),
        Content::Columns(e) => body!(Columns, e),
        Content::Align(e) => body!(Align, e),
        Content::Place(e) => body!(Place, e),
        Content::Repeat(e) => body!(Repeat, e),
        Content::Transform(e) => body!(Transform, e),
        Content::Label(e) => body!(Label, e),
        Content::Par { body } => {
            let body = substitute_context_blocks_if_changed(body, resolved, chain)?;
            return Some(Content::Par { body: Box::new(body) });
        }
        Content::SmallCaps { body, all } => {
            let body = substitute_context_blocks_if_changed(body, resolved, chain)?;
            return Some(Content::SmallCaps { body: Box::new(body), all: *all });
        }
        Content::Empty
        | Content::Text(..)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Ref(..) => return None,
        // These nodes delegate descendant substitution to the existing
        // generic mapper. Located(ContextBlock) deliberately retains its marker.
        Content::Located(..)
        | Content::HtmlElem(..)
        | Content::HtmlFrame(..)
        | Content::Raw(..)
        | Content::Equation(..)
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
        | Content::CounterDisplay(..)
        | Content::CounterUpdate(..)
        | Content::Outline(..)
        | Content::OutlineEntry(..)
        | Content::FigureCaption(..)
        | Content::Image(..)
        | Content::Shape(..)
        | Content::Curve(..)
        | Content::Grid(..)
        | Content::GridHeader(..)
        | Content::GridFooter(..)
        | Content::GridCell(..)
        | Content::SetPage(..)
        | Content::PageRun(..)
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
        | Content::Pad(..)
        | Content::Hide(..)
        | Content::HSpace(..)
        | Content::VSpace(..)
        | Content::Pagebreak(..)
        | Content::Colbreak(..)
        | Content::Stack(..)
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
        | Content::Metadata(..)
        | Content::State(..)
        | Content::StateUpdate(..)
        | Content::StateDisplay(..)
        | Content::CounterDisplayCallback(..)
        | Content::ContextBlock(..)
        | Content::Dynamic(..) => {}
    }
    let mut operational_templates = Vec::new();
    let _ = content.map_content(&mut |node| {
        if let Some(page) = page_run_at_callback(node) {
            operational_templates.push(page.clone());
        }
        Ok(None)
    });
    let mut operational_templates = operational_templates.into_iter();
    content
        .map_content(&mut |node| {
            if page_run_at_callback(node).is_some() {
                let original = operational_templates.next()
                    .expect("paired structural traversals preserve order");
                return Ok(Some(restore_page_run_templates(node, &original)));
            }
            if let Some(rebuilt) = crate::compiler::realize::reference_supplements::map_prepared_reference_supplement(node, |child| {
                Ok(substitute_context_blocks_in_chain(child.clone(), resolved, chain))
            })? {
                return Ok(Some(rebuilt));
            }
            Ok(match node {
                Content::Located(e) => {
                    if let Content::ContextBlock(elem) = &e.body {
                        let result =
                            resolved.get(&elem.id).cloned().unwrap_or(Content::Empty);
                        Some(Content::Sequence(vec![node.clone(), result].into()))
                    } else {
                        None
                    }
                }
                Content::ContextBlock(elem) => {
                    let result =
                        resolved.get(&elem.id).cloned().unwrap_or(Content::Empty);
                    Some(Content::Sequence(
                        vec![Content::ContextBlock(elem.clone()), result].into(),
                    ))
                }
                // Children have already been mapped. No node replacement is
                // needed outside the two contextual-marker forms above.
                Content::Source(..)
                | Content::ShowRecipe(..)
                | Content::Realized(..)
                | Content::Empty
                | Content::Text(..)
                | Content::Space
                | Content::SpaceFromNewline
                | Content::Parbreak
                | Content::Sequence(..)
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
                | Content::Symbol(..) | Content::MathIdent(..)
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
                | Content::SetPage(..)
                | Content::PageRun(..)
                | Content::Align(..)
                | Content::Place(..)
                | Content::Flush(..)
                | Content::Styled(..)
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
                | Content::Dynamic(..) => None,
            })
        })
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::elements::context_block::ContextBlockElem;
    use crate::entities::func::Func;
    use crate::entities::value::Value;

    fn dummy_context_block(id: u64) -> Content {
        let closure = Func::native("dummy", |_ctx, _args, _world, _file| Ok(Value::None));
        Content::ContextBlock(Arc::new(ContextBlockElem { id, closure }))
    }

    #[test]
    fn substitution_retains_unchanged_sequence_and_source_owners() {
        use crate::entities::{content::SourceContent, func::Func, span::Span};

        let prefix = Arc::new(SourceContent {
            body: Content::text("prefix"),
            span: Span::detached(),
        });
        let parts: Arc<[Content]> =
            vec![Content::Source(prefix.clone()), Content::text(" suffix")].into();
        let unchanged =
            substitute_context_blocks(Content::Sequence(parts.clone()), &HashMap::new());
        let Content::Sequence(unchanged) = unchanged else {
            panic!("sequence must survive")
        };
        assert!(Arc::ptr_eq(&parts, &unchanged));

        let block = Content::ContextBlock(Arc::new(ContextBlockElem {
            id: 14,
            closure: Func::native("unused", |_, _, _, _| Ok(Value::None)),
        }));
        let parts: Arc<[Content]> = vec![Content::Source(prefix.clone()), block].into();
        let changed = substitute_context_blocks(
            Content::Sequence(parts.clone()),
            &HashMap::from([(14, Content::text(" replacement"))]),
        );
        assert_eq!(changed.plain_text(), "prefix replacement");
        let Content::Sequence(changed) = changed else { panic!("sequence must survive") };
        assert!(!Arc::ptr_eq(&parts, &changed));
        let Content::Source(retained) = &changed[0] else {
            panic!("source must survive")
        };
        assert!(Arc::ptr_eq(&prefix, retained));
    }

    #[test]
    fn origin_certificate_preserves_closed_heading_owner_and_fields() {
        use crate::entities::elements::heading::HeadingElem;
        let mut elem = HeadingElem::new_with_outlined_and_bookmarked(
            3,
            Content::sequence(vec![
                Content::strong(Content::text("A")),
                Content::Space,
                Content::emph(Content::text("B")),
            ]),
            false,
            Some(true),
        );
        elem.set_fields = 7;
        let owner = Arc::new(elem);
        let source = Content::Heading(owner.clone());
        let resolved = HashMap::from([(999, Content::text("unrelated"))]);
        let mut out = source.clone();
        for _ in 0..4 {
            out = substitute_context_blocks(out, &resolved);
            let Content::Heading(h) = &out else { panic!("heading morphology") };
            assert!(
                Arc::ptr_eq(&owner, h),
                "certified source heading must retain its owner"
            );
            assert_eq!(
                (h.level, h.outlined, h.bookmarked, h.set_fields),
                (3, false, Some(true), 7)
            );
            assert_eq!(h.body.plain_text(), "A B");
        }
        let Content::Heading(other) = Content::heading(3, owner.body.clone()) else {
            unreachable!()
        };
        let Content::Heading(mapped) =
            substitute_context_blocks(Content::Heading(other.clone()), &resolved)
        else {
            unreachable!()
        };
        assert!(Arc::ptr_eq(&other, &mapped));
        assert!(!Arc::ptr_eq(&owner, &mapped), "equal origins must never coalesce");
    }
    #[test]
    fn origin_certificate_context_resolutions_still_change_and_do_not_mutate_source() {
        let source = Content::heading(2, dummy_context_block(77));
        let Content::Heading(owner) = &source else { unreachable!() };
        for text in ["A", "B"] {
            let out = substitute_context_blocks(
                source.clone(),
                &HashMap::from([(77, Content::text(text))]),
            );
            let Content::Heading(mapped) = out else { unreachable!() };
            assert!(!Arc::ptr_eq(owner, &mapped));
            assert_eq!(mapped.body.plain_text(), text);
            assert!(matches!(owner.body, Content::ContextBlock(_)));
        }
    }
    #[test]
    fn origin_certificate_bounds_and_unknown_carriers_decline_shortcut() {
        let mut deep = Content::text("X");
        for _ in 0..10 {
            deep = Content::strong(deep);
        }
        for body in [
            Content::text("X".repeat(16385)),
            Content::sequence(vec![Content::Space; 129]),
            deep,
            Content::heading(1, Content::text("nested")),
        ] {
            let Content::Heading(owner) = Content::heading(1, body) else {
                unreachable!()
            };
            let out = substitute_context_blocks(
                Content::Heading(owner.clone()),
                &HashMap::new(),
            );
            let Content::Heading(mapped) = out else { unreachable!() };
            assert!(
                !Arc::ptr_eq(&owner, &mapped),
                "uncertified heading must keep fallback"
            );
        }
    }
}

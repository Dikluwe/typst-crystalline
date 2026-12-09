//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/realize/context_order.md
//! @prompt-hash 862adb5a
//! @layer L1
//! @updated 2026-12-04

use std::collections::HashSet;
use std::sync::Arc;

use super::context_blocks::{
    body_context_view, collect_context_blocks, figure_context_supplement,
};
use crate::entities::content::Content;
use crate::entities::elements::context_block::ContextBlockElem;
use crate::entities::style_chain::StyleChain;

/// Collect in actual content order. The map supplies the existing exhaustive
/// style traversal, but never chooses diagnostic order or drops an occurrence.
pub fn ordered_blocks(
    content: &Content,
    chain: &StyleChain,
) -> Option<Vec<(Arc<ContextBlockElem>, StyleChain)>> {
    ordered_body_blocks(&body_context_view(content), chain)
}

fn ordered_body_blocks(
    content: &Content,
    chain: &StyleChain,
) -> Option<Vec<(Arc<ContextBlockElem>, StyleChain)>> {
    let mut actual_children = Vec::new();
    let explicit_children = if let Some(child) =
        crate::compiler::realize::reference_supplements::prepared_reference_supplement(
            content,
        ) {
        actual_children.push(child);
        true
    } else {
        match content {
            Content::Figure(e) => {
                actual_children.push(&e.body);
                if let Some(supplement) = figure_context_supplement(e, chain) {
                    actual_children.push(supplement);
                }
                if let Some(caption) = &e.caption {
                    actual_children.push(caption);
                }
                true
            }
            Content::Realized(e) => {
                actual_children.push(&e.visual);
                true
            }
            Content::Source(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Located(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::ShowRecipe(e) => return ordered_body_blocks(&e.body, &e.styles),
            Content::Styled(e) => {
                return ordered_body_blocks(&e.body, &chain.push_styles(&e.styles))
            }
            Content::Sequence(parts) | Content::MathSequence(parts) => {
                actual_children.extend(parts.iter());
                true
            }
            Content::Strong(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Emph(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Block(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Boxed(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Heading(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Title(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::ListItem(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::EnumItem(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Link(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Columns(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Align(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Place(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Repeat(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Transform(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Label(e) => {
                actual_children.push(&e.body);
                true
            }
            Content::Par { body } | Content::SmallCaps { body, .. } => {
                actual_children.push(body);
                true
            }
            // These current variants delegate to the existing generic actual-
            // member traversal below; they are not classified as empty leaves.
            Content::Empty
            | Content::Text(..)
            | Content::Space
            | Content::SpaceFromNewline
            | Content::Parbreak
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
            | Content::Ref(..)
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
            | Content::Dynamic(..) => false,
        }
    };
    if explicit_children {
        let mut ordered = Vec::new();
        let mut seen = HashSet::new();
        for child in actual_children {
            for pair in ordered_body_blocks(child, chain)? {
                if !seen.insert(pair.0.id) {
                    return None;
                }
                ordered.push(pair);
            }
        }
        return Some(ordered);
    }
    let by_id = collect_context_blocks(content, chain);
    if by_id.is_empty() {
        return Some(Vec::new());
    }
    let mut seen = HashSet::new();
    let mut ordered = Vec::new();
    let mut unique = true;
    let _ = content.map_content(&mut |node| {
        if let Some(child) = crate::compiler::realize::reference_supplements::prepared_reference_supplement(node) {
            match ordered_body_blocks(child, chain) {
                Some(blocks) => {
                    for (elem, _) in blocks {
                        if let Some(pair) = by_id.get(&elem.id) {
                            if !seen.insert(elem.id) { unique = false; }
                            ordered.push(pair.clone());
                        }
                    }
                }
                None => unique = false,
            }
            return Ok(None);
        }
        let contextual = match node {
            Content::ContextBlock(elem) => Some(elem),
            Content::Located(e) => {
                let mut producer_root = &e.body;
                while let Content::Source(origin) = producer_root {
                    producer_root = &origin.body;
                }
                match producer_root {
                    Content::ContextBlock(elem) => Some(elem),
                    Content::Source(..)
                    | Content::ShowRecipe(..)
                    | Content::Realized(..)
                    | Content::Located(..)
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
                }
            }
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
        };
        if let Some(elem) = contextual {
            if let Some(pair) = by_id.get(&elem.id) {
                if !seen.insert(elem.id) {
                    unique = false;
                }
                ordered.push(pair.clone());
            }
        }
        Ok(None)
    });
    unique.then_some(ordered)
}

pub fn distinguish_repeated_blocks(
    content: &Content,
    fresh: &mut impl FnMut(u64) -> u64,
) -> Option<(Content, Vec<Vec<u64>>)> {
    let mut floor = 0;
    let _ = content.map_content_pre(&mut |node| {
        if let Content::ContextBlock(elem) = node {
            floor = floor.max(elem.id.saturating_add(1));
        }
        Ok(None)
    });
    let mut placements = Placements::new();
    let rewritten = distinguish_into(content, &mut || fresh(floor), &mut placements);
    let groups: Vec<Vec<u64>> = placements
        .into_iter()
        .filter(|(_, _, ids)| ids.len() > 1)
        .map(|(_, _, ids)| ids.into_iter().map(|(id, _)| id).collect())
        .collect();
    (!groups.is_empty()).then_some((rewritten, groups))
}

pub fn distinguish_repeated_blocks_in(
    content: Content,
    ctx: &mut crate::compiler::eval::EvalContext,
) -> Content {
    match distinguish_repeated_blocks(&content, &mut |floor| {
        ctx.next_context_id = ctx.next_context_id.max(floor);
        super::context_occurrences::next_context_id(ctx)
    }) {
        Some((rewritten, _)) => rewritten,
        None => content,
    }
}

pub fn repeated_block_locations(
    intr: &crate::entities::introspector::TagIntrospector,
    groups: &[Vec<u64>],
) -> Vec<(u64, crate::entities::location::Location)> {
    let placed = intr
        .kind_index
        .get(&crate::entities::element_kind::ElementKind::ContextBlock)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut found = Vec::new();
    for ids in groups {
        let locations: Vec<_> = placed
            .iter()
            .copied()
            .filter(|location| {
                intr.elements.get(location).is_some_and(|entry| {
                    matches!(entry.content(), Content::ContextBlock(elem) if elem.id == ids[0])
                })
            })
            .collect();
        if locations.len() == ids.len() {
            found.extend(ids.iter().copied().zip(locations));
        }
    }
    found
}

type Placements = Vec<(
    u64,
    Arc<ContextBlockElem>,
    Vec<(u64, Option<crate::entities::location::Location>)>,
)>;

fn distinguish_into(
    content: &Content,
    fresh: &mut impl FnMut() -> u64,
    placements: &mut Placements,
) -> Content {
    fn place(
        placements: &mut Placements,
        elem: &Arc<ContextBlockElem>,
        location: Option<crate::entities::location::Location>,
        fresh: &mut impl FnMut() -> u64,
    ) -> u64 {
        let Some((_, first, ids)) =
            placements.iter_mut().find(|(known, _, _)| *known == elem.id)
        else {
            placements.push((elem.id, elem.clone(), vec![(elem.id, location)]));
            return elem.id;
        };
        if !Arc::ptr_eq(first, elem) {
            return elem.id;
        }
        if let Some((id, _)) =
            ids.iter().find(|(_, known)| location.is_some() && *known == location)
        {
            return *id;
        }
        let id = fresh();
        ids.push((id, location));
        id
    }
    fn with_root(body: &Content, elem: &ContextBlockElem, id: u64) -> Content {
        if let Content::Source(source) = body {
            let mut source = (**source).clone();
            source.body = with_root(&source.body, elem, id);
            return Content::Source(Arc::new(source));
        }
        Content::ContextBlock(Arc::new(ContextBlockElem {
            id,
            closure: elem.closure.clone(),
        }))
    }
    content
        .map_content_pre(&mut |node| {
            if let Content::ContextBlock(elem) = node {
                let id = place(placements, elem, None, fresh);
                if id == elem.id {
                    return Ok(Some(node.clone()));
                }
                return Ok(Some(with_root(node, elem, id)));
            }
            if let Content::Located(located) = node {
                if let Content::ContextBlock(elem) =
                    super::context_blocks::source_content_root(&located.body)
                {
                    let id = place(placements, elem, Some(located.location), fresh);
                    if id == elem.id {
                        return Ok(Some(node.clone()));
                    }
                    let mut located = (**located).clone();
                    located.body = with_root(&located.body, elem, id);
                    return Ok(Some(Content::Located(Arc::new(located))));
                }
            }
            if let Content::PageRun(page) = node {
                let mut page = (**page).clone();
                page.body = distinguish_into(&page.body, fresh, placements);
                return Ok(Some(Content::PageRun(Arc::new(page))));
            }
            Ok(None)
        })
        .expect("identity rewrite never fails")
}

#[cfg(test)]
mod ordered_blocks_tests {
    use super::*;
    use crate::compiler::realize::context_substitution::substitute_context_blocks;
    use crate::entities::content::RealizedContent;
    use crate::entities::func::Func;
    use crate::entities::layout_types::TrackSizing;
    use crate::entities::value::Value;
    use std::collections::HashMap;

    fn block(id: u64) -> Content {
        Content::ContextBlock(Arc::new(ContextBlockElem {
            id,
            closure: Func::native("dummy", |_ctx, _args, _world, _file| Ok(Value::None)),
        }))
    }

    fn figure_with_context_template(caption: bool) -> Content {
        use crate::entities::elements::figure::{FigureElem, FigureKind};
        Content::Figure(Arc::new(FigureElem {
            placement: None,
            resolved_placement: None,
            body: block(1),
            caption: caption.then(|| block(3)),
            kind: None,
            resolved_kind: Some(FigureKind::Name("test".into())),
            supplement: None,
            resolved_supplement: Some(Some(block(2))),
        }))
    }

    #[test]
    fn figure_context_template_is_not_an_unrendered_producer_or_substitution() {
        let content = Content::strong(figure_with_context_template(false));
        let blocks = ordered_blocks(&content, &StyleChain::default_chain()).unwrap();
        assert_eq!(blocks.iter().map(|(e, _)| e.id).collect::<Vec<_>>(), vec![1]);
        let resolved =
            HashMap::from([(1, Content::text("BODY")), (2, Content::text("PHANTOM"))]);
        let substituted = substitute_context_blocks(content, &resolved);
        let Content::Strong(strong) = substituted else { panic!("strong preserved") };
        let Content::Figure(figure) = &strong.body else { panic!("Figure preserved") };
        assert_eq!(figure.body.plain_text(), "BODY");
        assert!(matches!(
            figure.resolved_supplement,
            Some(Some(Content::ContextBlock(_)))
        ));
    }

    #[test]
    fn figure_context_caption_uses_actual_supplement_order_and_duplicate_policy() {
        let blocks = ordered_blocks(
            &figure_with_context_template(true),
            &StyleChain::default_chain(),
        )
        .unwrap();
        assert_eq!(blocks.iter().map(|(e, _)| e.id).collect::<Vec<_>>(), vec![1, 2, 3]);
        let duplicate =
            Content::sequence(vec![figure_with_context_template(false), block(1)]);
        assert!(ordered_blocks(&duplicate, &StyleChain::default_chain()).is_none());
    }

    #[test]
    fn empty_table_and_hidden_original_have_no_ordered_producers() {
        let table = Content::table(
            vec![TrackSizing::Auto],
            vec![],
            vec![Content::table_cell(Content::text("A"), None, None, None, None)],
        );
        let hidden = Content::Realized(Arc::new(RealizedContent {
            original: block(9),
            visual: Content::text("visible"),
        }));
        let content = Content::sequence(vec![table, hidden]);
        assert!(ordered_blocks(&content, &StyleChain::default_chain())
            .unwrap()
            .is_empty());
    }

    #[test]
    fn duplicate_ids_remain_impossible_and_distinct_ids_keep_order() {
        let chain = StyleChain::default_chain();
        let duplicate = Content::sequence(vec![block(7), block(7)]);
        assert!(ordered_blocks(&duplicate, &chain).is_none());
        let distinct = Content::sequence(vec![block(8), block(3)]);
        let ordered = ordered_blocks(&distinct, &chain).unwrap();
        assert_eq!(
            ordered.iter().map(|(elem, _)| elem.id).collect::<Vec<_>>(),
            vec![8, 3]
        );
    }
}

#[cfg(test)]
mod source_order_tests {
    use super::*;
    use crate::entities::content::{LocatedContent, SourceContent};
    use crate::entities::elements::math_frac::MathFracElem;
    use crate::entities::func::Func;
    use crate::entities::locator::Locator;
    use crate::entities::span::Span;
    use crate::entities::value::Value;

    fn block(id: u64, closure: Func) -> Content {
        Content::ContextBlock(Arc::new(ContextBlockElem { id, closure }))
    }

    fn empty(id: u64) -> Content {
        block(
            id,
            Func::native("ordered-witness", |_ctx, _args, _world, _file| Ok(Value::None)),
        )
    }

    fn located(
        location: crate::entities::location::Location,
        value: &Content,
    ) -> Content {
        Content::Located(Arc::new(LocatedContent {
            location,
            body: Content::Source(Arc::new(SourceContent {
                span: Span::detached(),
                body: value.clone(),
            })),
        }))
    }

    fn ids(content: &Content) -> Vec<u64> {
        ordered_blocks(content, &StyleChain::default_chain())
            .expect("distinct placements")
            .iter()
            .map(|(elem, _)| elem.id)
            .collect()
    }

    #[test]
    fn repeated_placements_receive_distinct_identities_above_every_carried_id() {
        let value = empty(2);
        let tree = Content::sequence(vec![
            value.clone(),
            empty(9),
            value.clone(),
            value.clone(),
        ]);
        assert!(ordered_blocks(&tree, &StyleChain::default_chain()).is_none());
        let mut next = 0;
        let (rewritten, groups) = distinguish_repeated_blocks(&tree, &mut |floor| {
            next = next.max(floor);
            next += 1;
            next - 1
        })
        .expect("a repeated identity");
        assert_eq!(groups, vec![vec![2, 10, 11]]);
        assert_eq!(ids(&rewritten), vec![2, 9, 10, 11]);
        let distinct = Content::sequence(vec![empty(1), empty(2)]);
        assert!(distinguish_repeated_blocks(&distinct, &mut |floor| floor).is_none());
        let colliding = Content::sequence(vec![empty(2), empty(2)]);
        assert!(distinguish_repeated_blocks(&colliding, &mut |floor| floor).is_none());
    }

    #[test]
    fn located_alias_keeps_its_identity_and_distinct_locations_are_distinguished() {
        let mut locator = Locator::new();
        let (first, second) = (locator.next(), locator.next());
        let value = empty(4);
        let tree = Content::sequence(vec![
            located(first, &value),
            located(first, &value),
            located(second, &value),
        ]);
        let mut next = 0;
        let (rewritten, groups) = distinguish_repeated_blocks(&tree, &mut |floor| {
            next = next.max(floor);
            next += 1;
            next - 1
        })
        .expect("a second Location for one identity");
        assert_eq!(groups, vec![vec![4, 5]]);
        let Content::Sequence(parts) = &rewritten else { panic!("sequence") };
        let Content::Located(last) = &parts[2] else { panic!("located") };
        assert_eq!(last.location, second);
        assert!(matches!(
            crate::compiler::realize::context_blocks::source_content_root(&last.body),
            Content::ContextBlock(elem) if elem.id == 5
        ));
        assert!(matches!(&last.body, Content::Source(_)));
    }

    #[test]
    fn repeated_placements_take_their_introspected_locations_in_document_order() {
        let value = empty(3);
        let tree = Content::sequence(vec![value.clone(), Content::text("x"), value]);
        let intr = crate::compiler::introspect::introspect_with_introspector(&tree);
        let placed = intr
            .kind_index
            .get(&crate::entities::element_kind::ElementKind::ContextBlock)
            .cloned()
            .unwrap_or_default();
        assert_eq!(placed.len(), 2);
        assert_eq!(
            repeated_block_locations(&intr, &[vec![3, 8]]),
            vec![(3, placed[0]), (8, placed[1])]
        );
        assert!(repeated_block_locations(&intr, &[vec![3, 8, 9]]).is_empty());
    }

    #[test]
    fn batch_g_generic_order_recognizes_bare_and_located_source_producers() {
        let located = Content::Source(Arc::new(SourceContent {
            span: Span::detached(),
            body: Content::Located(Arc::new(LocatedContent {
                location: Locator::new().next(),
                body: empty(3),
            })),
        }));
        let tree = Content::MathFrac(Arc::new(MathFracElem {
            num: empty(8),
            den: located,
            style: None,
            num_deparenthesized: false,
            denom_deparenthesized: false,
            line: true,
        }));
        let chain = StyleChain::default_chain();
        let ordered =
            ordered_blocks(&tree, &chain).expect("distinct actual IDs are ordered");
        assert_eq!(
            ordered.iter().map(|(elem, _)| elem.id).collect::<Vec<_>>(),
            vec![8, 3]
        );
        assert!(
            ordered_blocks(&Content::sequence(vec![tree, empty(3)]), &chain).is_none()
        );
    }
}

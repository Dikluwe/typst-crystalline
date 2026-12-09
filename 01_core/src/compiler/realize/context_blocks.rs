//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/realize/context_blocks.md
//! @prompt-hash fabaf616
//! @layer L1
//! @updated 2026-12-04

use std::collections::HashMap;
use std::sync::Arc;

use crate::entities::content::Content;
use crate::entities::elements::context_block::ContextBlockElem;
use crate::entities::style_chain::StyleChain;
use crate::entities::value::Value;

/// A private inspection view: operational templates are not body producers.
/// This clone is never published, indexed, or used as a layout contribution.
pub fn body_context_view(content: &Content) -> Content {
    content
        .map_content(&mut |node| {
            if let Content::Located(located) = node {
                let mut located = (**located).clone();
                located.body = body_context_view(&located.body);
                return Ok(Some(Content::Located(Arc::new(located))));
            }
            if let Content::PageRun(page) = node {
                let mut page = (**page).clone();
                page.header = None;
                page.footer = None;
                page.background = None;
                page.foreground = None;
                return Ok(Some(Content::PageRun(Arc::new(page))));
            }
            Ok(None)
        })
        .expect("inspection only clones content")
}

/// Generic bottom-up traversal intentionally suppresses Located.body's root
/// callback. Account for that existing contract at this operational boundary.
pub(super) fn source_content_root(mut content: &Content) -> &Content {
    while let Content::Source(source) = content {
        content = &source.body;
    }
    content
}

pub fn collect_context_blocks(
    content: &Content,
    chain: &StyleChain,
) -> HashMap<u64, (Arc<ContextBlockElem>, StyleChain)> {
    let mut map = HashMap::new();
    collect_context_blocks_into(&body_context_view(content), chain, &mut map);
    map
}

pub(super) fn figure_context_supplement<'a>(
    figure: &'a crate::entities::elements::figure::FigureElem,
    chain: &StyleChain,
) -> Option<&'a Content> {
    if figure.caption.is_some()
        && matches!(chain.custom("figure.numbering"), None | Some(Value::Str(_)))
    {
        figure.resolved_supplement.as_ref().and_then(Option::as_ref)
    } else {
        None
    }
}

fn collect_context_blocks_into(
    content: &Content,
    chain: &StyleChain,
    map: &mut HashMap<u64, (Arc<ContextBlockElem>, StyleChain)>,
) {
    if let Some(child) =
        crate::compiler::realize::reference_supplements::prepared_reference_supplement(
            content,
        )
    {
        collect_context_blocks_into(child, chain, map);
        return;
    }
    match content {
        Content::Located(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Realized(e) => collect_context_blocks_into(&e.visual, chain, map),
        Content::Source(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::ShowRecipe(e) => collect_context_blocks_into(&e.body, &e.styles, map),
        Content::ContextBlock(elem) => {
            map.insert(elem.id, (elem.clone(), chain.clone()));
        }
        Content::Styled(styled) => {
            let inner = &styled.body;
            let styles = &styled.styles;
            let inner_chain = chain.push_styles(styles);
            collect_context_blocks_into(inner, &inner_chain, map);
        }
        Content::Sequence(items) => {
            for item in items.iter() {
                collect_context_blocks_into(item, chain, map);
            }
        }
        Content::Figure(figure) => {
            collect_context_blocks_into(&figure.body, chain, map);
            if let Some(supplement) = figure_context_supplement(figure, chain) {
                collect_context_blocks_into(supplement, chain, map);
            }
            if let Some(caption) = &figure.caption {
                collect_context_blocks_into(caption, chain, map);
            }
        }
        Content::Strong(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Emph(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Block(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Boxed(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Heading(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Title(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::ListItem(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::EnumItem(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Link(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Columns(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Align(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Place(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Repeat(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Transform(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::Label(e) => collect_context_blocks_into(&e.body, chain, map),
        Content::SmallCaps { body, .. } | Content::Par { body } => {
            collect_context_blocks_into(body, chain, map)
        }
        Content::Table(table) => {
            if let Some(resolved) = &table.resolved {
                for cell in &resolved.cells {
                    collect_context_blocks_into(cell, chain, map);
                }
            } else if let Some(items) = &table.items {
                for child in items {
                    collect_context_blocks_into(child, chain, map);
                }
            } else {
                for child in &table.children {
                    collect_context_blocks_into(child, chain, map);
                }
                if let Some(header) = &table.header {
                    collect_context_blocks_into(header, chain, map);
                }
                if let Some(footer) = &table.footer {
                    collect_context_blocks_into(footer, chain, map);
                }
            }
            if let Some(caption) = &table.caption {
                collect_context_blocks_into(caption, chain, map);
            }
        }
        Content::TableCell(cell) => {
            let visual = cell
                .standalone
                .as_ref()
                .map(|r| &r.visual)
                .or_else(|| cell.resolved.as_ref().map(|r| &r.visual))
                .unwrap_or(&cell.body);
            collect_context_blocks_into(visual, chain, map);
        }
        other => {
            let _ = other.map_content(&mut |node| {
                if let Some(child) = crate::compiler::realize::reference_supplements::prepared_reference_supplement(node) {
                    collect_context_blocks_into(child, chain, map);
                    return Ok(None);
                }
                match node {
                    Content::Located(e) => {
                        collect_context_blocks_into(&e.body, chain, map)
                    }
                    Content::Realized(e) => {
                        collect_context_blocks_into(&e.visual, chain, map)
                    }
                    Content::ShowRecipe(e) => {
                        collect_context_blocks_into(&e.body, &e.styles, map)
                    }
                    Content::ContextBlock(e) => {
                        map.insert(e.id, (e.clone(), chain.clone()));
                    }
                    Content::Styled(styled) => {
                        let inner = &styled.body;
                        let styles = &styled.styles;
                        let inner_chain = chain.push_styles(styles);
                        collect_context_blocks_into(inner, &inner_chain, map);
                    }
                    Content::Source(..)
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
                    | Content::Dynamic(..) => {} // Descendants were visited by the enclosing L1 traversal.
                }
                Ok(None)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::realize::context_substitution::substitute_context_blocks;
    use crate::entities::content::{LocatedContent, RealizedContent, SourceContent};
    use crate::entities::elements::math_frac::MathFracElem;
    use crate::entities::elements::underline::UnderlineElem;
    use crate::entities::func::Func;
    use crate::entities::locator::Locator;
    use crate::entities::span::Span;
    use crate::entities::style::{Style, Styles};

    fn dummy_context_block(id: u64) -> Content {
        let closure = Func::native("dummy", |_ctx, _args, _world, _file| Ok(Value::None));
        Content::ContextBlock(Arc::new(ContextBlockElem { id, closure }))
    }

    fn producer(id: u64) -> Arc<ContextBlockElem> {
        Arc::new(ContextBlockElem {
            id,
            closure: Func::native("collection-witness", |_ctx, _args, _world, _file| {
                Ok(Value::None)
            }),
        })
    }

    #[test]
    fn collect_context_blocks_acumula_size_de_set_ancestral() {
        let styles = Styles::from_iter([Style::Size(
            crate::entities::layout_types::Length::pt(20.0),
        )]);
        let content = Content::styled(Box::new(dummy_context_block(1)), styles);
        let blocks = collect_context_blocks(&content, &StyleChain::default_chain());
        let (_, chain) = blocks.get(&1).expect("bloco 1 deve ter sido colectado");
        assert_eq!(
            chain.size(),
            20.0,
            "P711: a cadeia colectada tem de reflectir o #set ancestral, não o default"
        );
    }

    #[test]
    fn collect_context_blocks_sem_set_mantem_default() {
        let content = dummy_context_block(2);
        let blocks = collect_context_blocks(&content, &StyleChain::default_chain());
        let (_, chain) = blocks.get(&2).expect("bloco 2 deve ter sido colectado");
        assert_eq!(
            chain.size(),
            11.0,
            "sem #set ancestral, o tamanho por defeito (11pt) fica inalterado"
        );
    }

    #[test]
    fn collect_context_blocks_sets_aninhados_o_mais_interno_vence() {
        // #set text(size: 20pt) [ #set text(size: 30pt) [ context ] ]
        let inner_styles = Styles::from_iter([Style::Size(
            crate::entities::layout_types::Length::pt(30.0),
        )]);
        let inner = Content::styled(Box::new(dummy_context_block(3)), inner_styles);
        let outer_styles = Styles::from_iter([Style::Size(
            crate::entities::layout_types::Length::pt(20.0),
        )]);
        let content = Content::styled(Box::new(inner), outer_styles);
        let blocks = collect_context_blocks(&content, &StyleChain::default_chain());
        let (_, chain) = blocks.get(&3).expect("bloco 3 deve ter sido colectado");
        assert_eq!(
            chain.size(),
            30.0,
            "o #set mais interno (mais próximo do bloco) tem de vencer"
        );
    }

    #[test]
    fn collect_context_blocks_multiplos_blocos_em_sequence_cadeias_independentes() {
        let a = Content::styled(
            Box::new(dummy_context_block(4)),
            Styles::from_iter([Style::Size(crate::entities::layout_types::Length::pt(
                14.0,
            ))]),
        );
        let b = dummy_context_block(5);
        let content = Content::sequence(vec![a, b]);
        let blocks = collect_context_blocks(&content, &StyleChain::default_chain());
        assert_eq!(blocks.get(&4).unwrap().1.size(), 14.0);
        assert_eq!(
            blocks.get(&5).unwrap().1.size(),
            11.0,
            "bloco irmão fora do Styled não deve herdar o #set do outro ramo"
        );
    }

    #[test]
    fn collect_context_blocks_table_cell_header_footer_caption_keep_visual_styles() {
        use crate::entities::layout_types::TrackSizing;

        let inner = Content::styled(
            Box::new(dummy_context_block(41)),
            Styles::from_iter([Style::Size(crate::entities::layout_types::Length::pt(
                18.0,
            ))]),
        );
        let cell = Content::table_cell(inner, None, None, None, None);
        let mut table = match Content::table(vec![TrackSizing::Auto], vec![], vec![cell])
        {
            Content::Table(table) => table.as_ref().clone(),
            _ => unreachable!(),
        };
        table.header = Some(dummy_context_block(43));
        table.footer = Some(dummy_context_block(44));
        table.caption = Some(dummy_context_block(42));
        let wrapped = Content::styled(
            Box::new(Content::Table(Arc::new(table))),
            Styles::from_iter([Style::Size(crate::entities::layout_types::Length::pt(
                14.0,
            ))]),
        );
        let blocks = collect_context_blocks(&wrapped, &StyleChain::default_chain());
        assert_eq!(blocks.len(), 4);
        assert_eq!(blocks.get(&41).unwrap().1.size(), 18.0);
        assert_eq!(blocks.get(&42).unwrap().1.size(), 14.0);
        assert_eq!(blocks.get(&43).unwrap().1.size(), 14.0);
        assert_eq!(blocks.get(&44).unwrap().1.size(), 14.0);
    }

    #[test]
    fn collect_context_blocks_reused_id_in_table_keeps_later_visual_occurrence() {
        use crate::entities::layout_types::TrackSizing;

        let cell = |size| {
            Content::table_cell(
                Content::styled(
                    Box::new(dummy_context_block(51)),
                    Styles::from_iter([Style::Size(
                        crate::entities::layout_types::Length::pt(size),
                    )]),
                ),
                None,
                None,
                None,
                None,
            )
        };
        let table = Content::table(
            vec![TrackSizing::Auto, TrackSizing::Auto],
            vec![],
            vec![cell(14.0), cell(20.0)],
        );
        let blocks = collect_context_blocks(&table, &StyleChain::default_chain());
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks.get(&51).unwrap().1.size(), 20.0);
    }

    #[test]
    fn batch_g_generic_collection_preserves_located_source_and_visual_projection() {
        let bare = producer(11);
        let located = producer(12);
        let hidden = producer(13);
        let visual = producer(14);
        let tree = Content::MathFrac(Arc::new(MathFracElem {
            num: Content::Underline(Arc::new(UnderlineElem {
                body: Content::sequence(vec![
                    Content::ContextBlock(bare.clone()),
                    Content::Source(Arc::new(SourceContent {
                        span: Span::detached(),
                        body: Content::Located(Arc::new(LocatedContent {
                            location: Locator::new().next(),
                            body: Content::ContextBlock(located.clone()),
                        })),
                    })),
                ]),
                stroke: None,
                offset: None,
                extent: None,
            })),
            den: Content::Realized(Arc::new(RealizedContent {
                original: Content::ContextBlock(hidden),
                visual: Content::ContextBlock(visual.clone()),
            })),
            style: None,
            num_deparenthesized: false,
            denom_deparenthesized: false,
            line: true,
        }));
        let collected = collect_context_blocks(&tree, &StyleChain::default_chain());
        assert_eq!(collected.len(), 3);
        for (id, expected) in [(11, bare), (12, located), (14, visual)] {
            assert!(Arc::ptr_eq(&collected[&id].0, &expected));
        }
        assert!(!collected.contains_key(&13));
        let substituted = substitute_context_blocks(
            tree,
            &HashMap::from([
                (11, Content::text("BARE")),
                (12, Content::text("LOCATED")),
                (14, Content::text("VISUAL")),
            ]),
        );
        assert_eq!(substituted.plain_text(), "(BARELOCATED)/(VISUAL)");
    }
}

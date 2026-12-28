//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/realize/recipes.md
//! @prompt-hash b7154b81
//! @layer L1
//! @updated 2026-10-18

use super::*;
use crate::compiler::eval::{
    rules::{apply, textual},
    selector_matching,
};
use crate::entities::content::{RealizedContent, ShowRecipeContent};
use crate::entities::show::Transformation;
use ecow::EcoString;

pub(in crate::compiler) fn realize(
    content: &Content,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    if let Content::Source(source) = content {
        let previous = std::mem::replace(
            engine.styles,
            super::reference_supplements::source_styles(engine.styles, source.span),
        );
        let result = realize(&source.body, ctx, engine);
        *engine.styles = previous;
        return result.map(|body| body.with_source_span(source.span)).map_err(
            |mut errors| {
                for error in &mut errors {
                    if error.span.is_detached() {
                        error.span = source.span;
                    }
                }
                errors
            },
        );
    }
    content.map_content_pre_with_origin(&mut |node, origin| {
        with_origin(origin, ctx, engine, |ctx, engine| visit(node, ctx, engine))
    })
}

fn with_origin<T>(
    origin: crate::entities::span::Span,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    action: impl FnOnce(&mut EvalContext, &mut Engine<'_>) -> SourceResult<T>,
) -> SourceResult<T> {
    if origin.is_detached() {
        return action(ctx, engine);
    }
    let previous = std::mem::replace(
        engine.styles,
        super::reference_supplements::source_styles(engine.styles, origin),
    );
    let result = action(ctx, engine);
    *engine.styles = previous;
    result
}

/// Rebuild only emitted children. This skips the already-decided root and
/// keeps Located identity and Equation boundaries across recursive recipes.
pub(super) fn realize_children(
    content: &Content,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    if ctx.recipe_math_depth == 0 {
        if let Some(text) = symbol_text(content) {
            return realize(&text, ctx, engine);
        }
    }
    let old_math = ctx.recipe_math_depth;
    let mut first = true;
    let result = content.map_content_pre_with_origin(&mut |node, origin| {
        with_origin(origin, ctx, engine, |ctx, engine| {
            if std::mem::replace(&mut first, false) {
                match node {
                    Content::Located(located)
                        if matches!(located.body.source_body(), Content::Ref(_)) =>
                    {
                        return super::reference_supplements::capture(node, ctx, engine)
                            .map(Some);
                    }
                    Content::Located(located) => {
                        if ctx.target == crate::compiler::eval::EvalTarget::Paged
                            && super::figure::is_captionless(&located.body)
                        {
                            // The surrounding Realized keeps the canonical Figure
                            // Location; an actual Block/replacement keeps its own.
                            return realize_children(&located.body, ctx, engine)
                                .map(Some);
                        }
                        return realize_children(&located.body, ctx, engine).map(
                            |body| {
                                Some(Content::Located(Arc::new(LocatedContent {
                                    body,
                                    location: located.location,
                                })))
                            },
                        );
                    }
                    Content::Sequence(parts) => {
                        return realize_parts(parts.to_vec(), ctx, engine).map(Some);
                    }
                    Content::Styled(styled) => {
                        return styled_body(styled, ctx, engine).map(Some);
                    }
                    Content::Ref(_) => {
                        return super::reference_supplements::capture(node, ctx, engine)
                            .map(Some);
                    }
                    Content::Figure(figure) => {
                        ctx.recipe_math_depth = 0;
                        return super::figure::realize_children(figure, ctx, engine)
                            .map(Some);
                    }
                    Content::SetPage(_) | Content::PageRun(_) => {
                        let captured = super::page_running::capture(node, ctx, engine);
                        return super::page_running::map_body(&captured, |body| {
                            realize(body, ctx, engine)
                        });
                    }
                    Content::Equation(_) => ctx.recipe_math_depth += 1,
                    Content::Par { .. }
                    | Content::Heading(_)
                    | Content::Title(_)
                    | Content::ListItem(_)
                    | Content::EnumItem(_)
                    | Content::Boxed(_)
                    | Content::Block(_)
                    | Content::Pad(_)
                    | Content::Footnote(_)
                    | Content::Columns(_)
                    | Content::Place(_)
                    | Content::Grid(_)
                    | Content::Transform(_)
                    | Content::Stack(_)
                    | Content::Repeat(_)
                    | Content::Terms(_)
                    | Content::TermItem(_)
                    | Content::Table(_) => ctx.recipe_math_depth = 0,
                    Content::Quote(quote) if quote.block => ctx.recipe_math_depth = 0,
                    Content::Source(_)
                    | Content::ShowRecipe(_)
                    | Content::Realized(_)
                    | Content::Empty
                    | Content::Text(_)
                    | Content::Space
                    | Content::SpaceFromNewline
                    | Content::Parbreak
                    | Content::HtmlElem(_)
                    | Content::HtmlFrame(_)
                    | Content::Strong(_)
                    | Content::Emph(_)
                    | Content::Raw(_)
                    | Content::Link(_)
                    | Content::MathSequence(_)
                    | Content::Symbol(_)
                    | Content::MathIdent(_)
                    | Content::MathText(_)
                    | Content::MathFrac(_)
                    | Content::MathAttach(_)
                    | Content::MathPrimes(_)
                    | Content::MathRoot(_)
                    | Content::MathStretch(_)
                    | Content::MathDelimited(_)
                    | Content::MathLr(_)
                    | Content::MathMid(_)
                    | Content::MathOverbrace(_)
                    | Content::MathUnderbrace(_)
                    | Content::MathUnderbracket(_)
                    | Content::MathUnderparen(_)
                    | Content::MathUndershell(_)
                    | Content::MathOverbracket(_)
                    | Content::MathOverparen(_)
                    | Content::MathOvershell(_)
                    | Content::MathAlignPoint(_)
                    | Content::Linebreak(_)
                    | Content::MathMatrix(_)
                    | Content::MathCases(_)
                    | Content::MathAccent(_)
                    | Content::MathCancel(_)
                    | Content::MathUnderline(_)
                    | Content::MathOverline(_)
                    | Content::MathVec(_)
                    | Content::MathClassOverride(_)
                    | Content::MathLimitsOverride(_)
                    | Content::MathUnderover(_)
                    | Content::MathOp(_)
                    | Content::MathStyled(_)
                    | Content::Label(_)
                    | Content::CounterDisplay(_)
                    | Content::CounterUpdate(_)
                    | Content::Outline(_)
                    | Content::OutlineEntry(_)
                    | Content::FigureCaption(_)
                    | Content::Image(_)
                    | Content::Shape(_)
                    | Content::Curve(_)
                    | Content::GridHeader(_)
                    | Content::GridFooter(_)
                    | Content::GridCell(_)
                    | Content::Align(_)
                    | Content::Flush(_)
                    | Content::Divider(_)
                    | Content::Quote(_)
                    | Content::Document { .. }
                    | Content::Asset { .. }
                    | Content::SmartQuote(_)
                    | Content::PdfAttach(_)
                    | Content::PdfArtifact(_)
                    | Content::Underline(_)
                    | Content::Strike(_)
                    | Content::Overline(_)
                    | Content::SmallCaps { .. }
                    | Content::Hide(_)
                    | Content::HSpace(_)
                    | Content::VSpace(_)
                    | Content::Pagebreak(_)
                    | Content::Colbreak(_)
                    | Content::TableCell(_)
                    | Content::Bibliography(_)
                    | Content::Cite(_)
                    | Content::FootnoteEntry(_)
                    | Content::TableHeader(_)
                    | Content::TableFooter(_)
                    | Content::GridHLine(_)
                    | Content::GridVLine(_)
                    | Content::TableHLine(_)
                    | Content::TableVLine(_)
                    | Content::Metadata(_)
                    | Content::State(_)
                    | Content::StateUpdate(_)
                    | Content::StateDisplay(_)
                    | Content::CounterDisplayCallback(_)
                    | Content::ContextBlock(_)
                    | Content::Dynamic(_) => {}
                }
                return Ok(None);
            }
            visit(node, ctx, engine)
        })
    });
    ctx.recipe_math_depth = old_math;
    result
}

fn implicit_symbols(node: &Content) -> Vec<char> {
    if let Content::MathDelimited(elem) = node {
        vec![elem.open, elem.close]
    } else if let Content::MathMatrix(elem) = node {
        elem.delim.0.into_iter().chain(elem.delim.1).collect()
    } else if let Content::MathCases(elem) = node {
        elem.delim.0.into_iter().chain(elem.delim.1).collect()
    } else if let Content::MathVec(elem) = node {
        vec![elem.delim.0, elem.delim.1]
    } else if let Content::MathAccent(elem) = node {
        vec![elem.accent]
    } else if let Content::MathFrac(_) = node {
        vec!['/', '⁄', '(', ')']
    } else if let Content::MathPrimes(elem) = node {
        match elem.count {
            1 => vec!['′'],
            2 => vec!['″'],
            3 => vec!['‴'],
            4 => vec!['⁗'],
            _ => Vec::new(),
        }
    } else if let Content::MathRoot(_) = node {
        vec!['√']
    } else if let Content::MathOverbrace(_) = node {
        vec!['⏞']
    } else if let Content::MathUnderbrace(_) = node {
        vec!['⏟']
    } else if let Content::MathOverbracket(_) = node {
        vec!['⎴']
    } else if let Content::MathUnderbracket(_) = node {
        vec!['⎵']
    } else if let Content::MathOverparen(_) = node {
        vec!['⏜']
    } else if let Content::MathUnderparen(_) = node {
        vec!['⏝']
    } else if let Content::MathOvershell(_) = node {
        vec!['⏠']
    } else if let Content::MathUndershell(_) = node {
        vec!['⏡']
    } else {
        Vec::new()
    }
}

fn textual_match(text: &str, engine: &Engine<'_>) -> bool {
    engine.show_rules.iter().any(|rule| {
        !engine.active_guards.contains(&rule.id)
            && selector_matching::is_text_rule(&rule.selector)
            && !selector_matching::textual_match_ranges(&rule.selector, text).is_empty()
    })
}

fn is_mark(text: &str) -> bool {
    let mut chars = text.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if !c.is_alphanumeric())
}

fn symbol_products(
    node: &Content,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Vec<Value>> {
    let mut products = Vec::new();
    if ctx.recipe_math_depth == 0 || engine.show_rules.is_empty() {
        return Ok(products);
    }
    for symbol in implicit_symbols(node) {
        let text = EcoString::from(symbol);
        if textual_match(&text, engine) {
            let product = textual::realize_captured_text(
                Content::Symbol(text.clone()),
                ctx,
                engine,
            )?;
            products.push(Value::Array(vec![Value::Str(text), Value::Content(product)]));
        }
    }
    Ok(products)
}

fn visit(
    node: &Content,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Option<Content>> {
    let products = symbol_products(node, ctx, engine)?;
    if products.is_empty() {
        return visit_node(node, ctx, engine);
    }
    let body = match visit_node(node, ctx, engine)? {
        Some(body) => body,
        None => realize_children(node, ctx, engine)?,
    };
    Ok(Some(Content::styled(
        body,
        crate::entities::style::Styles::new()
            .push_custom("math.symbols", Value::Array(products)),
    )))
}

fn visit_node(
    node: &Content,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Option<Content>> {
    let label = if matches!(node, Content::Source(_) | Content::ShowRecipe(_)) {
        ctx.occurrence_label.clone()
    } else {
        ctx.occurrence_label.take()
    };
    ctx.recipe_root_exclusions = std::mem::take(&mut ctx.recipe_root_exclusions_next);
    if let Some(rules) = super::instance_guards(node) {
        ctx.recipe_root_exclusions_next = rules;
        let Content::Styled(styled) = node else { unreachable!() };
        return realize(&styled.body, ctx, engine).map(Some);
    }
    // Kind-specific normalization precedes native show rules. Mathematical
    // symbols retain identity, and textual regex rules run per element there.
    if ctx.recipe_math_depth > 0 && equation_root(node) {
        // A nested equation retains its language carrier but has no own-show
        // boundary in Math. Its emitted descendants still realize normally.
        return realize_children(node, ctx, engine).map(Some);
    }
    if let Content::MathText(text) = node {
        if ctx.recipe_math_depth > 0 && text == ", " && textual_match(",", engine) {
            let comma =
                textual::realize_captured_text(Content::Symbol(",".into()), ctx, engine)?;
            return Ok(Some(comma));
        }
        if ctx.recipe_math_depth > 0 && is_mark(text) && textual_match(text, engine) {
            return textual::realize_captured_text(node.clone(), ctx, engine).map(Some);
        }
    }
    if let Content::Symbol(text) = node {
        if ctx.recipe_math_depth == 0 {
            return realize(&Content::Text(text.clone()), ctx, engine).map(Some);
        }
        if textual_match(text, engine) {
            return textual::realize_captured_text(node.clone(), ctx, engine).map(Some);
        }
    }
    match node {
        Content::ContextBlock(block) => {
            super::refuse_deep_context(block, ctx)?;
            let content = if super::context_occurrences::instantiating_template(ctx)
                && !super::reference_supplements::is_reference_supplement_producer(block)
            {
                Content::ContextBlock(super::context_occurrences::instantiate_context(
                    block, ctx,
                ))
            } else {
                node.clone()
            };
            return Ok(Some(super::prepare_context_recipe(content, ctx, engine)));
        }
        Content::ShowRecipe(recipe) => {
            if super::page_running::is_context_transport(recipe) {
                return Ok(Some(node.clone()));
            }
            return realize_pending(recipe, ctx, engine).map(Some);
        }
        Content::Realized(done) => return realize_completed(done, ctx, engine).map(Some),
        Content::Styled(styled) => {
            if super::reference_supplements::already_prepared(node) {
                return Ok(Some(node.clone()));
            }
            return styled_body(styled, ctx, engine).map(Some);
        }
        Content::Located(located) if table_root(&located.body) => {
            ctx.occurrence_label = label;
            let prepared = super::realize_table_insertions(node.clone(), ctx, engine);
            ctx.occurrence_label = None;
            return prepared
                .and_then(|prepared| realize_children(&prepared, ctx, engine))
                .map(Some);
        }
        // A grid no show rule selects is prepared like a table insertion; a
        // selected grid keeps the ordinary recipe path.
        Content::Grid(grid)
            if super::grid::needs_preparation(grid)
                && !engine.show_rules.iter().any(|rule| {
                    crate::compiler::eval::selector_matching::selector_matches(
                        node,
                        &rule.selector,
                    )
                }) =>
        {
            return super::realize_table_insertions(node.clone(), ctx, engine)
                .and_then(|prepared| {
                    realize_children(&prepared, ctx, engine)
                        .map(|realized| super::grid::settle(&prepared, realized))
                })
                .map(Some);
        }
        Content::Table(table) if table.resolved.is_some() => return Ok(None),
        Content::TableCell(cell)
            if cell.stage()
                == Some(
                    crate::entities::elements::table_cell::TableCellStage::Complete,
                ) =>
        {
            return Ok(None);
        }
        Content::Table(_) => {
            ctx.occurrence_label = label;
            let prepared = super::realize_table_insertions(node.clone(), ctx, engine);
            ctx.occurrence_label = None;
            return prepared
                .and_then(|prepared| realize_children(&prepared, ctx, engine))
                .map(Some);
        }
        Content::TableCell(_) => {
            return super::realize_table_insertions(node.clone(), ctx, engine)
                .and_then(|prepared| realize_children(&prepared, ctx, engine))
                .map(Some);
        }
        Content::Empty if super::sequences::snapshot(engine).is_some() => {
            let captured = super::sequences::capture(node.clone(), ctx, engine);
            return realize(&captured, ctx, engine).map(Some);
        }
        Content::Sequence(parts) => {
            if super::sequences::snapshot(engine).is_some() {
                let captured = super::sequences::capture(node.clone(), ctx, engine);
                return realize(&captured, ctx, engine).map(Some);
            }
            if has_root_effect(node, engine, ctx)? {
                return realize_root(node, ctx, engine).map(Some);
            }
            return realize_parts(parts.to_vec(), ctx, engine).map(Some);
        }
        Content::SetPage(_) | Content::PageRun(_) => {
            if has_root_effect(node, engine, ctx)? {
                return realize_root(node, ctx, engine).map(Some);
            }
            let captured = super::page_running::capture(node, ctx, engine);
            return super::page_running::map_body(&captured, |body| {
                realize(body, ctx, engine)
            });
        }
        Content::Source(_)
        | Content::Located(_)
        | Content::Empty
        | Content::Text(_)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::HtmlElem(_)
        | Content::HtmlFrame(_)
        | Content::Par { .. }
        | Content::Heading(_)
        | Content::Title(_)
        | Content::Strong(_)
        | Content::Emph(_)
        | Content::Raw(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::Link(_)
        | Content::Equation(_)
        | Content::MathSequence(_)
        | Content::Symbol(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathDelimited(_)
        | Content::MathLr(_)
        | Content::MathMid(_)
        | Content::MathOverbrace(_)
        | Content::MathUnderbrace(_)
        | Content::MathUnderbracket(_)
        | Content::MathUnderparen(_)
        | Content::MathUndershell(_)
        | Content::MathOverbracket(_)
        | Content::MathOverparen(_)
        | Content::MathOvershell(_)
        | Content::MathAlignPoint(_)
        | Content::Linebreak(_)
        | Content::MathMatrix(_)
        | Content::MathCases(_)
        | Content::MathAccent(_)
        | Content::MathCancel(_)
        | Content::MathUnderline(_)
        | Content::MathOverline(_)
        | Content::MathVec(_)
        | Content::MathClassOverride(_)
        | Content::MathLimitsOverride(_)
        | Content::MathUnderover(_)
        | Content::MathOp(_)
        | Content::MathStyled(_)
        | Content::Label(_)
        | Content::Ref(_)
        | Content::CounterDisplay(_)
        | Content::CounterUpdate(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_)
        | Content::Figure(_)
        | Content::FigureCaption(_)
        | Content::Image(_)
        | Content::Shape(_)
        | Content::Curve(_)
        | Content::Transform(_)
        | Content::Grid(_)
        | Content::GridHeader(_)
        | Content::GridFooter(_)
        | Content::GridCell(_)
        | Content::Align(_)
        | Content::Place(_)
        | Content::Flush(_)
        | Content::Divider(_)
        | Content::Terms(_)
        | Content::TermItem(_)
        | Content::Quote(_)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::SmartQuote(_)
        | Content::PdfAttach(_)
        | Content::PdfArtifact(_)
        | Content::Underline(_)
        | Content::Strike(_)
        | Content::Overline(_)
        | Content::SmallCaps { .. }
        | Content::Pad(_)
        | Content::Hide(_)
        | Content::HSpace(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        | Content::Colbreak(_)
        | Content::Stack(_)
        | Content::Boxed(_)
        | Content::Block(_)
        | Content::Bibliography(_)
        | Content::Cite(_)
        | Content::Footnote(_)
        | Content::FootnoteEntry(_)
        | Content::TableHeader(_)
        | Content::TableFooter(_)
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_)
        | Content::Repeat(_)
        | Content::Columns(_)
        | Content::Metadata(_)
        | Content::State(_)
        | Content::StateUpdate(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::Dynamic(_) => {}
    }
    if ctx.recipe_math_depth == 0 {
        if let Some(equation) = super::bare_math::prepare_root(node, engine.styles) {
            return realize(&equation, ctx, engine).map(Some);
        }
    }
    if has_root_effect(node, engine, ctx)? || extract_payload(node).is_some() {
        ctx.occurrence_label = label;
        let result = realize_root(node, ctx, engine).map(Some);
        ctx.occurrence_label = None;
        return result;
    }
    if matches!(
        node,
        Content::Par { .. }
            | Content::Heading(_)
            | Content::Title(_)
            | Content::ListItem(_)
            | Content::EnumItem(_)
            | Content::Boxed(_)
            | Content::Block(_)
            | Content::Pad(_)
            | Content::Footnote(_)
            | Content::Columns(_)
            | Content::Place(_)
            | Content::Grid(_)
            | Content::Transform(_)
            | Content::Stack(_)
            | Content::Repeat(_)
            | Content::Terms(_)
            | Content::TermItem(_)
            | Content::Table(_)
    ) {
        // Decide the parent replacement first; only an actually emitted
        // external body establishes a fresh Flow realization scope.
        return realize_children(node, ctx, engine)
            .map(|realized| Some(super::grid::settle(node, realized)));
    }
    if matches!(node, Content::Quote(quote) if quote.block) {
        return realize_children(node, ctx, engine).map(Some);
    }
    if matches!(node, Content::Ref(_)) {
        return super::reference_supplements::capture(node, ctx, engine).map(Some);
    }
    if textual::can_group(node)
        && !(ctx.recipe_math_depth > 0 && matches!(node, Content::Symbol(_)))
    {
        return textual::realize_captured_text(node.clone(), ctx, engine).map(Some);
    }
    if let Content::Label(labelled) = node {
        ctx.occurrence_label =
            Some(crate::entities::label::Label(labelled.name.to_string()));
    }
    Ok(None)
}

fn equation_root(mut node: &Content) -> bool {
    loop {
        node = node.source_body();
        if let Content::Located(located) = node {
            node = &located.body;
        } else {
            return matches!(node, Content::Equation(_));
        }
    }
}

fn table_root(mut node: &Content) -> bool {
    loop {
        node = node.source_body();
        if let Content::Located(located) = node {
            node = &located.body;
        } else {
            return matches!(node, Content::Table(_) | Content::TableCell(_));
        }
    }
}

fn par_body(mut node: &Content) -> Option<&Content> {
    loop {
        node = node.source_body();
        if let Content::Located(located) = node {
            node = &located.body;
        } else if let Content::Par { body } = node {
            return Some(body);
        } else {
            return None;
        }
    }
}

fn is_par(mut node: &Content) -> bool {
    loop {
        node = node.source_body();
        if let Content::Located(located) = node {
            node = &located.body;
        } else {
            return matches!(node, Content::Par { .. });
        }
    }
}

fn container(node: &Content) -> Option<&crate::entities::elements::terms::TermsElem> {
    if let Content::Terms(e) = node.source_body() {
        Some(e)
    } else {
        None
    }
}

/// Locatable elements parity (2026-12-04): a set wrapped in its occurrence.
fn located_container(
    node: &Content,
) -> Option<(
    crate::entities::location::Location,
    &crate::entities::elements::terms::TermsElem,
)> {
    if let Content::Located(located) = node.source_body() {
        container(&located.body).map(|set| (located.location, set))
    } else {
        None
    }
}

fn eligible_root_rule(
    node: &Content,
    rule: &ShowRule,
    engine: &Engine<'_>,
    ctx: &EvalContext,
) -> bool {
    let protected = matches!(node.source_body(), Content::Located(located)
        if ctx.recipe_protected_locations.contains(&located.location));
    if ctx.recipe_root_exclusions.contains(&rule.id) {
        return false;
    }
    selector_matching::is_node_rule(&rule.selector)
        && !selector_matching::is_sequence_rule(&rule.selector)
        && (!selector_matching::is_par_rule(&rule.selector) || is_par(node))
        && if let Some(set) = container(node) {
            !set.guards.contains(&rule.id)
        } else if let Some((location, set)) = located_container(node) {
            // A located set is shown once per rule: neither a rule that
            // already showed the set nor one applied to this occurrence.
            !set.guards.contains(&rule.id)
                && !ctx.occurrence_show_results.contains_key(&(location, rule.id))
        } else {
            (extract_payload(node).is_some() && !protected)
                || !engine.active_guards.contains(&rule.id)
        }
}

pub(in crate::compiler) fn has_root_effect(
    node: &Content,
    engine: &Engine<'_>,
    ctx: &EvalContext,
) -> SourceResult<bool> {
    let preview = super::figure::preview(node, engine.styles)?;
    Ok(engine.show_rules.iter().any(|rule| {
        eligible_root_rule(&preview, rule, engine, ctx)
            && selector_matching::selector_matches(&preview, &rule.selector)
    }))
}

fn realize_root(
    node: &Content,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    let preview = super::figure::preview(node, engine.styles)?;
    let rules: Vec<_> = engine
        .show_rules
        .iter()
        .filter(|rule| {
            eligible_root_rule(&preview, rule, engine, ctx)
                && selector_matching::selector_matches(&preview, &rule.selector)
        })
        .cloned()
        .collect();
    let mut guards: Vec<_> = rules
        .iter()
        .filter(|rule| {
            matches!(rule.transform, Transformation::Style(_))
                && selector_matching::selector_matches(&preview, &rule.selector)
        })
        .map(|rule| rule.id)
        .collect();
    if let Some(rule) = rules.iter().rev().find(|rule| {
        !matches!(rule.transform, Transformation::Style(_))
            && selector_matching::selector_matches(&preview, &rule.selector)
    }) {
        guards.push(rule.id);
    }
    if rules.is_empty() && super::figure::is_figure(node) {
        let prepared = super::figure::prepare(node, ctx, engine)?;
        let located = super::locate(prepared, ctx);
        let visual = realize_children(&located, ctx, engine)?;
        return Ok(Content::Realized(Arc::new(RealizedContent {
            original: located,
            visual,
        })));
    }
    ctx.recipe_root_exclusions.clear();
    let instances = ctx.recipe_instance_rules.len();
    let result = apply::apply_show_rules_root(node.clone(), &rules, ctx, engine);
    let marked = ctx.recipe_instance_rules.split_off(instances);
    let result = result?;
    let result = regroup_paragraph(node, result, &rules, ctx, engine)?;
    let unguarded: Vec<_> = rules
        .iter()
        .filter(|rule| {
            matches!(rule.transform, Transformation::Content(_) | Transformation::Str(_))
        })
        .map(|rule| rule.id)
        .collect();
    guards.retain(|id| !marked.contains(id) && !unguarded.contains(id));
    if guards.is_empty() && marked.is_empty() && unguarded.is_empty() {
        return realize_children(&result, ctx, engine);
    }
    if ctx.occurrence_show_depth >= Route::MAX_SHOW_RULE_DEPTH {
        return Err(vec![
            crate::compiler::eval::show_rule_termination::show_rule_depth_exceeded_error(
                node.source_span(),
                false,
                false,
            ),
        ]);
    }
    let old_guards = engine.active_guards.len();
    let result = if let Content::Terms(_) = node.source_body() {
        // A guarda é da ocorrência: conjuntos interiores seguem a regra.
        guard_container(result, &guards)
    } else {
        engine.active_guards.extend(guards);
        result
    };
    ctx.occurrence_show_depth += 1;
    if ctx.full_error {
        ctx.occurrence_show_path.push(node.morph_canon());
    }
    let (original, product) = if let Content::Realized(done) = &result {
        (done.original.clone(), done.visual.clone())
    } else if matches!(result.source_body(), Content::Located(_)) {
        (result.clone(), result)
    } else {
        (node.clone(), result)
    };
    let old_locations = ctx.recipe_protected_locations.len();
    if let Content::Located(located) = original.source_body() {
        ctx.recipe_protected_locations.push(located.location);
    }
    let visual = textual::coalesce_for_insertion(&product, ctx, engine)
        .and_then(|product| realize(&product, ctx, engine));
    ctx.recipe_protected_locations.truncate(old_locations);
    if ctx.full_error {
        ctx.occurrence_show_path.pop();
    }
    ctx.occurrence_show_depth -= 1;
    let result =
        visual.map(|visual| textual::complete_product(original, visual, ctx, engine));
    engine.active_guards.truncate(old_guards);
    result
}

fn styled_body(
    styled: &crate::entities::content::StyledContent,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    let previous =
        std::mem::replace(engine.styles, engine.styles.push_styles(&styled.styles));
    let result = realize(&styled.body, ctx, engine)
        .map(|body| Content::styled(body, styled.styles.clone()));
    *engine.styles = previous;
    result
}

/// Marca as regras no próprio conjunto que a regra de estilo envolveu.
fn guard_container(
    content: Content,
    guards: &[crate::entities::show::RuleId],
) -> Content {
    if let Content::Styled(styled) = &content {
        return Content::styled(
            guard_container(styled.body.clone(), guards),
            styled.styles.clone(),
        );
    }
    let Content::Terms(e) = &content else { return content };
    let mut guarded = e.as_ref().clone();
    guarded
        .guards
        .extend(guards.iter().filter(|id| !e.guards.contains(id)));
    Content::Terms(Arc::new(guarded))
}

fn regroup_paragraph(
    node: &Content,
    mut product: Content,
    rules: &[ShowRule],
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    let Some(rule) = rules.iter().rev().find(|rule| {
        !matches!(rule.transform, Transformation::Style(_))
            && selector_matching::is_par_rule(&rule.selector)
    }) else {
        return Ok(product);
    };
    if !par_body(node).is_some_and(forms_paragraph) {
        return Ok(product);
    }
    let mut rounds = 0;
    while forms_paragraph(&product) {
        rounds += 1;
        if rounds > MAX_GROUPING_ROUNDS {
            return Err(vec![crate::entities::source_result::SourceDiagnostic::error(
                crate::entities::span::Span::detached(),
                crate::entities::source_result::Message::new(
                    crate::entities::source_result::MessageKey::MaxGroupingDepth,
                    vec![],
                ),
            )]);
        }
        product =
            apply::apply_sequence_rule_once(Content::par(product), rule, ctx, engine)?;
    }
    Ok(product)
}

const MAX_GROUPING_ROUNDS: usize = 512;

fn forms_paragraph(content: &Content) -> bool {
    let mut inline = false;
    inline_flow(content, &mut inline) && inline
}

fn inline_flow(content: &Content, inline: &mut bool) -> bool {
    match content {
        Content::Source(e) => inline_flow(&e.body, inline),
        Content::Styled(e) => inline_flow(&e.body, inline),
        Content::ShowRecipe(e) => inline_flow(&e.body, inline),
        Content::Sequence(parts) => parts.iter().all(|part| inline_flow(part, inline)),
        Content::Strong(e) => inline_flow(&e.body, inline),
        Content::Emph(e) => inline_flow(&e.body, inline),
        Content::Link(e) => inline_flow(&e.body, inline),
        Content::Underline(e) => inline_flow(&e.body, inline),
        Content::Strike(e) => inline_flow(&e.body, inline),
        Content::Overline(e) => inline_flow(&e.body, inline),
        Content::SmallCaps { body, .. } => inline_flow(body, inline),
        Content::Raw(e) if !e.block => {
            *inline = true;
            true
        }
        Content::Equation(e) if !e.block => {
            *inline = true;
            true
        }
        Content::Text(_)
        | Content::Symbol(_)
        | Content::Linebreak(_)
        | Content::SmartQuote(_)
        | Content::HSpace(_)
        | Content::Boxed(_) => {
            *inline = true;
            true
        }
        Content::Empty
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Label(_)
        | Content::CounterUpdate(_)
        | Content::Metadata(_)
        | Content::StateUpdate(_) => true,
        Content::Raw(_)
        | Content::Equation(_)
        | Content::Realized(_)
        | Content::Located(_)
        | Content::Parbreak
        | Content::HtmlElem(_)
        | Content::HtmlFrame(_)
        | Content::Par { .. }
        | Content::Heading(_)
        | Content::Title(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::MathSequence(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathDelimited(_)
        | Content::MathLr(_)
        | Content::MathMid(_)
        | Content::MathOverbrace(_)
        | Content::MathUnderbrace(_)
        | Content::MathUnderbracket(_)
        | Content::MathUnderparen(_)
        | Content::MathUndershell(_)
        | Content::MathOverbracket(_)
        | Content::MathOverparen(_)
        | Content::MathOvershell(_)
        | Content::MathAlignPoint(_)
        | Content::MathMatrix(_)
        | Content::MathCases(_)
        | Content::MathAccent(_)
        | Content::MathCancel(_)
        | Content::MathUnderline(_)
        | Content::MathOverline(_)
        | Content::MathVec(_)
        | Content::MathClassOverride(_)
        | Content::MathLimitsOverride(_)
        | Content::MathUnderover(_)
        | Content::MathOp(_)
        | Content::MathStyled(_)
        | Content::Ref(_)
        | Content::CounterDisplay(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_)
        | Content::Figure(_)
        | Content::FigureCaption(_)
        | Content::Image(_)
        | Content::Shape(_)
        | Content::Curve(_)
        | Content::Transform(_)
        | Content::Grid(_)
        | Content::GridHeader(_)
        | Content::GridFooter(_)
        | Content::GridCell(_)
        | Content::SetPage(_)
        | Content::PageRun(_)
        | Content::Align(_)
        | Content::Place(_)
        | Content::Flush(_)
        | Content::Divider(_)
        | Content::Terms(_)
        | Content::TermItem(_)
        | Content::Quote(_)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::PdfAttach(_)
        | Content::PdfArtifact(_)
        | Content::Pad(_)
        | Content::Hide(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        | Content::Colbreak(_)
        | Content::Stack(_)
        | Content::Block(_)
        | Content::TableCell(_)
        | Content::Bibliography(_)
        | Content::Cite(_)
        | Content::Footnote(_)
        | Content::FootnoteEntry(_)
        | Content::TableHeader(_)
        | Content::TableFooter(_)
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_)
        | Content::Table(_)
        | Content::Repeat(_)
        | Content::Columns(_)
        | Content::State(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::ContextBlock(_)
        | Content::Dynamic(_) => false,
    }
}

fn realize_parts(
    mut parts: Vec<Content>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    if ctx.recipe_math_depth == 0 {
        for part in &mut parts {
            if let Some(text) = symbol_text(part) {
                *part = text;
            }
        }
    }
    if !engine.show_rules.is_empty() {
        let grouped = super::lists::group_parts(&parts, &mut |made| {
            Ok::<_, Vec<SourceDiagnostic>>(made)
        })?;
        if let Some(grouped) = grouped {
            let matters = grouped.iter().any(|part| {
                container(part).is_some() && super::lists::matches_rule(part, engine)
            });
            if matters {
                parts = grouped;
            }
        }
    }
    textual::space::normalize_markup_spaces(&mut parts);
    let sequence_rules = super::sequences::snapshot(engine).is_some();
    let in_math = ctx.recipe_math_depth > 0;
    let groupable = |part: &Content| {
        !in_math
            && textual::can_group(part)
            && !(sequence_rules
                && matches!(part.source_body(), Content::Empty | Content::Sequence(_)))
    };
    let mut output = Vec::new();
    let mut start = 0;
    while start < parts.len() {
        if groupable(&parts[start]) && !has_root_effect(&parts[start], engine, ctx)? {
            let mut end = start + 1;
            while end < parts.len()
                && groupable(&parts[end])
                && !has_root_effect(&parts[end], engine, ctx)?
            {
                end += 1;
            }
            output.push(textual::realize_captured_text(
                Content::sequence(parts[start..end].to_vec()),
                ctx,
                engine,
            )?);
            start = end;
        } else {
            output.push(realize(&parts[start], ctx, engine)?);
            start += 1;
        }
    }
    Ok(Content::sequence(output))
}

fn realize_pending(
    pending: &ShowRecipeContent,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    let frame = textual::enter_scope(ctx, engine);
    let rules = textual::compose_rules(pending, engine.show_rules);
    let previous_styles =
        std::mem::replace(engine.styles, textual::captured_styles(pending));
    // As declarações da inserção envolvem o conteúdo capturado antes delas.
    *engine.styles = crate::compiler::stdlib::insert_table_declarations(
        engine.styles,
        &previous_styles,
    );
    let previous_rules = std::mem::replace(engine.show_rules, rules);
    let mut guards = engine.active_guards.clone();
    for id in &pending.guards {
        if !guards.contains(id) {
            guards.push(*id);
        }
    }
    if super::sequences::marked(pending) {
        guards.retain(|id| {
            !pending.rules.iter().any(|rule| {
                rule.id == *id && selector_matching::is_sequence_rule(&rule.selector)
            })
        });
    }
    let previous_guards = std::mem::replace(engine.active_guards, guards);
    let previous_file = std::mem::replace(&mut engine.current_file, pending.file);
    let previous_defer = std::mem::replace(&mut ctx.defer_show_rules, false);
    let previous_realizing = std::mem::replace(&mut ctx.realizing_show_rules, true);
    ctx.next_context_id = ctx.next_context_id.max(pending.context_id_floor);
    let result = if super::sequences::marked(pending) {
        super::sequences::realize_root(&pending.body, &pending.guards, ctx, engine)
    } else if pending.textual {
        textual::coalesce_for_insertion(&pending.body, ctx, engine).and_then(|body| {
            let parts = if let Content::Sequence(parts) = body.source_body() {
                parts.to_vec()
            } else {
                vec![body]
            };
            realize_parts(parts, ctx, engine)
        })
    } else if !pending.rules.is_empty()
        && pending
            .rules
            .iter()
            .all(|rule| selector_matching::is_par_rule(&rule.selector))
    {
        let body = if pending
            .rules
            .iter()
            .any(|rule| !engine.active_guards.contains(&rule.id))
        {
            crate::compiler::eval::rules::realize_paragraphs(pending.body.clone())
        } else {
            crate::compiler::eval::rules::realize_node(&pending.body)
        };
        realize(&body, ctx, engine)
    } else if crate::compiler::eval::rules::is_lone_inline(&pending.body)
        && pending.rules.iter().any(|rule| {
            selector_matching::is_par_rule(&rule.selector)
                && !engine.active_guards.contains(&rule.id)
        })
    {
        let body = crate::compiler::eval::rules::realize_paragraphs(pending.body.clone());
        realize(&body, ctx, engine)
    } else {
        realize(&pending.body, ctx, engine)
    };
    *engine.styles = previous_styles;
    *engine.show_rules = previous_rules;
    *engine.active_guards = previous_guards;
    engine.current_file = previous_file;
    ctx.defer_show_rules = previous_defer;
    ctx.realizing_show_rules = previous_realizing;
    textual::leave_scope(ctx, frame);
    result.map_err(|errors| super::anchor_recipe_errors(errors, &pending.styles))
}

fn realize_completed(
    done: &RealizedContent,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    let original = done.original.source_body();
    if let Content::ShowRecipe(origin) = original {
        if textual::is_product(&Content::Realized(Arc::new(done.clone()))) {
            let frame = textual::enter_scope(ctx, engine);
            let rules = textual::compose_rules(origin, engine.show_rules);
            let previous_rules = std::mem::replace(engine.show_rules, rules);
            let previous_guards = engine.active_guards.clone();
            for id in &origin.guards {
                if !engine.active_guards.contains(id) {
                    engine.active_guards.push(*id);
                }
            }
            let old_locations = ctx.recipe_protected_locations.len();
            if let Content::Located(located) = origin.body.source_body() {
                ctx.recipe_protected_locations.push(located.location);
            }
            let result = realize(&done.visual, ctx, engine).map(|visual| {
                Content::Realized(Arc::new(RealizedContent {
                    original: done.original.clone(),
                    visual,
                }))
            });
            ctx.recipe_protected_locations.truncate(old_locations);
            *engine.show_rules = previous_rules;
            *engine.active_guards = previous_guards;
            textual::leave_scope(ctx, frame);
            return result;
        }
    }
    realize(&done.visual, ctx, engine).map(|visual| {
        Content::Realized(Arc::new(RealizedContent {
            original: done.original.clone(),
            visual,
        }))
    })
}

/// Normalize only a direct leaf, preserving its lexical origin. Containers keep
/// their own realization boundary, especially equations and styled subtrees.
fn symbol_text(content: &Content) -> Option<Content> {
    match content.source_body() {
        Content::Symbol(text) => {
            Some(Content::Text(text.clone()).with_source_span(content.source_span()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod readiness_prepared_original_tests {
    use crate::contracts::world::World;
    use crate::entities::{
        element_kind::ElementKind,
        element_registry::ElementRegistry,
        file_id::FileId,
        font_book::FontBook,
        introspector::Introspector,
        module::Module,
        source::Source,
        source_result::SourceResult,
        world_types::{
            Bytes, Datetime, FileError, FileResult, Font, Library, Route, Routines, Sink,
            Traced,
        },
    };
    use comemo::Track;
    use std::num::NonZeroU16;

    struct MemoryWorld {
        library: Library,
        book: FontBook,
        source: Source,
    }
    impl World for MemoryWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            self.source.id()
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Ok(self.source.clone())
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<Datetime> {
            None
        }
    }
    fn evaluate_raw(text: &str) -> SourceResult<Module> {
        let world = MemoryWorld {
            library: Library::new(),
            book: FontBook::new(),
            source: Source::new(
                FileId::from_raw(NonZeroU16::new(1432).unwrap()),
                text.into(),
            )
            .expect("valid fixture"),
        };
        let routines = Routines::new();
        let traced = Traced::default();
        let mut sink = Sink::new();
        let route = Route::root();
        let registry = ElementRegistry::new();
        crate::compiler::eval::eval(
            &routines,
            &world,
            traced.track(),
            sink.track_mut(),
            route.track(),
            &world.source,
            &registry,
        )
    }
    fn assert_single(source: &str, kind: ElementKind) {
        let module = evaluate_raw(source).expect(source);
        let intr = crate::compiler::introspect::introspect(module.content().unwrap());
        assert_eq!(intr.query_by_kind(kind).len(), 1, "{source}");
    }
    #[test]
    fn readiness_external_scope_general_bodies_restore_flow() {
        for body in [
            "par[$x$]",
            "heading[$x$]",
            "title[$x$]",
            "list([$x$])",
            "enum([$x$])",
            "place(center)[$x$]",
            "grid(columns:1,[$x$])",
            "rotate(0deg)[$x$]",
            "scale(x:100%,y:100%)[$x$]",
            "move(dx:0pt)[$x$]",
            "skew(ax:0deg)[$x$]",
            "stack([$x$])",
            "repeat[$x$]",
        ] {
            let source = format!("#show math.equation.where(block:false):it=>[INNER]\n#math.equation(block:true,{body})");
            let module = evaluate_raw(&source).expect(&source);
            assert!(module.content().unwrap().plain_text().contains("INNER"), "{source}");
        }
    }
    #[test]
    fn readiness_external_scope_explicit_block_quote_and_term_fields_use_flow() {
        for (body, expected) in [
            ("quote(block:true)[$x$]", 1),
            ("quote(block:true,attribution:[$x$])[$x$]", 2),
            ("terms.item([$x$],[$x$])", 2),
        ] {
            let source = format!("#show math.equation.where(block:false):it=>[INNER]\n#math.equation(block:true,{body})");
            let module = evaluate_raw(&source).expect(&source);
            let text = module.content().unwrap().plain_text();
            assert_eq!(text.matches("INNER").count(), expected, "{source}: {text}");
        }
    }
    #[test]
    fn readiness_external_scope_actual_table_and_replaced_cell_use_flow() {
        for rule in ["", "#show table.cell:it=>$x$\n"] {
            let source = format!("#show math.equation.where(block:false):it=>[INNER]\n{rule}#math.equation(block:true,table(columns:1,[$x$]))");
            let module = evaluate_raw(&source).expect(&source);
            assert!(module.content().unwrap().plain_text().contains("INNER"), "{source}");
        }
    }
    #[test]
    fn readiness_external_scope_replaced_parents_keep_inherited_math() {
        for (kind, body) in [
            ("table", "table(columns:1,[$x$])"),
            ("heading", "heading[$x$]"),
            ("grid", "grid(columns:1,[$x$])"),
        ] {
            let source = format!("#show math.equation.where(block:false):it=>[INNER]\n#show {kind}:it=>$x$\n#math.equation(block:true,{body})");
            let module = evaluate_raw(&source).expect(&source);
            let text = module.content().unwrap().plain_text();
            assert!(!text.contains("INNER"), "{source}");
            assert!(text.contains('x'), "{source}");
        }
    }
    #[test]
    fn readiness_external_scope_standalone_cells_and_inline_controls_keep_math() {
        for body in [
            "table.cell[$x$]",
            "grid.cell[$x$]",
            "smallcaps[$x$]",
            r#"link("https://example.com")[$x$]"#,
            "strike[$x$]",
            "overline[$x$]",
            "text[$x$]",
            "text(fill:red)[$x$]",
            "math.mat(($x$,1))",
            "pdf.artifact[$x$]",
        ] {
            let source = format!("#show math.equation.where(block:false):it=>[INNER]\n#math.equation(block:true,{body})");
            let module = evaluate_raw(&source).expect(&source);
            assert!(
                !module.content().unwrap().plain_text().contains("INNER"),
                "{source}"
            );
        }
    }
    #[test]
    fn readiness_external_scope_sibling_math_is_restored_after_flow_body() {
        for body in ["heading[$x$]", "table(columns:1,[$x$])", "grid(columns:1,[$x$])"] {
            let source = format!("#show math.equation.where(block:false):it=>[INNER]\n#math.equation(block:true,[#{body} $y$])");
            let module = evaluate_raw(&source).expect(&source);
            let text = module.content().unwrap().plain_text();
            assert_eq!(text.matches("INNER").count(), 1, "{source}: {text}");
            assert!(text.contains('y'), "{source}: {text}");
        }
    }
    #[test]
    fn readiness_equation_own_show_nested_math_preserves_raw_body() {
        let source = "#show math.equation.where(block:false):it=>[BAD]\n#math.equation(block:true,$x$)";
        let module = evaluate_raw(source).expect(source);
        let content = module.content().unwrap();
        assert!(!content.plain_text().contains("BAD"), "{}", content.plain_text());
        let mut retained = false;
        content.visit_content_static(&mut |node| match node {
            crate::entities::content::Content::Equation(outer) if outer.block => {
                outer.body.visit_content_static(&mut |child| {
                    if let crate::entities::content::Content::Equation(inner) = child {
                        retained |= !inner.block;
                    }
                    true
                });
                false
            }
            _ => true,
        });
        assert!(retained, "the outer body must retain its raw nested Equation");
    }
    #[test]
    fn readiness_equation_own_show_external_flow_boundaries_keep_inline_rule() {
        for body in [
            "#box[$x$]",
            "#block[$x$]",
            "#pad[$x$]",
            "#footnote[$x$]",
            "#figure[$x$]",
            "#columns(2)[$x$]",
        ] {
            let source = format!(
                "#show math.equation.where(block:false):it=>[FLOW]\n#math.equation(block:true,[{body}])"
            );
            let module = evaluate_raw(&source).expect(&source);
            assert!(module.content().unwrap().plain_text().contains("FLOW"), "{source}");
        }
    }
    #[test]
    fn readiness_equation_own_show_inline_wrappers_preserve_math() {
        for body in [
            "#strong[$x$]",
            "#emph[$x$]",
            "#underline[$x$]",
            "#quote[$x$]",
            "#align(center)[$x$]",
            "#hide[$x$]",
        ] {
            let source = format!(
                "#show math.equation.where(block:false):it=>[BAD]\n#math.equation(block:true,[{body}])"
            );
            let module = evaluate_raw(&source).expect(&source);
            assert!(!module.content().unwrap().plain_text().contains("BAD"), "{source}");
        }
    }
    #[test]
    fn readiness_equation_own_show_top_level_control() {
        let source = "#show math.equation.where(block:false):it=>[TOP]\n$x$";
        let module = evaluate_raw(source).expect(source);
        assert!(module.content().unwrap().plain_text().contains("TOP"));
    }
    #[test]
    fn readiness_prepared_original_equation_empty_set_is_one_occurrence() {
        assert_single("#show math.equation:set text()\n$ x $", ElementKind::Equation);
    }
    #[test]
    fn readiness_prepared_original_heading_empty_set_is_one_occurrence() {
        assert_single("#show heading:set text()\n= H", ElementKind::Heading);
    }
    #[test]
    fn readiness_prepared_original_identity_and_figure_controls() {
        for (source, kind) in [
            ("#show math.equation:it=>it\n$ x $", ElementKind::Equation),
            ("#show heading:it=>it\n= H", ElementKind::Heading),
            ("#show figure:set text()\n#figure([x],caption:[c])", ElementKind::Figure),
            ("#show figure:it=>it\n#figure([x],caption:[c])", ElementKind::Figure),
        ] {
            assert_single(source, kind);
        }
    }

    fn metadata_count(source: &str) -> usize {
        let module = evaluate_raw(source).expect(source);
        let mut count = 0;
        module.content().expect(source).visit_content_static(&mut |node| {
            count += usize::from(matches!(
                node,
                crate::entities::content::Content::Metadata(_)
            ));
            true
        });
        count
    }

    #[test]
    fn paragraph_parity_local_par_rule_groups_a_lone_link() {
        for source in [
            "#let L = link(\"x\")[A]\n#{ show par: it => { metadata(\"P\"); it }; L }",
            "#let L = link(\"x\")[A]\n#{ show par: it => { metadata(\"P\"); it }; show link: it => it; L }",
        ] {
            assert_eq!(metadata_count(source), 1, "{source}");
        }
    }
}

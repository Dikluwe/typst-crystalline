//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/markup_stream.md
//! @prompt-hash bf689041
//! @layer L1
//! @updated 2026-10-07

use super::*;

enum TailAction {
    Style(Box<crate::entities::style::Styles>),
    Sequence(crate::compiler::realize::sequences::Snapshot),
    Whole(Box<super::whole_recipe::WholeRecipe>),
}

fn close_style_tail(
    index: usize,
    delta: crate::entities::style::Styles,
    parts: &mut Vec<Content>,
    consumed: &mut Vec<bool>,
) {
    let tail = parts
        .split_off(index)
        .into_iter()
        .zip(consumed.split_off(index))
        .filter_map(|(part, consumed)| (!consumed).then_some(part))
        .collect();
    let delta = delta.push_custom("eval.flow.scope", Value::Bool(true));
    parts.push(Content::styled(Box::new(Content::sequence(tail)), delta));
    consumed.push(false);
}

fn close_sequence_tail(
    index: usize,
    scope: crate::compiler::realize::sequences::Snapshot,
    origin: Span,
    parts: &mut Vec<Content>,
    consumed: &mut Vec<bool>,
    ctx: &mut EvalContext,
) {
    let tail = Content::sequence(
        parts
            .split_off(index)
            .into_iter()
            .zip(consumed.split_off(index))
            .filter_map(|(part, consumed)| (!consumed).then_some(part))
            .filter(|part| !matches!(part, Content::Empty))
            .collect(),
    );
    parts.push(crate::compiler::realize::sequences::capture_scope(
        tail, scope, origin, ctx,
    ));
    consumed.push(false);
}

pub(crate) fn eval_markup(
    node: &SyntaxNode,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    eval_markup_impl(node, scopes, ctx, engine, true)
}

/// Um ContentBlock ainda é um valor: conserva os espaços brutos até entrar
/// num fluxo de markup. Os demais corpos são realizados no próprio escopo.
pub(super) fn eval_markup_impl(
    node: &SyntaxNode,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    normalize_spaces: bool,
) -> SourceResult<Value> {
    let frame = rules::textual::enter_scope(ctx, engine);
    let previous_defer = ctx.defer_show_rules;
    let result = eval_markup_in_scope(node, scopes, ctx, engine, normalize_spaces);
    ctx.defer_show_rules = previous_defer;
    rules::textual::leave_scope(ctx, frame);
    result
}

fn eval_markup_in_scope(
    node: &SyntaxNode,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    normalize_spaces: bool,
) -> SourceResult<Value> {
    let mut parts: Vec<Content> = Vec::new();
    let mut sequence_scopes = Vec::new();
    let mut whole_scopes = Vec::new();
    let mut whole_generation = 0;
    let mut style_generations = Vec::new();
    let mut sequence_generations = Vec::new();
    if ctx.apply_show_rules {
        if let Some(scope) = crate::compiler::realize::sequences::snapshot(engine) {
            sequence_scopes.push((0, scope));
        }
    }

    // Set/show iniciam uma cauda lexical, mesmo quando não mudam estilos.
    let mut label_scope_start = 0;
    // P1494: snapshots por ocorrência, sem retroatividade de regras textuais.
    let mut textual_snapshots: Vec<rules::textual::TextualSnapshot> = Vec::new();

    // β1 fatia 1 (P339, §3a.8) + F-item3 (P368, §3a.11): snapshot do **delta
    // completo** à entrada deste corpo, para detectar um `#set` local (numbering,
    // prop de elemento de usuário, ou estilo tipado como `text.bold`) e embrulhar
    // o resto do escopo léxico num `Content::Styled` (transporte aditivo
    // `StyledElem`-scoped). Generaliza o antigo snapshot só-de-custom.
    // P373 (§3a.14): correção do transporte — **wraps aninhados por escopo léxico**
    // (espelho do `styled_with_map` por-`#set` do vanilla, recursivo). Rastreia cada
    // **fronteira de `#set`** (mudança do delta vs o estado corrente) com o delta
    // QUE ESTE `#set` introduziu; no fim, fold de dentro para fora produz o
    // aninhamento. Conserta o bug single-wrap-final-collapse (P372): `#set`
    // sequenciais da mesma chave deixam de colapsar para o valor final.
    // P431 (DEBT-50): o delta agora inclui origem (`from_strong`/`from_emph`),
    // propagada pelo `StyleDelta` e embrulhada via `diff_styles`.
    let snap_delta = engine.styles.collapse();
    let mut running_delta = snap_delta.clone();
    let mut boundaries: Vec<(usize, crate::entities::style::Styles)> = Vec::new();

    let content_block_origin = node
        .span()
        .id()
        .and_then(|id| engine.world.source(id).ok())
        .and_then(|source| {
            crate::entities::syntax_node::LinkedNode::new(source.root())
                .find(node.span())
                .and_then(|node| {
                    node.parent()
                        .filter(|parent| parent.kind() == SyntaxKind::ContentBlock)
                        .map(|parent| parent.span())
                })
        });
    let capture_origin = content_block_origin.is_some();
    let sequence_origin = content_block_origin.unwrap_or(node.span());
    let mut was_statement = false;
    let mut list_scope_start = 0;
    for child in node.children().filter(move |child| {
        let keep = !was_statement || child.kind() != SyntaxKind::Space;
        was_statement = child.kind().is_stmt();
        keep
    }) {
        let snapshot = rules::textual::TextualSnapshot::capture(engine, ctx);
        if matches!(child.kind(), SyntaxKind::SetRule | SyntaxKind::ShowRule)
            && normalize_spaces
        {
            intercept_lists(&mut parts, list_scope_start, ctx, engine)?;
            if let Some(last) = textual_snapshots.last().cloned() {
                textual_snapshots.resize(parts.len(), last);
            }
        }
        match child.kind() {
            SyntaxKind::Text => {
                // F-5b fatia 2 (P373): o render não é mais assado no node — viaja
                // na chain (custom), resolvido no layout.
                let text_node = Content::Text(child.text().as_str().into());
                append_markup_sequence(
                    &mut parts,
                    {
                        let text = rules::textual::intercept_text_element(
                            text_node, ctx, engine,
                        )?;
                        if capture_origin {
                            text.with_source_span(child.span())
                        } else {
                            text
                        }
                    },
                    capture_origin,
                );
            }
            SyntaxKind::SmartQuote => {
                let quote = Content::smartquote(child.text().as_str() == "\"");
                append_markup_sequence(
                    &mut parts,
                    rules::intercept_content(quote, ctx, engine)?,
                    capture_origin,
                );
            }
            SyntaxKind::Space => parts.push(if child.text().as_str().contains('\n') {
                Content::SpaceFromNewline
            } else {
                Content::Space
            }),
            // P622: quebra de parágrafo semântica — distinta de Space.
            SyntaxKind::Parbreak => parts.push(Content::Parbreak),
            k if k.is_trivia() => continue,
            SyntaxKind::Label => {
                if let Some(label_ast) = child.cast::<AstLabel<'_>>() {
                    attach_label(
                        &mut parts[label_scope_start..],
                        label_ast.get().to_string(),
                        child.span(),
                        ctx,
                        engine,
                    )?;
                }
            }
            _ => {
                if let Some(expr) = Expr::from_untyped(child) {
                    let value = match expr {
                        Expr::ShowRule(rule) if rule.selector().is_none() => {
                            let whole = super::whole_recipe::WholeRecipe::capture(
                                rule, scopes, ctx, engine,
                            )?;
                            if ctx.flow.is_some() {
                                break;
                            }
                            if whole_scopes.is_empty() {
                                style_generations.resize(boundaries.len(), 0);
                                sequence_generations.resize(sequence_scopes.len(), 0);
                            }
                            whole_scopes.push((parts.len(), whole_generation, whole));
                            whole_generation += 1;
                            ctx.defer_show_rules = true;
                            Value::None
                        }
                        _ => {
                            ctx.rule_statement = true;
                            eval_expr(expr, scopes, ctx, engine)?
                        }
                    };
                    if let Value::Label(label) = value {
                        attach_label(
                            &mut parts[label_scope_start..],
                            label.0,
                            child.span(),
                            ctx,
                            engine,
                        )?;
                    } else {
                        let own_content = matches!(
                            value,
                            Value::Content(..) | Value::LocatedContent(..)
                        );
                        let display = match value {
                            Value::None => (!matches!(
                                child.kind(),
                                SyntaxKind::SetRule | SyntaxKind::ShowRule
                            ))
                            .then(|| Content::Empty.with_source_span(child.span())),
                            Value::Bool(..)
                            | Value::Int(..)
                            | Value::Float(..)
                            | Value::Str(..)
                            | Value::Array(..)
                            | Value::Dict(..)
                            | Value::Module(..)
                            | Value::Datetime(..)
                            | Value::Func(..)
                            | Value::Content(..)
                            | Value::LocatedContent(..)
                            | Value::Auto
                            | Value::Length(..)
                            | Value::Relative(..)
                            | Value::Ratio(..)
                            | Value::Angle(..)
                            | Value::Color(..)
                            | Value::Stroke(..)
                            | Value::Fraction(..)
                            | Value::Align(..)
                            | Value::Location(..)
                            | Value::Gradient(..)
                            | Value::Regex(..)
                            | Value::Tiling(..)
                            | Value::Bytes(..)
                            | Value::Decimal(..)
                            | Value::Duration(..)
                            | Value::Version(..)
                            | Value::Selector(..)
                            | Value::Symbol(..)
                            | Value::Args(..)
                            | Value::State(..)
                            | Value::Counter(..)
                            | Value::Label(..)
                            | Value::Dir(..)
                            | Value::Path(..)
                            | Value::Type(..)
                            | Value::SpotColorant(..) => value_to_display_content(value),
                        };
                        if let Some(content) = display {
                            let content = if ctx.target == EvalTarget::Html
                                && child.kind() == SyntaxKind::ContentBlock
                                && has_effective_page_rule(&content)
                            {
                                Content::styled(
                                    content,
                                    crate::entities::style::Styles::new().push_custom(
                                        "eval.page.container",
                                        Value::Bool(true),
                                    ),
                                )
                            } else {
                                content
                            };
                            let content =
                                if !own_content && matches!(content, Content::Raw(_)) {
                                    rules::intercept_content(content, ctx, engine)?
                                } else {
                                    content
                                };
                            let content =
                                crate::compiler::realize::capture_table_insertion(
                                    content, ctx, engine,
                                )?;
                            let content =
                                if ctx.realizing_show_rules && !ctx.defer_show_rules {
                                    rules::apply::realize_inserted_occurrences(
                                        content, ctx, engine,
                                    )
                                    .map_err(
                                        |mut errors| {
                                            for error in &mut errors {
                                                if error.span.is_detached() {
                                                    error.span = child.span();
                                                }
                                            }
                                            errors
                                        },
                                    )?
                                } else {
                                    content
                                };
                            let content = crate::compiler::realize::sequences::capture_at(
                                content,
                                child.span(),
                                ctx,
                                engine,
                            );
                            let content = if ctx.defer_show_rules {
                                rules::textual::capture_local_output(content, ctx, engine)
                            } else {
                                content
                            };
                            append_markup_sequence(&mut parts, content, capture_origin);
                        }
                    }
                }
            }
        }
        if matches!(child.kind(), SyntaxKind::SetRule | SyntaxKind::ShowRule) {
            list_scope_start = parts.len();
            label_scope_start = parts.len();
            if ctx.apply_show_rules {
                if let Some(scope) = crate::compiler::realize::sequences::snapshot(engine)
                {
                    sequence_scopes.push((parts.len(), scope));
                    if !whole_scopes.is_empty() {
                        sequence_generations.push(whole_generation);
                    }
                }
            }
        }
        textual_snapshots.resize(parts.len(), snapshot);

        // P373/P431: fronteira de `#set` — o delta completo mudou vs o estado
        // corrente. Regista `(parts.len(), Styles do delta introduzido)` e actualiza
        // o corrente. (Só o `#set` muta `engine.styles` neste loop; o `#set` não
        // produz `part`, logo `parts.len()` é o início da cauda que este `#set`
        // escopa.)
        let cur = engine.styles.collapse();
        if cur != running_delta {
            let styles = cur.diff_styles(&running_delta);
            boundaries.push((parts.len(), styles));
            if !whole_scopes.is_empty() {
                style_generations.push(whole_generation);
            }
            running_delta = cur;
        }
    }

    if normalize_spaces {
        intercept_lists(&mut parts, list_scope_start, ctx, engine)?;
        if let Some(last) = textual_snapshots.last().cloned() {
            textual_snapshots.resize(parts.len(), last);
        }
    }
    // P373: fold de dentro para fora — cada fronteira embrulha a sua cauda
    // (`parts[idx..]`) no delta do seu `#set`, produzindo o aninhamento
    // `Styled(A, [X, Styled(B, [Y])])` (escopo léxico, fiel ao vanilla). `#set`
    // único → 1 fronteira → 1 wrap = comportamento de antes (content-preserving).
    let mut consumed = rules::textual::realize_textual_parts(
        &mut parts,
        &textual_snapshots,
        &boundaries,
        ctx,
        engine,
        normalize_spaces,
    )?;
    if whole_scopes.is_empty() {
        let mut styles = boundaries.into_iter().rev().peekable();
        let mut sequences = sequence_scopes.into_iter().rev().peekable();
        while styles.peek().is_some() || sequences.peek().is_some() {
            let take_sequence = sequences.peek().is_some_and(|(index, _)| {
                styles.peek().is_none_or(|(style_index, _)| index >= style_index)
            });
            if take_sequence {
                let (index, scope) = sequences.next().unwrap();
                close_sequence_tail(
                    index,
                    scope,
                    sequence_origin,
                    &mut parts,
                    &mut consumed,
                    ctx,
                );
            } else {
                let (index, delta) = styles.next().unwrap();
                close_style_tail(index, delta, &mut parts, &mut consumed);
            }
        }
    } else {
        let mut events = Vec::new();
        for (serial, ((index, delta), generation)) in
            boundaries.into_iter().zip(style_generations).enumerate()
        {
            events.push((
                index,
                generation,
                0,
                serial,
                TailAction::Style(Box::new(delta)),
            ));
        }
        for (serial, ((index, scope), generation)) in
            sequence_scopes.into_iter().zip(sequence_generations).enumerate()
        {
            events.push((index, generation, 1, serial, TailAction::Sequence(scope)));
        }
        for (serial, (index, generation, recipe)) in whole_scopes.into_iter().enumerate()
        {
            events.push((
                index,
                generation,
                2,
                serial,
                TailAction::Whole(Box::new(recipe)),
            ));
        }
        events.sort_by_key(|(index, generation, rank, serial, _)| {
            (*index, *generation, *rank, *serial)
        });
        for (index, _, _, _, action) in events.into_iter().rev() {
            match action {
                TailAction::Style(delta) => {
                    close_style_tail(index, *delta, &mut parts, &mut consumed)
                }
                TailAction::Sequence(scope) => close_sequence_tail(
                    index,
                    scope,
                    sequence_origin,
                    &mut parts,
                    &mut consumed,
                    ctx,
                ),
                TailAction::Whole(recipe) => {
                    let tail = Content::sequence(
                        parts
                            .split_off(index)
                            .into_iter()
                            .zip(consumed.split_off(index))
                            .filter_map(|(part, consumed)| (!consumed).then_some(part))
                            .collect(),
                    );
                    let product = recipe.apply(tail, ctx, engine)?;
                    append_markup_sequence(&mut parts, product, capture_origin);
                    consumed.resize(parts.len(), false);
                }
            }
        }
    }

    // P863: as show rules de elemento (NodeKind) são interceptadas nos pontos
    // de construção do conteúdo, mas os parágrafos são sintetizados a partir de
    // vários nós de texto/`Space`/`Parbreak`. Aplica-se apenas as regras
    // `NodeKind::Par` ao fluxo montado, para que `#show par: ...` possa realizar
    // e transformar os parágrafos sem re-disparar regras textuais já aplicadas
    // ao grupo normalizado acima.
    Ok(Value::Content(rules::intercept_paragraphs(
        Content::sequence(
            parts
                .into_iter()
                .zip(consumed)
                .filter_map(|(part, consumed)| (!consumed).then_some(part))
                .collect(),
        ),
        ctx,
        engine,
    )?))
}

/// Agrupa os itens de um trecho e aplica as regras de conjunto em vigor.
fn intercept_lists(
    parts: &mut Vec<Content>,
    start: usize,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<()> {
    let tail = Content::Sequence(parts[start..].to_vec().into());
    let shown = crate::compiler::realize::lists::intercept(tail, ctx, engine)?;
    if let Content::Sequence(shown) = shown {
        parts.truncate(start);
        parts.extend(shown.iter().cloned());
    }
    Ok(())
}

/// Labels literais e valores Label têm a mesma associação no fluxo local.
/// O corpo já passou pela intercepção própria; só aplicar regras de label.
fn attach_label(
    parts: &mut [Content],
    name: String,
    span: Span,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<()> {
    let target = parts.iter_mut().rev().find(|part| {
        !matches!(
            part.source_body(),
            Content::Space
                | Content::SpaceFromNewline
                | Content::Parbreak
                | Content::Empty
        )
    });
    if let Some(target) = target {
        let body = std::mem::replace(target, Content::Empty);
        let labelled = Content::label_auto(name, body);
        *target = rules::intercept_labelled(labelled, ctx, engine)?;
    } else {
        engine.sink.warn_diagnostic(SourceDiagnostic::warning(
            span,
            crate::entities::source_result::Message::new(
                crate::entities::source_result::MessageKey::LabelNotAttached,
                vec![crate::entities::source_result::MessageArg::Name(name.to_string())],
            ),
        ));
    }
    Ok(())
}

/// A value keeps its immediate interpolated children; the realized flow
/// expands sequences only after its causal capture has had access to them.
fn has_effective_page_rule(content: &Content) -> bool {
    let mut found = false;
    content.visit_content_static(&mut |node| {
        if let Content::SetPage(page) = node {
            found |= page.as_ref() != &crate::entities::content::SetPageDelta::default();
            return false;
        }
        if let Content::PageRun(page) = node {
            found |= has_effective_page_rule(&page.body);
            return false;
        }
        true
    });
    found
}

fn append_markup_sequence(
    parts: &mut Vec<Content>,
    content: Content,
    preserve_source: bool,
) {
    if preserve_source {
        parts.push(content);
        return;
    }
    match content {
        Content::Source(e)
            if matches!(
                e.body.source_body(),
                Content::Ref(_)
                    | Content::Repeat(_)
                    | Content::Place(_)
                    | Content::SetPage(_)
                    | Content::Heading(_)
                    | Content::OutlineEntry(_)
                    | Content::FootnoteEntry(_)
                    | Content::Shape(_)
                    | Content::Cite(_)
                    | Content::Stack(_)
                    | Content::Grid(_)
            ) =>
        {
            parts.push(Content::Source(e));
        }
        Content::Source(e) => append_markup_sequence(parts, e.body.clone(), false),
        Content::Sequence(children) => {
            for child in children.iter().cloned() {
                append_markup_sequence(parts, child, false);
            }
        }
        Content::ShowRecipe(..)
        | Content::Realized(..)
        | Content::Located(..)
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
        | Content::Repeat(..)
        | Content::Columns(..)
        | Content::Metadata(..)
        | Content::State(..)
        | Content::StateUpdate(..)
        | Content::StateDisplay(..)
        | Content::CounterDisplayCallback(..)
        | Content::ContextBlock(..)
        | Content::Dynamic(..)
        | Content::TableCell(..)
        | Content::Table(..) => parts.push(content),
    }
}

/// Display a value at markup, lexical code-tail and math insertion boundaries.
/// Markup handles its own None/Label semantics before this shared adapter.
/// A value without its own presentation is shown as inline `typc` code.
pub(crate) fn value_to_display_content(value: Value) -> Option<Content> {
    match value {
        Value::Content(content) => Some(content),
        Value::LocatedContent(content, _) => Some(content.into_content()),
        Value::Str(text) => Some(Content::Text(text)),
        Value::Auto => Some(Content::raw("auto", Some("typc".into()), false)),
        Value::Bool(value) => Some(Content::raw(
            if value { "true" } else { "false" },
            Some("typc".into()),
            false,
        )),
        length @ Value::Length(_) => Some(Content::raw(
            crate::compiler::eval::repr::repr_value(&length),
            Some("typc".into()),
            false,
        )),
        Value::Symbol(symbol) => Some(Content::Symbol(symbol.value)),
        Value::State(state) => {
            Some(Content::state(state.key.to_string(), state.init.as_ref().clone()))
        }
        Value::Counter(_) | Value::None => None,
        Value::Version(version) => {
            let text = version.to_string();
            if text.is_empty() {
                None
            } else {
                Some(Content::Text(text.into()))
            }
        }
        // Numeric display differs from constructor-form repr.
        Value::Int(value) => {
            Some(Content::Text(crate::compiler::stdlib::state::display_int(value).into()))
        }
        Value::Float(value) => Some(Content::Text(
            crate::compiler::stdlib::state::display_float(value).into(),
        )),
        Value::Decimal(value) => Some(Content::Text(
            crate::compiler::stdlib::state::display_decimal(&value).into(),
        )),
        module @ Value::Module(..) => {
            let text = crate::compiler::eval::repr::repr_value(&module);
            (!text.is_empty()).then(|| Content::Text(text.into()))
        }
        other @ (Value::Array(..)
        | Value::Dict(..)
        | Value::Datetime(..)
        | Value::Func(..)
        | Value::Relative(..)
        | Value::Ratio(..)
        | Value::Angle(..)
        | Value::Color(..)
        | Value::Stroke(..)
        | Value::Fraction(..)
        | Value::Align(..)
        | Value::Location(..)
        | Value::Gradient(..)
        | Value::Regex(..)
        | Value::Tiling(..)
        | Value::Bytes(..)
        | Value::Duration(..)
        | Value::Selector(..)
        | Value::Args(..)
        | Value::Label(..)
        | Value::Dir(..)
        | Value::Path(..)
        | Value::Type(..)
        | Value::SpotColorant(..)) => {
            let text = crate::compiler::eval::repr::repr_value(&other);
            (!text.is_empty())
                .then(|| Content::raw(text.as_str(), Some("typc".into()), false))
        }
    }
}

/// Avalia o corpo de um nó de markup como Content.
pub(super) fn eval_markup_body(
    node: &SyntaxNode,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    match eval_markup(node, scopes, ctx, engine)? {
        Value::Content(c) => Ok(c),
        _ => Ok(Content::Empty),
    }
}

#[cfg(test)]
mod smoke {
    #[test]
    fn modulo_compila_e_carrega() {}
}

#[cfg(test)]
mod sequence_r3_markup_tests {
    use super::*;

    #[test]
    fn sequence_r3_markup_value_keeps_source_sequence_while_flow_expands_it() {
        let id = crate::entities::file_id::FileId::from_raw(
            std::num::NonZeroU16::new(1).unwrap(),
        );
        let span = Span::from_range(id, 10..20);
        let inner = Content::sequence(vec![Content::text("A"), Content::text("B")])
            .with_source_span(span);
        let mut value = Vec::new();
        append_markup_sequence(&mut value, inner.clone(), true);
        assert_eq!(value.len(), 1);
        assert!(matches!(value[0].source_body(), Content::Sequence(_)));
        assert_eq!(value[0].source_span(), span);
        let mut flow = Vec::new();
        append_markup_sequence(&mut flow, inner.clone(), false);
        assert_eq!(flow.len(), 2);
        assert_eq!(flow[0].plain_text(), "A");
        assert_eq!(flow[1].plain_text(), "B");
        assert!(matches!(inner.source_body(), Content::Sequence(_)));
    }
}

#[cfg(test)]
mod v16_c_display_tests {
    use super::*;

    use crate::contracts::world::World;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    use crate::entities::{file_id::FileId, font_book::FontBook, source::Source};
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
    fn world(text: &str) -> MemoryWorld {
        let id = FileId::from_raw(std::num::NonZeroU16::new(1).unwrap());
        MemoryWorld {
            library: Library::new(),
            book: FontBook::new(),
            source: Source::new(id, text.into()).expect("valid Source test fixture"),
        }
    }

    fn rich() -> Content {
        Content::heading(1, Content::strong(Content::text("RICH")))
    }
    fn located() -> Value {
        Value::LocatedContent(
            crate::entities::value::IntrospectedContent::new(rich(), None),
            crate::entities::locator::Locator::new().next(),
        )
    }
    fn assert_rich(content: &Content) {
        let mut headings = 0;
        let mut strong = 0;
        content.visit_content_static(&mut |node| {
            if let Content::Heading(h) = node {
                headings += 1;
                assert_eq!(h.body.plain_text(), "RICH");
            }
            if let Content::Strong(s) = node {
                strong += 1;
                assert_eq!(s.body.plain_text(), "RICH");
            }
            true
        });
        assert_eq!((headings, strong), (1, 1), "rich content lost: {content:?}");
    }
    fn inserted(source: &str) -> Content {
        use comemo::Track;
        let world = world(source);
        let library = Library::with_global(super::super::make_stdlib(
            &crate::contracts::world::SysInputs::default(),
        ));
        let mut library = library;
        library.global.define(
            "text",
            Value::Func(crate::entities::func::Func::native(
                "text",
                crate::compiler::stdlib::native_text,
            )),
        );
        let mut scopes = Scopes::new(Some(&library));
        scopes.define("located", located());
        let metrics = crate::compiler::layout::FixedMetrics;
        let route = Route::root().with_id(world.main());
        let mut styles = StyleChain::default_chain();
        let mut rules = Arc::from([]);
        let mut guards = Vec::new();
        let mut sink = Sink::new();
        let mut tracked = sink.track_mut();
        let mut engine = Engine {
            world: &world,
            font_metrics: &metrics,
            route: route.track(),
            styles: &mut styles,
            show_rules: &mut rules,
            active_guards: &mut guards,
            current_file: world.main(),
            sink: &mut tracked,
        };
        let mut ctx = EvalContext::new();
        eval_markup(world.source.root(), &mut scopes, &mut ctx, &mut engine)
            .expect("source-level display route must evaluate");
        let Some(Value::Content(content)) = scopes.get("result") else {
            panic!("expected result content")
        };
        content.clone()
    }
    #[test]
    fn repeat_markup_preserves_actual_eval_to_layout_diagnostic_origin() {
        use crate::entities::{
            ast::{
                expr::{Expr, FuncCall},
                AstNode,
            },
            syntax_node::SyntaxNode,
        };
        fn repeat_call(node: &SyntaxNode) -> Option<FuncCall<'_>> {
            if let Some(Expr::FuncCall(call)) = Expr::from_untyped(node) {
                if matches!(call.callee(), Expr::Ident(name) if name.as_str() == "repeat")
                {
                    return Some(call);
                }
            }
            node.children().find_map(repeat_call)
        }
        let prefix = "#set page(width: 220pt, height: auto, margin: 10pt)\n#set text(font: \"DejaVu Sans\", size: 11pt)\n#set page(width: auto, height: auto, margin: 10pt)\n";
        for tail in ["#repeat([X])\n", "#let repeated = repeat([X])\n#repeated\n"] {
            let text = format!("{prefix}{tail}");
            let world = world(&text);
            let call = repeat_call(world.source.root()).expect("real Repeat call AST");
            let start = text.find("repeat(").unwrap();
            let end = start + "repeat([X])".len();
            assert_eq!(world.source.span_byte_range(call.span()), Some(start..end));
            let module = crate::compiler::eval::eval_for_test(&world, &world.source)
                .expect("actual document evaluation succeeds before layout");
            let document = crate::compiler::layout::layout(module.content().unwrap());
            assert_eq!(document.layout_errors.len(), 1);
            let error = &document.layout_errors[0];
            assert_eq!(error.described(), "RepeatUnbounded");
            assert_eq!(error.span, call.span(), "{tail}");
            assert_eq!(world.source.span_byte_range(error.span), Some(start..end));
        }
    }

    #[test]
    fn place_markup_preserves_actual_eval_to_layout_diagnostic_origin() {
        use crate::entities::{
            ast::{
                expr::{Expr, FuncCall},
                AstNode,
            },
            syntax_node::SyntaxNode,
        };
        fn place_call(node: &SyntaxNode) -> Option<FuncCall<'_>> {
            if let Some(Expr::FuncCall(call)) = Expr::from_untyped(node) {
                if matches!(call.callee(), Expr::Ident(name) if name.as_str() == "place")
                {
                    return Some(call);
                }
            }
            node.children().find_map(place_call)
        }
        for (call_text, key) in [
            ("place(auto)[Hello]", "PlaceAutoNeedsFloat"),
            (
                "place(center + horizon, float: true)[Hello]",
                "FigureFloatPlacementVertical",
            ),
            ("place(top, scope: \"parent\")[Hello]", "PlaceParentNeedsFloat"),
        ] {
            let text = format!("#{call_text}\n");
            let world = world(&text);
            let call = place_call(world.source.root()).expect("real Place call AST");
            assert_eq!(
                world.source.span_byte_range(call.span()),
                Some(1..text.len() - 1)
            );
            let module = crate::compiler::eval::eval_for_test(&world, &world.source)
                .expect("actual document evaluation succeeds before layout");
            let document = crate::compiler::layout::layout(module.content().unwrap());
            assert_eq!(document.layout_errors.len(), 1, "{call_text}");
            let error = &document.layout_errors[0];
            assert_eq!(error.described(), key);
            assert_eq!(error.span, call.span(), "{call_text}");
        }
    }

    #[test]
    fn v16_c_located_display_preserves_rich_body() {
        assert_rich(
            &value_to_display_content(located()).expect("content is displayable"),
        );
    }
    #[test]
    fn v16_c_located_display_markup_route() {
        assert_rich(&inserted("#let result = [#located]"));
    }
    #[test]
    fn v16_c_located_display_code_tail_route() {
        assert_rich(&inserted("#let result = {set text(size:12pt);located}"));
    }
    #[test]
    fn v16_c_located_display_math_route() {
        assert_rich(&inserted("#let result = $ #located $"));
    }
    #[test]
    fn v16_c_display_preserves_scalars_raw_and_empty() {
        assert_eq!(
            value_to_display_content(Value::Float(1.0)).unwrap().plain_text(),
            "1"
        );
        assert!(matches!(value_to_display_content(Value::Auto), Some(Content::Raw(_))));
        assert!(matches!(
            value_to_display_content(Value::Bool(false)),
            Some(Content::Raw(_))
        ));
        assert!(value_to_display_content(Value::None).is_none());
        assert!(matches!(
            value_to_display_content(Value::Content(Content::Empty)),
            Some(Content::Empty)
        ));
        assert_rich(&value_to_display_content(Value::Content(rich())).unwrap());
    }

    #[test]
    fn v16_c_displayed_numbers_use_the_minus_sign() {
        let shown = |value| value_to_display_content(value).unwrap().plain_text();
        assert_eq!(shown(Value::Int(-3)), "\u{2212}3");
        assert_eq!(shown(Value::Float(-1.5)), "\u{2212}1.5");
        let decimal = crate::entities::decimal::Decimal::from_str("-2.5").unwrap();
        assert_eq!(shown(Value::Decimal(decimal)), "\u{2212}2.5");
    }

    #[test]
    fn displayed_values_other_than_text_are_inline_typc_raw() {
        for (value, expected) in [
            (Value::Array(vec![Value::Int(1), Value::Int(2)]), "(1, 2)"),
            (Value::Type(crate::entities::value::Type::Int), "int"),
            (Value::Fraction(2.0), "2fr"),
        ] {
            let displayed = value_to_display_content(value).unwrap();
            let Content::Raw(raw) = displayed else {
                panic!("expected inline code: {displayed:?}")
            };
            assert_eq!(raw.text, expected);
            assert_eq!(raw.lang.as_deref(), Some("typc"));
            assert!(!raw.block);
        }
    }

    #[test]
    fn raw_show_rule_applies_to_a_displayed_array() {
        let content = inserted("#show raw: it => [shown]\n#let result = [#(1, 2)]");
        let mut raws = 0;
        content.visit_content_static(&mut |node| {
            raws += usize::from(matches!(node, Content::Raw(_)));
            true
        });
        assert!(content.plain_text().contains("shown"), "{content:?}");
        assert!(raws <= 1);
    }

    #[test]
    fn remaining_length_display_is_inline_typc_raw() {
        use crate::entities::layout_types::Length;
        for (length, expected) in [
            (Length::pt(158.33), "158.33pt"),
            (Length::em(1.5), "1.5em"),
            (Length::pt(12.0) + Length::em(0.5), "12pt + 0.5em"),
        ] {
            let displayed = value_to_display_content(Value::Length(length)).unwrap();
            let Content::Raw(raw) = displayed else {
                panic!("Length display must retain Raw morphology: {displayed:?}")
            };
            assert_eq!(raw.text, expected);
            assert_eq!(raw.lang.as_deref(), Some("typc"));
            assert!(!raw.block);
        }
    }

    #[test]
    fn remaining_length_display_markup_and_code_tail_keep_raw() {
        for source in [
            "#let result = [#(158.33pt)]",
            "#let value = 158.33pt\n#let result = [#value]",
            "#let result = {set text(size:12pt); 158.33pt}",
        ] {
            let content = inserted(source);
            let mut raws = Vec::new();
            content.visit_content_static(&mut |node| {
                if let Content::Raw(raw) = node {
                    raws.push((raw.text.to_string(), raw.lang.clone(), raw.block));
                }
                true
            });
            assert_eq!(raws.len(), 1, "{source}: {content:?}");
            assert_eq!(raws[0].0, "158.33pt");
            assert_eq!(raws[0].1.as_deref(), Some("typc"));
            assert!(!raws[0].2);
        }
    }

    #[test]
    fn remaining_length_display_runs_raw_replacement_once() {
        for source in [
            "#let result = [#show raw: it => [RAW#it.text]\n#(158.33pt)]",
            "#let result = {show raw: it => [RAW#it.text]; set text(size:12pt); 158.33pt}",
        ] {
            let content = inserted(source);
            assert_eq!(content.plain_text().trim(), "RAW158.33pt", "{source}");
        }
    }

    #[test]
    fn remaining_html_page_origin_survives_markup_flattening() {
        use crate::entities::content::SetPageDelta;
        let span = Span::from_range(
            FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
            5..25,
        );
        let page = Content::SetPage(Arc::new(SetPageDelta::default()));
        let mut parts = Vec::new();
        append_markup_sequence(&mut parts, page.with_source_span(span), false);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].source_span(), span);
        assert!(matches!(parts[0].source_body(), Content::SetPage(_)));
    }
    #[test]
    fn remaining_markup_statement_space_matches_canonical_ast() {
        for source in
            ["P#set text(size:12pt)\nQ", "P#let n = 1\nQ", "P#show text: it => it\nQ"]
        {
            let world = world(source);
            let module = crate::compiler::eval::eval_for_test(&world, &world.source)
                .expect("valid source-level statement");
            let content = module.content().expect("evaluated markup");
            assert_eq!(content.plain_text(), "PQ", "{source}: {content:?}");
        }
    }

    #[test]
    fn remaining_markup_keeps_literal_semicolon_and_paragraph_boundaries() {
        for source in ["P Q", "P#let n = 1; Q"] {
            let world = world(source);
            let module = crate::compiler::eval::eval_for_test(&world, &world.source)
                .expect("valid whitespace control");
            assert_eq!(module.content().unwrap().plain_text(), "P Q", "{source}");
        }
        let world = world("P#set text(size:12pt)\n\nQ");
        let module = crate::compiler::eval::eval_for_test(&world, &world.source)
            .expect("valid paragraph control");
        let mut breaks = 0;
        module.content().unwrap().visit_content_static(&mut |node| {
            breaks += usize::from(matches!(node, Content::Parbreak));
            true
        });
        assert_eq!(breaks, 1, "blank line must retain the paragraph boundary");
    }
}

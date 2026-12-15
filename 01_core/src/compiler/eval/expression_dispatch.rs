//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/expression_dispatch.md
//! @prompt-hash c8389cc3
//! @layer L1
//! @updated 2026-10-07

use super::*;
use crate::compiler::stdlib::{key_diag, message_diags};
use crate::entities::source_result::{Message, MessageArg, MessageKey};

enum CodeTail {
    Set(Box<CodeSetTail>),
    Whole { prefix: Value, span: Span, recipe: Box<super::whole_recipe::WholeRecipe> },
}

struct CodeSetTail {
    prefix: Value,
    styles: crate::entities::style::Styles,
    span: Span,
    carrier: Option<Content>,
    recipe: crate::entities::content::ShowRecipeContent,
}

fn style_code_tail(content: Content, styles: crate::entities::style::Styles) -> Content {
    match content {
        Content::Source(source) => {
            style_code_tail(source.body.clone(), styles).with_source_span(source.span)
        }
        Content::Styled(inner) => {
            if inner
                .styles
                .delta()
                .custom
                .iter()
                .rev()
                .find(|(key, _)| key == "equation.constructor")
                .is_some_and(|(_, value)| matches!(value, Value::Bool(true)))
            {
                return Content::styled(Content::Styled(inner), styles);
            }
            let styles = StyleChain::empty()
                .push_styles(&styles)
                .push_styles(&inner.styles)
                .collapse();
            Content::styled(
                inner.body.clone(),
                crate::entities::style::Styles::from_delta(styles),
            )
        }
        other => Content::styled(other, styles),
    }
}

/// ``cannot access variable `{name}` because the `{feature}` feature is not
/// enabled`` with the hints of the language.
fn variable_feature_diag(span: Span, name: &str, feature: &str) -> SourceDiagnostic {
    key_diag(
        span,
        MessageKey::VariableFeatureNotEnabled,
        vec![MessageArg::Name(name.to_string()), MessageArg::Name(feature.to_string())],
    )
    .with_hint(Message::new(
        MessageKey::TryEnablingFeature,
        vec![MessageArg::Name(feature.to_string())],
    ))
    .with_hint(Message::new(MessageKey::SeeCompilerFeatures, vec![]))
}

/// `cannot spread {type} into array|dictionary`.
fn key_diags_spread(span: Span, key: MessageKey, value: Value) -> Vec<SourceDiagnostic> {
    vec![key_diag(
        span,
        key,
        vec![MessageArg::Type(vanilla_type_name(&value).to_string())],
    )]
}

fn warn_discarded_output(output: &Value, ctx: &EvalContext, engine: &mut Engine<'_>) {
    if let Some(FlowEvent::Return(span, Some(_), false)) = &ctx.flow {
        if let Value::Content(c) = output {
            let mut warning = SourceDiagnostic::warning(
                *span,
                Message::new(MessageKey::ReturnDiscardsContent, vec![]),
            )
            .with_hint(Message::new(MessageKey::TryOmitReturn, vec![]));
            if content_has_state_or_counter(c) {
                warning = warning.with_hint(Message::new(
                    MessageKey::StateCounterUpdatesNeedDocument,
                    vec![],
                ));
            }
            engine.sink.warn_diagnostic(warning);
        }
    }
}

fn dict_key(key: &Value, span: Span) -> SourceResult<EcoString> {
    if let Value::Symbol(symbol) = key {
        return Ok(symbol.value.clone());
    }
    let Value::Str(text) = key else {
        return Err(crate::compiler::stdlib::found_diags(span, &["string"], key));
    };
    Ok(text.clone())
}

pub(crate) fn eval_expr(
    expr: Expr<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let span = expr.span();
    let rule_statement = std::mem::take(&mut ctx.rule_statement);
    if !rule_statement && matches!(expr, Expr::SetRule(_) | Expr::ShowRule(_)) {
        let key = if matches!(expr, Expr::SetRule(_)) {
            MessageKey::SetOnlyDirectlyInBlocks
        } else {
            MessageKey::ShowOnlyDirectlyInBlocks
        };
        return Err(vec![SourceDiagnostic::error(span, Message::new(key, vec![]))]);
    }
    let previous = ctx.replace_context_read_styles(engine.styles.clone());
    let previous_file = ctx.replace_context_read_file(Some(engine.current_file));
    let previous_rules = ctx.replace_context_read_rules(
        engine.show_rules.clone(),
        engine.active_guards.clone(),
    );
    let result = eval_expr_inner(expr, scopes, ctx, engine).map(|value| {
        let content_origin_required =
            matches!(expr, Expr::ContentBlock(_) | Expr::CodeBlock(_))
                || (ctx.defer_show_rules && !engine.show_rules.is_empty());
        match value {
            Value::Func(func) => Value::Func(func.with_diagnostic_span(span)),
            Value::Content(content) => {
                if content_origin_required
                    || matches!(content.source_body(), Content::Ref(_))
                {
                    Value::Content(content.with_source_span(span))
                } else {
                    Value::Content(content)
                }
            }
            other => other,
        }
    });
    ctx.replace_context_read_styles(previous);
    ctx.replace_context_read_file(previous_file);
    ctx.replace_context_read_rules(previous_rules.0, previous_rules.1);
    result
}

fn eval_expr_inner(
    expr: Expr<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    match expr {
        Expr::Int(node) => {
            let text = node.to_untyped().text_str();
            int_literal(text).map(Value::Int).map_err(|error| {
                vec![int_literal_error(node.to_untyped().span(), text, error)]
            })
        }
        Expr::Float(node) => Ok(Value::Float(node.get())),
        Expr::Str(node) => Ok(Value::Str(EcoString::from(node.get()?))),
        Expr::Bool(node) => Ok(Value::Bool(node.get())),
        Expr::None(_) => Ok(Value::None),
        Expr::Auto(_) => Ok(Value::Auto),

        Expr::Ident(ident) => {
            let name = ident.as_str();
            if name == "asset" {
                if let Some(value) = scopes.get(name) {
                    return Ok(value.clone());
                }
                if !ctx
                    .features
                    .contains(crate::entities::compiler_features::Feature::Bundle)
                {
                    return Err(vec![variable_feature_diag(
                        ident.span(),
                        "asset",
                        "bundle",
                    )]);
                }
            }
            if name == "html"
                && !ctx
                    .features
                    .contains(crate::entities::compiler_features::Feature::Html)
            {
                return Err(vec![variable_feature_diag(ident.span(), "html", "html")]);
            }
            // P772r — hint de subtracção quando o nome contém hífen,
            // paridade vanilla `foundations/scope.rs::unknown_variable`.
            scopes
                .get(name)
                .cloned()
                .ok_or_else(|| vec![bindings::unknown_variable(ident.span(), name)])
        }

        Expr::LetBinding(binding) => bindings::eval_let(binding, scopes, ctx, engine),

        Expr::CodeBlock(code_block) => {
            let textual_frame = rules::textual::enter_scope(ctx, engine);
            let previous_defer = ctx.defer_show_rules;
            // Bloco de código — styles e show_rules locais (atomização
            // Passos 94 e 95). `#set`/`#show` dentro do bloco mutam as
            // cópias locais mas não afectam o chamador. Engine
            // reconstruído localmente (ADR-0044, Passo 109).
            let mut local_styles = engine.styles.clone();
            let insertion_styles = local_styles.clone();
            let insertion_rules = engine.show_rules.clone();
            let mut local_show_rules = Arc::clone(engine.show_rules);
            let mut local_sink = TrackedMut::reborrow_mut(&mut *engine.sink);
            let mut output = Value::None;
            let mut tails: Vec<CodeTail> = Vec::new();
            let mut styled_set_tail = false;
            let mut set_tail_rules = Arc::clone(engine.show_rules);
            // **P772l** — paridade vanilla `ast::CodeBlock::eval`
            // (`typst-eval/src/code.rs:317-323`): o bloco introduz um
            // âmbito léxico próprio via `scopes.enter()`/`exit()`. Sem isto,
            // um `let` interno mutava o âmbito do chamador directamente —
            // medido: `#let x = 1; #{ let x = 2; x }; #x` devolvia `2, 2`
            // em vez de `2, 1` (shadowing vazava para fora do bloco).
            scopes.enter();
            let result = (|| {
                let mut local_engine = Engine {
                    world: engine.world,
                    font_metrics: engine.font_metrics,
                    route: engine.route,
                    styles: &mut local_styles,
                    show_rules: &mut local_show_rules,
                    active_guards: &mut *engine.active_guards,
                    current_file: engine.current_file,
                    sink: &mut local_sink,
                };
                for expr in code_block.body().exprs() {
                    // **P728** — o valor do bloco é o `join` sequencial dos
                    // valores das expressões (paridade vanilla
                    // `typst-eval/src/code.rs:57` + `ops::join`), não só o
                    // da última. Medido: `{ (1,); (2,) }` → `(1, 2)`.
                    let span = expr.span();
                    if let Expr::ShowRule(rule) = expr {
                        if rule.selector().is_none() {
                            let recipe = super::whole_recipe::WholeRecipe::capture(
                                rule,
                                scopes,
                                ctx,
                                &mut local_engine,
                            )?;
                            if ctx.flow.is_some() {
                                break;
                            }
                            tails.push(CodeTail::Whole {
                                prefix: std::mem::replace(&mut output, Value::None),
                                span,
                                recipe: Box::new(recipe),
                            });
                            ctx.defer_show_rules = true;
                            continue;
                        }
                    }
                    if matches!(expr, Expr::SetRule(_)) {
                        let before = local_engine.styles.clone();
                        ctx.rule_statement = true;
                        let carrier = eval_expr(expr, scopes, ctx, &mut local_engine)?;
                        if ctx.flow.is_some() {
                            break;
                        }
                        let styles = crate::entities::style::Styles::from_delta(
                            local_engine
                                .styles
                                .local_delta_since(&before)
                                .expect("set styles must descend from their entry"),
                        );
                        styled_set_tail |=
                            !styles.is_empty() || !styles.delta().declared.is_empty();
                        set_tail_rules = Arc::clone(local_engine.show_rules);
                        tails.push(CodeTail::Set(Box::new(CodeSetTail {
                            prefix: std::mem::replace(&mut output, Value::None),
                            styles,
                            span,
                            carrier: value_to_display_content(carrier),
                            recipe: crate::entities::content::ShowRecipeContent {
                                body: Content::Empty,
                                textual: false,
                                context_id_floor: ctx.next_context_id,
                                rules: local_engine
                                    .show_rules
                                    .iter()
                                    .filter(|r| {
                                        !insertion_rules
                                            .iter()
                                            .any(|base| base.id == r.id)
                                    })
                                    .cloned()
                                    .collect::<Vec<_>>()
                                    .into(),
                                styles: local_engine.styles.clone(),
                                guards: local_engine.active_guards.clone(),
                                file: local_engine.current_file,
                            },
                        })));
                        continue;
                    }
                    ctx.rule_statement = true;
                    let mut value = eval_expr(expr, scopes, ctx, &mut local_engine)?;
                    if let Value::LocatedContent(located, _) = &value {
                        if !Arc::ptr_eq(local_engine.show_rules, &insertion_rules) {
                            value = Value::Content(located.clone().into_content());
                        }
                    }
                    if let Value::Content(content) = &mut value {
                        *content = rules::textual::capture_local_output(
                            content.clone(),
                            ctx,
                            &local_engine,
                        );
                        *content = crate::compiler::realize::sequences::capture_at(
                            content.clone(),
                            span,
                            ctx,
                            &local_engine,
                        );

                        let local_delta = if styled_set_tail {
                            StyleChain::empty().collapse()
                        } else {
                            local_engine
                                .styles
                                .local_delta_since(&insertion_styles)
                                .expect("local styles must descend from CodeBlock entry")
                        };
                        let local_tail = !local_delta.is_empty()
                            || !Arc::ptr_eq(
                                local_engine.show_rules,
                                if styled_set_tail {
                                    &set_tail_rules
                                } else {
                                    &insertion_rules
                                },
                            );
                        if styled_set_tail
                            && !local_tail
                            && crate::compiler::realize::table_cells_needed(content)
                        {
                            // A fronteira lexical transportará a receita da cauda.
                        } else if local_tail
                            && crate::compiler::realize::table_cells_needed(content)
                        {
                            let recipe = Content::ShowRecipe(Arc::new(
                                crate::entities::content::ShowRecipeContent {
                                    body: content.clone(),
                                    textual: false,
                                    context_id_floor: ctx.next_context_id,
                                    rules: local_engine
                                        .show_rules
                                        .iter()
                                        .filter(|r| {
                                            !insertion_rules
                                                .iter()
                                                .any(|base| base.id == r.id)
                                        })
                                        .cloned()
                                        .collect::<Vec<_>>()
                                        .into(),
                                    styles: local_engine.styles.clone(),
                                    guards: local_engine.active_guards.clone(),
                                    file: local_engine.current_file,
                                },
                            ));
                            let mut styles =
                                crate::entities::style::Styles::from_delta(local_delta);
                            styles = styles
                                .push_custom(
                                    "eval.table.local.recipe",
                                    Value::Content(recipe),
                                )
                                .push_custom("eval.table.local", Value::Bool(true));
                            *content = Content::styled(content.clone(), styles);
                        } else {
                            *content = crate::compiler::realize::capture_table_insertion(
                                content.clone(),
                                ctx,
                                &mut local_engine,
                            )?;
                            if !styled_set_tail
                                && local_engine.styles.collapse()
                                    != insertion_styles.collapse()
                                && crate::compiler::realize::bare_math::needs_preparation(
                                    content,
                                )
                            {
                                *content = Content::styled(
                                    content.clone(),
                                    crate::entities::style::Styles::from_delta(
                                        local_engine.styles.collapse(),
                                    ),
                                );
                            }
                        }
                    }
                    output = operators::join(output, value)
                        .map_err(|msg| message_diags(span, msg))?;
                    if ctx.flow.is_some() {
                        break;
                    }
                }
                for tail in tails.into_iter().rev() {
                    match tail {
                        CodeTail::Set(tail) => {
                            let mut tail = *tail;
                            let raw_display = matches!(
                                output,
                                Value::Bool(_) | Value::Auto | Value::Length(_)
                            );
                            let mut content = value_to_display_content(output)
                                .unwrap_or(Content::Empty);
                            if raw_display {
                                content = rules::intercept_content(
                                    content,
                                    ctx,
                                    &mut local_engine,
                                )?;
                            }
                            if let Some(carrier) = tail.carrier {
                                content = Content::sequence(vec![carrier, content]);
                            }
                            if !tail.styles.is_empty()
                                || !tail.styles.delta().declared.is_empty()
                            {
                                if crate::compiler::realize::table_cells_needed(&content)
                                {
                                    tail.recipe.body = content.clone();
                                    tail.styles = tail
                                        .styles
                                        .push_custom(
                                            "eval.table.local.recipe",
                                            Value::Content(Content::ShowRecipe(
                                                Arc::new(tail.recipe),
                                            )),
                                        )
                                        .push_custom(
                                            "eval.table.local",
                                            Value::Bool(true),
                                        );
                                }
                                content = style_code_tail(
                                    content,
                                    tail.styles.push_custom(
                                        "eval.flow.scope",
                                        Value::Bool(true),
                                    ),
                                );
                            }
                            output =
                                operators::join(tail.prefix, Value::Content(content))
                                    .map_err(|message| {
                                        message_diags(tail.span, message)
                                    })?;
                        }
                        CodeTail::Whole { prefix, span, recipe } => {
                            warn_discarded_output(&output, ctx, &mut local_engine);
                            let content = value_to_display_content(output)
                                .unwrap_or(Content::Empty);
                            let content =
                                recipe.apply(content, ctx, &mut local_engine)?;
                            output = operators::join(prefix, Value::Content(content))
                                .map_err(|message| message_diags(span, message))?;
                        }
                    }
                }
                warn_discarded_output(&output, ctx, &mut local_engine);
                if let Some(FlowEvent::Return(
                    span,
                    Some(Value::Content(content)),
                    conditional,
                )) = ctx.flow.clone()
                {
                    ctx.flow = Some(FlowEvent::Return(
                        span,
                        Some(Value::Content(rules::textual::capture_local_output(
                            content,
                            ctx,
                            &local_engine,
                        ))),
                        conditional,
                    ));
                }
                Ok(output)
            })();
            scopes.exit();
            ctx.defer_show_rules = previous_defer;
            rules::textual::leave_scope(ctx, textual_frame);
            result
        }

        // **P715** — `Assign`/`AddAssign`/`SubAssign`/`MulAssign`/`DivAssign`
        // não podem avaliar `lhs` como valor (precisam do nome/local para
        // mutar) — intercepta antes do dispatch genérico de operadores.
        // Ver `bindings::eval_assign`.
        Expr::Binary(binary)
            if matches!(
                binary.op(),
                BinOp::Assign
                    | BinOp::AddAssign
                    | BinOp::SubAssign
                    | BinOp::MulAssign
                    | BinOp::DivAssign
            ) =>
        {
            bindings::eval_assign(binary, scopes, ctx, engine)
        }

        // **P728** — short-circuit de `and`/`or` (paridade vanilla
        // `apply_binary` em `typst-eval/src/ops.rs:52-66`): o segundo
        // operando só é avaliado se o primeiro não decidir o resultado.
        // Medido: `false and (1/0 == 0)` → `false` (sem erro de divisão).
        Expr::Binary(binary) if matches!(binary.op(), BinOp::And | BinOp::Or) => {
            let lhs = eval_expr(binary.lhs(), scopes, ctx, engine)?;
            let decided = matches!(
                (binary.op(), &lhs),
                (BinOp::And, Value::Bool(false)) | (BinOp::Or, Value::Bool(true))
            );
            if decided {
                Ok(lhs)
            } else {
                let rhs = eval_expr(binary.rhs(), scopes, ctx, engine)?;
                operators::eval_binary_op(binary.op(), lhs, rhs)
                    .map_err(|msg| message_diags(binary.span(), msg))
            }
        }

        Expr::Binary(binary) => {
            let lhs = eval_expr(binary.lhs(), scopes, ctx, engine)?;
            let rhs = eval_expr(binary.rhs(), scopes, ctx, engine)?;
            if let (BinOp::In | BinOp::NotIn, Value::Str(name), Value::Module(module)) =
                (binary.op(), &lhs, &rhs)
            {
                let found = module.scope().get(name).is_some()
                    && bindings::module_field_gate(&rhs, name, ctx.features).is_none();
                return Ok(Value::Bool(found == (binary.op() == BinOp::In)));
            }
            operators::eval_binary_op(binary.op(), lhs, rhs)
                .map_err(|msg| message_diags(binary.span(), msg))
        }

        Expr::Unary(unary) => {
            let operand = eval_expr(unary.expr(), scopes, ctx, engine)
                .map_err(|errors| negated_int_literal_error(unary, errors))?;
            operators::eval_unary_op(unary.op(), operand)
                .map_err(|msg| message_diags(unary.span(), msg))
        }

        Expr::Conditional(cond) => {
            control_flow::eval_conditional(cond, scopes, ctx, engine)
        }
        Expr::WhileLoop(loop_expr) => {
            control_flow::eval_while(loop_expr, scopes, ctx, engine)
        }
        Expr::ForLoop(loop_expr) => {
            control_flow::eval_for(loop_expr, scopes, ctx, engine)
        }

        Expr::Closure(c) => closures::eval_closure_expr(c, scopes, ctx, engine),
        Expr::FuncCall(c) => call_dispatch::eval_func_call(c, scopes, ctx, engine),

        Expr::Strong(s) => markup::eval_strong(s, scopes, ctx, engine),
        Expr::Emph(e) => markup::eval_emph(e, scopes, ctx, engine),
        Expr::Heading(h) => markup::eval_heading(h, scopes, ctx, engine),
        Expr::Raw(r) => markup::eval_raw(r, scopes, ctx, engine),
        Expr::Link(l) => markup::eval_link(l, &*engine.styles),
        Expr::ListItem(i) => markup::eval_list_item(i, scopes, ctx, engine),
        Expr::TermItem(i) => markup::eval_term_item(i, scopes, ctx, engine),
        Expr::EnumItem(i) => markup::eval_enum_item(i, scopes, ctx, engine),

        Expr::FieldAccess(a) => bindings::eval_field_access(a, scopes, ctx, engine),

        Expr::SetRule(s) => rules::eval_set_rule(s, scopes, ctx, engine),

        Expr::ContentBlock(content_block) => {
            // Content block [ ] — styles locais ao bloco. Engine
            // reconstruído localmente (ADR-0044, Passo 109).
            //
            // **Caso 4 / f3s3 (P340, F-realização fatia 2):** `show_rules` também
            // local (clone O(1) do Arc), espelhando o `CodeBlock` (`{}`). Antes,
            // o `[]` partilhava `&mut *engine.show_rules` → um `#show` dentro do
            // bloco VAZAVA para fora (mutava a chain do chamador da declaração em
            // diante). Agora confina ao escopo do bloco — paridade com o vanilla,
            // que confina via `StyledElem` (`content/mod.rs:744-752`). É o
            // confinamento estrutural que faltava ao modelo eager no `[]`.
            let mut local_styles = engine.styles.clone();
            let mut local_show_rules = Arc::clone(engine.show_rules);
            let mut local_sink = TrackedMut::reborrow_mut(&mut *engine.sink);
            // **P772l** — paridade vanilla `ast::ContentBlock::eval`
            // (`typst-eval/src/code.rs:326-332`): mesmo âmbito léxico
            // próprio do `CodeBlock`. Sem isto, `#let` dentro de `[ ]`
            // vazava para o âmbito do chamador (mesmo bug do CodeBlock).
            scopes.enter();
            let mut local_engine = Engine {
                world: engine.world,
                font_metrics: engine.font_metrics,
                route: engine.route,
                styles: &mut local_styles,
                show_rules: &mut local_show_rules,
                active_guards: &mut *engine.active_guards,
                current_file: engine.current_file,
                sink: &mut local_sink,
            };
            let result = eval_markup_impl(
                content_block.body().to_untyped(),
                scopes,
                ctx,
                &mut local_engine,
                false,
            );
            scopes.exit();
            result
        }

        Expr::Equation(eq) => {
            let block = eq.block();
            let body = math::eval_math_content(scopes, ctx, engine, eq.body())?;
            // F-5a de-bake (P364, `f_fronteira_e1.md` §3a.9): a equação **não
            // baka** mais o gate. O `#set math.equation(numbering:)` vive **só na
            // chain** (`custom("equation.numbering")` no `Content::Styled` da
            // fatia-1). O consumidor lê o gate da chain e mantém `block &&
            // numbering` (só equações de bloco numeram, paridade vanilla). Fonte
            // única.
            let content = crate::compiler::stdlib::equation_content(body, block);
            rules::intercept_content(content, ctx, engine).map(Value::Content)
        }

        Expr::Math(math) => {
            // Math node isolado (fora de Equation) — produzir como sequence.
            let content = math::eval_math_content(scopes, ctx, engine, math)?;
            Ok(Value::Content(content))
        }

        Expr::ModuleImport(i) => modules::eval_module_import(i, scopes, ctx, engine),
        Expr::ModuleInclude(i) => modules::eval_module_include(i, scopes, ctx, engine),

        // Passo 56 — referência cruzada: @nome → Content::Ref placeholder.
        // **P788** — suplemento explícito `@nome[sup]` avaliado como
        // `ContentBlock` normal (antes: descartado — `@sec1[Cap]`
        // renderizava o suplemento default; vanilla: "Cap 1").
        Expr::Ref(ref_node) => {
            let name = ref_node.target().to_string();
            let supplement = match ref_node.supplement() {
                Some(block) => {
                    match eval_expr(Expr::ContentBlock(block), scopes, ctx, engine)? {
                        Value::Content(c) => Some(c),
                        _ => None,
                    }
                }
                None => None,
            };
            Ok(Value::Content(Content::reference_with_supplement(name, supplement)))
        }

        // Passo 56 — label em contexto de código; associação retroactiva em markup
        // acontece via SyntaxKind::Label. Em código, <label> é um valor de primeira
        // classe (P509) para query/locate.
        Expr::Label(label_node) => {
            let name = label_node.get().to_string();
            Ok(Value::Label(crate::entities::label::Label(name)))
        }

        Expr::ShowRule(s) => rules::eval_show_rule(s, scopes, ctx, engine),

        // Passo 81 — array literal `(1fr, 1fr)` / `(10pt, auto, 1fr)`.
        // Necessário para o argumento `columns` de `grid()`.
        // **P718** — mirror de `ast::Array::eval` (vanilla `code.rs:224-271`):
        // `..spread` de `none` é ignorado, de `array` estende, de `dict`
        // erra (com hint se TODOS os itens forem spreads de dict — ver
        // `remaining_are_dict_spreads`), outro tipo erra sem hint.
        Expr::Array(arr) => {
            let items_vec: Vec<ArrayItem> = arr.items().collect();
            let mut result: Vec<Value> = Vec::with_capacity(items_vec.len());
            let mut all_dict_spreads = true;
            for (i, item) in items_vec.iter().enumerate() {
                match *item {
                    ArrayItem::Pos(expr) => {
                        all_dict_spreads = false;
                        result.push(eval_expr(expr, scopes, ctx, engine)?);
                    }
                    ArrayItem::Spread(spread) => {
                        let value = eval_expr(spread.expr(), scopes, ctx, engine)?;
                        match value {
                            Value::None => {}
                            Value::Array(a) => {
                                all_dict_spreads = false;
                                result.extend(a);
                            }
                            Value::Dict(dict) => {
                                let all_remaining_are_dict_spreads = all_dict_spreads
                                    && remaining_are_dict_spreads(
                                        &items_vec[i + 1..],
                                        scopes,
                                        ctx,
                                        engine,
                                    );
                                if !all_remaining_are_dict_spreads {
                                    return Err(key_diags_spread(
                                        spread.span(),
                                        MessageKey::CannotSpreadIntoArray,
                                        Value::Dict(dict),
                                    ));
                                }
                                let full_text =
                                    arr.to_untyped().clone().into_text().to_string();
                                let fixed = full_text.replacen('(', "(: ", 1);
                                return Err(vec![key_diag(
                                    spread.span(),
                                    MessageKey::CannotSpreadIntoArray,
                                    vec![MessageArg::Type("dictionary".to_string())],
                                )
                                .with_hint(Message::new(
                                    MessageKey::TryAddColonForDictionary,
                                    vec![MessageArg::Text(fixed)],
                                ))]);
                            }
                            other => {
                                return Err(key_diags_spread(
                                    spread.span(),
                                    MessageKey::CannotSpreadIntoArray,
                                    other,
                                ));
                            }
                        }
                    }
                }
            }
            Ok(Value::Array(result))
        }

        // **P466** — dict literal `(a: 1, b: 2)` e `("a": 1)`.
        // Um dict com chave regex é deixado como `Value::None` para que
        // `#set text(font:)` possa inspeccionar o AST directamente.
        // **P718** — `..spread` mirror de `ast::Dict::eval` (vanilla
        // `code.rs:273-306`): `none` ignorado, `dict` estende, outro erra.
        Expr::Dict(dict) => {
            let mut map = indexmap::IndexMap::default();
            let mut invalid_keys = Vec::new();
            for item in dict.items() {
                match item {
                    crate::entities::ast::expr::DictItem::Named(named) => {
                        let key = named.name().as_str();
                        let value = eval_expr(named.expr(), scopes, ctx, engine)?;
                        map.insert(key.into(), value);
                    }
                    crate::entities::ast::expr::DictItem::Keyed(keyed) => {
                        let key_expr = keyed.key();
                        let key = match key_expr {
                            crate::entities::ast::expr::Expr::Str(node) => {
                                EcoString::from(node.get()?)
                            }
                            other => {
                                let key = eval_expr(other, scopes, ctx, engine)?;
                                if matches!(key, Value::Regex(_)) {
                                    return Ok(Value::None);
                                }
                                dict_key(&key, other.span()).unwrap_or_else(|errors| {
                                    invalid_keys.extend(errors);
                                    EcoString::new()
                                })
                            }
                        };
                        let value = eval_expr(keyed.expr(), scopes, ctx, engine)?;
                        map.insert(key, value);
                    }
                    crate::entities::ast::expr::DictItem::Spread(spread) => {
                        let value = eval_expr(spread.expr(), scopes, ctx, engine)?;
                        match value {
                            Value::None => {}
                            Value::Dict(d) => map.extend(d),
                            other => {
                                return Err(key_diags_spread(
                                    spread.span(),
                                    MessageKey::CannotSpreadIntoDictionary,
                                    other,
                                ));
                            }
                        }
                    }
                }
            }
            if !invalid_keys.is_empty() {
                return Err(invalid_keys);
            }
            Ok(Value::Dict(map))
        }

        // `(expr)` — parêntese de agrupamento. Expressão única dentro de
        // parênteses avalia para o valor da expressão. Passo 83.
        // (Um tuplo com um elemento requer a vírgula trailing: `(x,)`.)
        Expr::Parenthesized(paren) => eval_expr(paren.expr(), scopes, ctx, engine),

        // Passo 76 — literais numéricos com unidade (ex: 100pt, 1.5em).
        Expr::Numeric(num) => {
            use crate::entities::ast::expr::Unit;
            use crate::entities::layout_types::{Abs, Angle, Length};
            let (value, unit) = num.get();
            match unit {
                Unit::Pt => Ok(Value::Length(Length { abs: Abs(value), em: 0.0 })),
                Unit::Mm => Ok(Value::Length(Length::mm(value))),
                Unit::Cm => Ok(Value::Length(Length::cm(value))),
                Unit::In => Ok(Value::Length(Length::inches(value))),
                Unit::Em => Ok(Value::Length(Length { abs: Abs(0.0), em: value })),
                Unit::Deg => Ok(Value::Angle(Angle::deg(value))),
                Unit::Rad => Ok(Value::Angle(Angle::rad(value))),
                // P842 (#32) — percentual puro materializa `Ratio` (paridade
                // vanilla medida: `type(50%)` → ratio). Pré-P842 era
                // `Value::Relative` com abs zero (P469), o que fundia os
                // tipos ratio/relative. `Ratio + Length` → `Relative` nos
                // operadores, como no vanilla.
                Unit::Percent => Ok(Value::Ratio(
                    crate::entities::layout_types::Ratio::from_percent(value),
                )),
                Unit::Fr => Ok(Value::Fraction(value)),
            }
        }

        // **P506** — `context { body }` cria um bloco de delayed evaluation.
        // O parser expõe `Contextual` como sugar; construímos uma closure
        // sem argumentos que captura o scope actual e devolvemos
        // `Content::ContextBlock`.
        Expr::Contextual(node) => {
            let body_span = node.body().span();
            let body = node.body().to_untyped().clone();
            let captured = std::sync::Arc::new(scopes.snapshot());
            let closure = Func::closure(ClosureRepr {
                name: None,
                params: Vec::new(),
                sink_name: None,
                body,
                captured,
                // P772q — bloco `context { }`, paridade vanilla
                // `CapturesVisitor::new(scopes, Capturer::Context)`.
                capturer: crate::entities::scope::Capturer::Context,
            })
            .with_diagnostic_span(body_span);
            let id = ctx.next_context_id();
            Ok(Value::Content(crate::compiler::realize::capture_context_recipe(
                Content::ContextBlock(Arc::new(ContextBlockElem { id, closure })),
                ctx,
                engine,
            )))
        }

        Expr::Escape(v) => Ok(Value::Symbol(crate::entities::symbol::Symbol::new(
            EcoString::from(v.get()),
            "",
        ))),
        Expr::Shorthand(v) => Ok(Value::Str(EcoString::from(v.get()))),
        Expr::Linebreak(_) => Ok(Value::Content(Content::linebreak())),

        // P635 — controlo de fluxo: definir `FlowEvent` em `ctx.flow` e
        // devolver `Value::None`. O consumo (e a detecção de "fora de
        // contexto") é feito pelos ciclos, por `apply_closure` e pelo
        // entrypoint `eval_with_full_error`.
        Expr::LoopBreak(node) => {
            if ctx.flow.is_none() {
                ctx.flow = Some(FlowEvent::Break(node.span()));
            }
            Ok(Value::None)
        }
        Expr::LoopContinue(node) => {
            if ctx.flow.is_none() {
                ctx.flow = Some(FlowEvent::Continue(node.span()));
            }
            Ok(Value::None)
        }
        Expr::FuncReturn(node) => {
            let value = node
                .body()
                .map(|body| eval_expr(body, scopes, ctx, engine))
                .transpose()?;
            if ctx.flow.is_none() {
                ctx.flow = Some(FlowEvent::Return(node.span(), value, false));
            }
            Ok(Value::None)
        }

        // Fronteira deliberada — variantes estritamente estruturais que não
        // entram no dispatcher normal (markup/math) ou ainda não migradas.
        Expr::Text(_)
        | Expr::Space(_)
        | Expr::Parbreak(_)
        | Expr::SmartQuote(_)
        | Expr::MathText(_)
        | Expr::MathIdent(_)
        | Expr::MathShorthand(_)
        | Expr::MathAlignPoint(_)
        | Expr::MathDelimited(_)
        | Expr::MathAttach(_)
        | Expr::MathPrimes(_)
        | Expr::MathFrac(_)
        | Expr::MathRoot(_) => Ok(Value::None),

        // **P715** — `(a, b) = expr`. Ver `bindings::eval_destruct_assignment`.
        Expr::DestructAssignment(node) => {
            bindings::eval_destruct_assignment(node, scopes, ctx, engine)
        }
    }
}

#[derive(Debug, PartialEq)]
enum IntLiteralError<'a> {
    PosOverflow { decimal: bool, max_plus_one: bool },
    InvalidDigit(u32, &'a str),
}

fn int_literal(text: &str) -> Result<i64, IntLiteralError<'_>> {
    let (base, digits) = if let Some(rest) = text.strip_prefix("0x") {
        (16, rest)
    } else if let Some(rest) = text.strip_prefix("0o") {
        (8, rest)
    } else if let Some(rest) = text.strip_prefix("0b") {
        (2, rest)
    } else {
        (10, text)
    };
    i64::from_str_radix(digits, base).map_err(|error| {
        if *error.kind() == std::num::IntErrorKind::InvalidDigit {
            IntLiteralError::InvalidDigit(if base == 10 { 16 } else { base }, digits)
        } else {
            IntLiteralError::PosOverflow {
                decimal: base == 10,
                max_plus_one: u64::from_str_radix(digits, base)
                    == Ok(i64::MAX as u64 + 1),
            }
        }
    })
}

fn int_literal_error(
    span: Span,
    text: &str,
    error: IntLiteralError<'_>,
) -> SourceDiagnostic {
    use crate::entities::source_result::{Message, MessageArg, MessageKey};
    match error {
        IntLiteralError::PosOverflow { decimal, .. } => {
            let diagnostic = SourceDiagnostic::error(
                span,
                Message::plain(MessageKey::IntegerTooLarge),
            )
            .with_hint(Message::plain(MessageKey::ValueDoesNotFitI64));
            if decimal {
                float_hints(diagnostic, text)
            } else {
                diagnostic
            }
        }
        IntLiteralError::InvalidDigit(base, digits) => {
            let ranges: &[std::ops::RangeInclusive<char>] = match base {
                2 => &['2'..='9'],
                8 => &['8'..='9'],
                _ => &['g'..='z', 'G'..='Z'],
            };
            let bad: Vec<String> = ranges
                .iter()
                .flat_map(|range| range.clone().filter(|c| digits.contains(*c)))
                .map(String::from)
                .collect();
            let digit_hint = match bad.as_slice() {
                [digit] => Message::new(
                    MessageKey::InvalidDigitSingle,
                    vec![MessageArg::Text(digit.clone())],
                ),
                [first, last] => Message::new(
                    MessageKey::InvalidDigitPair,
                    vec![MessageArg::Text(first.clone()), MessageArg::Text(last.clone())],
                ),
                [digits @ .., last] => Message::new(
                    MessageKey::InvalidDigitList,
                    vec![
                        MessageArg::Text(
                            digits.iter().map(|digit| format!("`{digit}`, ")).collect(),
                        ),
                        MessageArg::Text(last.clone()),
                    ],
                ),
                [] => Message::new(
                    MessageKey::InvalidDigitList,
                    vec![
                        MessageArg::Text(String::new()),
                        MessageArg::Text(String::new()),
                    ],
                ),
            };
            let (key, name, allowed) = match base {
                2 => (MessageKey::IntegerInvalidBinaryDigits, "binary", "0-1"),
                8 => (MessageKey::IntegerInvalidOctalDigits, "octal", "0-7"),
                _ => (
                    MessageKey::IntegerInvalidHexadecimalDigits,
                    "hexadecimal",
                    "0-9, a-f, A-F",
                ),
            };
            SourceDiagnostic::error(span, Message::plain(key))
                .with_hint(digit_hint)
                .with_hint(Message::new(
                    MessageKey::BaseAllowsDigits,
                    vec![
                        MessageArg::Type(name.to_string()),
                        MessageArg::Text(allowed.to_string()),
                    ],
                ))
        }
    }
}

fn float_hints(diagnostic: SourceDiagnostic, text: &str) -> SourceDiagnostic {
    use crate::entities::source_result::{Message, MessageArg, MessageKey};
    diagnostic
        .with_hint(Message::plain(MessageKey::FloatCouldApproximateInteger))
        .with_hint(Message::new(
            MessageKey::TryAppendingDotForFloat,
            vec![MessageArg::Text(text.to_string())],
        ))
}

fn negated_int_literal_error(
    unary: crate::entities::ast::expr::Unary<'_>,
    errors: Vec<SourceDiagnostic>,
) -> Vec<SourceDiagnostic> {
    use crate::entities::source_result::{Message, MessageKey};
    let Expr::Int(node) = unary.expr() else { return errors };
    if unary.op() != crate::entities::ast::expr::UnOp::Neg {
        return errors;
    }
    let text = node.to_untyped().text_str();
    let Err(IntLiteralError::PosOverflow { decimal, max_plus_one }) = int_literal(text)
    else {
        return errors;
    };
    let diagnostic = if max_plus_one {
        SourceDiagnostic::error(
            unary.span(),
            Message::plain(MessageKey::CannotWriteMinimumInteger),
        )
        .with_hint(Message::plain(MessageKey::IntegersInitiallyPositive))
        .with_hint(Message::plain(MessageKey::TwoPow63DoesNotFitI64))
        .with_hint(Message::plain(MessageKey::TryWritingIntMin))
    } else {
        let diagnostic = SourceDiagnostic::error(
            unary.span(),
            Message::plain(MessageKey::IntegerTooSmall),
        )
        .with_hint(Message::plain(MessageKey::ValueDoesNotFitI64));
        if decimal {
            float_hints(diagnostic, text)
        } else {
            diagnostic
        }
    };
    vec![diagnostic]
}

/// Inspect discarded static content for update nodes without evaluating callbacks.
fn content_has_state_or_counter(content: &crate::entities::content::Content) -> bool {
    fn value_has_update(value: &Value) -> bool {
        match value {
            Value::Content(content) => content_has_state_or_counter(content),
            Value::LocatedContent(content, _) => {
                content_has_state_or_counter(content.content())
            }
            Value::Array(values) => values.iter().any(value_has_update),
            Value::Float(..)
            | Value::Decimal(..)
            | Value::None
            | Value::Bool(..)
            | Value::Int(..)
            | Value::Str(..)
            | Value::Dict(..)
            | Value::Module(..)
            | Value::Datetime(..)
            | Value::Func(..)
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
            | Value::SpotColorant(..) => false,
        }
    }
    let mut found = false;
    content.visit_content_static(&mut |node| {
        if found {
            return false;
        }
        found = match node {
            Content::StateUpdate(_) | Content::CounterUpdate(_) => true,
            Content::Metadata(metadata) => value_has_update(&metadata.value),
            Content::Ref(reference) => reference
                .supplement
                .as_ref()
                .is_some_and(content_has_state_or_counter),
            Content::Dynamic(element) => element
                .as_any()
                .downcast_ref::<crate::entities::elements::raw::RawLineElem>()
                .is_some_and(|line| content_has_state_or_counter(&line.body)),
            Content::Styled(_) => {
                node.constructor_heading().is_some_and(|(_, styles)| {
                    styles
                        .delta()
                        .custom
                        .iter()
                        .rev()
                        .find(|(key, _)| key.as_str() == "heading.constructor.supplement")
                        .is_some_and(|(_, value)| value_has_update(value))
                })
            }
            Content::PageRun(page) => {
                // Page properties are deferred; the static public child is its body.
                found = content_has_state_or_counter(&page.body);
                return false;
            }
            Content::Source(_)
            | Content::ShowRecipe(_)
            | Content::Par { .. }
            | Content::Realized(_)
            | Content::Located(_)
            | Content::Empty
            | Content::Text(_)
            | Content::Space
            | Content::SpaceFromNewline
            | Content::Parbreak
            | Content::Sequence(_)
            | Content::HtmlElem(_)
            | Content::HtmlFrame(_)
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
            | Content::ContextBlock(_) => false,
        };
        !found
    });
    found
}

/// **P718** — lookahead para o hint de `Expr::Array` (mirror do
/// `items.all(...)` de `ast::Array::eval`, vanilla `code.rs:253-265`):
/// devolve `true` sse todos os itens restantes forem `Spread` cuja
/// expressão avalia a `Value::Dict`. Qualquer `Pos`, spread de outro tipo,
/// ou erro de avaliação → `false` (short-circuit, sem consumir o resto).
fn remaining_are_dict_spreads(
    items: &[ArrayItem],
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> bool {
    for item in items {
        match item {
            ArrayItem::Spread(s) => match eval_expr(s.expr(), scopes, ctx, engine) {
                Ok(Value::Dict(_)) => continue,
                _ => return false,
            },
            ArrayItem::Pos(_) => return false,
        }
    }
    true
}

#[cfg(test)]
mod smoke {
    #[test]
    fn modulo_compila_e_carrega() {}
}

#[cfg(test)]
mod v16_c_effect_tests {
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

    #[test]
    fn v16_e_external_set_style_keeps_equation_constructor_boundary() {
        use crate::entities::layout_types::Color;
        use crate::entities::style::{Style, Styles};

        let constructor = Content::styled(
            Content::equation(Content::text("x"), false),
            Styles::new()
                .push_custom("equation.numbering", Value::None)
                .push_custom("equation.constructor", Value::Bool(true)),
        );
        let span = Span::from_range(
            FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
            4..8,
        );
        let red = Color::rgb(255, 0, 0);
        let result = style_code_tail(
            constructor.with_source_span(span),
            Styles::from_iter([Style::Fill(red.clone().into())]),
        );
        assert_eq!(result.elem_name(), "styled");
        assert_eq!(result.source_span(), span);
        assert_eq!(result.get_field("body"), None);
        let Content::Styled(outer) = result.source_body() else {
            panic!("external set must retain its Styled language object")
        };
        assert_eq!(outer.styles.delta().fill, Some(red.into()));
        assert!(!outer
            .styles
            .delta()
            .custom
            .iter()
            .any(|(key, _)| key == "equation.constructor"));
        assert_eq!(outer.body.elem_name(), "equation");
        assert_eq!(outer.body.get_field("numbering"), Some(Value::None));
        let Content::Styled(inner) = outer.body.source_body() else {
            panic!("the constructor transport must remain inside the external style")
        };
        assert!(inner.styles.delta().custom.iter().any(|(key, value)| {
            key == "equation.constructor" && matches!(value, Value::Bool(true))
        }));
    }

    #[test]
    fn v16_e_external_set_style_preserves_ordinary_merge_and_latest_marker() {
        use crate::entities::layout_types::Color;
        use crate::entities::style::{Style, Styles};

        let red = Color::rgb(255, 0, 0);
        let blue = Color::rgb(0, 0, 255);
        for marker in [None, Some(Value::Bool(false)), Some(Value::None)] {
            let mut inner_styles = Styles::from_iter([Style::Fill(blue.clone().into())]);
            if let Some(marker) = marker {
                inner_styles = inner_styles
                    .push_custom("equation.constructor", Value::Bool(true))
                    .push_custom("equation.constructor", marker);
            }
            let result = style_code_tail(
                Content::styled(Content::text("ordinary"), inner_styles),
                Styles::from_iter([Style::Fill(red.clone().into())]),
            );
            let Content::Styled(merged) = result else {
                panic!("ordinary styles retain the existing merge")
            };
            assert!(matches!(merged.body, Content::Text(_)));
            assert_eq!(merged.styles.delta().fill, Some(blue.clone().into()));
            assert_eq!(merged.body.elem_name(), "text");
        }
    }

    #[test]
    fn paragraph_parity_declaration_only_set_scopes_the_recipe_product() {
        let world = world(
            "#let product = { set bibliography(title: metadata(\"r\")); par[X] }\n\
             #let plain = { par[X] }",
        );
        let (result, _) =
            super::super::tests::eval_for_test_keep_sink(&world, &world.source);
        let module = result.expect("a declaration-only set tail must evaluate");
        let content = |name: &str| match module.scope().get(name) {
            Some(Value::Content(content)) => content.clone(),
            other => panic!("{name} must be content, found {other:?}"),
        };
        let product = content("product");
        let Content::Styled(styled) = product.source_body() else {
            panic!("the declaration must scope the tail: {product:?}")
        };
        assert!(!styled.styles.delta().declared.is_empty());
        assert!(!matches!(content("plain").source_body(), Content::Styled(_)));
    }

    fn warning(text: &str) -> SourceDiagnostic {
        let world = world(text);
        let (result, sink) =
            super::super::tests::eval_for_test_keep_sink(&world, &world.source);
        let errors = result.expect_err("return outside a function must remain invalid");
        assert!(errors
            .iter()
            .any(|e| e.described().contains("CannotReturnOutsideFunction")));
        sink.into_diagnostics()
            .into_iter()
            .find(|d| d.described() == "ReturnDiscardsContent")
            .expect("discarded-content warning must coexist with the return error")
    }
    fn has_update_hint(warning: &SourceDiagnostic) -> bool {
        warning
            .described_hints()
            .iter()
            .any(|h| h == "StateCounterUpdatesNeedDocument")
    }
    #[test]
    fn v16_c_update_hint_follows_content_block() {
        let warning =
            warning("#{ let s = state(\"k\", 0); [#s.update(1)]; return \"x\" }");
        assert!(has_update_hint(&warning), "{warning:?}");
    }
    #[test]
    fn v16_c_update_hint_follows_strong_body() {
        let warning =
            warning("#{ let s = state(\"k\", 0); strong(s.update(1)); return \"x\" }");
        assert!(has_update_hint(&warning), "{warning:?}");
    }
    #[test]
    fn v16_c_update_hint_preserves_direct_and_opaque_context() {
        assert!(has_update_hint(&warning(
            "#{ state(\"k\", 0).update(1); return \"x\" }"
        )));
        let hidden = warning(
            "#{ context { panic(\"EXECUTED\"); state(\"k\",0).update(1) }; return \"x\" }",
        );
        assert!(!has_update_hint(&hidden));
        assert_eq!(hidden.described_hints().len(), 1);
        assert_eq!(hidden.described_hints()[0], "TryOmitReturn");
    }
    #[test]
    fn v16_c_update_hint_inspects_metadata_content_and_arrays() {
        for field in ["state(\"k\",0).update(1)", "(state(\"k\",0).update(1),)"] {
            let source = format!("#{{ metadata({field}); return \"x\" }}");
            let diagnostic = warning(&source);
            assert!(has_update_hint(&diagnostic), "{source}: {diagnostic:?}");
        }
    }
    #[test]
    fn v16_c_update_hint_preserves_metadata_dictionary_opacity() {
        let diagnostic =
            warning("#{ metadata((value:state(\"k\",0).update(1))); return \"x\" }");
        assert!(!has_update_hint(&diagnostic));
    }
    #[test]
    fn v16_c_update_hint_inspects_ref_supplement() {
        let diagnostic =
            warning(r#"#{ ref(<x>, supplement:state("k",0).update(1)); return "x" }"#);
        assert!(has_update_hint(&diagnostic), "{diagnostic:?}");
    }
    #[test]
    fn v16_c_update_hint_inspects_native_raw_line_body() {
        let diagnostic =
            warning(r#"#{ raw.line(1,1,"x",state("k",0).update(1)); return "x" }"#);
        assert!(has_update_hint(&diagnostic), "{diagnostic:?}");
    }
    #[test]
    fn v16_c_update_hint_inspects_constructor_heading_supplement() {
        let diagnostic =
            warning(r#"#{ heading(supplement:state("k",0).update(1))[A]; return "x" }"#);
        assert!(has_update_hint(&diagnostic), "{diagnostic:?}");
    }
    #[test]
    fn v16_c_update_hint_preserves_heading_supplement_provenance() {
        for source in [
            r#"#{ set heading(supplement:state("k",0).update(1)); heading(numbering:"1")[A]; return "x" }"#,
            r#"#{ set heading(supplement:state("k",0).update(1)); heading(numbering:"1",supplement:none)[A]; return "x" }"#,
        ] {
            let diagnostic = warning(source);
            assert!(!has_update_hint(&diagnostic), "{source}: {diagnostic:?}");
        }
    }
    #[test]
    fn v16_c_update_hint_inspects_explicit_heading_override() {
        let diagnostic = warning(
            r#"#{ set heading(supplement:none); heading(numbering:"1",supplement:state("k",0).update(1))[A]; return "x" }"#,
        );
        assert!(has_update_hint(&diagnostic), "{diagnostic:?}");
    }
    #[test]
    fn v16_c_update_hint_excludes_deferred_page_properties() {
        for field in ["header", "footer", "supplement", "background", "foreground"] {
            let source =
                format!(r#"#{{ page({field}:state("k",0).update(1))[A]; return "x" }}"#);
            let diagnostic = warning(&source);
            assert!(!has_update_hint(&diagnostic), "{field}: {diagnostic:?}");
        }
    }
    #[test]
    fn v16_c_update_hint_preserves_static_field_boundaries() {
        for source in [
            r#"#{ ref(<x>,supplement:none); return "x" }"#,
            r#"#{ raw.line(1,1,"x",context {panic("EXECUTED");state("k",0).update(1)}); return "x" }"#,
            r#"#{ heading(supplement:it=>{panic("EXECUTED");state("k",0).update(1)})[A]; return "x" }"#,
            r#"#{ set heading(supplement:state("k",0).update(1)); heading[A]; return "x" }"#,
        ] {
            let diagnostic = warning(source);
            assert!(!has_update_hint(&diagnostic), "{source}: {diagnostic:?}");
        }
        let diagnostic = warning(r#"#{ page(state("k",0).update(1)); return "x" }"#);
        assert!(has_update_hint(&diagnostic), "{diagnostic:?}");
    }
    #[test]
    fn v16_c_update_hint_excludes_displays_and_observes_only_visual() {
        use crate::entities::content::RealizedContent;
        use crate::entities::state_update::StateUpdate;
        let update =
            Content::state_update("k", StateUpdate::Set(Box::new(Value::Int(1))));
        let display = Content::counter_display(
            crate::entities::counter::CounterKey::Str("k".into()),
        );
        assert!(!content_has_state_or_counter(&display));
        assert!(!content_has_state_or_counter(&Content::state_display("k", None)));
        assert!(!content_has_state_or_counter(&Content::counter_display_callback(
            crate::entities::counter::CounterKey::Str("k".into()),
            None
        )));
        assert!(!content_has_state_or_counter(&Content::state("k", Value::Int(0))));
        assert!(!content_has_state_or_counter(&Content::Realized(Arc::new(
            RealizedContent { original: update.clone(), visual: display.clone() }
        ))));
        assert!(content_has_state_or_counter(&Content::Realized(Arc::new(
            RealizedContent { original: display, visual: update }
        ))));
    }

    #[test]
    fn readiness_math_input_markup_escape_preserves_symbol_identity() {
        let world = world(
            r"#let escaped=repr([\u{0041}].func())
#let literal=repr([A].func())",
        );
        let module = crate::compiler::eval::tests::eval_for_test(&world, &world.source)
            .expect("escape and literal controls");
        assert_eq!(module.scope().get("escaped"), Some(&Value::Str("symbol".into())));
        assert_eq!(module.scope().get("literal"), Some(&Value::Str("text".into())));
    }
}

#[cfg(test)]
mod value_cast_parity_tests {
    use crate::entities::value::Value;

    #[derive(Default)]
    struct TestWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
    }
    impl crate::contracts::world::World for TestWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> crate::entities::file_id::FileId {
            crate::entities::file_id::FileId::from_raw(
                std::num::NonZeroU16::new(1).unwrap(),
            )
        }
        fn source(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn file(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::world_types::Bytes>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<crate::entities::world_types::Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<crate::entities::world_types::Datetime> {
            None
        }
    }

    fn evaluate(expression: &str) -> Value {
        crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
            .0
            .unwrap_or_else(|errors| panic!("{expression}: {errors:?}"))
    }

    fn holds(expression: &str) {
        assert_eq!(evaluate(expression), Value::Bool(true), "{expression}");
    }

    #[test]
    fn in_operator_reads_module_bindings_and_regexes() {
        holds("\"sys\" in std");
        holds("\"system\" not in std");
        holds("\"html\" not in std");
        holds("regex(\"\\\\d\") in \"a1\"");
    }

    #[test]
    fn script_evaluation_dynamic_dictionary_keys() {
        holds(r#"{ let a = "hello"; ((a): 1, (a): 2) == (hello: 2) }"#);
        holds(r#"{ let a = "x"; (a + "y": 1).keys() == ("xy",) }"#);
    }

    fn rejects(expression: &str) -> String {
        let errors =
            crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
                .0
                .expect_err(expression);
        errors[0].described()
    }

    #[test]
    fn script_evaluation_rules_only_directly_in_blocks() {
        assert_eq!(rejects("{ let x = set text(blue) }"), "SetOnlyDirectlyInBlocks");
        assert_eq!(rejects("{ (set text(blue)) }"), "SetOnlyDirectlyInBlocks");
        assert_eq!(rejects("(1 + show heading: none)"), "ShowOnlyDirectlyInBlocks");
        assert_eq!(
            rejects("{ let f() = set text(red); f() }"),
            "SetOnlyDirectlyInBlocks"
        );
        evaluate("{ set text(blue); 1 }");
        evaluate("{ if true { set text(red) }; [b] }");
        evaluate("{ show heading: it => it; 1 }");
        evaluate("[#set text(red); a]");
    }

    fn rejects_with_hints(expression: &str) -> (String, Vec<String>) {
        let errors =
            crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
                .0
                .expect_err(expression);
        (errors[0].described(), errors[0].described_hints())
    }

    #[test]
    fn int_literal_errors_happen_at_evaluation() {
        evaluate("{ let _ = () => 9223372036854775808; let _ = () => 0b123; 1 }");
        assert_eq!(
            rejects_with_hints("9223372036854775808"),
            (
                "IntegerTooLarge".to_string(),
                vec![
                    "ValueDoesNotFitI64".to_string(),
                    "FloatCouldApproximateInteger".to_string(),
                    "TryAppendingDotForFloat(9223372036854775808)".to_string(),
                ]
            )
        );
        assert_eq!(
            rejects_with_hints("0x8000000000000000"),
            ("IntegerTooLarge".to_string(), vec!["ValueDoesNotFitI64".to_string()])
        );
        assert_eq!(
            rejects_with_hints("0o1078970"),
            (
                "IntegerInvalidOctalDigits".to_string(),
                vec![
                    "InvalidDigitPair(8, 9)".to_string(),
                    "BaseAllowsDigits(octal, 0-7)".to_string(),
                ]
            )
        );
        assert_eq!(
            rejects_with_hints("0b0123456789").1[0],
            "InvalidDigitList(`2`, `3`, `4`, `5`, `6`, `7`, `8`, , 9)"
        );
        assert_eq!(rejects_with_hints("0x123z4").1[0], "InvalidDigitSingle(z)");
    }

    #[test]
    fn negated_int_literal_overflow_names_the_minimum() {
        assert_eq!(
            rejects_with_hints("-9223372036854775808").0,
            "CannotWriteMinimumInteger"
        );
        assert_eq!(
            rejects_with_hints("-0x8000000000000000").0,
            "CannotWriteMinimumInteger"
        );
        assert_eq!(
            rejects_with_hints("-9223372036854775809"),
            (
                "IntegerTooSmall".to_string(),
                vec![
                    "ValueDoesNotFitI64".to_string(),
                    "FloatCouldApproximateInteger".to_string(),
                    "TryAppendingDotForFloat(9223372036854775809)".to_string(),
                ]
            )
        );
        assert_eq!(evaluate("-9223372036854775807"), Value::Int(-i64::MAX));
    }
}

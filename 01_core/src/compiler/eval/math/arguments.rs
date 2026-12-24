//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/math/arguments.md
//! @prompt-hash 1a1068b0
//! @layer L1
//! @updated 2026-10-06

use super::*;

pub(super) fn extract_math_named<'a>(
    node: &'a crate::entities::syntax_node::SyntaxNode,
) -> Option<crate::entities::ast::expr::Named<'a>> {
    if node.kind() == crate::entities::syntax_kind::SyntaxKind::Named {
        return crate::entities::ast::AstNode::from_untyped(node);
    }
    None
}

/// **P772y** — avalia um argumento posicional/nomeado de uma `FuncCall`
/// namespaced em modo math (ex.: `math.class("relation", body)`). Um
/// literal string avalia directamente para `Value::Str` (paridade com
/// chamadas de código normal — `class` em `math.class` é uma string, não
/// content); literais escalares (int/float/bool/numeric) avaliam em modo
/// código (P825 — paridade vanilla: `#class(3, x)` reporta
/// `found integer`); qualquer outro expr passa por `eval_math_expr` e
/// embrulha-se em `Value::Content`, tal como o mecanismo P510 já fazia
/// para `bb(x)`/`bold(x + y)`.
pub(super) fn eval_math_arg_value(
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    expr: Expr<'_>,
) -> SourceResult<Value> {
    match expr {
        Expr::Str(s) => Ok(Value::Str(EcoString::from(s.get()?))),
        // The math parser keeps an argument expression in a synthetic `Math`
        // wrapper. Peel that wrapper only when its sole child is executable;
        // every ordinary math body keeps the existing Content path.
        Expr::Math(math) => {
            if math.exprs().any(|expr| matches!(expr, Expr::MathAlignPoint(_))) {
                return Ok(Value::Content(eval_math_content(scopes, ctx, engine, math)?));
            }
            let mut children = math.exprs();
            let first = children.next();
            if matches!(
                first,
                Some(Expr::MathIdent(_) | Expr::Ident(_) | Expr::Escape(_))
            ) && children.next().is_none()
            {
                return eval_math_arg_value(scopes, ctx, engine, first.unwrap());
            }
            let text = math.to_untyped().clone().into_text();
            let reparsed = crate::compiler::parse::parse_anchored(
                text.as_str(),
                crate::entities::syntax_mode::SyntaxMode::Code,
                math.span(),
            );
            let mut code_exprs = reparsed.children().filter_map(Expr::from_untyped);
            let first = code_exprs.next();
            let second = code_exprs.next();
            drop(code_exprs);
            match (first, second) {
                (
                    Some(
                        inner @ (Expr::Str(_)
                        | Expr::Int(_)
                        | Expr::Float(_)
                        | Expr::Bool(_)
                        | Expr::Numeric(_)
                        | Expr::None(_)
                        | Expr::Auto(_)
                        | Expr::Parenthesized(_)
                        | Expr::CodeBlock(_)
                        | Expr::Array(_)
                        | Expr::Dict(_)
                        | Expr::Closure(_)
                        | Expr::Contextual(_)),
                    ),
                    None,
                ) if !reparsed.erroneous() => eval_expr(inner, scopes, ctx, engine),
                _ => Ok(Value::Content(eval_math_content(scopes, ctx, engine, math)?)),
            }
        }
        // **P825 (sub-A)** — literais escalares avaliam em modo código
        // (paridade vanilla: após `#`, os args são código — `class(3, x)`
        // reporta `found integer`, não `found content`). Só afecta
        // chamadas namespaced via `#` — chamadas bare de módulos são
        // rejeitadas antes (sub-B).
        Expr::Int(_)
        | Expr::Float(_)
        | Expr::Bool(_)
        | Expr::Numeric(_)
        | Expr::None(_)
        | Expr::Auto(_)
        | Expr::Parenthesized(_)
        | Expr::CodeBlock(_)
        | Expr::Array(_)
        | Expr::Dict(_)
        | Expr::Closure(_)
        | Expr::Contextual(_)
        | Expr::Ident(_)
        | Expr::Escape(_) => eval_expr(expr, scopes, ctx, engine),
        other => {
            // Lexical math arguments retain their actual Value until the
            // constructor cast. Only Code Ident may consult global values;
            // an unresolved MathIdent keeps the mathematical namespace/hints.
            if let Expr::MathIdent(ident) = &other {
                if let Some(value) = scopes.get_local(ident.as_str()) {
                    return Ok(value.clone());
                }
            }
            // Embedded code (`#range(0, 4)`, `#x.y`) keeps its value: its root
            // is a code identifier, which only `#` introduces in math.
            if code_rooted(other) {
                return eval_expr(other, scopes, ctx, engine);
            }
            Ok(Value::Content(eval_math_expr(scopes, ctx, engine, other)?))
        }
    }
}

/// Whether a call or field access hangs from a code identifier.
fn code_rooted(expr: Expr<'_>) -> bool {
    let mut root = expr;
    let mut nested = false;
    loop {
        if let Expr::FuncCall(call) = root {
            root = call.callee();
        } else if let Expr::FieldAccess(access) = root {
            root = access.target();
        } else {
            return nested && matches!(root, Expr::Ident(_));
        }
        nested = true;
    }
}

/// A piece of a math argument list, read flat through the parser's rows.
enum MathArgPiece<'a> {
    Arg(Arg<'a>),
    Semicolon(&'a crate::entities::syntax_node::SyntaxNode),
    Punct(&'a crate::entities::syntax_node::SyntaxNode),
    Space,
}

/// The arguments and semicolons of a math argument list, in source order.
/// A row the parser wrapped is read through; a code array, which opens with a
/// parenthesis, stays one argument.
fn math_arg_pieces(call_args: AstArgs<'_>) -> Vec<MathArgPiece<'_>> {
    use crate::entities::syntax_kind::SyntaxKind;
    fn walk<'a>(
        node: &'a crate::entities::syntax_node::SyntaxNode,
        out: &mut Vec<MathArgPiece<'a>>,
    ) {
        let children: Vec<_> = node.children().collect();
        for (index, child) in children.iter().copied().enumerate() {
            // A semicolon directly after an embedded code expression ends
            // that expression, not a row.
            let code_end = child.kind() == SyntaxKind::Semicolon
                && index >= 2
                && !children[index - 1].kind().is_trivia()
                && children[index - 2].kind() == SyntaxKind::Hash;
            if code_end {
                continue;
            }
            let row = child.kind() == SyntaxKind::Array
                && child
                    .children()
                    .find(|c| !c.kind().is_trivia())
                    .is_none_or(|c| c.kind() != SyntaxKind::LeftParen);
            match child.kind() {
                _ if row => walk(child, out),
                SyntaxKind::Semicolon => out.push(MathArgPiece::Semicolon(child)),
                SyntaxKind::Comma | SyntaxKind::LeftParen | SyntaxKind::RightParen => {
                    out.push(MathArgPiece::Punct(child))
                }
                SyntaxKind::Space => out.push(MathArgPiece::Space),
                _ => {
                    if let Some(arg) = Arg::from_untyped(child) {
                        out.push(MathArgPiece::Arg(arg));
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(call_args.to_untyped(), &mut out);
    out
}

/// Warns that a matrix cell, vector element or case branch ignores its line
/// breaks, pointing at it.
pub(super) fn warn_ignored_linebreaks(
    engine: &mut Engine<'_>,
    value: &Value,
    span: crate::entities::span::Span,
    message: MessageKey,
) {
    let Value::Content(content) = value else { return };
    let is_linebreak = |node: &Content| {
        if let Content::Linebreak(_) = node.source_body() {
            return true;
        }
        false
    };
    let broken = if let Content::MathSequence(nodes) = content.source_body() {
        nodes.iter().any(is_linebreak)
    } else {
        is_linebreak(content)
    };
    if broken {
        engine.sink.warn_diagnostic(
            SourceDiagnostic::warning(span, Message::new(message, vec![]))
                .with_hint(Message::new(MessageKey::UseCommasForLines, vec![])),
        );
    }
}

/// Avalia uma lista de argumentos math uma vez, como os `MathArgs` da
/// linguagem: cada `;` junta os posicionais desde o anterior num array, os
/// nomeados ficam fora das linhas e vêm primeiro.
pub(super) fn eval_p1293_math_args(
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    call_args: AstArgs<'_>,
) -> SourceResult<Args> {
    let mut named = Vec::new();
    let mut pos: Vec<ArgOccurrence> = Vec::new();
    let mut two_dim_start: Option<usize> = None;
    let row = |pos: &mut Vec<ArgOccurrence>, start: usize| {
        let values = pos.drain(start..).map(|occurrence| occurrence.value).collect();
        pos.push(ArgOccurrence {
            name: None,
            value: Value::Array(values),
            span: call_args.span(),
            value_span: call_args.span(),
        });
    };
    for piece in math_arg_pieces(call_args) {
        let arg = match piece {
            MathArgPiece::Arg(arg) => arg,
            MathArgPiece::Semicolon(_) => {
                row(&mut pos, two_dim_start.unwrap_or(0));
                two_dim_start = Some(pos.len());
                continue;
            }
            MathArgPiece::Punct(_) | MathArgPiece::Space => continue,
        };
        match arg {
            Arg::Pos(expr) => pos.push(ArgOccurrence {
                name: None,
                value: eval_math_arg_value(scopes, ctx, engine, expr)?,
                span: expr.span(),
                value_span: expr.span(),
            }),
            Arg::Named(named_arg) => {
                let value = eval_math_arg_value(scopes, ctx, engine, named_arg.expr())?;
                named.push(ArgOccurrence {
                    name: Some(named_arg.name().as_str().into()),
                    value,
                    span: named_arg.span(),
                    value_span: named_arg.expr().span(),
                });
            }
            Arg::Spread(spread) => {
                let value = eval_math_arg_value(scopes, ctx, engine, spread.expr())?;
                let occurrence = |name, value| ArgOccurrence {
                    name,
                    value,
                    span: spread.span(),
                    value_span: spread.span(),
                };
                match value {
                    Value::None => {}
                    Value::Array(values) => {
                        pos.extend(
                            values.into_iter().map(|value| occurrence(None, value)),
                        );
                    }
                    Value::Dict(values) => {
                        named.extend(
                            values
                                .into_iter()
                                .map(|(name, value)| occurrence(Some(name), value)),
                        );
                    }
                    Value::Args(args) => {
                        for item in args.occurrence_sequence() {
                            if item.name.is_some() {
                                named.push(item);
                            } else {
                                pos.push(item);
                            }
                        }
                    }
                    other => {
                        return Err(key_diags(
                            spread.span(),
                            MessageKey::CannotSpread,
                            vec![MessageArg::Type(
                                crate::compiler::eval::operators::error_formatting::vanilla_type_name(&other)
                                    .to_string(),
                            )],
                        ));
                    }
                }
            }
        }
    }
    if let Some(start) = two_dim_start {
        if start != pos.len() {
            row(&mut pos, start);
        }
    }
    named.extend(pos);
    Ok(Args::from_occurrences(call_args.span(), named))
}

/// Para um alvo que não é função: os argumentos e a pontuação, na ordem do
/// fonte, dentro de parênteses. Argumentos nomeados e espalhados são erros.
pub(super) fn unparse_math_args(
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    call_args: AstArgs<'_>,
    callee: &crate::entities::syntax_node::SyntaxNode,
) -> SourceResult<Content> {
    let name = callee.clone().into_text();
    let not_function = || {
        Message::new(MessageKey::NotAFunction, vec![MessageArg::Name(name.to_string())])
    };
    let mut body = Vec::new();
    let mut errors = Vec::new();
    for piece in math_arg_pieces(call_args) {
        match piece {
            MathArgPiece::Space => body.push(Content::Space),
            MathArgPiece::Semicolon(node) | MathArgPiece::Punct(node) => {
                let text = node.text_str();
                if !matches!(text, "(" | ")") {
                    body.push(Content::Symbol(text.into()));
                }
            }
            MathArgPiece::Arg(Arg::Pos(expr)) => {
                let value = eval_math_arg_value(scopes, ctx, engine, expr)?;
                let shown = match super::value_to_display_content(value) {
                    Some(Content::Text(text)) => Content::MathText(text),
                    Some(content) => content,
                    None => Content::Empty,
                };
                body.push(shown);
            }
            MathArgPiece::Arg(Arg::Named(named)) => {
                let fixed = named
                    .to_untyped()
                    .clone()
                    .into_text()
                    .to_string()
                    .replacen(':', "\\:", 1);
                errors.push(
                    key_diag(
                        named.span(),
                        MessageKey::NamedArgSyntaxFunctionsOnly,
                        vec![],
                    )
                    .with_hint(not_function())
                    .with_hint(Message::new(
                        MessageKey::TryEscapeColon,
                        vec![MessageArg::Text(fixed)],
                    )),
                );
            }
            MathArgPiece::Arg(Arg::Spread(spread)) => {
                let fixed = spread
                    .to_untyped()
                    .clone()
                    .into_text()
                    .to_string()
                    .replacen("..", ".. ", 1);
                errors.push(
                    key_diag(
                        spread.span(),
                        MessageKey::SpreadArgSyntaxFunctionsOnly,
                        vec![],
                    )
                    .with_hint(not_function())
                    .with_hint(Message::new(
                        MessageKey::TryAddSpaceAfterDots,
                        vec![MessageArg::Text(fixed)],
                    )),
                );
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let body = match body.len() {
        0 => Content::Empty,
        1 => body.remove(0),
        _ => Content::MathSequence(body.into()),
    };
    Ok(Content::math_delimited('(', body, ')'))
}

/// The right delimiter of a symbol that wraps its argument, if it does.
pub(super) fn lr_wrapper(symbol: &str) -> Option<(char, char)> {
    crate::compiler::stdlib::lr_symbol_pair(symbol)
}

/// A call of a delimiter symbol: its one body wrapped in the pair, with an
/// optional `size`.
pub(super) fn call_lr_wrapper(
    (left, right): (char, char),
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    call: crate::entities::ast::expr::FuncCall<'_>,
) -> SourceResult<Content> {
    let args = eval_p1293_math_args(scopes, ctx, engine, call.args())?;
    let mut size = None;
    let mut body = None;
    for occurrence in args.occurrence_sequence() {
        match (occurrence.name.as_deref(), occurrence.value) {
            (Some("size"), value) => {
                let rel = match value {
                    Value::Length(abs) => crate::entities::rel::Rel { rel: 0.0, abs },
                    Value::Ratio(ratio) => crate::entities::rel::Rel {
                        rel: ratio.0,
                        abs: crate::entities::layout_types::Length::ZERO,
                    },
                    Value::Relative(rel) => rel,
                    other => {
                        return Err(found_diags(
                            occurrence.value_span,
                            &["relative length"],
                            &other,
                        ));
                    }
                };
                size = Some(rel);
            }
            (Some(name), _) => {
                return Err(vec![unexpected_named_diag(occurrence.span, name)]);
            }
            (None, value) if body.is_none() => {
                body = Some(
                    super::value_to_display_content(value).unwrap_or(Content::Empty),
                );
            }
            (None, _) => {
                return Err(unexpected_arg_diags(occurrence.span));
            }
        }
    }
    let Some(body) = body else {
        return Err(missing_arg_diags(call.span(), "body"));
    };
    Ok(match size {
        Some(size) => Content::math_lr(
            Content::MathSequence(
                vec![
                    Content::Symbol(left.to_string().into()),
                    body,
                    Content::Symbol(right.to_string().into()),
                ]
                .into(),
            ),
            size,
            true,
        ),
        None => Content::math_delimited(left, body, right),
    })
}

/// The array a semicolon makes of the cells before it has no parentheses of
/// its own; an array written in code is just a value.
fn is_row(array: crate::entities::ast::expr::Array<'_>) -> bool {
    !array
        .to_untyped()
        .children()
        .any(|child| child.kind() == crate::entities::syntax_kind::SyntaxKind::LeftParen)
}

/// The arguments a `..value` stands for.
fn spread_occurrences(value: Value, span: Span) -> SourceResult<Vec<ArgOccurrence>> {
    let occurrence = |name, value| ArgOccurrence { name, value, span, value_span: span };
    Ok(match value {
        Value::None => Vec::new(),
        Value::Array(values) => {
            values.into_iter().map(|value| occurrence(None, value)).collect()
        }
        Value::Dict(values) => values
            .into_iter()
            .map(|(name, value)| occurrence(Some(name), value))
            .collect(),
        Value::Args(args) => args.occurrence_sequence().to_vec(),
        other => {
            return Err(key_diags(
                span,
                MessageKey::CannotSpread,
                vec![MessageArg::Type(
                    crate::compiler::eval::operators::error_formatting::vanilla_type_name(
                        &other,
                    )
                    .to_string(),
                )],
            ));
        }
    })
}

/// Variante de P1431: parênteses posicionais em `mat((a, b), (c, d))`
/// representam linhas. A decomposição acontece ainda no AST, antes de o
/// conteúdo matemático esconder as fronteiras entre células.
pub(super) fn eval_p1431_mat_args(
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
    call_args: AstArgs<'_>,
) -> SourceResult<Args> {
    let mut occurrences = Vec::new();
    let row_mode = call_args
        .items()
        .any(|arg| matches!(arg, Arg::Pos(Expr::Array(array)) if is_row(array)));
    let mut trailing_row = Vec::new();
    for arg in call_args.items() {
        match arg {
            Arg::Pos(Expr::Array(array)) if is_row(array) => {
                if !trailing_row.is_empty() {
                    occurrences.push(ArgOccurrence {
                        name: None,
                        value: Value::Array(std::mem::take(&mut trailing_row)),
                        span: array.span(),
                        value_span: array.span(),
                    });
                }
                let mut row = Vec::new();
                for item in array.items() {
                    let expr = match item {
                        ArrayItem::Pos(expr) => expr,
                        ArrayItem::Spread(spread) => {
                            let value =
                                eval_math_arg_value(scopes, ctx, engine, spread.expr())?;
                            for spread in spread_occurrences(value, spread.span())? {
                                if spread.name.is_some() {
                                    occurrences.push(spread);
                                } else {
                                    row.push(spread.value);
                                }
                            }
                            continue;
                        }
                    };
                    if let Some(named) = extract_math_named(expr.to_untyped()) {
                        occurrences.push(ArgOccurrence {
                            name: Some(named.name().as_str().into()),
                            value: eval_math_arg_value(
                                scopes,
                                ctx,
                                engine,
                                named.expr(),
                            )?,
                            span: named.span(),
                            value_span: named.expr().span(),
                        });
                    } else {
                        let cell =
                            Value::Content(eval_math_expr(scopes, ctx, engine, expr)?);
                        warn_ignored_linebreaks(
                            engine,
                            &cell,
                            expr.span(),
                            MessageKey::LinebreaksIgnoredInCells,
                        );
                        row.push(cell);
                    }
                }
                if !row.is_empty() {
                    occurrences.push(ArgOccurrence {
                        name: None,
                        value: Value::Array(row),
                        span: array.span(),
                        value_span: array.span(),
                    });
                }
            }
            Arg::Pos(Expr::Math(math)) if math.was_deparenthesized() => {
                let values = math
                    .exprs()
                    .filter(|expr| !matches!(expr, Expr::Space(_)))
                    .map(|expr| eval_math_arg_value(scopes, ctx, engine, expr))
                    .collect::<SourceResult<Vec<_>>>()?;
                occurrences.push(ArgOccurrence {
                    name: None,
                    value: Value::Array(values),
                    span: math.span(),
                    value_span: math.span(),
                });
            }
            Arg::Pos(expr) => {
                if row_mode {
                    if let Some(named) = extract_math_named(expr.to_untyped()) {
                        occurrences.push(ArgOccurrence {
                            name: Some(named.name().as_str().into()),
                            value: eval_math_arg_value(
                                scopes,
                                ctx,
                                engine,
                                named.expr(),
                            )?,
                            span: named.span(),
                            value_span: named.expr().span(),
                        });
                    } else {
                        let cell =
                            Value::Content(eval_math_expr(scopes, ctx, engine, expr)?);
                        warn_ignored_linebreaks(
                            engine,
                            &cell,
                            expr.span(),
                            MessageKey::LinebreaksIgnoredInCells,
                        );
                        trailing_row.push(cell);
                    }
                } else {
                    let value = eval_math_arg_value(scopes, ctx, engine, expr)?;
                    warn_ignored_linebreaks(
                        engine,
                        &value,
                        expr.span(),
                        MessageKey::LinebreaksIgnoredInCells,
                    );
                    occurrences.push(ArgOccurrence {
                        name: None,
                        value,
                        span: expr.span(),
                        value_span: expr.span(),
                    });
                }
            }
            Arg::Named(named) => occurrences.push(ArgOccurrence {
                name: Some(named.name().as_str().into()),
                value: eval_math_arg_value(scopes, ctx, engine, named.expr())?,
                span: named.span(),
                value_span: named.expr().span(),
            }),
            Arg::Spread(spread) => {
                let value = eval_math_arg_value(scopes, ctx, engine, spread.expr())?;
                occurrences.extend(spread_occurrences(value, spread.span())?);
            }
        }
    }
    if !trailing_row.is_empty() {
        occurrences.push(ArgOccurrence {
            name: None,
            value: Value::Array(trailing_row),
            span: call_args.span(),
            value_span: call_args.span(),
        });
    }
    Ok(Args::from_occurrences(call_args.span(), occurrences))
}

#[cfg(test)]
mod residue_tests {
    use crate::compiler::eval::tests::eval_for_test;
    use crate::contracts::world::World;
    use crate::entities::font_book::FontBook;
    use crate::entities::source_result::SourceResult;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    use crate::entities::{file_id::FileId, module::Module, source::Source};
    use std::num::NonZeroU16;
    struct TestWorld {
        library: Library,
        book: FontBook,
        source: Source,
    }
    impl TestWorld {
        fn new(text: &str) -> Self {
            Self {
                library: Library::new(),
                book: FontBook::new(),
                source: Source::new(id(), text.into())
                    .expect("valid Source test fixture"),
            }
        }
    }
    impl World for TestWorld {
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
    fn id() -> FileId {
        FileId::from_raw(NonZeroU16::new(1431).unwrap())
    }
    fn evaluate(text: &str) -> SourceResult<Module> {
        let world = TestWorld::new(text);
        eval_for_test(&world, &world.source)
    }

    #[test]
    fn math_argument_local_bindings_keep_value_type() {
        assert!(evaluate(
            "#let aa=left
$mat(align:aa,a)$"
        )
        .is_ok());
        assert!(evaluate(
            "#let aa=none
$mat(delim:aa,a)$"
        )
        .is_ok());
        let errors = evaluate(
            "#let aa=auto
$mat(delim:aa,a)$",
        )
        .unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "ExpectedFound(array|none|symbol|string, auto)"
        );
    }

    #[test]
    fn math_argument_bare_literals_and_globals_keep_math_resolution() {
        for (source, name) in
            [("$mat(delim:none,a)$", "none"), ("$mat(align:left,a)$", "left")]
        {
            let error = evaluate(source).expect_err("bare math identifier must fail");
            assert_eq!(error[0].described(), format!("UnknownVariable({name})"));
            assert!(!error[0].described_hints().is_empty());
        }
        assert!(evaluate("$mat(delim:#none,align:#left,a)$").is_ok());
        assert!(evaluate(
            "#let left = [q]
$mat(left)$"
        )
        .is_ok());
    }
}

#[cfg(test)]
mod readiness_math_input_tests {
    use crate::compiler::eval::tests::eval_for_test;
    use crate::contracts::world::World;
    use crate::entities::font_book::FontBook;
    use crate::entities::source_result::SourceResult;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    use crate::entities::{file_id::FileId, module::Module, source::Source};
    use std::num::NonZeroU16;
    struct TestWorld {
        library: Library,
        book: FontBook,
        source: Source,
    }
    impl TestWorld {
        fn new(text: &str) -> Self {
            Self {
                library: Library::new(),
                book: FontBook::new(),
                source: Source::new(id(), text.into())
                    .expect("valid Source test fixture"),
            }
        }
    }
    impl World for TestWorld {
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
    fn id() -> FileId {
        FileId::from_raw(NonZeroU16::new(1431).unwrap())
    }
    fn evaluate(text: &str) -> SourceResult<Module> {
        let world = TestWorld::new(text);
        eval_for_test(&world, &world.source)
    }

    #[test]
    fn readiness_math_input_code_identifier_retains_ratio_and_function() {
        let module = evaluate("#let size=150%\n#let angle=a=>a+45deg\n$stretch(integral,size:#size) cancel(x,angle:#angle)$").expect("typed Code bindings");
        let mut stretches = 0;
        let mut callbacks = 0;
        module.content().unwrap().visit_content_static(&mut |node| {
            if let crate::entities::content::Content::MathStretch(elem) = node {
                assert_eq!(elem.size.rel, 1.5);
                assert!(elem.size.abs.is_zero());
                assert!(elem.size_explicit);
                stretches += 1;
            }
            if let crate::entities::content::Content::MathCancel(elem) = node {
                assert!(matches!(
                    elem.angle,
                    crate::entities::elements::math_cancel::MathCancelAngle::Func(_)
                ));
                assert!(elem.explicit.angle);
                callbacks += 1;
            }

            true
        });
        assert_eq!((stretches, callbacks), (1, 1));
    }

    #[test]
    fn readiness_math_input_loop_binding_keeps_each_ratio() {
        let module =
            evaluate("#for size in (100%,200%) { $stretch(integral,size:#size)$ }")
                .expect("loop Code binding");
        let mut ratios = Vec::new();
        module.content().unwrap().visit_content_static(&mut |node| {
            if let crate::entities::content::Content::MathStretch(elem) = node {
                ratios.push(elem.size.rel);
            }
            true
        });
        assert_eq!(ratios, vec![1.0, 2.0]);
    }

    #[test]
    fn readiness_math_input_controls_preserve_math_and_content_types() {
        for source in [
            "#let size=150%\n$stretch(integral,size:size)$",
            "$stretch(integral,size:#150%)$",
            "#let value=[x]\n$bold(#value)$",
        ] {
            evaluate(source).expect(source);
        }
        let errors = evaluate("#let size=[x]\n$stretch(integral,size:#size)$")
            .expect_err("content is not a relative length");
        assert!(errors.iter().any(|e| crate::entities::source_result::described(e)
            .contains("ExpectedFound(relative length, content)")));
    }

    #[test]
    fn readiness_math_input_unicode_escape_is_symbol() {
        let module = evaluate(r"$accent(a,\u{0303})$").expect("escaped combining symbol");
        let mut accents = 0;
        module.content().unwrap().visit_content_static(&mut |node| {
            if let crate::entities::content::Content::MathAccent(elem) = node {
                assert_eq!(elem.accent, '\u{0303}');
                assert_eq!(elem.base.plain_text(), "a");
                accents += 1;
            }
            true
        });
        assert_eq!(accents, 1);
        for source in ["$accent(a,̃)$", r#"$accent(a,"\u{0303}")$"#] {
            evaluate(source).expect("existing literal/string accent");
        }
        let errors = evaluate("#math.accent($a$,[̃])").expect_err("prose is not a Symbol");
        assert!(errors.iter().any(|e| crate::entities::source_result::described(e)
            .contains("ExpectedSingleCodepointSymbol")));
    }
    #[test]
    fn readiness_math_input_escape_callback_observes_symbol_value() {
        let module = evaluate(
            r"#let inspect(value)=[#type(value)]
$inspect(\u{0303})$",
        )
        .expect("callback returning content");
        assert_eq!(module.content().unwrap().plain_text().trim(), "symbol");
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

    #[test]
    fn math_argument_with_unbalanced_delimiter_stays_math() {
        assert!(matches!(evaluate("$lr(]1)$"), Value::Content(_)));
    }

    #[test]
    fn math_arguments_keep_their_spaces() {
        for (source, expected) in [
            ("$args(a\\: b)$", "arguments(sequence([a], [:], [ ], [b]))"),
            ("$args(a : b)$", "arguments(sequence([a], [ ], [:], [ ], [b]))"),
            ("$args(.. a)$", "arguments(sequence([.], [.], [ ], [a]))"),
            ("$args(a: a : b)$", "arguments(a: sequence([a], [ ], [:], [ ], [b]))"),
            ("$args(a b,/**/; b)$", "arguments((sequence([a], [ ], [b]), []), ([b],))"),
            ("$args(\"a\" #\"b\";)$", "arguments(sequence([a], [ ], [b]))"),
            ("$args( a; b; )$", "arguments(([a],), ([b],))"),
        ] {
            let program =
                format!("{{ let args(..body) = repr(body); {source}.body.text }}");
            assert_eq!(evaluate(&program), Value::Str(expected.into()), "{source}");
        }
    }

    #[test]
    fn non_function_math_call_keeps_its_spaces() {
        assert_eq!(
            evaluate("repr($f(a b)$.body)"),
            Value::Str(
                "sequence([f], lr(body: sequence([(], [a], [ ], [b], [)])))".into()
            )
        );
    }
}

#[cfg(test)]
mod cell_linebreak_tests {
    use crate::compiler::eval::tests::eval_for_test_keep_sink;
    use crate::contracts::world::World;
    use crate::entities::font_book::FontBook;
    use crate::entities::world_types::{
        Bytes, Datetime, FileError, FileResult, Font, Library,
    };
    use crate::entities::{file_id::FileId, source::Source};
    use std::num::NonZeroU16;

    struct TestWorld {
        library: Library,
        book: FontBook,
        source: Source,
    }
    impl World for TestWorld {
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

    /// The source text each line-break warning points at, with its message.
    fn warned(text: &str) -> Vec<(String, String)> {
        let id = FileId::from_raw(NonZeroU16::new(1432).unwrap());
        let world = TestWorld {
            library: Library::new(),
            book: FontBook::new(),
            source: Source::new(id, text.into()).expect("valid Source test fixture"),
        };
        let (result, sink) = eval_for_test_keep_sink(&world, &world.source);
        result.expect("cells with line breaks must evaluate");
        sink.into_diagnostics()
            .into_iter()
            .filter(|d| d.described().starts_with("LinebreaksIgnored"))
            .map(|d| {
                assert_eq!(d.described_hints(), ["UseCommasForLines"]);
                let range = world.source.span_byte_range(d.span).expect("span in source");
                (d.described(), text[range].to_string())
            })
            .collect()
    }

    fn pair(message: &str, at: &str) -> (String, String) {
        (message.to_string(), at.to_string())
    }

    #[test]
    fn each_cell_with_a_line_break_warns_at_the_cell() {
        assert_eq!(
            warned("$ mat(a; b; c) mat(a \\ b \\ c) $"),
            [pair("LinebreaksIgnoredInCells", "a \\ b \\ c")]
        );
        assert_eq!(
            warned("$ vec(a, b) vec(a \\ b) $"),
            [pair("LinebreaksIgnoredInElements", "a \\ b")]
        );
        assert_eq!(
            warned("$ cases(reverse: #true, a \\ ) $"),
            [pair("LinebreaksIgnoredInBranches", "a \\")]
        );
        assert_eq!(
            warned("$ mat(a \\ b, c; d, e) $"),
            [pair("LinebreaksIgnoredInCells", "a \\ b")]
        );
    }

    #[test]
    fn cells_without_line_breaks_do_not_warn() {
        assert!(warned("$ mat(a, b; c, d) vec(a) cases(a) a \\ b $").is_empty());
    }
}

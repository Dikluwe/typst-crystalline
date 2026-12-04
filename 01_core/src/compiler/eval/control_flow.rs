//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/control_flow.md
//! @prompt-hash 391fa32c
//! @layer L1
//! @updated 2026-07-09
//!
//! Controlo de fluxo: `if`/`else`, `while`, `for`. Extraído de `eval.rs` no
//! Passo 96.1 conforme ADR-0037 (coesão por domínio). Assinaturas
//! simplificadas no Passo 109 (ADR-0044) via `Engine<'_>`.

use crate::compiler::scopes::Scopes;
use crate::compiler::stdlib::{found_diags, key_diags, message_diags};
use crate::entities::ast::code::{Conditional, ForLoop, WhileLoop};
use crate::entities::ast::expr::Pattern;
use crate::entities::ast::AstNode;
use crate::entities::engine::Engine;
use crate::entities::source_result::{MessageArg, MessageKey, SourceResult};
use crate::entities::value::Value;
use unicode_segmentation::UnicodeSegmentation;

use super::{bindings::destructure_let, eval_expr, operators, EvalContext, FlowEvent};

pub(super) fn eval_conditional(
    cond: Conditional<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let condition = eval_expr(cond.condition(), scopes, ctx, engine)?;
    let output = match condition {
        Value::Bool(true) => eval_expr(cond.if_body(), scopes, ctx, engine),
        Value::Bool(false) => match cond.else_body() {
            Some(else_body) => eval_expr(else_body, scopes, ctx, engine),
            None => Ok(Value::None),
        },
        other => Err(found_diags(cond.condition().span(), &["boolean"], &other)),
    };

    // P635 — marcar return como conditional (paridade com
    // `typst-eval/src/flow.rs:55-57`).
    if let Some(FlowEvent::Return(_, _, conditional)) = &mut ctx.flow {
        *conditional = true;
    }

    output
}

pub(super) fn eval_while(
    loop_expr: WhileLoop<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let flow = ctx.flow.take();
    // **P729** — o valor do `while` é o `join` dos valores dos corpos de
    // todas as iterações (paridade vanilla `typst-eval/src/flow.rs:69,86`),
    // não `None`. Reaproveita `operators::join` de P728; o valor de cada
    // corpo já traz o join intra-bloco (`Expr::CodeBlock`).
    let mut output = Value::None;
    loop {
        let cond = eval_expr(loop_expr.condition(), scopes, ctx, engine)?;
        match cond {
            Value::Bool(true) => {
                ctx.tick_loop(loop_expr.span())?;
                scopes.enter();
                let value = eval_expr(loop_expr.body(), scopes, ctx, engine)?;
                let joined = operators::join(output, value);
                scopes.exit();
                output =
                    joined.map_err(|msg| message_diags(loop_expr.body().span(), msg))?;

                match ctx.flow {
                    Some(FlowEvent::Break(_)) => {
                        ctx.flow = None;
                        break;
                    }
                    Some(FlowEvent::Continue(_)) => ctx.flow = None,
                    Some(FlowEvent::Return(..)) => break,
                    Option::None => {}
                }
            }
            Value::Bool(false) => break,
            other => {
                return Err(found_diags(
                    loop_expr.condition().span(),
                    &["boolean"],
                    &other,
                ));
            }
        }
    }
    if flow.is_some() {
        ctx.flow = flow;
    }
    Ok(output)
}

pub(super) fn eval_for(
    loop_expr: ForLoop<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let iterable = eval_expr(loop_expr.iterable(), scopes, ctx, engine)?;
    match iterable {
        Value::Array(items) => run_for_loop(items, loop_expr, scopes, ctx, engine),
        // **P719** — mirror do vanilla (`typst-eval/flow.rs:159-162`,
        // `dict.iter()`): cada par (chave, valor) vira o mesmo formato usado
        // pela iteração de array — `Value::Array([Str(key), value])`,
        // espelho de `IntoValue for (&Str, &Value)` (`foundations/cast.rs:
        // 186-189`). Reaproveita directamente `run_for_loop` — um só nome
        // liga o par inteiro; dois nomes destroem posicionalmente (mesma
        // lógica já usada para array, sem código novo de bind).
        Value::Dict(dict) => {
            let items: Vec<Value> = dict
                .into_iter()
                .map(|(k, v)| Value::Array(vec![Value::Str(k), v]))
                .collect();
            run_for_loop(items, loop_expr, scopes, ctx, engine)
        }
        Value::Str(_) | Value::Bytes(_)
            if matches!(loop_expr.pattern(), Pattern::Destructuring(_)) =>
        {
            Err(key_diags(
                loop_expr.pattern().span(),
                MessageKey::CannotDestructureValuesOf,
                vec![MessageArg::Type(
                    super::operators::error_formatting::vanilla_type_name(&iterable)
                        .to_string(),
                )],
            ))
        }
        Value::Str(text) => {
            let items = text.graphemes(true).map(|g| Value::Str(g.into())).collect();
            run_for_loop(items, loop_expr, scopes, ctx, engine)
        }
        Value::Bytes(bytes) => {
            let items =
                bytes.as_slice().iter().map(|b| Value::Int(i64::from(*b))).collect();
            run_for_loop(items, loop_expr, scopes, ctx, engine)
        }
        // `()` em Typst avalia para None via fronteira deliberada (não há parsing
        // de array literal neste passo). Tratar None como iterável vazio.
        Value::None => Ok(Value::None),
        other => Err(key_diags(
            loop_expr.iterable().span(),
            MessageKey::CannotLoopOver,
            vec![MessageArg::Type(
                super::operators::error_formatting::vanilla_type_name(&other).to_string(),
            )],
        )),
    }
}

/// Corpo do `for`: percorre `items` (já achatado para o formato de
/// iteração — array directo, ou pares de dict como `Value::Array([k, v])`
/// via P719), ligando o padrão a cada item.
fn run_for_loop(
    items: Vec<Value>,
    loop_expr: ForLoop<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let iterations = items.len();
    let memo = ctx.subtree_memo.clone();
    let key = memo.as_ref().and_then(|_| {
        super::subtree_session::key(loop_expr, &items, scopes, ctx, engine)
    });
    if let Some(key) = key.as_ref() {
        if let Some(value) = memo.as_ref().and_then(|memo| memo.borrow_mut().lookup(key))
        {
            ctx.loop_iterations += iterations;
            return Ok(value);
        }
    }
    let flow = ctx.flow.take();
    // **P729** — o valor do `for` é o `join` dos valores dos corpos de
    // todas as iterações (paridade vanilla `typst-eval/src/flow.rs:120,
    // 132`), não só `Content`/`Str` acumulados — qualquer tipo junta-se
    // pela tabela de `operators::join` (P728), o resto é erro
    // "cannot join X with Y". Medido: `#for i in (1,) { (1,); (2,) }` →
    // `(1, 2)` no vanilla (cristalino pré-P729 errava "corpo do for deve
    // ser content").
    let mut output = Value::None;
    for item in items {
        ctx.tick_loop(loop_expr.span())?;
        scopes.enter();

        // **P723** — delegar o binding de cada item ao destructuring
        // genérico (mesma entrada do `#let`, bindings.rs): suporta spread
        // `..sink` (cetz path-util.typ:106), destrói tuplos de 1 elemento
        // e produz as mensagens de aridade exactas do vanilla
        // (wrong_number_of_elements, P715). Substitui o bind manual de
        // P540 (sem spread, mensagem própria).
        destructure_let(loop_expr.pattern(), item, scopes, ctx, engine)?;

        let value = eval_expr(loop_expr.body(), scopes, ctx, engine)?;
        let joined = operators::join(output, value);
        scopes.exit();
        output = joined.map_err(|msg| message_diags(loop_expr.body().span(), msg))?;

        match ctx.flow {
            Some(FlowEvent::Break(_)) => {
                ctx.flow = None;
                break;
            }
            Some(FlowEvent::Continue(_)) => ctx.flow = None,
            Some(FlowEvent::Return(..)) => break,
            Option::None => {}
        }
    }
    if flow.is_some() {
        ctx.flow = flow;
    }
    if let (Some(memo), Some(key)) = (memo, key) {
        memo.borrow_mut().store(key, output.clone());
    }
    Ok(output)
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
    fn for_loop_iterates_string_graphemes_and_bytes() {
        holds("{ let out = (); for c in \"ab👩‍👩‍👦‍👦\" { out.push(c) }; out } == (\"a\", \"b\", \"👩‍👩‍👦‍👦\")");
        holds("{ let n = 0; for _ in \"foo\" { n += 1 }; n } == 3");
        holds("{ let out = (); for b in bytes((1, 2)) { out.push(b) }; out } == (1, 2)");
    }

    #[test]
    fn for_loop_rejects_destructuring_a_string() {
        let errors = crate::compiler::eval::eval_expression(
            &TestWorld::default(),
            "for (a, b) in \"ab\" {}",
        )
        .0
        .unwrap_err();
        assert_eq!(
            crate::entities::source_result::described(&errors[0]),
            "CannotDestructureValuesOf(string)"
        );
    }
}

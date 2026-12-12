//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/closures.md
//! @prompt-hash 34f00a54
//! @layer L1
//! @updated 2026-08-12
//!
//! Criação e aplicação de closures. Extraído do monólito
//! `compiler/eval/closures.rs` no Passo 1012 conforme ADR-0109 (atomização —
//! forma B, free function no arquivo da unidade). O dispatch geral de chamadas
//! (`eval_func_call`, `apply_func`, avaliação de args, etc.) mudou-se para
//! `compiler/eval/call_dispatch.rs`.

use comemo::TrackedMut;

use crate::compiler::scopes::Scopes;
use crate::compiler::stdlib::{
    key_diags, missing_arg_diags, unexpected_arg_diags, unexpected_named_diags,
};
use crate::entities::args::{ArgOccurrence, Args};
use crate::entities::ast::expr::{Closure as ClosureNode, Expr, Param, Pattern};
use crate::entities::ast::AstNode;
use crate::entities::engine::Engine;
use crate::entities::func::{ClosureParam, ClosureRepr, Func};
use crate::entities::source_result::{MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::syntax_kind::SyntaxKind;
use crate::entities::value::Value;
use crate::entities::world_types::{check_call_depth as route_check_call_depth, Route};

use super::{bindings::destructure_let, eval_expr, EvalContext, FlowEvent};

/// Aplica uma closure: cria scope filho do captured, injeta auto-ref + params.
///
/// **Lookup lazy via Arc**: `Scopes::with_parent(Arc::clone(&closure.captured))`
/// cria um scope filho sem clonar os valores capturados. O lookup percorre
/// `top` (params/auto-ref) → `captured` (scope da definição) sem cópia.
///
/// **Auto-injecção para recursão**: se a closure tem nome, injeta
/// `Value::Func(func.clone())` em `call_scopes.top`. O Arc é destruído
/// quando `call_scopes` sai de scope — sem ciclo permanente.
///
/// **Ordem auto-ref → params**: a auto-referência é definida primeiro para
/// que um parâmetro com o mesmo nome que a função sombre correctamente.
pub(super) fn apply_closure(
    closure: &ClosureRepr,
    func: &Func,
    mut args: Args,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    // Limite de chamadas vanilla (MAX_CALL_DEPTH = 80) — paridade com
    // `typst-eval/src/call.rs:33` (ADR-0033). Pago parcial do DEBT-45
    // no Passo 93.
    route_check_call_depth(engine.route)?;
    if matches!(closure.capturer, crate::entities::scope::Capturer::Context) {
        if let Some(Value::Content(crate::entities::content::Content::ShowRecipe(
            recipe,
        ))) = engine.styles.custom("eval.context.recipe")
        {
            for rule in recipe.rules.iter() {
                ctx.next_rule_id = ctx.next_rule_id.max(rule.id.saturating_add(1));
            }
        }
    }

    // Criar scope filho do captured — O(1), sem clone dos valores capturados.
    // P772q — propaga por que motivo o scope foi capturado (Function/Context).
    let mut call_scopes =
        Scopes::with_parent(std::sync::Arc::clone(&closure.captured), closure.capturer);

    // Auto-injecção para recursão — definida antes dos params para que um
    // parâmetro com o mesmo nome sombre a função (comportamento do original).
    if let Some(ref name) = closure.name {
        call_scopes.define(name.clone(), Value::Func(func.clone()));
    }

    // Bind parâmetros: named args têm prioridade sobre posicionais.
    // **P708** — `param.default.is_some()` significa que o parâmetro foi
    // declarado como `nome: default` (`Param::Named` no parser) — é
    // keyword-only no vanilla, nunca preenchível por posição (medido:
    // `#let f(close: false) = close; f(true)` → `error: unexpected
    // argument`, não `close = true`). Só parâmetros posicionais
    // (`default.is_none()`, de `Param::Pos`) consomem `args.items`.
    // Invariante documentada em `entities/func.md` §"Invariante P708".
    let is_sink = |param: &ClosureParam| {
        param
            .pattern
            .as_ref()
            .is_some_and(|node| node.kind() == SyntaxKind::Spread)
    };
    let positional_params = closure
        .params
        .iter()
        .filter(|param| param.default.is_none() && !is_sink(param))
        .count();
    let sink_size = args.items.len().checked_sub(positional_params);
    let mut sink: Option<String> = None;
    let mut sink_values: Vec<ArgOccurrence> = Vec::new();
    for param in closure.params.iter() {
        if is_sink(param) {
            sink = Some(param.name.clone());
            if let Some(size) = sink_size {
                let positional: Vec<ArgOccurrence> = args
                    .occurrence_sequence()
                    .into_iter()
                    .filter(|occurrence| occurrence.name.is_none())
                    .take(size)
                    .collect();
                for _ in 0..size {
                    args.remove_positional(0);
                }
                sink_values = positional;
            }
            continue;
        }
        let val = if let Some(v) = args.remove_named(param.name.as_str()) {
            v
        } else if param.default.is_none() {
            match args.remove_positional(0) {
                Some(v) => v,
                None => {
                    let name = if param.name.is_empty() {
                        "pattern"
                    } else {
                        param.name.as_str()
                    };
                    return Err(missing_arg_diags(args.span, name));
                }
            }
        } else {
            param.default.clone().unwrap()
        };
        match &param.pattern {
            Some(node) => {
                let Some(pattern) = Pattern::from_untyped(node) else {
                    return Err(key_diags(
                        Span::detached(),
                        MessageKey::InvalidParameterPattern,
                        vec![],
                    ));
                };
                destructure_let(pattern, val, &mut call_scopes, ctx, engine)?;
            }
            None => call_scopes.define(param.name.as_str(), val),
        }
    }

    if let Some(sink_name) = sink {
        let (mut named, positional): (Vec<_>, Vec<_>) = args
            .occurrence_sequence()
            .into_iter()
            .partition(|occurrence| occurrence.name.is_some());
        named.extend(positional);
        named.extend(sink_values);
        if !sink_name.is_empty() {
            call_scopes.define(
                sink_name.as_str(),
                Value::Args(Args::from_occurrences(args.span, named)),
            );
        }
    } else {
        if !args.items.is_empty() {
            return Err(unexpected_arg_diags(Span::detached()));
        }
        if let Some(k) = args.named.keys().next() {
            return Err(unexpected_named_diags(Span::detached(), k));
        }
    }

    // Frame de chamada: novo segmento `Route::extend(route)` com `len: 1`.
    // Paridade com `typst-eval/src/call.rs` do vanilla.
    let child_route = Route::extend(engine.route);

    // Engine local com route e styles novos (ADR-0044, Passo 109).
    // `local_styles` substitui o `styles` do engine do caller — `#set`
    // dentro da closure muta `local_styles` e não o styles do caller.
    let mut local_styles = engine.styles.clone();
    // `sink` é `TrackedMut<'caller, Sink>`; precisa de reborrow para
    // shortar o lifetime ao do `local_engine`.
    let mut local_sink = TrackedMut::reborrow_mut(&mut *engine.sink);
    let outer_flow = ctx.flow.take();
    let output = if let Some(body_expr) = Expr::from_untyped(&closure.body) {
        let mut local_engine = Engine {
            world: engine.world,
            font_metrics: engine.font_metrics,
            route: child_route.track(),
            styles: &mut local_styles,
            show_rules: &mut *engine.show_rules,
            active_guards: &mut *engine.active_guards,
            current_file: engine.current_file,
            sink: &mut local_sink,
        };
        eval_expr(body_expr, &mut call_scopes, ctx, &mut local_engine)
    } else {
        Ok(Value::None)
    };
    let inner_flow = std::mem::replace(&mut ctx.flow, outer_flow);
    let output = output?;
    // A context's result without an origin takes its body's, as call results do.
    let output = match output {
        Value::Content(content)
            if matches!(closure.capturer, crate::entities::scope::Capturer::Context) =>
        {
            Value::Content(content.with_source_span(closure.body.span()))
        }
        other => other,
    };

    // P635 — consumir FlowEvent ao sair da closure.
    match inner_flow {
        Some(FlowEvent::Return(_, Some(explicit), _)) => Ok(explicit),
        Some(FlowEvent::Return(_, None, _)) | None => Ok(output),
        Some(flow @ (FlowEvent::Break(_) | FlowEvent::Continue(_))) => {
            Err(vec![flow.forbidden()])
        }
    }
}

/// Avalia uma expressão de closure: captura o scope e constrói um `Func`.
pub(super) fn eval_closure_expr(
    closure_expr: ClosureNode<'_>,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    // Captura eager por snapshot — O(N) uma única vez, depois partilhado em O(1).
    // Semântica: snapshot do scope no momento da definição (Opção B — DEBT-2).
    // A closure vê o estado do scope no momento da captura, não da chamada.
    // Integração com comemo para lazy semantics completas: trabalho futuro.
    let captured = std::sync::Arc::new(scopes.snapshot());

    // Nome da closure — preenchido para sintaxe #let fib(n) = ...
    // Para closures anónimas (n) => ..., name é None (preenchido por eval_let).
    let name = closure_expr.name().map(|n| n.as_str().to_string());

    // Extrair parâmetros — Param::Pos(Pattern::Normal(Ident)), Param::Pos
    // com pattern de desestruturação/placeholder (**P724** — guarda o
    // pattern completo como SyntaxNode owned; bind via `destructure_let`
    // na chamada, mirror do vanilla `call.rs:655-665`), Param::Named,
    // e sink spread `..args` (P504).
    let mut sink_name: Option<String> = None;
    let params: SourceResult<Vec<ClosureParam>> = closure_expr
        .params()
        .children()
        .map(|param| match param {
            Param::Pos(Pattern::Normal(Expr::Ident(ident))) => Ok(ClosureParam {
                name: ident.as_str().to_string(),
                default: None,
                pattern: None,
            }),
            Param::Pos(pattern) => Ok(ClosureParam {
                name: String::new(),
                default: None,
                pattern: Some(pattern.to_untyped().clone()),
            }),
            Param::Named(named) => {
                let name = named.name().as_str().to_string();
                eval_expr(named.expr(), scopes, ctx, engine).map(|v| ClosureParam {
                    name,
                    default: Some(v),
                    pattern: None,
                })
            }
            Param::Spread(spread) => {
                let name = spread
                    .sink_ident()
                    .map(|ident| ident.as_str().to_string())
                    .unwrap_or_default();
                if !name.is_empty() {
                    sink_name = Some(name.clone());
                }
                Ok(ClosureParam {
                    name,
                    default: None,
                    pattern: Some(spread.to_untyped().clone()),
                })
            }
        })
        .collect();
    let params = params?;

    // Body: SyntaxNode clone O(1) via Arc interno
    let body = closure_expr.body().to_untyped().clone();

    Ok(Value::Func(
        Func::closure(ClosureRepr {
            name,
            params,
            sink_name,
            body,
            captured,
            // P772q — closure normal (não `context { }`, que constrói o seu
            // próprio ClosureRepr directamente em eval/mod.rs).
            capturer: crate::entities::scope::Capturer::Function,
        })
        .with_diagnostic_span(closure_expr.params().span()),
    ))
}

#[cfg(test)]
mod script_evaluation_parity_tests {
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

    fn holds(expression: &str) {
        let (result, _) =
            crate::compiler::eval::eval_expression(&TestWorld::default(), expression);
        assert_eq!(
            result.unwrap_or_else(|errors| panic!("{expression}: {errors:?}")),
            Value::Bool(true),
            "{expression}"
        );
    }

    #[test]
    fn script_evaluation_argument_sinks() {
        holds(
            r#"{ let f(..a, b) = (a, b); repr(f(1, 2, 3)) == "(arguments(1, 2), 3)" }"#,
        );
        holds(
            r#"{ let f(a, ..b, c) = (a, b, c); repr(f(1, 2)) == "(1, arguments(), 2)" }"#,
        );
        holds(r#"{ let f(.., a) = a; f(1, 2, 3) == 3 }"#);
        holds(r#"{ let f(a, b: 5, ..) = (a, b); f(13, 20, b: 12) == (13, 12) }"#);
    }

    #[test]
    fn script_evaluation_flow_survives_calls() {
        holds(r#"{ let id(x) = x; let f() = { id(..return, 6); "nope" }; f() == 6 }"#);
        holds(
            r#"{ let id(x) = x; let out = for i in range(5) { "A"; id({ "B"; break }); "C" }; out == "AB" }"#,
        );
    }
}

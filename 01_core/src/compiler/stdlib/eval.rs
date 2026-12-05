//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/eval.md
//! @prompt-hash 1e0171f6
//! @layer L1
//! @updated 2026-07-22
//!
//! Função nativa `eval(source, mode:, scope:)` — P394; P814 (mode/scope,
//! mensagens vanilla, span sintético).

use std::sync::Arc;

use comemo::TrackedMut;

use crate::compiler::eval::{eval_expr, eval_markup, EvalContext};
use crate::compiler::parse::parse_anchored;
use crate::compiler::scopes::Scopes;
use crate::compiler::stdlib::{
    expected_diag, found_diag, found_diags, missing_arg_diags, unexpected_arg_diags,
    unexpected_named_diags,
};
use crate::entities::args::Args;
use crate::entities::ast::expr::Expr;
use crate::entities::ast::AstNode;
use crate::entities::engine::Engine;
use crate::entities::file_id::FileId;
use crate::entities::source_result::SourceResult;
use crate::entities::syntax_mode::SyntaxMode;
use crate::entities::syntax_node::SyntaxNode;
use crate::entities::value::Value;

/// The accepted values of `eval(mode:)`.
const MODES: &[&str] = &["\"markup\"", "\"math\"", "\"code\""];

/// `eval(source, mode:, scope:)` → re-parseia e re-avalia `source` como código
/// Typst no contexto actual.
///
/// - `source`: único argumento posicional, `Str`. Parseado no `mode` indicado
///   (`code`/`markup`/`math`; default `code`).
/// - `mode:` (named, P814): modo sintáctico do parse. O **default vanilla é
///   `SyntaxMode::Code`** (vanilla `foundations/mod.rs:279`,
///   `#[default(SyntaxMode::Code)]`) — confirmado por sonda em P810/P814. O
///   comentário que aqui existia afirmando que o default vanilla era
///   `"markup"` era **falso**.
/// - `scope:` (named, P814): dict de bindings extra, visíveis durante a
///   avaliação e confinados a ela (não vazam para o chamador).
/// - Erros de sintaxe dentro do string propagam com a **mensagem real do
///   parser** e o **span âncora** da chamada (P814 — `parse_anchored`,
///   equivalente ao `SpanMode::Uniform` do vanilla), não `<detached>`.
/// - `#set`/`#show` dentro do `eval` são confinados a uma engine local
///   (não afectam o chamador).
///
/// **Paridade vanilla (P830, decisão do dono, 2026-07-22):** `eval` NÃO vê
/// o scope do chamador — a re-avaliação corre num `Scopes` fresco (só a base
/// stdlib + os bindings de `scope:`), como o `eval_string` do vanilla
/// (`typst-eval/src/lib.rs:151`). Medição P814 `t12`:
/// `#let y = 10 \n #eval("y + 1")` → `error: unknown variable: y` nos dois
/// compiladores. Até P829 o cristalino avaliava no scope do chamador
/// (design original P394 do `NativeWithEngine`); a divergência foi medida
/// em P814 e a correcção decidida pelo dono em P830.
pub fn native_eval(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
    scopes: &mut Scopes<'_>,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    // P814 — named args `mode:`/`scope:`, com as mensagens de cast do vanilla
    // (medidas por sonda; a mensagem é o observável — ADR-0107).
    let mut mode = SyntaxMode::Code;
    let mut extra_scope = None;
    for (name, value) in &args.named {
        match name.as_str() {
            "mode" => {
                mode = match value {
                    Value::Str(s) => match s.as_str() {
                        "markup" => SyntaxMode::Markup,
                        "math" => SyntaxMode::Math,
                        "code" => SyntaxMode::Code,
                        _ => return Err(vec![expected_diag(args.span, MODES)]),
                    },
                    other => return Err(vec![found_diag(args.span, MODES, other)]),
                };
            }
            "scope" => match value {
                Value::Dict(d) => extra_scope = Some(d),
                other => return Err(vec![found_diag(args.span, &["dictionary"], other)]),
            },
            other => return Err(unexpected_named_diags(args.span, other)),
        }
    }

    let source = match args.items.as_slice() {
        [] => return Err(missing_arg_diags(args.span, "source")),
        [Value::Str(s)] => s.clone(),
        [other] => return Err(found_diags(args.span, &["string"], other)),
        _ => return Err(unexpected_arg_diags(args.span)),
    };

    // P814 — span sintético: todos os nós (e erros) da árvore parseada ficam
    // ancorados ao span da chamada (`SpanMode::Uniform` do vanilla).
    let root = parse_anchored(source.as_str(), mode, args.span);

    // Erros de sintaxe no string avaliado propagam com a mensagem real do
    // parser (+ hints) e o span âncora — não erro genérico com `<detached>`.
    crate::compiler::eval::validate_syntax(&root, |diagnostic| {
        engine.sink.warn_diagnostic(diagnostic);
    })?;

    // Confinar #set/#show do eval a engine local (paridade CodeBlock).
    let mut local_styles = engine.styles.clone();
    let mut local_show_rules = Arc::clone(engine.show_rules);
    let mut local_sink = TrackedMut::reborrow_mut(&mut *engine.sink);
    // P830 (decisão do dono, 2026-07-22) — paridade vanilla: `eval` NÃO vê
    // o scope do chamador. `eval_string` do vanilla cria um `Scopes` fresco
    // (só stdlib + `scope:`) — `typst-eval/src/lib.rs:151`. O scope do
    // chamador entra aqui só como dador da base (stdlib). Os bindings de
    // `scope:` ficam confinados a um âmbito próprio (P814 — o vanilla
    // empurra um `Scope` com os bindings do dict na pilha do VM do eval).
    let builtin = match scopes.base {
        Some(_) => None,
        None => Some(crate::compiler::eval::builtin_library(ctx, &engine.world.inputs())),
    };
    let mut fresh = Scopes::new(scopes.base.or(builtin.as_ref()));
    fresh.enter();
    if let Some(dict) = extra_scope {
        for (key, value) in dict {
            fresh.define(key.as_str(), value.clone());
        }
    }
    let result = {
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
        eval_synthetic_root(&root, mode, &mut fresh, ctx, &mut local_engine)
    };
    fresh.exit();
    result
}

/// **P814** — avalia a raiz sintética de `eval()` conforme o modo.
///
/// - `code`: avalia cada expressão do bloco; devolve o valor da última.
/// - `markup`: avalia como markup → `Value::Content`.
/// - `math`: avalia como math e embrulha em `Content::Equation` com
///   `block: false` (paridade vanilla `EquationElem::new(..).with_block(false)`).
fn eval_synthetic_root(
    root: &SyntaxNode,
    mode: SyntaxMode,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    match mode {
        SyntaxMode::Code => {
            let mut last = Value::None;
            for child in root.children() {
                if let Some(expr) = Expr::from_untyped(child) {
                    ctx.rule_statement = true;
                    last = eval_expr(expr, scopes, ctx, engine)?;
                }
            }
            Ok(last)
        }
        SyntaxMode::Markup => eval_markup(root, scopes, ctx, engine),
        SyntaxMode::Math => {
            let value = match Expr::from_untyped(root) {
                Some(expr) => eval_expr(expr, scopes, ctx, engine)?,
                None => Value::None,
            };
            match value {
                Value::Content(c) => Ok(Value::Content(
                    crate::compiler::stdlib::equation_content(c, false),
                )),
                other => Ok(other),
            }
        }
    }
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
    fn script_evaluation_eval_in_closure_sees_library() {
        holds(
            r##"{ let f(x) = eval("[" + x + "]"); type(f("#text(blue)[x]")) == content }"##,
        );
        holds(r#"{ let f() = eval("upper(\"a\")"); f() == "A" }"#);
    }

    #[test]
    fn script_evaluation_eval_reports_markup_warnings() {
        let (result, warnings) = crate::compiler::eval::eval_expression(
            &TestWorld::default(),
            r#"eval("**", mode: "markup")"#,
        );
        assert!(result.is_ok(), "{result:?}");
        assert!(
            warnings.iter().any(|w| w.described() == "NoTextWithinStars"),
            "{warnings:?}"
        );
    }
}

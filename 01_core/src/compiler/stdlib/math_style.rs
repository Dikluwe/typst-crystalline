//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/math_style.md
//! @prompt-hash 7021bc06
//! @layer L1
//! @updated 2026-08-31
//!
//! 12 funções math style — `bb`/`bold`/`cal`/`frak`/`italic`/`mono`/
//! `sans`/`scr`/`script`/`serif`/`sscript`/`upright` (P311b.3 per
//! diagnóstico P311a). Cada função wrap o body em
//! `Content::MathStyled` com `kind`/`bold`/`italic`/`cramped`
//! específicos. Composição (inner-wins no mesmo eixo; eixos ortogonais
//! preservados) resolvida em `MathLayouter` (P311b.4/P1291).

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{
    found_diags, missing_arg_diags, positional_named_diag, unexpected_arg_diags,
    unexpected_named_diag,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::math_style::MathStyleKind;
use crate::entities::source_result::SourceResult;
use crate::entities::span::Span;
use crate::entities::value::Value;

/// Helper único — extrai o body do primeiro arg e wraps em
/// `Content::MathStyled` com os fields fornecidos.
///
/// Elimina duplicação nas funções nativas math style.
///
/// `default_cramped`: valor usado quando o named arg `cramped` não é
/// fornecido. `None` significa que `cramped` fica `None` e a função rejeita
/// qualquer named arg.
fn wrap_math_style(
    args: &Args,
    name: &str,
    kind: Option<MathStyleKind>,
    bold: Option<bool>,
    italic: Option<bool>,
    default_cramped: Option<bool>,
) -> SourceResult<Value> {
    // P1293-B-spans — somente estas duas identidades recebem do dispatcher
    // uma âncora sintática pontual. As outras doze funções preservam a
    // política histórica detached deste owner.
    let diagnostic_span =
        if matches!(name, "mono" | "script") { args.span } else { Span::detached() };

    let cramped = if let Some(default) = default_cramped {
        for key in args.named.keys() {
            if key.as_str() != "cramped" {
                let diagnostic =
                    if matches!(name, "mono" | "script") && key.as_str() == "body" {
                        positional_named_diag(diagnostic_span, "body")
                    } else {
                        unexpected_named_diag(diagnostic_span, key)
                    };
                return Err(vec![diagnostic]);
            }
        }
        match args.named.get("cramped") {
            Some(Value::Bool(b)) => Some(*b),
            Some(other) => {
                return Err(found_diags(diagnostic_span, &["boolean"], other));
            }
            None => Some(default),
        }
    } else {
        if let Some(key) = args.named.keys().next() {
            let diagnostic =
                if matches!(name, "mono" | "script") && key.as_str() == "body" {
                    positional_named_diag(diagnostic_span, "body")
                } else {
                    unexpected_named_diag(diagnostic_span, key)
                };
            return Err(vec![diagnostic]);
        }
        None
    };

    if args.items.len() > 1 {
        return Err(unexpected_arg_diags(diagnostic_span));
    }
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        // **P899** — `Content::MathText`, não `Content::text` (prosa):
        // `apply_math_style` (`compiler/math/layout/mod.rs`) só tem braço
        // para variantes math (`MathIdent`/`MathText`/`MathSequence`/
        // `MathMatrix`), não para `Content::Text` — ver nota em
        // `00_nucleo/prompts/core/compiler/stdlib/math_style.md`.
        Some(Value::Str(s)) => Content::MathText(s.as_str().into()),
        Some(Value::Symbol(symbol)) => Content::Symbol(symbol.value.clone()),
        Some(Value::None) => Content::Empty,
        Some(other) => return Err(found_diags(diagnostic_span, &["content"], other)),
        // **P811** — paridade vanilla medida (`$ frak() $` →
        // `error: missing argument: body`). Antes: `Content::Empty`
        // silencioso — uma equação vazia chegava ao export e produzia um
        // PDF inválido (kid inexistente no /Pages).
        None => return Err(missing_arg_diags(diagnostic_span, "body")),
    };
    Ok(Value::Content(Content::math_styled(kind, bold, italic, body, cramped)))
}

/// A whole equation chooses its own size when it is prepared, so a size style
/// written around it by hand has no effect. A show rule receives the equation
/// already prepared, and there the style does apply.
fn equation_that_sizes_itself(ctx: &EvalContext, args: &Args) -> Option<Value> {
    if ctx.show_styles_known || !args.named.is_empty() || args.items.len() != 1 {
        return None;
    }
    let Some(Value::Content(body)) = args.items.first() else { return None };
    matches!(body.source_body(), Content::Equation(_))
        .then(|| Value::Content(body.clone()))
}

/// `bb(body)` — wrap em variant DoubleStruck (blackboard bold).
pub fn native_bb(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_math_style(args, "bb", Some(MathStyleKind::DoubleStruck), None, None, None)
}

/// `bold(body)` — flag bold ortogonal (preserva variant inner).
pub fn native_bold(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_math_style(args, "bold", None, Some(true), None, None)
}

/// `cal(body)` — wrap em variant Chancery (script).
pub fn native_cal(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_math_style(args, "cal", Some(MathStyleKind::Chancery), None, None, None)
}

/// `display(body, cramped: false)` — forced display style in math.
pub fn native_display(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some(equation) = equation_that_sizes_itself(ctx, args) {
        return Ok(equation);
    }
    wrap_math_style(
        args,
        "display",
        Some(MathStyleKind::Display),
        None,
        None,
        Some(false),
    )
}

/// `frak(body)` — wrap em variant Fraktur.
pub fn native_frak(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_math_style(args, "frak", Some(MathStyleKind::Fraktur), None, None, None)
}

/// `inline(body, cramped: false)` — forced inline (text) style in math.
pub fn native_inline(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some(equation) = equation_that_sizes_itself(ctx, args) {
        return Ok(equation);
    }
    wrap_math_style(args, "inline", Some(MathStyleKind::Inline), None, None, Some(false))
}

/// `italic(body)` — flag italic ortogonal.
pub fn native_math_italic(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_math_style(args, "italic", None, None, Some(true), None)
}

/// `mono(body)` — wrap em variant Monospace.
pub fn native_mono(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_math_style(args, "mono", Some(MathStyleKind::Monospace), None, None, None)
}

/// `sans(body)` — wrap em variant Sans-Serif.
pub fn native_sans(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_math_style(args, "sans", Some(MathStyleKind::SansSerif), None, None, None)
}

/// `scr(body)` — wrap em variant Roundhand (Bold Script).
pub fn native_scr(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_math_style(args, "scr", Some(MathStyleKind::Roundhand), None, None, None)
}

/// `script(body, cramped: true)` — wrap em variant Script (size factor 0.7) + cramped.
pub fn native_script(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some(equation) = equation_that_sizes_itself(ctx, args) {
        return Ok(equation);
    }
    wrap_math_style(args, "script", Some(MathStyleKind::Script), None, None, Some(true))
}

/// `serif(body)` — force variant Plain (override outer variant).
pub fn native_serif(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_math_style(args, "serif", Some(MathStyleKind::Plain), None, None, None)
}

/// `sscript(body, cramped: true)` — wrap em variant SScript (size factor 0.5) + cramped.
pub fn native_sscript(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some(equation) = equation_that_sizes_itself(ctx, args) {
        return Ok(equation);
    }
    wrap_math_style(args, "sscript", Some(MathStyleKind::SScript), None, None, Some(true))
}

/// `upright(body)` — flag italic=Some(false) (suprime itálico).
pub fn native_upright(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_math_style(args, "upright", None, None, Some(false), None)
}

// Tests para as funções math style ficam em `stdlib::mod.rs` per
// pattern P308 — todos os tests de submódulos stdlib partilham
// `NullWorld`/`null_ctx!`/`test_file_id` definidos no `mod` parent.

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
    fn math_styles_and_operators_accept_symbols() {
        assert!(matches!(
            evaluate("{ let c = symbol(\"U\"); $bb(#c) op(#sym.slash)$ }"),
            Value::Content(_)
        ));
        assert!(matches!(evaluate("$underbrace(#sym.slash)$"), Value::Content(_)));
    }
}

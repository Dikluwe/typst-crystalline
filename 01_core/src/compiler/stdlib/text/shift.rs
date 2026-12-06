//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/text/shift.md
//! @prompt-hash 058f51f9
//! @layer L1
//! @updated 2026-08-13
//!
//! `sub` / `super` — deslocamento de baseline com redução de corpo.
//!
//! Extraído de `stdlib/text.rs` (2026-08-13) conforme ADR-0109 — atomização
//! forma B: a lógica vive no ficheiro da unidade, o hub é só fronteira.

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{
    found_diags, found_length_diags, missing_arg_diags, unexpected_arg_diags,
    unexpected_named_diags,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::layout_types::Length;
use crate::entities::source_result::SourceResult;
use crate::entities::value::Value;

/// `typographic` is a boolean; `super(typographic: false)` synthesizes.
fn typographic(args: &Args, value: &Value) -> SourceResult<()> {
    match value {
        Value::Bool(_) => Ok(()),
        other => Err(found_diags(args.span, &["boolean"], other)),
    }
}

// ── Passo 448 — `sub(body)` / `super(body)` ─────────────────────────────────
//
// Paridade vanilla `text/sub.rs::SubElem` e `text/superscript.rs::SuperElem`:
// elementos de texto que deslocam a baseline e reduzem o corpo. Modelo
// minimal: `Content::Styled` com `Style::Subscript`/`Style::Superscript`.

/// `sub(body, size:?)` → content embrulhado em `Content::Styled([Subscript(true)])`.
/// P471: argumento nomeado `size: Length` define tamanho explícito do script.
pub fn native_subscript(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let body = match args.items.as_slice() {
        [Value::Content(c)] => c.clone(),
        [Value::Str(s)] => Content::text(s.as_str()),
        [other] => return Err(found_diags(args.span, &["content"], other)),
        [] => return Err(missing_arg_diags(args.span, "body")),
        _ => return Err(unexpected_arg_diags(args.span)),
    };
    let mut size: Option<Length> = None;
    for (key, value) in args.named.iter() {
        match key.as_str() {
            "size" => {
                size = match value {
                    Value::Length(l) => Some(*l),
                    other => {
                        return Err(found_length_diags(
                            args.span,
                            &["length", "auto"],
                            other,
                        ))
                    }
                };
            }
            "typographic" => typographic(args, value)?,
            other => return Err(unexpected_named_diags(args.span, other)),
        }
    }
    Ok(Value::Content(Content::sub_with_size(body, size)))
}

/// `super(body, size:?)` → content embrulhado em `Content::Styled([Superscript(true)])`.
/// P471: argumento nomeado `size: Length` define tamanho explícito do script.
pub fn native_superscript(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let body = match args.items.as_slice() {
        [Value::Content(c)] => c.clone(),
        [Value::Str(s)] => Content::text(s.as_str()),
        [other] => return Err(found_diags(args.span, &["content"], other)),
        [] => return Err(missing_arg_diags(args.span, "body")),
        _ => return Err(unexpected_arg_diags(args.span)),
    };
    let mut size: Option<Length> = None;
    for (key, value) in args.named.iter() {
        match key.as_str() {
            "size" => {
                size = match value {
                    Value::Length(l) => Some(*l),
                    other => {
                        return Err(found_length_diags(
                            args.span,
                            &["length", "auto"],
                            other,
                        ))
                    }
                };
            }
            "typographic" => typographic(args, value)?,
            other => return Err(unexpected_named_diags(args.span, other)),
        }
    }
    let content = Content::superscript_with_size(body, size);
    Ok(Value::Content(match args.named.get("typographic") {
        Some(Value::Bool(false)) => Content::styled(
            Box::new(content),
            crate::entities::style::Styles::new()
                .push_custom("super.typographic", Value::Bool(false)),
        ),
        _ => content,
    }))
}

#[cfg(test)]
mod layout_feature_parity_tests {
    use super::*;

    #[test]
    fn typographic_takes_a_boolean() {
        let args = Args::positional(vec![]);
        assert!(typographic(&args, &Value::Bool(false)).is_ok());
        assert!(typographic(&args, &Value::Int(1)).is_err());
    }
}

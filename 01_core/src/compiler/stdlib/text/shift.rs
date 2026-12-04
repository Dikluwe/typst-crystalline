//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/text/shift.md
//! @prompt-hash 6933f2f5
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
            other => return Err(unexpected_named_diags(args.span, other)),
        }
    }
    Ok(Value::Content(Content::superscript_with_size(body, size)))
}

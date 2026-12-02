//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/math/overline.md
//! @prompt-hash ce63c47a
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `math.overline` na camada stdlib.

use super::casts::math_lr_content_value;
use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::source_result::SourceResult;
use crate::compiler::stdlib::{missing_arg_diag, positional_named_diag, unexpected_arg_diag, unexpected_named_diag};
use crate::entities::value::Value;

/// Validação e construção compartilhada de `math.overline` e da forma bare.
pub(crate) fn math_overline_from_args(args: &Args) -> SourceResult<Content> {
    if args.named.contains_key("body") {
        return Err(vec![positional_named_diag(args.span, "body")]);
    }
    if let Some(name) = args.named.keys().next() {
        return Err(vec![unexpected_named_diag(args.span, &name)]);
    }
    let body = match args.items.as_slice() {
        [body] => math_lr_content_value(body, args.span)?,
        [] => {
            return Err(vec![missing_arg_diag(args.span, "body")])
        }
        [_, _, ..] => {
            return Err(vec![unexpected_arg_diag(args.span)])
        }
    };
    Ok(Content::math_overline(body))
}

pub fn native_math_overline(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    math_overline_from_args(args).map(Value::Content)
}

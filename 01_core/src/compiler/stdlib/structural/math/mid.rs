//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/math/mid.md
//! @prompt-hash 34d4af89
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `math.mid` na camada stdlib.

use super::casts::math_lr_content_value;
use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::source_result::SourceResult;
use crate::compiler::stdlib::{missing_arg_diag, positional_named_diag, unexpected_arg_diag, unexpected_named_diag};
use crate::entities::value::Value;

/// Validação e construção compartilhada de `math.mid` e `mid(...)` bare.
pub(crate) fn math_mid_from_args(args: &Args) -> SourceResult<Content> {
    if args.named.contains_key("body") {
        return Err(vec![positional_named_diag(args.span, "body")]);
    }
    if let Some(name) = args.named.keys().next() {
        return Err(vec![unexpected_named_diag(args.span, &name)]);
    }
    let body = match args.items.as_slice() {
        [value] => math_lr_content_value(value, args.span)?,
        [] => {
            return Err(vec![missing_arg_diag(args.span, "body")])
        }
        _ => {
            return Err(vec![unexpected_arg_diag(args.span)])
        }
    };
    Ok(Content::math_mid(body))
}

pub fn native_math_mid(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    math_mid_from_args(args).map(Value::Content)
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/math/primes.md
//! @prompt-hash 51b7ec40
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `math.primes` na camada stdlib.

use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::source_result::{MessageKey, SourceResult};
use crate::compiler::stdlib::{found_diag, key_diag, missing_arg_diag, positional_named_diag, unexpected_arg_diag, unexpected_named_diag};
use crate::entities::value::Value;

/// `math.primes(count)` — grupo semântico de apóstrofos matemáticos.
pub fn native_math_primes(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if args.named.contains_key("count") {
        return Err(vec![positional_named_diag(args.span, "count")]);
    }
    if let Some(name) = args.named.keys().next() {
        return Err(vec![unexpected_named_diag(args.span, &name)]);
    }
    let count = match args.items.as_slice() {
        [] => {
            return Err(vec![missing_arg_diag(args.span, "count")])
        }
        [Value::Int(count)] if *count < 0 => {
            return Err(vec![key_diag(args.span, MessageKey::NumberMustBeAtLeastZero, vec![])])
        }
        [Value::Int(count)] => usize::try_from(*count).map_err(|_| {
            vec![key_diag(args.span, MessageKey::NumberTooLarge, vec![])]
        })?,
        [other] => {
            return Err(vec![found_diag(args.span, &["integer"], other)])
        }
        [_, _, ..] => {
            return Err(vec![unexpected_arg_diag(args.span)])
        }
    };
    Ok(Value::Content(Content::math_primes(count)))
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/text/smartquote.md
//! @prompt-hash c39db407
//! @layer L1
//! @updated 2026-10-06
//!
//! `smartquote` — aspa tipográfica resolvida lang-aware pelo layout.
//!
//! Extraído de `stdlib/text.rs` (2026-08-13) conforme ADR-0109 — atomização
//! forma B: a lógica vive no ficheiro da unidade, o hub é só fronteira.

use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::elements::smartquote::SmartQuoteElem;
use crate::entities::file_id::FileId;
use crate::compiler::stdlib::{found_diags, unexpected_arg_diags, unexpected_named_diags};
use crate::entities::source_result::SourceResult;
use crate::entities::value::Value;

// Preserve explicit fields, including disabled, until the target renders them.

pub fn native_smartquote(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if !args.items.is_empty() {
        return Err(unexpected_arg_diags(args.span));
    }

    let mut double = None;
    let mut enabled = None;
    let mut alternative = None;
    let mut quotes = None;

    for (key, value) in args.named.iter() {
        match key.as_str() {
            "double" => match value {
                Value::Bool(b) => double = Some(*b),
                other => {
                    return Err(found_diags(args.span, &["boolean"], other))
                }
            },
            "enabled" => match value {
                Value::Bool(b) => enabled = Some(*b),
                other => {
                    return Err(found_diags(args.span, &["boolean"], other))
                }
            },
            "alternative" => match value {
                Value::Bool(value) => alternative = Some(*value),
                other => {
                    return Err(found_diags(args.span, &["boolean"], other))
                }
            },
            "quotes" => {
                quotes = Some(crate::compiler::lang::quotes::parse_smartquote_quotes(
                    value, args.span,
                )?);
            }
            other => {
                return Err(unexpected_named_diags(args.span, other))
            }
        }
    }

    Ok(Value::Content(Content::SmartQuote(std::sync::Arc::new(SmartQuoteElem {
        double,
        enabled,
        alternative,
        quotes,
    }))))
}

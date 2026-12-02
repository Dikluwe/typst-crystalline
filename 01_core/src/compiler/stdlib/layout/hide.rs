//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/layout/hide.md
//! @prompt-hash 6b10774d
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `stdlib/layout::hide`.

use super::*;

/// `hide(body)` → `Content::Hide`. Sem argumentos nomeados.
pub fn native_hide(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(other) => return Err(found_diags(args.span, &["content"], other)),
        None => return Err(missing_arg_diags(args.span, "body")),
    };
    Ok(Value::Content(Content::hide(body)))
}

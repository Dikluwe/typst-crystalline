//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/text/smallcaps.md
//! @prompt-hash c7148712
//! @layer L1
//! @updated 2026-08-13
//!
//! `smallcaps` — versaletes.
//!
//! Extraído de `stdlib/text.rs` (2026-08-13) conforme ADR-0109 — atomização
//! forma B: a lógica vive no ficheiro da unidade, o hub é só fronteira.

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{
    found_diags, missing_arg_diags, unexpected_arg_diags, unexpected_named_diags,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::source_result::SourceResult;
use crate::entities::value::Value;

// ── Passo 408 — `smallcaps(body)` ───────────────────────────────────────────
//
// Paridade vanilla `text/smallcaps.rs::SmallcapsElem`: elemento de texto que
// transforma o body em small capitals. Consumer real requer shaping OpenType
// (`smcp` / `c2sc`) — DEBT-53 scope-out XL. Neste passo materializa-se o
// variant `Content::SmallCaps` e a stdlib; o consumer em layout é stub
// transparente (output byte-idêntico ao body).
//

/// `smallcaps(body)` → content embrulhado em `Content::SmallCaps`.
pub fn native_smallcaps(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let mut all = None;
    for (key, value) in args.named.iter() {
        match (key.as_str(), value) {
            ("all", Value::Bool(flag)) => all = Some(*flag),
            ("all", other) => return Err(found_diags(args.span, &["boolean"], other)),
            (other, _) => return Err(unexpected_named_diags(args.span, other)),
        }
    }

    let body = match args.items.as_slice() {
        [Value::Content(c)] => c.clone(),
        [Value::Str(s)] => Content::text(s.as_str()),
        [other] => return Err(found_diags(args.span, &["content"], other)),
        [] => return Err(missing_arg_diags(args.span, "body")),
        _ => return Err(unexpected_arg_diags(args.span)),
    };

    Ok(Value::Content(Content::SmallCaps { body: Box::new(body), all }))
}

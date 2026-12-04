//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/foundations/ty.md
//! @prompt-hash ce215211
//! @layer L1
//! @updated 2026-08-13
//!
//! `type(v)` — valor-tipo do argumento.
//! Fatiado de `foundations.rs` no Passo 1032.

use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::file_id::FileId;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::value::Value;

use crate::compiler::stdlib::expect_no_named;

/// The language's report of a wrong number of positional arguments: the
/// first parameter not given when too few, otherwise an unexpected argument.
fn arity_error(given: usize, names: &[&str]) -> Vec<SourceDiagnostic> {
    let message = match names.get(given) {
        Some(name) => Message::new(
            MessageKey::MissingArgument,
            vec![MessageArg::Name((*name).into())],
        ),
        None => Message::new(MessageKey::UnexpectedArgument, vec![]),
    };
    vec![SourceDiagnostic::error(Span::detached(), message)]
}

/// `type(v)` → valor-tipo do argumento (`Value::Type`). P685: paridade vanilla —
/// `type(1) == int` funciona por comparação directa de valores de tipo.
pub fn native_type(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [v] => Ok(Value::Type(v.type_of())),
        _ => Err(arity_error(args.items.len(), &["value"])),
    }
}

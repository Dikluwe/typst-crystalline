//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/quote.md
//! @prompt-hash ca14c1b1
//! @layer L1
//! @updated 2026-08-13
//!
//! `quote` — citação em bloco ou inline.
//!
//! Separado de `structural/flow.rs` em 2026-08-13: a fronteira anterior
//! estava sustentada por um cluster de co-mudança que não existia (artefacto
//! de atribuição da ferramenta). Fronteira nova medida no L0 deste nó.

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{found_diag, missing_arg_diag, unexpected_named_diag};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::source_result::SourceResult;
use crate::entities::span::Span;
use crate::entities::value::Value;

// ── Sentinelas e construtores de nós estruturais (Passo 69) ─────────────────

/// `quote(body, attribution: ?, block: false, quotes: true)` — emite
/// `Content::Quote`. Body posicional obrigatório (content ou string);
/// outros argumentos via named.
pub fn native_quote(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let body = match args.items.first() {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["content"], other)])
        }
        None => return Err(vec![missing_arg_diag(Span::detached(), "body")]),
    };

    let mut attribution: Option<Content> = None;
    let mut block: bool = false;
    let mut quotes: bool = true;

    for (key, value) in args.named.iter() {
        match key.as_str() {
            "attribution" => {
                attribution = match value {
                    Value::Content(c) => Some(c.clone()),
                    Value::Str(s) => Some(Content::text(s.as_str())),
                    Value::None => None,
                    other => {
                        return Err(vec![found_diag(
                            Span::detached(),
                            &["content", "label", "none"],
                            other,
                        )])
                    }
                };
            }
            "block" => match value {
                Value::Bool(b) => block = *b,
                other => {
                    return Err(vec![found_diag(Span::detached(), &["boolean"], other)])
                }
            },
            "quotes" => match value {
                Value::Bool(b) => quotes = *b,
                other => {
                    return Err(vec![found_diag(
                        Span::detached(),
                        &["boolean", "auto"],
                        other,
                    )])
                }
            },
            other => return Err(vec![unexpected_named_diag(Span::detached(), other)]),
        }
    }

    Ok(crate::compiler::stdlib::with_given(
        Value::Content(Content::quote(body, attribution, block, quotes)),
        "quote",
        args,
    ))
}

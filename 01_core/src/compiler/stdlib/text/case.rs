//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/text/case.md
//! @prompt-hash 06098486
//! @layer L1
//! @updated 2026-08-13
//!
//! Transformação de caixa e substituição: `upper`, `lower`, `replace`.
//!
//! Extraído de `stdlib/text.rs` (2026-08-13) conforme ADR-0109 — atomização
//! forma B: a lógica vive no ficheiro da unidade, o hub é só fronteira.

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::expect_no_named;
use crate::compiler::stdlib::{arity_diags, found_diags, key_diags, unexpected_named_diags};
use crate::entities::args::Args;
use crate::entities::file_id::FileId;
use crate::entities::source_result::{MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::value::Value;

// ── `upper()` / `lower()` / `replace()` — motor map_text (Passo 67) ─────────

/// `upper(str | content)` → texto em maiúsculas.
pub fn native_upper(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [Value::Str(s)] => Ok(Value::Str(s.to_uppercase())),
        [Value::Content(c)] => {
            let mut f = |text: &str| text.to_uppercase();
            Ok(Value::Content(c.map_text(&mut f)))
        }
        [other] => Err(found_diags(Span::detached(), &["string", "content"], other)),
        items => Err(arity_diags(Span::detached(), items.len(), &["text"])),
    }
}

/// `lower(str | content)` → texto em minúsculas.
pub fn native_lower(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    expect_no_named(&args.named)?;
    match args.items.as_slice() {
        [Value::Str(s)] => Ok(Value::Str(s.to_lowercase())),
        [Value::Content(c)] => {
            let mut f = |text: &str| text.to_lowercase();
            Ok(Value::Content(c.map_text(&mut f)))
        }
        [other] => Err(found_diags(Span::detached(), &["string", "content"], other)),
        items => Err(arity_diags(Span::detached(), items.len(), &["text"])),
    }
}

/// `replace(fonte, padrão, substituição, count: N)` → string ou content com substituição.
///
/// `count` é global ao documento: persiste entre nós de texto via `FnMut`.
pub fn native_replace(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // Validar named args: apenas "count" é aceite.
    for key in args.named.keys() {
        if key.as_str() != "count" {
            return Err(unexpected_named_diags(Span::detached(), key));
        }
    }

    if args.items.len() < 3 {
        return Err(arity_diags(
            Span::detached(),
            args.items.len(),
            &["text", "pattern", "replacement"],
        ));
    }

    let pattern = match &args.items[1] {
        Value::Str(s) => s.to_string(),
        other => {
            return Err(found_diags(Span::detached(), &["string"], other))
        }
    };
    let replacement = match &args.items[2] {
        Value::Str(s) => s.to_string(),
        other => {
            return Err(found_diags(Span::detached(), &["string"], other))
        }
    };

    // Bloquear padrão vazio: replacen("", ...) entra em ciclo infinito.
    if pattern.is_empty() {
        return Err(key_diags(Span::detached(), MessageKey::ReplacePatternEmpty, vec![]));
    }

    let mut remaining_count: Option<i64> =
        args.named.get("count").and_then(|v| match v {
            Value::Int(i) => Some(*i),
            _ => None,
        });

    // A closure carrega `remaining_count` como estado mutável.
    // `map_text` usa `&mut F`, portanto o estado persiste entre nós do AST.
    // Isto garante que `count: N` é global ao documento, não por nó de texto.
    let mut do_replace = |text: &str| -> String {
        match remaining_count.as_mut() {
            Some(c) if *c <= 0 => text.to_string(),
            Some(c) => {
                let limit = *c as usize;
                let count_used = text.matches(pattern.as_str()).take(limit).count();
                let result = text.replacen(pattern.as_str(), replacement.as_str(), limit);
                *c -= count_used as i64;
                result
            }
            None => text.replace(pattern.as_str(), replacement.as_str()),
        }
    };

    match &args.items[0] {
        Value::Str(s) => Ok(Value::Str(do_replace(s.as_str()).into())),
        Value::Content(c) => Ok(Value::Content(c.map_text(&mut do_replace))),
        other => Err(found_diags(Span::detached(), &["string", "content"], other)),
    }
}

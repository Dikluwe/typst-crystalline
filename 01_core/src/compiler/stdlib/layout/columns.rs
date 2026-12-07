//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/layout/columns.md
//! @prompt-hash 97c2c196
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `stdlib/layout::columns`.

use super::*;

/// **P218 (DEBT-56 sub-fase b — Layout Fase 3)** —
/// `columns(count, body, gutter: ?)` → `Content::Columns`.
///
/// Forma: `#columns(2)[body]` ou `#columns(2, gutter: 1em)[body]`.
///
/// Aditivo P218 — arm Layouter é stub transparente em P217 (consumer
/// real P219 sub-fase (b) DEBT-56).
///
/// Validações:
/// - `count >= 1` rejeita `count = 0` (paridade `NonZeroUsize`
///   vanilla per ADR-0054 graded).
/// - `gutter` negativo rejeitado (paridade `Stack.spacing` P156I,
///   `Repeat.gap` P156J).
/// - Named arg desconhecido rejeitado.
/// - Body `Value::Content` ou `Value::Str` obrigatório.
pub fn native_columns(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    // 1. Extract count (posicional [0] obrigatório).
    let count = extract_count(args, "columns")?;

    // 2. Extract body (posicional [1], Content ou Str).
    let body = match args.items.get(1) {
        Some(Value::Content(c)) => c.clone(),
        Some(Value::Str(s)) => Content::text(s.as_str()),
        Some(other) => return Err(found_diags(args.span, &["content"], other)),
        None => return Err(missing_arg_diags(args.span, "body")),
    };

    // 3. Validate no extra positionals.
    if args.items.len() > 2 {
        return Err(unexpected_arg_diags(args.span));
    }

    // 4. Extract gutter (named opcional, Option<Length>); validar negativo.
    let mut gutter: Option<Length> = None;
    let mut balanced = false;
    let mut separator: Option<Content> = None;
    for (key, value) in args.named.iter() {
        match key.as_str() {
            "gutter" => {
                let len = extract_length(value)
                    .ok_or_else(|| found_diags(args.span, &["relative length"], value))?;
                if len.abs.0 < 0.0 || len.em < 0.0 {
                    return Err(vec![negative_diag(args.span, "gutter")]);
                }
                gutter = Some(len);
            }
            "balanced" => match value {
                Value::Bool(b) => balanced = *b,
                other => return Err(found_diags(args.span, &["boolean"], other)),
            },
            "separator" => {
                separator = match value {
                    Value::None => None,
                    Value::Content(c) => Some(c.clone()),
                    Value::Str(s) => Some(Content::text(s.as_str())),
                    other => {
                        return Err(found_diags(args.span, &["content", "none"], other))
                    }
                }
            }
            other => return Err(unexpected_named_diags(args.span, other)),
        }
    }

    let mut columns = Content::columns(body, count, gutter);
    if let Content::Columns(e) = &mut columns {
        let e = std::sync::Arc::make_mut(e);
        e.balanced = balanced;
        e.separator = separator;
    }
    Ok(Value::Content(columns))
}

/// `colbreak(weak: false)` → `Content::Colbreak` — Passo 220
/// (ADR-0078 PROPOSTO sub-fase b 4/4 — fecha sub-fase b).
///
/// Forma: `#colbreak()` ou `#colbreak(weak: true)`.
///
/// Sem argumentos posicionais. `weak` armazenado mas semantic
/// de collapse adiada (paridade `Pagebreak.weak` P156E).
/// **Sem `to:`** — vanilla `ColbreakElem` não tem (paridade só
/// faz sentido em páginas).
///
/// **Semantic graded P220** — colbreak downgrade a pagebreak
/// pós-P219 (Opção B graded; sem multi-region flow real).
/// Refino multi-region salto entre colunas reais é
/// P-Layout-Fase4 candidato (não-reservado).
pub fn native_colbreak(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if !args.items.is_empty() {
        return Err(unexpected_arg_diags(args.span));
    }

    let mut weak: bool = false;

    for (key, value) in args.named.iter() {
        match key.as_str() {
            "weak" => match value {
                Value::Bool(b) => weak = *b,
                other => return Err(found_diags(args.span, &["boolean"], other)),
            },
            other => return Err(unexpected_named_diags(args.span, other)),
        }
    }

    Ok(Value::Content(Content::colbreak_with_weak_presence(
        weak,
        args.named.contains_key("weak"),
    )))
}

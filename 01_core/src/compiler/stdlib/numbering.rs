//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/numbering.md
//! @prompt-hash 9c449922
//! @layer L1
//! @updated 2026-07-23
//!
//! Função nativa global `numbering()` e o algoritmo partilhado de
//! formatação de padrões de numeração (`format_pattern`), reutilizado
//! por `counter.display(pattern)` (`stdlib/counter.rs`).
//! Extraído de `stdlib/structural.rs` no P847 (um ficheiro, um prompt).

use codex::numeral_systems::{NamedNumeralSystem, RepresentationError};

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::layout::positional_value_span;
use crate::compiler::stdlib::{found_diags, key_diags};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::engine::Engine;
use crate::entities::file_id::FileId;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};
use crate::entities::span::Span;
use crate::entities::value::Value;

/// Aplica uma numeração e converte o valor Typst resultante em markup.
pub fn realize_numbering(
    numbering: &crate::entities::numbering::Numbering,
    numbers: &[usize],
    span: Span,
    scopes: &mut crate::compiler::scopes::Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    let value = match numbering {
        crate::entities::numbering::Numbering::Pattern(pattern) => {
            let numbers: Vec<u32> = numbers.iter().map(|n| *n as u32).collect();
            Value::Str(format_pattern(engine, span, pattern, &numbers)?.into())
        }
        crate::entities::numbering::Numbering::Func(func) => {
            let args = Args::from_parts(
                numbers.iter().map(|n| Value::Int(*n as i64)).collect(),
                indexmap::IndexMap::default(),
                span,
            );
            crate::compiler::eval::call_dispatch::apply_func(
                func.clone(),
                args,
                scopes,
                ctx,
                engine,
            )?
        }
    };
    Ok(crate::compiler::stdlib::value_to_content(&value))
}

/// `#numbering(pattern, ..numbers)` — função nativa de formatação.
/// Passo 793.
pub fn native_numbering(
    ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
    scopes: &mut crate::compiler::scopes::Scopes<'_>,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    if args.items.is_empty() {
        return Err(crate::compiler::stdlib::missing_arg_diags(args.span, "numbering"));
    }

    let pattern_val = &args.items[0];
    let pattern_span = positional_value_span(args, 0);
    if !matches!(pattern_val, Value::Str(_) | Value::Symbol(_) | Value::Func(_)) {
        return Err(found_diags(pattern_span, &["string", "function"], pattern_val));
    }
    check_numbering_pattern(pattern_val, pattern_span)?;
    let numbers_args = &args.items[1..];

    let mut numbers = Vec::with_capacity(numbers_args.len());
    for (index, v) in numbers_args.iter().enumerate() {
        let span = positional_value_span(args, index + 1);
        match v {
            Value::Int(n) => {
                if *n >= 0 {
                    numbers.push(*n as u32);
                } else {
                    return Err(key_diags(
                        span,
                        MessageKey::NumberMustBeAtLeastZero,
                        vec![],
                    ));
                }
            }
            other => {
                return Err(found_diags(span, &["integer"], other));
            }
        }
    }

    match pattern_val {
        Value::Func(func) => {
            let size_arg = Args::from_parts(
                numbers.into_iter().map(|n| Value::Int(n as i64)).collect(),
                indexmap::IndexMap::default(),
                args.span,
            );
            crate::compiler::eval::call_dispatch::apply_func(
                func.clone(),
                size_arg,
                scopes,
                ctx,
                engine,
            )
        }
        Value::Str(pat) => {
            let formatted = format_pattern(engine, args.span, pat.as_str(), &numbers)?;
            Ok(Value::Str(formatted.into()))
        }
        Value::Symbol(symbol) => {
            let formatted =
                format_pattern(engine, args.span, symbol.value.as_str(), &numbers)?;
            Ok(Value::Str(formatted.into()))
        }
        other => Err(found_diags(pattern_span, &["string", "function"], other)),
    }
}

/// **P844** (achado #53 de P831) — promovido a `pub(crate)` para
/// reuso por `counter.display(pattern)` (`stdlib/counter.rs`), que
/// passa a partilhar este algoritmo (tokens, descarte de tokens extra,
/// repetição do último token) em vez do stub "Pattern minimal".
pub(crate) fn format_pattern(
    engine: &mut Engine<'_>,
    span: Span,
    pat: &str,
    numbers: &[u32],
) -> SourceResult<String> {
    let (pieces, suffix) = pieces(pat);

    if pieces.is_empty() {
        return Err(key_diags(span, MessageKey::InvalidNumberingPattern, vec![]));
    }

    if numbers.is_empty() {
        return Ok(String::new());
    }

    let mut result = String::new();
    let mut numbers_iter = numbers.iter();

    for (prefix, symbol) in &pieces {
        if let Some(&n) = numbers_iter.next() {
            result.push_str(prefix);
            let formatted_num = format_numeral(engine, span, *symbol, n);
            result.push_str(&formatted_num);
        } else {
            break;
        }
    }

    if let Some(&(last_prefix, last_symbol)) = pieces.last() {
        for &n in numbers_iter {
            if last_prefix.is_empty() {
                result.push_str(suffix);
            } else {
                result.push_str(last_prefix);
            }
            let formatted_num = format_numeral(engine, span, last_symbol, n);
            result.push_str(&formatted_num);
        }
    }

    result.push_str(suffix);
    Ok(result)
}

/// Refuses a pattern without a counting symbol; other types are the caller's.
pub(in crate::compiler) fn check_numbering_pattern(
    value: &Value,
    span: Span,
) -> SourceResult<()> {
    let pattern = if let Value::Str(text) = value {
        text.as_str()
    } else if let Value::Symbol(symbol) = value {
        symbol.value.as_str()
    } else {
        return Ok(());
    };
    if pattern.chars().any(|c| system(c).is_some()) {
        Ok(())
    } else {
        Err(key_diags(span, MessageKey::InvalidNumberingPattern, vec![]))
    }
}

fn system(c: char) -> Option<NamedNumeralSystem> {
    NamedNumeralSystem::from_shorthand(c.encode_utf8(&mut [0; 4]))
}

fn pieces(pattern: &str) -> (Vec<(&str, NamedNumeralSystem)>, &str) {
    let mut pieces = Vec::new();
    let mut handled = 0;
    for (i, c) in pattern.char_indices() {
        if let Some(system) = system(c) {
            pieces.push((&pattern[handled..i], system));
            handled = i + c.len_utf8();
        }
    }
    (pieces, &pattern[handled..])
}

fn represent(system: NamedNumeralSystem, n: u32) -> Result<String, Message> {
    match system.system().represent(u64::from(n)) {
        Ok(represented) => Ok(represented.to_string()),
        Err(RepresentationError::Zero) => Err(Message::new(
            MessageKey::NumeralSystemCannotRepresentZero,
            vec![MessageArg::Name(system.name().into())],
        )),
        Err(RepresentationError::TooLarge) => Err(Message::new(
            MessageKey::NumeralTooLarge,
            vec![MessageArg::Int(i64::from(n)), MessageArg::Name(system.name().into())],
        )),
    }
}

/// Numeral sem avisos, para o layout; fora do sistema fica em decimal.
fn plain_numeral(system: NamedNumeralSystem, n: u32) -> String {
    represent(system, n).unwrap_or_else(|_| n.to_string())
}

/// Todos os números segundo o padrão.
pub(crate) fn numbering_text(pattern: &str, numbers: &[u32]) -> String {
    let (pieces, suffix) = pieces(pattern);
    let Some(&(last_prefix, last_system)) = pieces.last() else {
        return numbers.iter().map(|n| format!("{n}.")).collect();
    };
    let mut text = String::new();
    for (index, n) in numbers.iter().enumerate() {
        let (prefix, system) = pieces.get(index).copied().unwrap_or((
            if last_prefix.is_empty() { suffix } else { last_prefix },
            last_system,
        ));
        text.push_str(prefix);
        text.push_str(&plain_numeral(system, *n));
    }
    text + suffix
}

/// Um só número, com o símbolo do nível `level`.
pub(crate) fn numbering_level(pattern: &str, level: usize, number: u32) -> String {
    let (pieces, suffix) = pieces(pattern);
    let (Some(first), Some(last)) = (pieces.first(), pieces.last()) else {
        return format!("{number}.");
    };
    let (_, system) = pieces.get(level).unwrap_or(last);
    format!("{}{}{suffix}", first.0, plain_numeral(*system, number))
}

fn format_numeral(
    engine: &mut Engine<'_>,
    span: Span,
    system: NamedNumeralSystem,
    n: u32,
) -> String {
    represent(system, n).unwrap_or_else(|message| {
        engine.sink.warn_diagnostic(
            SourceDiagnostic::warning(span, message)
                .with_hint(Message::new(MessageKey::WillBecomeHardError, vec![])),
        );
        n.to_string()
    })
}

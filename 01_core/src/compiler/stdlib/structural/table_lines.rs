//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/table_lines.md
//! @prompt-hash 22b0a057
//! @layer L1
//! @updated 2026-08-12
//!
//! Nativas de linha de tabela e grelha: `grid.hline`/`grid.vline`,
//! `table.hline`/`table.vline`, e o traço por omissão.
//!
//! Extraído de `stdlib/structural.rs` no Passo 1014 conforme ADR-0109
//! (atomização — forma B, free function no arquivo da unidade).

use crate::entities::file_id::FileId;
use ecow::EcoString;

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{found_diag, found_name_diag, found_text_diag, key_diag};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::geometry::Stroke;
use crate::entities::layout_types::{Align2D, Color, HAlign, VAlign};
use crate::entities::paint::Paint;
use crate::entities::source_result::{MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::value::Value;

// ── Sentinelas e construtores de nós estruturais (Passo 69) ─────────────────

/// Stroke padrão para `grid.hline`/`grid.vline`/`table.hline`/`table.vline`
/// quando `stroke` é omitido: 1pt preto com overhang vanilla (`true`).
pub(super) fn default_hline_stroke() -> Stroke {
    Stroke {
        paint: Paint::Solid(Color::rgb(0, 0, 0)),
        thickness: crate::entities::layout_types::Length::pt(1.0),
        overhang: true,
        ..Stroke::default()
    }
}

/// The explicit track of a line (`y` for hlines, `x` for vlines), or
/// `usize::MAX` when the line follows the automatic position.
fn line_track(args: &Args, name: &str) -> SourceResult<usize> {
    match args.named.get(name) {
        None | Some(Value::Auto) => Ok(usize::MAX),
        Some(Value::Int(n)) if *n >= 0 => Ok(*n as usize),
        Some(other) => Err(vec![found_diag(
            crate::compiler::stdlib::layout::named_value_span(args, name),
            &["integer", "auto"],
            other,
        )]),
    }
}

/// Helper P512 — extrai `start`/`end` comuns a hline/vline.
fn extract_line_range(
    args: &Args,
    _fn_name: &str,
) -> SourceResult<(usize, Option<usize>)> {
    let start = match args.named.get("start") {
        Some(v) => match v {
            Value::Int(n) if *n >= 0 => *n as usize,
            Value::Int(_) => {
                return Err(vec![key_diag(
                    Span::detached(),
                    MessageKey::NumberMustBeAtLeastZero,
                    vec![],
                )])
            }
            other => return Err(vec![found_diag(Span::detached(), &["integer"], other)]),
        },
        None => 0,
    };
    let end = match args.named.get("end") {
        Some(v) => match v {
            Value::Auto | Value::None => None,
            Value::Int(n) if *n >= 0 => Some(*n as usize),
            Value::Int(_) => {
                return Err(vec![key_diag(
                    Span::detached(),
                    MessageKey::NumberMustBePositive,
                    vec![],
                )])
            }
            other => {
                return Err(vec![found_diag(
                    Span::detached(),
                    &["integer", "none"],
                    other,
                )])
            }
        },
        None => None,
    };
    if end.is_some_and(|end| end < start) {
        return Err(vec![key_diag(args.span, MessageKey::LineEndsBeforeStart, vec![])]);
    }
    Ok((start, end))
}

/// Position of an hline: `top`, `bottom` or `auto` (grid lines package).
fn hline_position(args: &Args, _fn_name: &str) -> SourceResult<EcoString> {
    let position = match args.named.get("position") {
        Some(Value::Str(s)) => s.clone(),
        Some(Value::Align(Align2D { h: None, v: Some(VAlign::Top) })) => {
            EcoString::from("top")
        }
        Some(Value::Align(Align2D { h: None, v: Some(VAlign::Bottom) })) => {
            EcoString::from("bottom")
        }
        Some(value @ Value::Align(_)) => {
            return Err(vec![found_text_diag(
                crate::compiler::stdlib::layout::named_value_span(args, "position"),
                &["`top`", "`bottom`"],
                &crate::compiler::eval::repr::repr_value(value),
            )])
        }
        Some(Value::Auto) | Some(Value::None) | None => EcoString::from("auto"),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["alignment"], other)])
        }
    };
    if !matches!(position.as_str(), "top" | "bottom" | "auto") {
        return Err(vec![found_name_diag(Span::detached(), &["alignment"], "string")]);
    }
    Ok(position)
}

/// Position of a vline: `start`, `left`, `right` or `end`, kept as given and
/// resolved by the text direction at layout; `auto` is `start`.
fn vline_position(args: &Args, _fn_name: &str) -> SourceResult<EcoString> {
    let position = match args.named.get("position") {
        Some(Value::Str(s)) => s.clone(),
        Some(Value::Align(Align2D { h: Some(h), v: None })) if *h != HAlign::Center => {
            EcoString::from(match h {
                HAlign::Start => "start",
                HAlign::Left => "left",
                HAlign::Right => "right",
                HAlign::End | HAlign::Center => "end",
            })
        }
        Some(value @ Value::Align(_)) => {
            return Err(vec![found_text_diag(
                crate::compiler::stdlib::layout::named_value_span(args, "position"),
                &["`start`", "`left`", "`right`", "`end`"],
                &crate::compiler::eval::repr::repr_value(value),
            )])
        }
        Some(Value::Auto) | Some(Value::None) | None => EcoString::from("start"),
        Some(other) => {
            return Err(vec![found_diag(Span::detached(), &["alignment"], other)])
        }
    };
    if !matches!(position.as_str(), "start" | "left" | "right" | "end" | "auto") {
        return Err(vec![found_name_diag(Span::detached(), &["alignment"], "string")]);
    }
    Ok(position)
}

/// `grid.hline(start, end, stroke, position)` — Passo 512.
pub fn native_grid_hline(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let (start, end) = extract_line_range(args, "grid.hline")?;
    // **P739A** — `stroke: none` aceite (paridade vanilla, medido): a linha
    // não é desenhada. Zero-thickness proibido (hairline em PDF — P726).
    let stroke = match args.named.get("stroke") {
        Some(Value::None) => None,
        Some(v) => Some(crate::compiler::stdlib::layout::extract_stroke(
            v,
            "grid.hline",
            "stroke",
        )?),
        None => Some(default_hline_stroke()),
    };
    let position = hline_position(args, "grid.hline")?;
    Ok(Value::Content(Content::grid_hline(
        start,
        end,
        line_track(args, "y")?,
        stroke,
        position,
    )))
}

/// `grid.vline(start, end, stroke, position)` — Passo 512.
pub fn native_grid_vline(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let (start, end) = extract_line_range(args, "grid.vline")?;
    let stroke = match args.named.get("stroke") {
        Some(Value::None) => None,
        Some(v) => Some(crate::compiler::stdlib::layout::extract_stroke(
            v,
            "grid.vline",
            "stroke",
        )?),
        None => Some(default_hline_stroke()),
    };
    let position = vline_position(args, "grid.vline")?;
    Ok(Value::Content(Content::grid_vline(
        start,
        end,
        line_track(args, "x")?,
        stroke,
        position,
    )))
}

/// `table.hline(start, end, stroke, position)` — Passo 512.
pub fn native_table_hline(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let (start, end) = extract_line_range(args, "table.hline")?;
    let stroke = match args.named.get("stroke") {
        Some(Value::None) => None,
        Some(v) => Some(crate::compiler::stdlib::layout::extract_stroke(
            v,
            "table.hline",
            "stroke",
        )?),
        None => Some(default_hline_stroke()),
    };
    let position = hline_position(args, "table.hline")?;
    Ok(Value::Content(Content::table_hline(
        start,
        end,
        line_track(args, "y")?,
        stroke,
        position,
    )))
}

/// `table.vline(start, end, stroke, position)` — Passo 512.
pub fn native_table_vline(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let (start, end) = extract_line_range(args, "table.vline")?;
    let stroke = match args.named.get("stroke") {
        Some(Value::None) => None,
        Some(v) => Some(crate::compiler::stdlib::layout::extract_stroke(
            v,
            "table.vline",
            "stroke",
        )?),
        None => Some(default_hline_stroke()),
    };
    let position = vline_position(args, "table.vline")?;
    Ok(Value::Content(Content::table_vline(
        start,
        end,
        line_track(args, "x")?,
        stroke,
        position,
    )))
}

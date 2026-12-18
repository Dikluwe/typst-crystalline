//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/text/deco.md
//! @prompt-hash 98a48ced
//! @layer L1
//! @updated 2026-08-13
//!
//! Decoração de texto: `underline`, `strike`, `overline`, `highlight`.
//!
//! Extraído de `stdlib/text.rs` (2026-08-13) conforme ADR-0109 — atomização
//! forma B: a lógica vive no ficheiro da unidade, o hub é só fronteira.

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::shapes::parse_color;
use crate::compiler::stdlib::{
    found_diags, found_length_diags, key_diags, missing_arg_diags, unexpected_arg_diags,
    unexpected_named_diags,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::layout_types::{Color, Length};
use crate::entities::source_result::{MessageArg, MessageKey, SourceResult};
use crate::entities::value::Value;

// ── Passo 284 — decoração textual (underline / strike / overline) ───────────
//
// Paridade vanilla `text/deco.rs`: três funções com `body` posicional
// obrigatório + cosméticos `stroke`/`offset`/`extent` opcionais (named).
// Atributos scope-out (`evade`, `background`, objecto Stroke rico) per
// diagnóstico P284 §A.1 + ADR-0054 graded.

/// Discriminador interno para escolher o construtor de `Content::*` no
/// helper partilhado `build_decoration`. Não é exposto em L0 — é apenas
/// um eixo de variação dentro de `text.rs`.
#[derive(Clone, Copy)]
enum DecoKind {
    Underline,
    Strike,
    Overline,
}

fn build_decoration(kind: DecoKind, args: &Args, _fn_name: &str) -> SourceResult<Value> {
    let body = match args.items.as_slice() {
        [Value::Content(c)] => c.clone(),
        [Value::Str(s)] => Content::text(s.as_str()),
        [other] => return Err(found_diags(args.span, &["content"], other)),
        [] => return Err(missing_arg_diags(args.span, "body")),
        _ => return Err(unexpected_arg_diags(args.span)),
    };

    let mut stroke: Option<Color> = None;
    let mut offset: Option<Length> = None;
    let mut extent: Option<Length> = None;

    for (key, value) in args.named.iter() {
        match key.as_str() {
            "stroke" => {
                // Apenas Color (paint puro) — Stroke rico vanilla é
                // scope-out per diagnóstico §A.1. `none` desactiva default.
                stroke = match value {
                    Value::None | Value::Auto | Value::Length(_) => None,
                    Value::Stroke(s) => match &s.paint {
                        crate::entities::paint::Paint::Solid(c) if s.specified.paint => {
                            Some(c.clone())
                        }
                        _ => None,
                    },
                    v => match parse_color(v) {
                        Some(c) => Some(c),
                        None => {
                            return Err(found_length_diags(
                                args.span,
                                &[
                                    "length",
                                    "color",
                                    "gradient",
                                    "tiling",
                                    "dictionary",
                                    "stroke",
                                    "auto",
                                ],
                                v,
                            ));
                        }
                    },
                };
            }
            "offset" => {
                offset = match value {
                    Value::None => None,
                    Value::Length(l) => Some(*l),
                    Value::Int(i) => Some(Length::pt(*i as f64)),
                    Value::Float(f) => Some(Length::pt(*f)),
                    other => {
                        return Err(found_length_diags(
                            args.span,
                            &["length", "auto"],
                            other,
                        ))
                    }
                };
            }
            "extent" => {
                extent = match value {
                    Value::None => None,
                    Value::Length(l) => Some(*l),
                    Value::Int(i) => Some(Length::pt(*i as f64)),
                    Value::Float(f) => Some(Length::pt(*f)),
                    other => {
                        return Err(found_length_diags(args.span, &["length"], other))
                    }
                };
            }
            // P284 §A.1 scope-out: erros amigáveis para parâmetros vanilla
            // adiados, em vez de "argumento inesperado" genérico.
            "evade" => {
                if !matches!(value, Value::Bool(_)) {
                    return Err(found_diags(args.span, &["boolean"], value));
                }
            }
            "background" => {
                return Err(key_diags(
                    args.span,
                    MessageKey::NamedArgumentUnsupported,
                    vec![MessageArg::Name(key.to_string())],
                ));
            }
            other => return Err(unexpected_named_diags(args.span, other)),
        }
    }

    // Modelo D (Lote 4 P319): construtores ergonómicos (body sem Box).
    let c = match kind {
        DecoKind::Underline => Content::underline(body, stroke, offset, extent),
        DecoKind::Strike => Content::strike(body, stroke, offset, extent),
        DecoKind::Overline => Content::overline(body, stroke, offset, extent),
    };
    Ok(Value::Content(c))
}

pub fn native_underline(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    build_decoration(DecoKind::Underline, args, "underline")
}

pub fn native_strike(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    build_decoration(DecoKind::Strike, args, "strike")
}

pub fn native_overline(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    build_decoration(DecoKind::Overline, args, "overline")
}

// ── Passo 449 — `highlight(body, fill: color)` ──────────────────────────────
//
// Paridade vanilla `text/highlight.rs::HighlightElem`: fundo colorido por
// detrás do texto. Modelo minimal: `Content::Styled` com `Style::Highlight`.

/// Cor amarela translúcida padrão do Typst para highlight (`#fffd11a1`).
fn default_highlight_color() -> Color {
    Color::rgba(0xFF, 0xFD, 0x11, 0xA1)
}

/// Per-side strokes of `highlight(stroke: ..)`: `none` draws no border, a
/// sides dictionary strokes each side, any other stroke value every side.
fn highlight_stroke(
    value: &Value,
    span: crate::entities::span::Span,
) -> SourceResult<Option<crate::entities::layout_types::HighlightStroke>> {
    use crate::compiler::stdlib::layout::{specified_stroke, stroke_sides};
    use crate::entities::sides::Sides;
    if !matches!(
        value,
        Value::None
            | Value::Length(_)
            | Value::Color(_)
            | Value::Gradient(_)
            | Value::Tiling(_)
            | Value::Dict(_)
            | Value::Stroke(_)
    ) {
        return Err(found_diags(
            span,
            &["length", "color", "gradient", "tiling", "dictionary", "stroke", "none"],
            value,
        ));
    }
    if matches!(value, Value::None) {
        return Ok(None);
    }
    let sides = match stroke_sides(value, "highlight")? {
        Some(sides) => Sides::new(
            sides.left.flatten(),
            sides.top.flatten(),
            sides.right.flatten(),
            sides.bottom.flatten(),
        ),
        None => {
            let stroke = specified_stroke(value, "highlight")?;
            Sides::new(
                Some(stroke.clone()),
                Some(stroke.clone()),
                Some(stroke.clone()),
                Some(stroke),
            )
        }
    };
    if sides.left.is_none()
        && sides.top.is_none()
        && sides.right.is_none()
        && sides.bottom.is_none()
    {
        return Ok(None);
    }
    Ok(Some(std::sync::Arc::new(sides)))
}

/// `highlight(body, fill:?, radius:?, extent:?)` → content com fundo colorido.
/// P471: adiciona `radius: Length` (cantos arredondados) e `extent: Length`
/// (extensão horizontal). Cor default: amarelo translúcido vanilla `#fffd11a1`.
pub fn native_highlight(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let body = match args.items.as_slice() {
        [Value::Content(c)] => c.clone(),
        [Value::Str(s)] => Content::text(s.as_str()),
        [other] => return Err(found_diags(args.span, &["content"], other)),
        [] => return Err(missing_arg_diags(args.span, "body")),
        _ => return Err(unexpected_arg_diags(args.span)),
    };

    let mut fill: Option<Color> = Some(default_highlight_color());
    let mut radius: Option<Length> = None;
    let mut extent: Option<Length> = None;
    let mut stroke: Option<crate::entities::layout_types::HighlightStroke> = None;
    for (key, value) in args.named.iter() {
        match key.as_str() {
            "fill" => {
                fill = match value {
                    Value::None => None,
                    v => match parse_color(v) {
                        Some(c) => Some(c),
                        None => {
                            return Err(found_diags(
                                args.span,
                                &["color", "gradient", "tiling", "none"],
                                v,
                            ));
                        }
                    },
                };
            }
            "radius" => {
                radius = match value {
                    Value::None => None,
                    Value::Length(l) => Some(*l),
                    other => {
                        return Err(found_diags(
                            args.span,
                            &["relative length", "dictionary"],
                            other,
                        ))
                    }
                };
            }
            "extent" => {
                extent = match value {
                    Value::None => None,
                    Value::Length(l) => Some(*l),
                    other => {
                        return Err(found_length_diags(args.span, &["length"], other))
                    }
                };
            }
            "stroke" => stroke = highlight_stroke(value, args.span)?,
            other => return Err(unexpected_named_diags(args.span, other)),
        }
    }

    Ok(Value::Content(Content::highlight_stroked(body, fill, radius, extent, stroke)))
}

#[cfg(test)]
mod value_cast_parity_tests {
    use crate::entities::value::Value;

    #[derive(Default)]
    struct TestWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
    }
    impl crate::contracts::world::World for TestWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> crate::entities::file_id::FileId {
            crate::entities::file_id::FileId::from_raw(
                std::num::NonZeroU16::new(1).unwrap(),
            )
        }
        fn source(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn file(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::world_types::Bytes>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<crate::entities::world_types::Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<crate::entities::world_types::Datetime> {
            None
        }
    }

    fn evaluate(expression: &str) -> Value {
        crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
            .0
            .unwrap_or_else(|errors| panic!("{expression}: {errors:?}"))
    }

    fn holds(expression: &str) {
        assert_eq!(evaluate(expression), Value::Bool(true), "{expression}");
    }

    #[test]
    fn decoration_accepts_evade() {
        holds("type(underline(stroke: red, evade: false)[x]) == content");
        holds("type(strike(evade: true)[x]) == content");
    }

    #[test]
    fn decoration_stroke_accepts_strokes_and_lengths() {
        holds("type(underline(stroke: aqua + 4pt)[x]) == content");
        holds("type(strike(stroke: 10pt)[x]) == content");
        holds("type(overline(stroke: auto)[x]) == content");
    }
}

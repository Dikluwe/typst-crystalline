//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/text/constructor.md
//! @prompt-hash 068514f0
//! @layer L1
//! @updated 2026-11-01
//!
//! `text(...)` — constructor de elemento de texto e os seus validadores.
//!
//! Extraído de `stdlib/text.rs` (2026-08-13) conforme ADR-0109 — atomização
//! forma B: a lógica vive no ficheiro da unidade, o hub é só fronteira.

use std::str::FromStr;

use crate::compiler::eval::rules::{
    edge_cast_error, expected_length_error, VANILLA_TEXT_SET_PROPS,
};
use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{
    expected_diag, found_diag, found_diags, found_length_diags, key_diag, key_diags,
    layout::positional_stroke, message_diag, missing_arg_diags, positional_named_diag,
    unexpected_arg_diags, unexpected_named_diags,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::font_book::FontWeight;
use crate::entities::font_list::{FontFamily, FontList};
use crate::entities::font_variations::validate_axis_tag;
use crate::entities::lang::Lang;
use crate::entities::layout_types::Length;
use crate::entities::source_result::{Message, MessageArg, MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::style::{Style, Styles};
use crate::entities::value::Value;

/// Accepted values of `text(weight:)`.
const WEIGHT_NAMES: &[&str] = &[
    "integer",
    "\"thin\"",
    "\"extralight\"",
    "\"light\"",
    "\"regular\"",
    "\"medium\"",
    "\"semibold\"",
    "\"bold\"",
    "\"extrabold\"",
    "\"black\"",
];

/// Accepted values of `text(style:)`.
const STYLE_NAMES: &[&str] = &["\"normal\"", "\"italic\"", "\"oblique\""];

// ── P492 — constructor `text(...)` ──────────────────────────────────────────

/// `text(...)` — constructor de elemento de texto (parcial).
///
/// Size e fill posicionais são encontrados por tipo, com preferência nomeada.
/// O corpo restante aceita `Content`, `Str` ou `None`.
pub fn native_text(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    check_text_options(args)?;
    let mut remaining = args.clone();
    let mut styles = Styles::new();

    // Named declarations have priority; positional search is type-directed.
    if args.named.contains_key("size") {
        for arg in args
            .occurrence_sequence()
            .iter()
            .filter(|arg| arg.name.as_deref() == Some("size"))
        {
            styles.push(Style::Size(require_length(
                &arg.value,
                argument_span(arg.value_span, args.span),
            )?));
        }
        remaining.remove_named("size");
    } else if let Some(index) = remaining
        .items
        .iter()
        .position(|value| matches!(value, Value::Length(_)))
    {
        if let Some(Value::Length(length)) = remaining.remove_positional(index) {
            styles.push(Style::Size(length));
        }
    }
    if args.named.contains_key("fill") {
        for arg in args
            .occurrence_sequence()
            .iter()
            .filter(|arg| arg.name.as_deref() == Some("fill"))
        {
            match &arg.value {
                Value::Color(color) => styles.push(Style::Fill(color.clone().into())),
                Value::Gradient(gradient) => {
                    reject_self_relative(
                        gradient,
                        argument_span(arg.value_span, args.span),
                    )?;
                    styles.push(Style::Fill(gradient.clone().into()));
                }
                Value::Tiling(_) => {
                    return Err(key_diags(
                        args.span,
                        MessageKey::TilingTextFillUnsupported,
                        vec![],
                    ))
                }
                other => {
                    return Err(found_diags(
                        argument_span(arg.value_span, args.span),
                        &["color", "gradient", "tiling"],
                        other,
                    ))
                }
            }
        }
        remaining.remove_named("fill");
    } else if let Some(index) = remaining
        .items
        .iter()
        .position(|value| matches!(value, Value::Color(_) | Value::Gradient(_)))
    {
        let value_span = remaining
            .occurrence_sequence()
            .iter()
            .filter(|arg| arg.name.is_none())
            .nth(index)
            .map_or(args.span, |arg| argument_span(arg.value_span, args.span));
        match remaining.remove_positional(index) {
            Some(Value::Color(color)) => styles.push(Style::Fill(color.into())),
            Some(Value::Gradient(gradient)) => {
                reject_self_relative(&gradient, value_span)?;
                styles.push(Style::Fill(gradient.into()));
            }
            _ => unreachable!("position selected a color or gradient"),
        }
    }

    let body_arg = remaining
        .occurrence_sequence()
        .into_iter()
        .find(|arg| arg.name.is_none());
    let body = match body_arg {
        Some(arg) => {
            remaining.remove_positional(0);
            match arg.value {
                Value::Content(content) => content,
                Value::Str(text) => Content::text(text.as_str()),
                Value::Symbol(symbol) => Content::Symbol(symbol.value),
                Value::None => Content::empty(),
                other => {
                    return Err(found_diags(
                        argument_span(arg.value_span, args.span),
                        &["content"],
                        &other,
                    ))
                }
            }
        }
        None => {
            if let Some(arg) = remaining
                .occurrence_sequence()
                .iter()
                .find(|arg| arg.name.as_deref() == Some("body"))
            {
                return Err(vec![positional_named_diag(
                    argument_span(arg.span, args.span),
                    "body",
                )]);
            }
            return Err(missing_arg_diags(args.span, "body"));
        }
    };
    reject_leftover(&remaining, args.span)?;

    // P865 — argumentos nomeados válidos em `#set text(...)` também são
    // válidos em `#text(...)`. A validação replica a de `eval_set_rule`
    // (`compiler/eval/rules.rs`); os valores transportam-se pelo mesmo mecanismo
    // (`Style` tipado ou canal custom `"text.<campo>"`).
    for (key, value) in args.named.iter() {
        let key_str = key.as_str();
        let span = args
            .occurrence_sequence()
            .iter()
            .rev()
            .find(|arg| arg.name.as_ref() == Some(key))
            .map_or(args.span, |arg| argument_span(arg.value_span, args.span));
        if key_str == "fill" || key_str == "size" {
            // Processados acima por busca tipada e sequência causal.
            continue;
        }
        if key_str == "stroke" {
            styles = styles.push_custom("text.stroke", text_stroke(value, span)?);
            continue;
        }
        if key_str == "variations" {
            crate::entities::font_variations::FontVariations::from_value(value, span)?;
            styles = styles.push_custom("text.variations", value.clone());
            continue;
        }
        match key_str {
            "weight" => {
                let w = parse_text_weight(value, span)?;
                styles.push(Style::Weight(w));
            }
            "style" => {
                let s = parse_text_style(value, span)?;
                styles = styles.push_custom("text.style", Value::Str(s));
            }
            "tracking" => {
                let length = require_length(value, span)?;
                styles.push(Style::Tracking(length));
            }
            "spacing" => {
                styles = styles.push_custom("text.spacing", text_spacing(value, span)?);
            }
            "lang" => {
                let lang = parse_text_lang(value, span)?;
                styles.push(Style::Lang(lang));
            }
            "region" => {
                let region = match value {
                    Value::Str(code) => Value::Str(code.to_uppercase()),
                    _ => Value::None,
                };
                styles = styles.push_custom("text.region", region);
            }
            "fallback" => {
                if !matches!(value, Value::Bool(_)) {
                    return Err(found_diags(span, &["boolean"], value));
                }
                styles = styles.push_custom("text.fallback", value.clone());
            }
            "font" => {
                let font_list = parse_text_font(value, span)?;
                styles.push(Style::Font(font_list));
            }
            "top-edge" => {
                let v = parse_text_edge(value, span, true)?;
                styles = styles.push_custom("text.top-edge", v);
            }
            "bottom-edge" => {
                let v = parse_text_edge(value, span, false)?;
                styles = styles.push_custom("text.bottom-edge", v);
            }
            "costs" => {
                for (key, value) in crate::compiler::text_costs::parse(value, span)? {
                    styles = styles.push_custom(key, value);
                }
            }
            "overhang" => match value {
                Value::Bool(_) => {
                    styles = styles.push_custom("text.overhang", value.clone())
                }
                other => return Err(found_diags(span, &["boolean"], other)),
            },
            "hyphenate" => match value {
                Value::Bool(_) | Value::Auto => {
                    styles = styles.push_custom("text.hyphenate", value.clone())
                }
                other => return Err(found_diags(span, &["boolean", "auto"], other)),
            },
            "dir" => {
                if let Value::Dir(dir) = value {
                    if dir.is_vertical() {
                        return Err(key_diags(
                            span,
                            MessageKey::TextDirectionHorizontal,
                            vec![],
                        ));
                    }
                    styles = styles.push_custom("text.dir", Value::Dir(*dir));
                } else if matches!(value, Value::Auto) {
                    styles = styles.push_custom("text.dir", Value::Auto);
                }
            }
            _ => {}
        }
    }

    let styled =
        if styles.is_empty() { body } else { Content::styled(Box::new(body), styles) };
    Ok(Value::Content(styled))
}

/// Valor de `stroke` tal como segue no canal `"text.stroke"`: `none` remove o
/// contorno, qualquer outra forma vira um `Stroke` com os campos declarados.
pub(in crate::compiler) fn text_stroke(value: &Value, span: Span) -> SourceResult<Value> {
    Ok(match value {
        Value::None => Value::None,
        other => Value::Stroke(std::sync::Arc::new(positional_stroke(other, span)?)),
    })
}

pub(in crate::compiler) fn check_text_options(args: &Args) -> SourceResult<()> {
    let occurrences = args.occurrence_sequence();
    for name in VANILLA_TEXT_SET_PROPS {
        for arg in occurrences.iter().filter(|arg| arg.name.as_deref() == Some(*name)) {
            check_text_option(
                name,
                &arg.value,
                argument_span(arg.value_span, args.span),
            )?;
        }
    }
    Ok(())
}

fn check_text_option(name: &str, value: &Value, span: Span) -> SourceResult<()> {
    let admit = |accepted: bool, names: &[&str]| {
        if accepted {
            Ok(())
        } else {
            Err(found_length_diags(span, names, value))
        }
    };
    match name {
        "font" => admit(
            matches!(
                value,
                Value::Str(_) | Value::Dict(_) | Value::Array(_) | Value::None
            ),
            &["string", "dictionary", "array"],
        ),
        "fallback"
        | "overhang"
        | "kerning"
        | "ligatures"
        | "discretionary-ligatures"
        | "historical-ligatures"
        | "slashed-zero"
        | "fractions" => admit(matches!(value, Value::Bool(_)), &["boolean"]),
        "style" => parse_text_style(value, span).map(drop),
        "weight" => parse_text_weight(value, span).map(drop),
        "stretch" => admit(matches!(value, Value::Ratio(_)), &["ratio"]),
        "size" | "tracking" | "baseline" => {
            admit(matches!(value, Value::Length(_)), &["length"])
        }
        "fill" => match value {
            Value::Gradient(gradient) => reject_self_relative(gradient, span),
            _ => admit(
                matches!(value, Value::Color(_) | Value::Tiling(_)),
                &["color", "gradient", "tiling"],
            ),
        },
        "stroke" => {
            if matches!(value, Value::Dict(_)) {
                positional_stroke(value, span)?;
                return Ok(());
            }
            admit(
                matches!(
                    value,
                    Value::None
                        | Value::Length(_)
                        | Value::Color(_)
                        | Value::Gradient(_)
                        | Value::Tiling(_)
                        | Value::Stroke(_)
                ),
                &[
                    "length",
                    "color",
                    "gradient",
                    "tiling",
                    "dictionary",
                    "stroke",
                    "none",
                ],
            )
        }
        "spacing" => text_spacing(value, span).map(drop),
        "cjk-latin-spacing" => {
            admit(matches!(value, Value::None | Value::Auto), &["none", "auto"])
        }
        "top-edge" | "bottom-edge" => {
            parse_text_edge(value, span, name == "top-edge").map(drop)
        }
        "lang" => parse_text_lang(value, span).map(drop),
        "region" => match option_text(value) {
            Some(code) => admit_code(code, &[2], MessageKey::ExpectedRegionCode, span),
            None => admit(matches!(value, Value::None), &["string", "none"]),
        },
        "script" => match option_text(value) {
            Some(code) => admit_code(code, &[3, 4], MessageKey::ExpectedScriptCode, span),
            None => admit(matches!(value, Value::Auto), &["string", "auto"]),
        },
        "dir" => match value {
            Value::Dir(dir) if dir.is_vertical() => {
                Err(key_diags(span, MessageKey::TextDirectionHorizontal, vec![]))
            }
            _ => admit(
                matches!(value, Value::Dir(_) | Value::Auto),
                &["direction", "auto"],
            ),
        },
        "hyphenate" => {
            admit(matches!(value, Value::Bool(_) | Value::Auto), &["boolean", "auto"])
        }
        "costs" => crate::compiler::text_costs::parse(value, span).map(drop),
        "alternates" => {
            if let Value::Int(number) = value {
                return fits_u32(*number).map_err(|key| key_diags(span, key, vec![]));
            }
            admit(matches!(value, Value::Bool(_)), &["boolean", "integer"])
        }
        "stylistic-set" => check_stylistic_set(value, span),
        "number-type" => {
            check_choice(value, &["\"lining\"", "\"old-style\"", "auto"], span)
        }
        "number-width" => {
            check_choice(value, &["\"proportional\"", "\"tabular\"", "auto"], span)
        }
        "features" => check_features(value, span),
        "variations" => {
            crate::entities::font_variations::FontVariations::from_value(value, span)
                .map(drop)
        }
        _ => Ok(()),
    }
}

fn option_text(value: &Value) -> Option<&str> {
    if let Value::Str(text) = value {
        return Some(text.as_str());
    }
    let Value::Symbol(symbol) = value else { return None };
    Some(symbol.value.as_str())
}

fn admit_code(
    code: &str,
    lengths: &[usize],
    key: MessageKey,
    span: Span,
) -> SourceResult<()> {
    if lengths.contains(&code.len()) && code.is_ascii() {
        Ok(())
    } else {
        Err(key_diags(span, key, vec![]))
    }
}

fn fits_u32(number: i64) -> Result<(), MessageKey> {
    if number < 0 {
        Err(MessageKey::NumberMustBeAtLeastZero)
    } else if u32::try_from(number).is_err() {
        Err(MessageKey::NumberTooLarge)
    } else {
        Ok(())
    }
}

fn check_choice(value: &Value, choices: &[&str], span: Span) -> SourceResult<()> {
    if matches!(value, Value::Auto) {
        return Ok(());
    }
    let Value::Str(text) = value else {
        return Err(found_diags(span, choices, value));
    };
    let quoted = format!("\"{text}\"");
    if choices.contains(&quoted.as_str()) {
        Ok(())
    } else {
        Err(vec![expected_diag(span, choices)])
    }
}

fn check_stylistic_set(value: &Value, span: Span) -> SourceResult<()> {
    let in_range = |number: &i64| {
        if (1..=20).contains(number) {
            Ok(())
        } else {
            Err(key_diags(span, MessageKey::StylisticSetRange, vec![]))
        }
    };
    match value {
        Value::None => Ok(()),
        Value::Int(number) => in_range(number),
        Value::Array(items) => {
            let mut numbers = Vec::with_capacity(items.len());
            for item in items {
                let Value::Int(number) = item else {
                    return Err(found_diags(span, &["integer"], item));
                };
                numbers.push(*number);
            }
            numbers.iter().try_for_each(in_range)
        }
        _ => Err(found_diags(span, &["none", "integer", "array"], value)),
    }
}

fn check_features(value: &Value, span: Span) -> SourceResult<()> {
    let occurred_at = |index: usize, repr: String| {
        Message::new(
            MessageKey::TagOccurredAt,
            vec![MessageArg::Int(index as i64), MessageArg::Repr(repr)],
        )
    };
    let check_tag = |tag: &str| {
        validate_axis_tag(tag).map(drop).map_err(|(message, hints)| {
            hints
                .into_iter()
                .fold(message_diag(span, message), |error, hint| error.with_hint(hint))
        })
    };
    match value {
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                let text = option_text(item);
                let checked = match text {
                    Some(tag) => check_tag(tag),
                    None => Err(found_diag(span, &["string"], item)),
                };
                if let Err(error) = checked {
                    let repr = match item {
                        Value::Str(tag) => format!("{:?}", tag.as_str()),
                        _ => crate::compiler::eval::repr_value_for_serialization(item),
                    };
                    let error = error.with_hint(occurred_at(index, repr));
                    return Err(vec![if text.is_none_or(|tag| tag.contains('=')) {
                        error.with_hint(Message::new(
                            MessageKey::FeaturesUseDictionary,
                            vec![],
                        ))
                    } else {
                        error
                    }]);
                }
            }
            Ok(())
        }
        Value::Dict(entries) => {
            for (index, (tag, number)) in entries.iter().enumerate() {
                let checked = check_tag(tag).and_then(|()| match number {
                    Value::Int(number) => {
                        fits_u32(*number).map_err(|key| key_diag(span, key, vec![]))
                    }
                    other => Err(found_diag(span, &["integer"], other)),
                });
                if let Err(error) = checked {
                    return Err(vec![
                        error.with_hint(occurred_at(index, format!("{tag:?}")))
                    ]);
                }
            }
            Ok(())
        }
        _ => Err(found_diags(span, &["array", "dictionary"], value)),
    }
}

pub(in crate::compiler) fn reject_leftover(
    remaining: &Args,
    fallback: Span,
) -> SourceResult<()> {
    for arg in remaining.occurrence_sequence() {
        let span = argument_span(arg.span, fallback);
        match arg.name.as_deref() {
            None => return Err(unexpected_arg_diags(span)),
            Some(name) if !VANILLA_TEXT_SET_PROPS.contains(&name) => {
                return Err(unexpected_named_diags(span, name))
            }
            Some(_) => {}
        }
    }
    Ok(())
}

/// `text.spacing` as a relative length.
pub(in crate::compiler) fn text_spacing(
    value: &Value,
    span: Span,
) -> SourceResult<Value> {
    use crate::entities::rel::Rel;
    match value {
        Value::Relative(rel) => Ok(Value::Relative(*rel)),
        Value::Length(abs) => Ok(Value::Relative(Rel { rel: 0.0, abs: *abs })),
        Value::Ratio(ratio) => {
            Ok(Value::Relative(Rel { rel: ratio.0, abs: Length::ZERO }))
        }
        other => Err(found_diags(span, &["relative length"], other)),
    }
}

/// Text paint has no own box: an explicit `relative: "self"` is invalid.
pub(in crate::compiler) fn reject_self_relative(
    gradient: &crate::entities::gradient::Gradient,
    span: Span,
) -> SourceResult<()> {
    use crate::entities::gradient::{Gradient, RelativeTo};
    let relative = match gradient {
        Gradient::Linear(g) => g.relative,
        Gradient::Radial(g) => g.relative,
        Gradient::Conic(g) => g.relative,
    };
    if relative == Some(RelativeTo::Self_) {
        return Err(vec![key_diag(span, MessageKey::TextPaintRelativeParent, vec![])
            .with_hint(Message::new(MessageKey::TrySetRelativeAuto, vec![]))]);
    }
    Ok(())
}

fn argument_span(origin: Span, fallback: Span) -> Span {
    if origin.is_detached() {
        fallback
    } else {
        origin
    }
}

/// **P865** — extrai um `Length` para `size:` / `tracking:`.
fn require_length(value: &Value, span: Span) -> SourceResult<Length> {
    match value {
        Value::Length(l) => Ok(*l),
        other => Err(vec![expected_length_error(other, span)]),
    }
}

/// **P865** — valida `weight:` como `Int` (raw 0-1000) ou nome simbólico.
pub(in crate::compiler) fn parse_text_weight(
    value: &Value,
    span: Span,
) -> SourceResult<u16> {
    match value {
        Value::Int(n) => {
            if let Ok(w) = u16::try_from(*n) {
                Ok(w)
            } else {
                Err(key_diags(span, MessageKey::FontWeightOutOfRange, vec![]))
            }
        }
        Value::Str(s) => match FontWeight::from_name(s.as_str()) {
            Some(fw) => Ok(fw.to_number()),
            None => Err(vec![expected_diag(span, WEIGHT_NAMES)]),
        },
        other => Err(found_diags(span, WEIGHT_NAMES, other)),
    }
}

/// **P865** — valida `style:` como uma das strings canónicas do vanilla.
pub(in crate::compiler) fn parse_text_style(
    value: &Value,
    span: Span,
) -> SourceResult<ecow::EcoString> {
    if let Value::Str(s) = value {
        match s.as_str() {
            "normal" | "italic" | "oblique" => Ok(s.clone()),
            _ => Err(vec![expected_diag(span, STYLE_NAMES)]),
        }
    } else {
        Err(found_diags(span, STYLE_NAMES, value))
    }
}

/// **P865** — valida `lang:` como código BCP-47.
pub(in crate::compiler) fn parse_text_lang(
    value: &Value,
    span: Span,
) -> SourceResult<Lang> {
    let Some(text) = option_text(value) else {
        return Err(found_diags(span, &["string"], value));
    };
    Lang::from_str(text).map_err(|message| {
        let error = message_diag(span, message);
        vec![match text.split_once('-') {
            Some((lang, region))
                if Lang::from_str(lang).is_ok()
                    && region.len() == 2
                    && region.is_ascii() =>
            {
                error.with_hint(Message::new(
                    MessageKey::LangRegionSeparate,
                    vec![
                        MessageArg::Text(lang.to_string()),
                        MessageArg::Text(region.to_string()),
                    ],
                ))
            }
            _ => error,
        }]
    })
}

/// The family name of a `(name: .., covers: ..)` font dictionary, as a string.
pub(in crate::compiler) fn font_family_name(
    value: &Value,
    span: Span,
) -> SourceResult<Value> {
    let Value::Dict(dict) = value else {
        return Err(found_diags(span, &["string", "dictionary"], value));
    };
    if let Some(key) = dict.keys().find(|key| !matches!(key.as_str(), "name" | "covers"))
    {
        return Err(vec![crate::compiler::stdlib::unexpected_key_diag(
            span,
            key,
            &["name", "covers"],
        )]);
    }
    match dict.get("covers") {
        Some(Value::Regex(regex)) if !regex.is_single_class() => {
            return Err(vec![key_diag(
                span,
                MessageKey::CoverageRegexSingleClass,
                vec![],
            )
            .with_hint(crate::entities::source_result::Message::new(
                MessageKey::CoverageRegexPerLetter,
                vec![],
            ))])
        }
        None | Some(Value::Regex(_)) => {}
        Some(Value::Str(s)) if s.as_str() == "latin-in-cjk" => {}
        Some(other) => {
            return Err(found_diags(span, &["\"latin-in-cjk\"", "regex"], other))
        }
    }
    match dict.get("name") {
        Some(Value::Str(name)) => Ok(Value::Str(name.clone())),
        Some(other) => Err(found_diags(span, &["string"], other)),
        None => Err(crate::compiler::stdlib::missing_arg_diags(span, "name")),
    }
}

/// **P865** — converte o valor de `font:` para `FontList`.
/// Aceita string, array de strings, ou dict (forma nomeada ou legada).
fn parse_text_font(value: &Value, span: Span) -> SourceResult<FontList> {
    match value {
        Value::Str(s) => Ok(FontList::single(s.clone())),
        Value::Array(arr) => {
            if arr.is_empty() {
                return Err(key_diags(span, MessageKey::FontFallbackEmpty, vec![]));
            }
            let mut families = Vec::with_capacity(arr.len());
            for item in arr {
                if let Value::Str(s) = item {
                    families.push(FontFamily::new(s.clone()));
                } else if let (Value::Dict(_), Value::Str(s)) =
                    (item, font_family_name(item, span)?)
                {
                    families.push(FontFamily::new(s));
                } else {
                    return Err(found_diags(span, &["string", "dictionary"], item));
                }
            }
            FontList::new(families)
                .ok_or_else(|| key_diags(span, MessageKey::FontFallbackEmpty, vec![]))
        }
        Value::Dict(d) if d.contains_key("name") => {
            match font_family_name(value, span)? {
                Value::Str(s) => Ok(FontList::single(s)),
                other => Err(found_diags(span, &["string", "dictionary"], &other)),
            }
        }
        Value::Dict(d) => {
            const NAMED_FIELDS: &[&str] = &["family", "variant", "weight", "style"];
            let is_named = d.keys().any(|k| NAMED_FIELDS.contains(&k.as_str()));
            if is_named {
                let family = d
                    .get("family")
                    .ok_or_else(|| {
                        key_diags(span, MessageKey::FontDictFamilyMissing, vec![])
                    })?
                    .clone();
                let name_pattern = match family {
                    Value::Str(s) => {
                        crate::entities::font_list::FontNamePattern::Literal(s)
                    }
                    other => return Err(found_diags(span, &["string"], &other)),
                };
                let variant = match d.get("variant") {
                    Some(Value::Str(s)) => Some(s.clone()),
                    Some(other) => return Err(found_diags(span, &["string"], other)),
                    None => None,
                };
                let weight = d
                    .get("weight")
                    .map(|v| match v {
                        Value::Int(i) => Ok(ecow::EcoString::from(i.to_string())),
                        Value::Str(s) => Ok(s.clone()),
                        other => Err(found_diags(span, &["integer", "string"], other)),
                    })
                    .transpose()?;
                let style = match d.get("style") {
                    Some(Value::Str(s)) => Some(s.clone()),
                    Some(other) => return Err(found_diags(span, &["string"], other)),
                    None => None,
                };
                let family = FontFamily::new_named(
                    name_pattern,
                    Vec::new(),
                    variant,
                    weight,
                    style,
                );
                Ok(FontList::new(vec![family]).expect("lista non-empty"))
            } else {
                // Forma legada: chaves são nomes de família, valores são
                // variantes (string ou array de strings).
                let mut families = Vec::with_capacity(d.len());
                for (name, variants_val) in d.iter() {
                    let variants = match variants_val {
                        Value::Str(s) => vec![s.clone()],
                        Value::Array(a) => {
                            let mut out = Vec::with_capacity(a.len());
                            for item in a {
                                if let Value::Str(s) = item {
                                    out.push(s.clone());
                                } else {
                                    return Err(found_diags(span, &["string"], item));
                                }
                            }
                            out
                        }
                        other => {
                            return Err(found_diags(span, &["string", "array"], other))
                        }
                    };
                    families.push(FontFamily::new_literal(name.clone(), variants));
                }
                if families.is_empty() {
                    return Err(key_diags(span, MessageKey::FontFallbackEmpty, vec![]));
                }
                Ok(FontList::new(families).expect("lista non-empty"))
            }
        }
        other => Err(found_diags(span, &["string", "dictionary", "array"], other)),
    }
}

/// **P865** — valida `top-edge:` / `bottom-edge:` (métrica nomeada ou Length).
fn parse_text_edge(value: &Value, span: Span, is_top: bool) -> SourceResult<Value> {
    match value {
        Value::Str(s) => {
            let valid = if is_top {
                &["ascender", "cap-height", "x-height", "baseline", "bounds"][..]
            } else {
                &["baseline", "descender", "bounds"][..]
            };
            if valid.contains(&s.as_str()) {
                Ok(Value::Str(s.clone()))
            } else {
                Err(vec![edge_cast_error(is_top, value, span)])
            }
        }
        Value::Length(l) => Ok(Value::Length(*l)),
        _ => Err(vec![edge_cast_error(is_top, value, span)]),
    }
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
    fn text_body_accepts_a_symbol() {
        holds("type(text(sym.diamond.small)) == content");
    }

    fn refused(expression: &str) -> crate::entities::source_result::SourceDiagnostic {
        crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
            .0
            .expect_err(expression)
            .remove(0)
    }

    #[test]
    fn options_without_effect_still_cast_their_value() {
        for (option, message) in [
            ("stretch: none", "ExpectedFound(ratio, none)"),
            ("baseline: 1%", "ExpectedFound(length, ratio)"),
            ("cjk-latin-spacing: 1pt", "ExpectedFound(none|auto, length)"),
            ("kerning: 1", "ExpectedFound(boolean, integer)"),
            ("region: \"hey\"", "ExpectedRegionCode"),
            ("region: auto", "ExpectedFound(string|none, auto)"),
            ("script: \"ab\"", "ExpectedScriptCode"),
            ("script: none", "ExpectedFound(string|auto, none)"),
            ("dir: none", "ExpectedFound(direction|auto, none)"),
            ("alternates: -1", "NumberMustBeAtLeastZero"),
            ("alternates: 99999999999", "NumberTooLarge"),
            ("stylistic-set: 25", "StylisticSetRange"),
            ("stylistic-set: (1, none)", "ExpectedFound(integer, none)"),
            ("stylistic-set: false", "ExpectedFound(none|integer|array, boolean)"),
            ("number-type: 2", "ExpectedFound(\"lining\"|\"old-style\"|auto, integer)"),
            ("number-width: \"x\"", "Expected(\"proportional\"|\"tabular\"|auto)"),
            ("features: false", "ExpectedFound(array|dictionary, boolean)"),
            ("features: (liga: 1.5)", "ExpectedFound(integer, float)"),
        ] {
            let error = refused(&format!("text({option})[x]"));
            assert_eq!(error.described(), message, "{option}");
        }
        for option in [
            "stretch: 80%",
            "stroke: none",
            "stroke: 1pt + red",
            "region: \"gb\"",
            "script: \"math\"",
            "alternates: 2",
            "stylistic-set: (1, 20)",
            "number-type: \"old-style\"",
            "features: (\"liga\", \"a\")",
            "features: (liga: 0)",
        ] {
            holds(&format!("type(text({option})[x]) == content"));
        }
    }

    #[test]
    fn feature_tags_explain_the_failing_entry() {
        for (value, message, hints) in [
            (
                "(\"feat=2\",)",
                "TagLength",
                &[
                    "TagCharacterCount(6)",
                    "TagOccurredAt(0, \"feat=2\")",
                    "FeaturesUseDictionary",
                ][..],
            ),
            (
                "(\"tag\", false)",
                "ExpectedFound(string, boolean)",
                &["TagOccurredAt(1, false)", "FeaturesUseDictionary"][..],
            ),
            (
                "(\"e\\u{301}\",)",
                "TagPrintableAscii",
                &["TagInvalidCluster(\"e\\u{301}\")", "TagOccurredAt(0, \"e\\u{301}\")"]
                    [..],
            ),
            (
                "(liga: -1)",
                "NumberMustBeAtLeastZero",
                &["TagOccurredAt(0, \"liga\")"][..],
            ),
        ] {
            let error = refused(&format!("text(features: {value})[x]"));
            assert_eq!(error.described(), message, "{value}");
            assert_eq!(error.described_hints(), hints, "{value}");
        }
    }

    #[test]
    fn options_are_cast_in_declaration_order_before_leftovers() {
        for (call, message) in [
            ("text(region: \"hey\", lang: none)[x]", "ExpectedFound(string, none)"),
            (
                "text(foo: 1, features: false)[x]",
                "ExpectedFound(array|dictionary, boolean)",
            ),
            ("text(features: false)", "ExpectedFound(array|dictionary, boolean)"),
            ("text(foo: 1)", "MissingArgument(body)"),
            ("text([x], foo: 1, [y])", "UnexpectedNamedArgument(foo)"),
            ("text([x], [y], foo: 1)", "UnexpectedArgument"),
        ] {
            assert_eq!(refused(call).described(), message, "{call}");
        }
    }

    #[test]
    fn an_invalid_option_is_reported_at_its_value() {
        for value in ["true", "none"] {
            for option in ["weight", "lang", "tracking", "font", "script", "stretch"] {
                let call = format!("text({option}: {value})[x]");
                let source = crate::entities::source::Source::new_with_parser(
                    crate::contracts::world::World::main(&TestWorld::default()),
                    call.clone(),
                    crate::compiler::parse::parse_code,
                )
                .unwrap();
                let range = source.span_byte_range(refused(&call).span).unwrap();
                assert_eq!(&call[range], value, "{call}");
            }
        }
    }

    #[test]
    fn a_locale_in_lang_is_split_by_the_hint() {
        let error = refused("text(lang: \"en-gb\")[x]");
        assert_eq!(error.described(), "ExpectedLanguageCode");
        assert_eq!(error.described_hints(), ["LangRegionSeparate(en, gb)"]);
        assert!(refused("text(lang: \"en-xyz\")[x]").described_hints().is_empty());
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/math/cases.md
//! @prompt-hash e495c805
//! @layer L1
//! @updated 2026-09-30
//!
//! Delimitadores, opções e construção semântica de `math.cases`.

use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{
    duplicate_arg_diag, found_diag, key_diag, unexpected_named_diag,
};
use crate::entities::args::Args;
use crate::entities::content::Content;
use crate::entities::elements::math_cases::MathCasesExplicit;
use crate::entities::file_id::FileId;
use crate::entities::layout_types::Length;
use crate::entities::rel::Rel;
use crate::entities::source_result::{MessageArg, MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::value::Value;

#[derive(Debug, Clone, Copy)]
pub(crate) struct MathCasesOptions {
    pub delim: (Option<char>, Option<char>),
    pub reverse: bool,
    pub gap: Rel<Length>,
    pub explicit: MathCasesExplicit,
}

impl Default for MathCasesOptions {
    fn default() -> Self {
        Self {
            delim: (Some('{'), Some('}')),
            reverse: false,
            gap: Rel { rel: 0.0, abs: Length::em(0.2) },
            explicit: MathCasesExplicit::default(),
        }
    }
}

fn math_cases_delim_char(value: &Value, span: Span) -> SourceResult<Option<char>> {
    let text = match value {
        Value::None => return Ok(None),
        Value::Str(text) => text.as_str(),
        Value::Symbol(symbol) => symbol.value.as_str(),
        other => {
            return Err(vec![found_diag(span, &["none", "symbol", "string"], other)])
        }
    };
    let mut chars = text.chars();
    let Some(character) = chars.next() else {
        return Err(vec![key_diag(
            span,
            MessageKey::ExpectedExactlyOneCharacter,
            vec![],
        )]);
    };
    if chars.next().is_some() {
        return Err(vec![key_diag(
            span,
            MessageKey::ExpectedExactlyOneCharacter,
            vec![],
        )]);
    }
    if !matches!(
        crate::entities::math_class::default_math_class(character),
        Some(
            crate::entities::math_class::MathClass::Opening
                | crate::entities::math_class::MathClass::Closing
                | crate::entities::math_class::MathClass::Fence
        )
    ) {
        return Err(vec![key_diag(
            span,
            MessageKey::InvalidDelimiter,
            vec![MessageArg::Text(character.to_string())],
        )]);
    }
    Ok(Some(character))
}

/// The partner of a delimiter: brackets and braces mirror each other; other
/// opening and closing characters take the neighbouring code point; a fence
/// is its own partner.
fn math_cases_matching_delim(character: char) -> char {
    let neighbour = |step: i32| {
        char::from_u32((character as u32).wrapping_add_signed(step)).unwrap_or(character)
    };
    match character {
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        other => match crate::entities::math_class::default_math_class(other) {
            Some(crate::entities::math_class::MathClass::Opening) => neighbour(1),
            Some(crate::entities::math_class::MathClass::Closing) => neighbour(-1),
            _ => other,
        },
    }
}

pub(crate) fn math_cases_delim(
    value: &Value,
    span: Span,
) -> SourceResult<(Option<char>, Option<char>)> {
    if let Value::Content(Content::Symbol(symbol)) = value {
        return math_cases_delim(&Value::Str(symbol.clone()), span);
    }
    match value {
        Value::None => Ok((None, None)),
        Value::Str(_) | Value::Symbol(_) => {
            let single = math_cases_delim_char(value, span)?;
            // The given character opens, whatever its class.
            Ok(single.map_or((None, None), |character| {
                (Some(character), Some(math_cases_matching_delim(character)))
            }))
        }
        Value::Array(values) => {
            let [left, right] = values.as_slice() else {
                return Err(vec![key_diag(
                    span,
                    MessageKey::ExpectedDelimiterCount,
                    vec![MessageArg::Int(2), MessageArg::Int(values.len() as i64)],
                )]);
            };
            Ok((math_cases_delim_char(left, span)?, math_cases_delim_char(right, span)?))
        }
        other => {
            Err(vec![found_diag(span, &["array", "none", "symbol", "string"], other)])
        }
    }
}

pub(crate) fn apply_math_cases_option(
    options: &mut MathCasesOptions,
    name: &str,
    value: &Value,
    span: Span,
    explicit: bool,
) -> SourceResult<()> {
    match name {
        "delim" => {
            options.delim = math_cases_delim(value, span)?;
            options.explicit.delim |= explicit;
        }
        "reverse" => {
            let Value::Bool(reverse) = value else {
                return Err(vec![found_diag(span, &["boolean"], value)]);
            };
            options.reverse = *reverse;
            options.explicit.reverse |= explicit;
        }
        "gap" => {
            options.gap = match value {
                Value::Relative(gap) => *gap,
                Value::Ratio(gap) => Rel { rel: gap.get(), abs: Length::ZERO },
                Value::Length(gap) => Rel { rel: 0.0, abs: *gap },
                other => return Err(vec![found_diag(span, &["relative length"], other)]),
            };
            options.explicit.gap |= explicit;
        }
        other => return Err(vec![unexpected_named_diag(span, other)]),
    }
    Ok(())
}

fn math_cases_child(value: &Value, span: Span) -> SourceResult<Content> {
    match value {
        Value::Content(Content::MathIdent(text)) => Ok(Content::MathText(text.clone())),
        Value::Content(content) => Ok(content.clone()),
        Value::LocatedContent(content, _) => match content.content() {
            Content::MathIdent(text) => Ok(Content::MathText(text.clone())),
            content => Ok(content.clone()),
        },
        Value::Str(text) => Ok(Content::text(text.as_str())),
        Value::Symbol(symbol) => Ok(Content::Symbol(symbol.value.clone())),
        Value::None => Ok(Content::Empty),
        other => Err(vec![found_diag(span, &["content"], other)]),
    }
}

pub(crate) fn math_cases_content(args: &Args) -> SourceResult<Content> {
    for name in ["delim", "reverse", "gap"] {
        let count = args
            .occurrence_sequence()
            .iter()
            .filter(|occurrence| occurrence.name.as_deref() == Some(name))
            .count();
        if count > 1 {
            return Err(vec![duplicate_arg_diag(args.span, name)]);
        }
    }
    let mut options = MathCasesOptions::default();
    for (name, value) in &args.named {
        apply_math_cases_option(&mut options, name, value, args.span, true)?;
    }
    let children = args
        .items
        .iter()
        .map(|value| math_cases_child(value, args.span))
        .collect::<SourceResult<Vec<_>>>()?;
    Ok(Content::math_cases_full(
        children,
        options.delim,
        options.reverse,
        options.gap,
        options.explicit,
    ))
}

pub fn native_math_cases(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    math_cases_content(args).map(Value::Content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_delimiter_preserves_side_and_infers_opening_partner() {
        let pair = math_cases_delim(&Value::Str(")".into()), Span::detached()).unwrap();
        assert_eq!(pair, (Some(')'), Some('(')));
    }

    #[test]
    fn a_single_delimiter_stays_on_the_left_and_takes_its_partner() {
        for (given, partner) in [
            ("⟦", '⟧'),
            ("]", '['),
            ("}", '{'),
            ("⟩", '⟨'),
            ("⌈", '⌉'),
            ("|", '|'),
            ("‖", '‖'),
        ] {
            let pair = math_cases_delim(&Value::Str(given.into()), Span::detached());
            assert_eq!(pair.unwrap(), (given.chars().next(), Some(partner)), "{given}");
        }
    }
}

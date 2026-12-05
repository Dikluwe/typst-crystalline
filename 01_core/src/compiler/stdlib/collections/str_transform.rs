//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/collections/str_transform.md
//! @prompt-hash c6c12b73
//! @layer L1
//! @updated 2026-09-30
//!
//! Algoritmos de `collections::str_transform`.

use super::*;

/// **P692** — `str.normalize(form:)`: normalização Unicode. `form` (named) ∈
/// {"nfc", "nfd", "nfkc", "nfkd"}; default "nfc". Não aceita argumentos posicionais.
pub(super) fn str_normalize(s: EcoString, args: Args) -> SourceResult<Value> {
    if !args.items.is_empty() {
        return Err(unexpected_arg_diags(Span::detached()));
    }
    const FORMS: &[&str] = &["\"nfc\"", "\"nfd\"", "\"nfkc\"", "\"nfkd\""];
    let form = match args.named.get("form") {
        None => "nfc".to_string(),
        Some(Value::Str(f)) => f.to_string(),
        Some(other) => return Err(found_diags(Span::detached(), FORMS, other)),
    };
    let normalized: String = match form.as_str() {
        "nfc" => s.nfc().collect(),
        "nfd" => s.nfd().collect(),
        "nfkc" => s.nfkc().collect(),
        "nfkd" => s.nfkd().collect(),
        _ => return Err(vec![expected_diag(Span::detached(), FORMS)]),
    };
    Ok(Value::Str(normalized.into()))
}

pub(super) fn str_replace(
    s: EcoString,
    args: Args,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    if args.named.keys().any(|name| name.as_str() != "count") {
        return Err(vec![unexpected_arg_diag(args.span)]);
    }
    let count = match args.named.get("count") {
        None => usize::MAX,
        Some(Value::Int(count)) if *count >= 0 => *count as usize,
        Some(Value::Int(_)) => {
            return Err(key_diags(args.span, MessageKey::NumberMustBeAtLeastZero, vec![]))
        }
        Some(other) => return Err(found_diags(args.span, &["integer"], other)),
    };
    let span = args.span;
    let (pattern, replacement) = match args.items.as_slice() {
        [pattern, replacement] => (
            StrPattern::of(pattern).ok_or_else(|| {
                found_diags(Span::detached(), &["string", "regex"], pattern)
            })?,
            replacement.clone(),
        ),
        _ => {
            return Err(arity_diags(
                Span::detached(),
                args.items.len(),
                &["pattern", "replacement"],
            ))
        }
    };
    let function = if let Value::Func(func) = &replacement {
        Some(func.clone())
    } else if matches!(replacement, Value::Str(_)) {
        None
    } else {
        return Err(found_diags(Span::detached(), &["string", "function"], &replacement));
    };
    let matches: Vec<(usize, usize, Value)> = match &pattern {
        StrPattern::Regex(re) => re
            .captures_all(&s)
            .into_iter()
            .take(count)
            .map(|m| (m.start, m.end, match_dict(m.start, m.end, &m.text, m.captures)))
            .collect(),
        StrPattern::Str(pat) => s
            .match_indices(pat.as_str())
            .take(count)
            .map(|(i, m)| (i, i + m.len(), match_dict(i, i + m.len(), m, vec![])))
            .collect(),
    };
    let mut output = EcoString::with_capacity(s.len());
    let mut last = 0;
    for (start, end, found) in matches {
        output.push_str(&s[last..start]);
        last = end;
        let Some(func) = &function else {
            if let Value::Str(text) = &replacement {
                output.push_str(text);
            }
            continue;
        };
        let piece =
            apply_func(func.clone(), Args::positional(vec![found]), scopes, ctx, engine)?;
        let Value::Str(piece) = piece else {
            return Err(found_diags(span, &["string"], &piece));
        };
        output.push_str(&piece);
    }
    output.push_str(&s[last..]);
    Ok(Value::Str(output))
}

pub(super) fn str_trim_dispatch(s: EcoString, args: Args) -> SourceResult<Value> {
    if args.items.len() > 1 {
        return Err(vec![unexpected_arg_diag(args.span)]);
    }
    for name in args.named.keys() {
        if !matches!(name.as_str(), "at" | "repeat") {
            return Err(vec![unexpected_named_diag(args.span, name.as_ref())]);
        }
    }

    let repeat = match args.named.get("repeat") {
        None | Some(Value::Bool(true)) => true,
        Some(Value::Bool(false)) => false,
        Some(other) => return Err(vec![found_diag(args.span, &["boolean"], other)]),
    };
    let (trim_start, trim_end) = match args.named.get("at") {
        None | Some(Value::None) => (true, true),
        Some(Value::Align(align)) => {
            use crate::entities::layout_types::HAlign;
            match (align.h, align.v) {
                (Some(HAlign::Start), None) => (true, false),
                (Some(HAlign::End), None) => (false, true),
                _ => {
                    return Err(key_diags(
                        args.span,
                        MessageKey::ExpectedStartOrEnd,
                        vec![],
                    ))
                }
            }
        }
        Some(other) => return Err(vec![found_diag(args.span, &["alignment"], other)]),
    };

    let Some(pattern) = args.items.first() else {
        let result = match (trim_start, trim_end) {
            (true, true) => s.trim(),
            (true, false) => s.trim_start(),
            (false, true) => s.trim_end(),
            (false, false) => s.as_str(),
        };
        return Ok(Value::Str(result.into()));
    };
    let pattern = match pattern {
        Value::Str(pattern) => pattern,
        Value::Regex(re) => {
            let result = trim_regex(&s, re, trim_start, trim_end, repeat);
            return Ok(Value::Str(result.into()));
        }
        Value::None => {
            let result = match (trim_start, trim_end) {
                (true, true) => s.trim(),
                (true, false) => s.trim_start(),
                (false, true) => s.trim_end(),
                (false, false) => s.as_str(),
            };
            return Ok(Value::Str(result.into()));
        }
        other => {
            return Err(vec![found_diag(args.span, &["string", "regex", "none"], other)])
        }
    };
    if pattern.is_empty() {
        return Ok(Value::Str(s));
    }

    let mut result = s.as_str();
    if trim_start {
        result = if repeat {
            result.trim_start_matches(pattern.as_str())
        } else {
            result.strip_prefix(pattern.as_str()).unwrap_or(result)
        };
    }
    if trim_end {
        result = if repeat {
            result.trim_end_matches(pattern.as_str())
        } else {
            result.strip_suffix(pattern.as_str()).unwrap_or(result)
        };
    }
    Ok(Value::Str(result.into()))
}

fn trim_regex<'s>(
    s: &'s str,
    re: &crate::entities::regex::Regex,
    mut start: bool,
    end: bool,
    repeat: bool,
) -> &'s str {
    let mut last = None;
    let mut range = 0..s.len();
    for (m_start, m_end) in re.find_ranges(s) {
        let consecutive = last == Some(m_start);
        start &= m_start == 0 || consecutive;
        if start {
            range.start = m_end;
            start &= repeat;
        }
        if end && (!consecutive || !repeat) {
            range.end = m_start;
        }
        last = Some(m_end);
    }
    if last.is_some_and(|last| last < s.len()) {
        range.end = s.len();
    }
    &s[range.start..range.start.max(range.end)]
}

pub(super) fn str_split(s: EcoString, args: Args) -> SourceResult<Value> {
    let parts: Vec<&str> = match args.items.as_slice() {
        [] | [Value::None] if args.named.is_empty() => s.split_whitespace().collect(),
        [Value::Regex(re)] if args.named.is_empty() => re.split(&s),
        _ => {
            let sep = expect_one_str(args, "str.split()")?;
            return Ok(Value::Array(
                s.split(sep.as_str()).map(|part| Value::Str(part.into())).collect(),
            ));
        }
    };
    Ok(Value::Array(parts.into_iter().map(|part| Value::Str(part.into())).collect()))
}

pub(super) fn str_repeat(s: EcoString, args: Args) -> SourceResult<Value> {
    let n = expect_one_int(args, "str.repeat()")?;
    if n < 0 {
        return Err(key_diags(
            Span::detached(),
            MessageKey::NumberMustBeAtLeastZero,
            vec![],
        ));
    }
    Ok(Value::Str(s.repeat(n as usize)))
}

pub(super) fn str_to_upper(s: EcoString) -> Value {
    Value::Str(s.to_uppercase())
}

pub(super) fn str_to_lower(s: EcoString) -> Value {
    Value::Str(s.to_lowercase())
}

pub(super) fn str_to_unicode(s: EcoString) -> SourceResult<Value> {
    let mut chars = s.chars();
    match (chars.next(), chars.next()) {
        (Some(character), None) => Ok(Value::Int(character as i64)),
        _ => Err(vec![key_diag(
            Span::detached(),
            MessageKey::ExpectedExactlyOneCharacter,
            vec![],
        )]),
    }
}

pub(super) fn str_rev(s: EcoString) -> Value {
    Value::Str(s.graphemes(true).rev().collect::<String>().into())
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
    fn replace_accepts_a_regex_and_a_function() {
        holds("\"a1b2\".replace(regex(\"\\\\d\"), \"_\") == \"a_b_\"");
        holds(
            "\"abc\".replace(regex(\"[a-z]\"), m => str(m.start) + m.text) == \"0a1b2c\"",
        );
        holds("\"abc\".replace(\"\", m => \"-\", count: 1) == \"-abc\"");
    }

    #[test]
    fn trim_and_split_accept_a_regex() {
        holds("\"11a1\".trim(regex(\"1\")) == \"a\"");
        holds("\"11a1\".trim(regex(\"1\"), at: start, repeat: false) == \"1a1\"");
        holds("\"a123c\".split(regex(\"\\\\d\")) == (\"a\", \"\", \"\", \"c\")");
        holds("\" a  b \".split() == (\"a\", \"b\")");
    }

    #[test]
    fn script_evaluation_rev_keeps_graphemes() {
        holds(r#""ex\u{0302}a".rev() == "ax\u{0302}e""#);
    }
}

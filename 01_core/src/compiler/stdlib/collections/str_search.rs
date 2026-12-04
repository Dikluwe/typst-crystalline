//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/collections/str_search.md
//! @prompt-hash 046bd8be
//! @layer L1
//! @updated 2026-09-30
//!
//! Algoritmos de `collections::str_search`.

use super::*;

/// **P689** — `str.position(hay)`: índice em **bytes** da primeira ocorrência,
/// ou `none`. Aceita `str` (substring literal) ou `regex` (primeiro match).
pub(super) fn str_position(s: EcoString, args: Args) -> SourceResult<Value> {
    match args.items.as_slice() {
        [Value::Str(sub)] => Ok(s
            .find(sub.as_str())
            .map(|i| Value::Int(i as i64))
            .unwrap_or(Value::None)),
        [Value::Regex(re)] => Ok(re
            .captures_first(s.as_str())
            .map(|m| Value::Int(m.start as i64))
            .unwrap_or(Value::None)),
        [other] => Err(vec![found_diag(Span::detached(), &["string", "regex"], other)]),
        _ => Err(arity_diags(Span::detached(), args.items.len(), &["pattern"])),
    }
}

/// Constrói o dict `{start, end, text, captures}` de um match (índices em bytes).
/// Partilhado por `str.match` (P689) e `str.matches` (P692).
pub(super) fn match_dict(
    start: usize,
    end: usize,
    text: &str,
    captures: Vec<Option<String>>,
) -> Value {
    let mut dict: IndexMap<EcoString, Value, FxBuildHasher> = IndexMap::default();
    dict.insert("start".into(), Value::Int(start as i64));
    dict.insert("end".into(), Value::Int(end as i64));
    dict.insert("text".into(), Value::Str(text.to_string().into()));
    dict.insert(
        "captures".into(),
        Value::Array(
            captures
                .into_iter()
                .map(|c| match c {
                    Some(s) => Value::Str(s.into()),
                    None => Value::None,
                })
                .collect(),
        ),
    );
    Value::Dict(dict)
}

/// **P689** — `str.match(pattern)`: primeiro match, como dict
/// `{start, end, text, captures}` com índices em **bytes**, ou `none`.
/// Aceita `str` (literal; `captures` vazio) ou `regex` (capturas em ordem
/// posicional, grupos nomeados inclusive). (**P693**: alargado de `regex`-only
/// para `str | regex`, espelhando `str_matches`.)
pub(super) fn str_match(s: EcoString, args: Args) -> SourceResult<Value> {
    match args.items.as_slice() {
        [Value::Str(pat)] => Ok(s
            .match_indices(pat.as_str())
            .next()
            .map(|(i, m)| match_dict(i, i + m.len(), m, vec![]))
            .unwrap_or(Value::None)),
        [Value::Regex(re)] => Ok(re
            .captures_first(s.as_str())
            .map(|m| match_dict(m.start, m.end, &m.text, m.captures))
            .unwrap_or(Value::None)),
        [other] => Err(vec![found_diag(Span::detached(), &["string", "regex"], other)]),
        _ => Err(arity_diags(Span::detached(), args.items.len(), &["pattern"])),
    }
}

/// **P692** — `str.matches(pattern)`: array de dicts `{start, end, text, captures}`
/// (índices em **bytes**), um por ocorrência não sobreposta; `[]` se nenhuma.
/// Aceita `str` (literal, via `match_indices`) ou `regex` (via `captures_all`).
pub(super) fn str_matches(s: EcoString, args: Args) -> SourceResult<Value> {
    match args.items.as_slice() {
        [Value::Str(pat)] => {
            let arr: Vec<Value> = s
                .match_indices(pat.as_str())
                .map(|(i, m)| match_dict(i, i + m.len(), m, vec![]))
                .collect();
            Ok(Value::Array(arr))
        }
        [Value::Regex(re)] => {
            let arr: Vec<Value> = re
                .captures_all(s.as_str())
                .into_iter()
                .map(|m| match_dict(m.start, m.end, &m.text, m.captures))
                .collect();
            Ok(Value::Array(arr))
        }
        [other] => Err(vec![found_diag(Span::detached(), &["string", "regex"], other)]),
        _ => Err(arity_diags(Span::detached(), args.items.len(), &["pattern"])),
    }
}

pub(super) fn str_contains(s: EcoString, args: Args) -> SourceResult<Value> {
    Ok(Value::Bool(match expect_one_pattern(args, "str.contains()")? {
        StrPattern::Regex(re) => re.is_match(&s),
        StrPattern::Str(pat) => s.contains(pat.as_str()),
    }))
}

pub(super) fn str_starts_with(s: EcoString, args: Args) -> SourceResult<Value> {
    Ok(Value::Bool(match expect_one_pattern(args, "str.starts-with()")? {
        StrPattern::Regex(re) => re.find_at(&s, 0).is_some_and(|(start, _)| start == 0),
        StrPattern::Str(pat) => s.starts_with(pat.as_str()),
    }))
}

pub(super) fn str_ends_with(s: EcoString, args: Args) -> SourceResult<Value> {
    Ok(Value::Bool(match expect_one_pattern(args, "str.ends-with()")? {
        StrPattern::Regex(re) => {
            let mut from = 0;
            while let Some((start, end)) = re.find_at(&s, from) {
                if end == s.len() {
                    return Ok(Value::Bool(true));
                }
                let Some(c) = s[start..].chars().next() else { break };
                from = start + c.len_utf8();
            }
            false
        }
        StrPattern::Str(pat) => s.ends_with(pat.as_str()),
    }))
}

pub(super) fn str_find(s: EcoString, args: Args) -> SourceResult<Value> {
    // Paridade vanilla (P691): devolve a **substring** encontrada (texto do
    // primeiro match), ou `none`. Aceita `str` (substring literal) ou `regex`
    // (texto do match). O índice da ocorrência continua disponível via
    // `str.position()`.
    match args.items.as_slice() {
        [Value::Str(sub)] => Ok(s
            .find(sub.as_str())
            .map(|i| Value::Str(s[i..i + sub.len()].to_string().into()))
            .unwrap_or(Value::None)),
        [Value::Regex(re)] => Ok(re
            .captures_first(s.as_str())
            .map(|m| Value::Str(m.text.into()))
            .unwrap_or(Value::None)),
        [other] => Err(vec![found_diag(Span::detached(), &["string", "regex"], other)]),
        _ => Err(arity_diags(Span::detached(), args.items.len(), &["pattern"])),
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
    fn contains_and_affixes_accept_a_regex() {
        holds("\"abc1\".contains(regex(\"\\\\d\"))");
        holds("not \"abc\".contains(regex(\"\\\\d\"))");
        holds("\"1abc\".starts-with(regex(\"\\\\d\"))");
        holds("not \"a1bc\".starts-with(regex(\"\\\\d\"))");
        holds("\"abc1\".ends-with(regex(\"\\\\d\"))");
        holds("\"aaa\".ends-with(regex(\"a{2}\"))");
    }
}

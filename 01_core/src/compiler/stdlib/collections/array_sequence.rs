//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/collections/array_sequence.md
//! @prompt-hash 29af6639
//! @layer L1
//! @updated 2026-09-30
//!
//! Algoritmos de `collections::array_sequence`.

use super::*;
use crate::compiler::eval::operators::equality::values_eq;

pub(super) fn array_rev(arr: Vec<Value>) -> Value {
    Value::Array(arr.into_iter().rev().collect())
}

pub(super) fn array_zip(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    for name in args.named.keys() {
        if name != "exact" {
            return Err(vec![unexpected_named_diag(args.span, name.as_ref())]);
        }
    }
    let exact = match args.named.get("exact") {
        None | Some(Value::Bool(false)) => false,
        Some(Value::Bool(true)) => true,
        Some(other) => return Err(vec![found_diag(args.span, &["boolean"], other)]),
    };
    let mut arrays = Vec::with_capacity(args.items.len() + 1);
    arrays.push(arr);
    for value in args.items {
        match value {
            Value::Array(array) => arrays.push(array),
            other => return Err(vec![found_diag(args.span, &["array"], &other)]),
        }
    }
    let first_len = arrays[0].len();
    if exact {
        let others = &arrays[1..];
        let differing = |array: &&Vec<Value>| array.len() != first_len;
        if others.len() == 1 {
            if differing(&&others[0]) {
                return Err(key_diags(
                    args.span,
                    MessageKey::ZipSecondArrayLength,
                    vec![
                        MessageArg::Int(others[0].len() as i64),
                        MessageArg::Int(first_len as i64),
                    ],
                ));
            }
        } else {
            let errors: Vec<SourceDiagnostic> = others
                .iter()
                .filter(differing)
                .map(|array| {
                    key_diag(
                        args.span,
                        MessageKey::ZipArrayLength,
                        vec![
                            MessageArg::Int(array.len() as i64),
                            MessageArg::Int(first_len as i64),
                        ],
                    )
                })
                .collect();
            if !errors.is_empty() {
                return Err(errors);
            }
        }
    }
    let len = arrays.iter().map(Vec::len).min().unwrap_or(0);
    Ok(Value::Array(
        (0..len)
            .map(|index| {
                Value::Array(arrays.iter().map(|array| array[index].clone()).collect())
            })
            .collect(),
    ))
}

pub(super) fn array_enumerate(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    if !args.items.is_empty() {
        return Err(vec![unexpected_arg_diag(args.span)]);
    }
    if let Some(name) = args.named.keys().find(|name| name.as_str() != "start") {
        return Err(vec![unexpected_named_diag(args.span, name.as_ref())]);
    }
    let start = match args.named.get("start") {
        None => 0,
        Some(Value::Int(value)) => *value,
        Some(other) => return Err(vec![found_diag(args.span, &["integer"], other)]),
    };
    arr.into_iter()
        .enumerate()
        .map(|(i, v)| {
            let index = start.checked_add_unsigned(i as u64).ok_or_else(|| {
                vec![key_diag(args.span, MessageKey::ArrayIndexTooLarge, vec![])]
            })?;
            Ok(Value::Array(vec![Value::Int(index), v]))
        })
        .collect::<SourceResult<Vec<_>>>()
        .map(Value::Array)
}

pub(super) fn array_chunks(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    for name in args.named.keys() {
        if name != "exact" {
            return Err(vec![unexpected_named_diag(args.span, name.as_ref())]);
        }
    }
    let exact = match args.named.get("exact") {
        None | Some(Value::Bool(false)) => false,
        Some(Value::Bool(true)) => true,
        Some(other) => return Err(vec![found_diag(args.span, &["boolean"], other)]),
    };
    let n = expect_one_int(args, "array.chunks()")?;
    if n <= 0 {
        return Err(key_diags(
            Span::detached(),
            MessageKey::NumberMustBePositive,
            vec![],
        ));
    }
    let n = n as usize;
    let chunks: Vec<Value> = arr
        .chunks(n)
        .filter(|chunk| !exact || chunk.len() == n)
        .map(|c| Value::Array(c.to_vec()))
        .collect();
    Ok(Value::Array(chunks))
}

pub(super) fn array_windows(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    let n = expect_one_int(args, "array.windows()")?;
    if n <= 0 {
        return Err(key_diags(
            Span::detached(),
            MessageKey::NumberMustBePositive,
            vec![],
        ));
    }
    let n = n as usize;
    let windows: Vec<Value> = arr.windows(n).map(|w| Value::Array(w.to_vec())).collect();
    Ok(Value::Array(windows))
}

pub(super) fn array_flatten(arr: Vec<Value>) -> Value {
    fn push_flat(value: Value, output: &mut Vec<Value>) {
        match value {
            Value::Array(inner) => {
                for value in inner {
                    push_flat(value, output);
                }
            }
            other => output.push(other),
        }
    }
    let mut result = Vec::new();
    for item in arr {
        push_flat(item, &mut result);
    }
    Value::Array(result)
}

/// **P843 (#60)** — `array.join(separator?, last:?, default:?)` — paridade
/// vanilla `Array::join` (foundations/array.rs:754-786), medida em
/// `temp/p843/join*.typ`: separador posicional opcional (default `none`);
/// `last:` separador alternativo antes do último elemento; `default:`
/// devolvido para array vazio (vazio sem default → `none`). A concatenação
/// usa a op `join` da linguagem (mesma de code blocks), incluindo o erro
/// `cannot join X with Y` para tipos incompatíveis.
pub(super) fn array_join(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    for key in args.named.keys() {
        if key.as_str() != "last" && key.as_str() != "default" {
            return Err(vec![unexpected_named_diag(args.span, key.as_str())]);
        }
    }
    if args.items.len() > 1 {
        return Err(vec![unexpected_arg_diag(args.span)]);
    }

    let span = args.span;
    let separator = args.items.into_iter().next().unwrap_or(Value::None);
    let default = args.named.get("default").cloned();
    let mut last = args.named.get("last").cloned();

    let len = arr.len();
    if len == 0 {
        return Ok(default.unwrap_or(Value::None));
    }

    let mut result = Value::None;
    for (i, value) in arr.into_iter().enumerate() {
        if i > 0 {
            let sep = if i + 1 == len && last.is_some() {
                last.take().unwrap()
            } else {
                separator.clone()
            };
            result = crate::compiler::eval::operators::join(result, sep)
                .map_err(|msg| message_diags(span, msg))?;
        }
        result = crate::compiler::eval::operators::join(result, value)
            .map_err(|msg| message_diags(span, msg))?;
    }
    Ok(result)
}

pub(super) fn array_intersperse(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    if !args.named.is_empty() || args.items.len() != 1 {
        return Err(arity_diags(args.span, args.items.len(), &["separator"]));
    }
    let separator = args.items[0].clone();
    let mut output = Vec::with_capacity(arr.len().saturating_mul(2).saturating_sub(1));
    for (index, value) in arr.into_iter().enumerate() {
        if index > 0 {
            output.push(separator.clone());
        }
        output.push(value);
    }
    Ok(Value::Array(output))
}

pub(super) fn array_split(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    if !args.named.is_empty() || args.items.len() != 1 {
        return Err(arity_diags(args.span, args.items.len(), &["at"]));
    }
    let separator = &args.items[0];
    let mut groups = Vec::new();
    let mut current = Vec::new();
    for value in arr {
        if values_eq(&value, separator) {
            groups.push(Value::Array(std::mem::take(&mut current)));
        } else {
            current.push(value);
        }
    }
    groups.push(Value::Array(current));
    Ok(Value::Array(groups))
}

pub(super) fn array_to_dict(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    ensure_no_args(&args)?;
    let mut output = IndexMap::with_hasher(FxBuildHasher);
    for entry in arr {
        match entry {
            Value::Array(pair) => match pair.as_slice() {
                [Value::Str(key), value] => {
                    output.insert(key.clone(), value.clone());
                }
                [key, _] => {
                    return Err(key_diags(
                        args.span,
                        MessageKey::ExpectedKeyStringFound,
                        vec![MessageArg::Type(vanilla_type_name(key).to_string())],
                    ))
                }
                _ => {
                    return Err(key_diags(
                        args.span,
                        MessageKey::ExpectedPairLength,
                        vec![MessageArg::Int(pair.len() as i64)],
                    ))
                }
            },
            other => {
                return Err(key_diags(
                    args.span,
                    MessageKey::ExpectedPairsFound,
                    vec![MessageArg::Type(vanilla_type_name(&other).to_string())],
                ))
            }
        }
    }
    Ok(Value::Dict(output))
}

#[cfg(test)]
mod script_evaluation_parity_tests {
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

    fn holds(expression: &str) {
        let (result, _) =
            crate::compiler::eval::eval_expression(&TestWorld::default(), expression);
        assert_eq!(
            result.unwrap_or_else(|errors| panic!("{expression}: {errors:?}")),
            Value::Bool(true),
            "{expression}"
        );
    }

    #[test]
    fn script_evaluation_enumerate_start() {
        holds(r#"("a", "b").enumerate(start: -7) == ((-7, "a"), (-6, "b"))"#);
        holds(r#"().enumerate(start: 5) == ()"#);
    }
}

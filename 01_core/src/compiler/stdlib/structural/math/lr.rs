//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/structural/math/lr.md
//! @prompt-hash 234f7353
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `math.lr` na camada stdlib.

use super::casts::{math_lr_content_value, math_lr_size_from_args};
use crate::compiler::eval::EvalContext;
use crate::compiler::stdlib::{missing_arg_diag, unexpected_arg_diag};
use crate::entities::args::{ArgOccurrence, Args};
use crate::entities::content::Content;
use crate::entities::file_id::FileId;
use crate::entities::func::Func;
use crate::entities::source_result::SourceResult;
use crate::entities::span::Span;
use crate::entities::value::Value;

/// Validação e construção compartilhada de `math.lr` e `lr(...)` bare.
pub(crate) fn math_lr_from_args(args: &Args) -> SourceResult<Content> {
    let (size, size_explicit) = math_lr_size_from_args(args)?;
    let mut body =
        Vec::with_capacity(args.items.len().saturating_mul(2).saturating_sub(1));
    for (index, value) in args.items.iter().enumerate() {
        if index > 0 {
            body.push(Content::text(","));
        }
        let content = math_lr_content_value(value, args.span)?;
        match content {
            Content::MathSequence(children) | Content::Sequence(children)
                if args.items.len() > 1 =>
            {
                body.extend(children.iter().cloned())
            }
            other => body.push(other),
        }
    }
    let body = match body.len() {
        0 => Content::Empty,
        1 => body.pop().unwrap(),
        _ => Content::MathSequence(body.into()),
    };
    Ok(Content::math_lr(body, size, size_explicit))
}

pub fn native_math_lr(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    math_lr_from_args(args).map(Value::Content)
}

/// The delimiter pairs a symbol calls as a left/right wrapper, as the language
/// lists them, with `⌈` and `⌊` for `ceil` and `floor`.
const LR_DELIMS: &[(char, char)] = &[
    ('⌈', '⌉'),
    ('⌊', '⌋'),
    ('(', ')'),
    ('⟮', '⟯'),
    ('⦇', '⦈'),
    ('⦅', '⦆'),
    ('⦓', '⦔'),
    ('⦕', '⦖'),
    ('{', '}'),
    ('⦃', '⦄'),
    ('[', ']'),
    ('⦍', '⦐'),
    ('⦏', '⦎'),
    ('⟦', '⟧'),
    ('⦋', '⦌'),
    ('❲', '❳'),
    ('⟬', '⟭'),
    ('⦗', '⦘'),
    ('⟅', '⟆'),
    ('⎰', '⎱'),
    ('⎱', '⎰'),
    ('⧘', '⧙'),
    ('⧚', '⧛'),
    ('⟨', '⟩'),
    ('⧼', '⧽'),
    ('⦑', '⦒'),
    ('⦉', '⦊'),
    ('⟪', '⟫'),
    ('⌜', '⌝'),
    ('⌞', '⌟'),
    ('|', '|'),
    ('‖', '‖'),
    ('⦀', '⦀'),
    ('⦙', '⦙'),
    ('⦚', '⦚'),
];

/// The left/right pair of a symbol that wraps its argument, if it does.
pub(crate) fn lr_symbol_pair(symbol: &str) -> Option<(char, char)> {
    let mut chars = symbol.chars();
    let left = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    LR_DELIMS.iter().copied().find(|(l, _)| *l == left)
}

/// Classify the pinned left/right symbol wrappers without calling them.
pub(crate) fn is_callable_lr_symbol(value: &str) -> bool {
    lr_symbol_pair(value).is_some()
}

/// The function a left/right wrapper symbol casts to: `ceil` and `floor` for
/// their opening brackets, an anonymous wrapper for the other pairs.
pub(in crate::compiler) fn symbol_lr_func(
    selected: &str,
    call_span: Span,
) -> Option<Func> {
    let (left, _) = lr_symbol_pair(selected)?;
    match left {
        '⌈' => return Some(Func::native("ceil", native_symbol_ceil)),
        '⌊' => return Some(Func::native("floor", native_symbol_floor)),
        _ => {}
    }
    let bound = Args::from_occurrences(
        call_span,
        vec![ArgOccurrence {
            name: None,
            value: Value::Str(left.to_string().into()),
            span: call_span,
            value_span: call_span,
        }],
    );
    Some(Func::native("(..) => ..", native_symbol_lr).with(bound))
}

fn native_symbol_ceil(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_in_pair(('⌈', '⌉'), args)
}

fn native_symbol_floor(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    wrap_in_pair(('⌊', '⌋'), args)
}

fn native_symbol_lr(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    let mut sequence = args.occurrence_sequence().into_iter();
    let pair = sequence.next().and_then(|occurrence| {
        if let Value::Str(left) = &occurrence.value {
            lr_symbol_pair(left)
        } else {
            None
        }
    });
    let Some(pair) = pair else {
        return Err(vec![missing_arg_diag(args.span, "body")]);
    };
    wrap_in_pair(pair, &Args::from_occurrences(args.span, sequence.collect()))
}

fn wrap_in_pair((left, right): (char, char), args: &Args) -> SourceResult<Value> {
    let (size, size_explicit) = math_lr_size_from_args(args)?;
    let body = match args.items.as_slice() {
        [value] => math_lr_content_value(value, args.span)?,
        [] => return Err(vec![missing_arg_diag(args.span, "body")]),
        [..] => return Err(vec![unexpected_arg_diag(args.span)]),
    };
    let content = if size_explicit {
        Content::math_lr(
            Content::MathSequence(
                vec![
                    Content::Symbol(left.to_string().into()),
                    body,
                    Content::Symbol(right.to_string().into()),
                ]
                .into(),
            ),
            size,
            true,
        )
    } else {
        Content::math_delimited(left, body, right)
    };
    Ok(Value::Content(content))
}

#[cfg(test)]
mod symbol_function_tests {
    use super::*;

    #[test]
    fn wrapper_symbols_cast_to_named_or_anonymous_functions() {
        assert_eq!(lr_symbol_pair("⟨"), Some(('⟨', '⟩')));
        assert_eq!(lr_symbol_pair("⎱"), Some(('⎱', '⎰')));
        assert_eq!(lr_symbol_pair("+"), None);
        assert_eq!(lr_symbol_pair("(("), None);
        for (symbol, name) in [("⌈", "ceil"), ("⌊", "floor"), ("⟨", "(..) => ..")] {
            let function = symbol_lr_func(symbol, Span::detached()).expect(symbol);
            assert_eq!(function.name(), Some(name));
        }
        assert!(symbol_lr_func("+", Span::detached()).is_none());
    }

    #[test]
    fn several_arguments_join_into_one_flat_sequence() {
        let atom = |text: &str| Content::MathText(text.into());
        let first = Content::MathSequence(vec![atom("|"), atom("1")].into());
        let second = Content::MathSequence(vec![atom("2"), atom("|")].into());
        let lr = math_lr_from_args(&Args::positional(vec![
            Value::Content(first.clone()),
            Value::Content(second),
        ]))
        .expect("lr");
        let Content::MathLr(elem) = lr else { panic!("lr expected: {lr:?}") };
        assert_eq!(
            elem.body,
            Content::MathSequence(
                vec![atom("|"), atom("1"), Content::text(","), atom("2"), atom("|")]
                    .into()
            )
        );
        let single =
            math_lr_from_args(&Args::positional(vec![Value::Content(first.clone())]))
                .expect("lr");
        let Content::MathLr(elem) = single else { panic!("lr expected: {single:?}") };
        assert_eq!(elem.body, first);
    }
}

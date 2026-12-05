//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/collections/array_aggregate.md
//! @prompt-hash b1ed6c90
//! @layer L1
//! @updated 2026-09-30
//!
//! Algoritmos de `collections::array_aggregate`.

use super::*;

pub(super) fn array_sum(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    let default = optional_default(&args)?;
    let mut values = arr.into_iter();
    let Some(mut acc) = values.next().or(default) else {
        return Err(vec![key_diag(args.span, MessageKey::SumOfEmptyArray, vec![])]);
    };
    for value in values {
        acc = match (acc, value) {
            (Value::Int(a), Value::Int(b)) => {
                Value::Int(a.checked_add(b).ok_or_else(|| {
                    key_diags(Span::detached(), MessageKey::ValueTooLarge, vec![])
                })?)
            }
            (acc, value) => crate::compiler::eval::operators::eval_binary_op(
                crate::entities::ast::expr::BinOp::Add,
                acc,
                value,
            )
            .map_err(|message| message_diags(Span::detached(), message))?,
        };
    }
    Ok(acc)
}

pub(super) fn array_product(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    let default = optional_default(&args)?;
    if arr.is_empty() {
        return default.ok_or_else(|| {
            vec![key_diag(args.span, MessageKey::ProductOfEmptyArray, vec![])]
        });
    }
    let mut product = Value::Int(1);
    for value in arr {
        product = crate::compiler::eval::operators::eval_binary_op(
            crate::entities::ast::expr::BinOp::Mul,
            product,
            value,
        )
        .map_err(|message| message_diags(args.span, message))?;
    }
    Ok(product)
}

pub(super) fn array_fold(
    arr: Vec<Value>,
    args: Args,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let given = args.items.len();
    let mut items = args.items.into_iter();
    let (Some(start), Some(reducer)) = (items.next(), items.next()) else {
        return Err(arity_diags(Span::detached(), given, &["init", "folder"]));
    };
    let reducer = match reducer {
        Value::Func(f) => f,
        other => return Err(found_diags(Span::detached(), &["function"], &other)),
    };
    let mut acc = start;
    for item in arr {
        acc = apply_func(
            reducer.clone(),
            Args::positional(vec![acc, item]),
            scopes,
            ctx,
            engine,
        )?;
    }
    Ok(acc)
}

pub(super) fn array_reduce(
    arr: Vec<Value>,
    args: Args,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let reducer = expect_one_func(args, "array.reduce()")?;
    let mut values = arr.into_iter();
    let Some(mut acc) = values.next() else {
        return Ok(Value::None);
    };
    for item in values {
        acc = apply_func(
            reducer.clone(),
            Args::positional(vec![acc, item]),
            scopes,
            ctx,
            engine,
        )?;
    }
    Ok(acc)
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
    fn script_evaluation_sum_adds_any_values() {
        holds(r#"(arguments(1, a: 2), arguments(3)).sum() == arguments(1, 3, a: 2)"#);
        holds(r#"("a", "b").sum() == "ab""#);
        holds(r#"().sum(default: 0) == 0 and (1, 2.5).sum() == 3.5"#);
    }
}

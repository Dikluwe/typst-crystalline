//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/collections/array_aggregate.md
//! @prompt-hash ccd3ddf2
//! @layer L1
//! @updated 2026-09-30
//!
//! Algoritmos de `collections::array_aggregate`.

use super::*;

pub(super) fn array_sum(arr: Vec<Value>, args: Args) -> SourceResult<Value> {
    let default = optional_default(&args)?;
    if arr.is_empty() {
        return default.ok_or_else(|| {
            vec![key_diag(args.span, MessageKey::SumOfEmptyArray, vec![])]
        });
    }
    let mut sum_int = 0i64;
    let mut sum_float = 0.0f64;
    let mut has_float = false;
    for v in arr {
        match v {
            Value::Int(i) => {
                if has_float {
                    sum_float += i as f64;
                } else {
                    sum_int = sum_int.checked_add(i).ok_or_else(|| {
                        key_diags(Span::detached(), MessageKey::ValueTooLarge, vec![])
                    })?;
                }
            }
            Value::Float(f) => {
                sum_float += f + sum_int as f64;
                sum_int = 0;
                has_float = true;
            }
            _ => {
                return Err(key_diags(
                    Span::detached(),
                    MessageKey::CannotAdd,
                    vec![
                        MessageArg::Type(
                            if has_float { "float" } else { "integer" }.to_string(),
                        ),
                        MessageArg::Type(vanilla_type_name(&v).to_string()),
                    ],
                ));
            }
        }
    }
    Ok(if has_float { Value::Float(sum_float) } else { Value::Int(sum_int) })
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
        .map_err(|message| external_diags(args.span, message))?;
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

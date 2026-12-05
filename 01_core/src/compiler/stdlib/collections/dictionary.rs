//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/collections/dictionary.md
//! @prompt-hash 308e7f7c
//! @layer L1
//! @updated 2026-09-30
//!
//! Algoritmos de `collections::dictionary`.

use super::*;

pub(crate) fn native_dictionary(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: crate::entities::file_id::FileId,
) -> SourceResult<Value> {
    let mut remaining = args.clone();
    let Some(value) = remaining.remove_positional(0) else {
        if remaining.named.contains_key("value") {
            return Err(key_diags(
                args.span,
                MessageKey::PositionalNamed,
                vec![MessageArg::Name("value".into())],
            ));
        }
        return Err(vec![missing_arg_diag(args.span, "value")]);
    };
    if let Some(arg) = remaining.occurrence_sequence().first() {
        let span = if arg.span.is_detached() { args.span } else { arg.span };
        return Err(match &arg.name {
            Some(name) => unexpected_named_diags(span, name),
            None => unexpected_arg_diags(span),
        });
    }
    match value {
        Value::Module(module) => Ok(Value::Dict(
            module
                .scope()
                .iter()
                .map(|(name, binding)| (EcoString::from(name), binding.value().clone()))
                .collect(),
        )),
        other => Err(found_diags(args.span, &["module"], &other)),
    }
}

pub(super) fn dict_keys(dict: IndexMap<EcoString, Value, FxBuildHasher>) -> Value {
    Value::Array(dict.into_keys().map(Value::Str).collect())
}

pub(super) fn dict_values(dict: IndexMap<EcoString, Value, FxBuildHasher>) -> Value {
    Value::Array(dict.into_values().collect())
}

pub(super) fn dict_pairs(dict: IndexMap<EcoString, Value, FxBuildHasher>) -> Value {
    Value::Array(
        dict.into_iter()
            .map(|(k, v)| Value::Array(vec![Value::Str(k), v]))
            .collect(),
    )
}

pub(super) fn dict_remove(
    mut dict: IndexMap<EcoString, Value, FxBuildHasher>,
    args: Args,
) -> SourceResult<Value> {
    if args.named.keys().any(|name| name.as_str() != "default") {
        return Err(vec![unexpected_arg_diag(args.span)]);
    }
    let default = args.named.get("default").cloned();
    let key = expect_one_str(args.clone(), "dict.remove()")?;
    dict.shift_remove(&key).or(default).ok_or_else(|| {
        key_diags(
            args.span,
            MessageKey::DictMissingKey,
            vec![MessageArg::Repr(crate::compiler::eval::repr::repr_value(&Value::Str(
                key.clone(),
            )))],
        )
    })
}

pub(super) fn dict_update(
    mut dict: IndexMap<EcoString, Value, FxBuildHasher>,
    args: Args,
) -> SourceResult<Value> {
    let other = expect_one_dict(args, "dict.update()")?;
    dict.extend(other);
    Ok(Value::Dict(dict))
}

/// `dict.at(key, default: value)` — P491.
/// Retorna o valor associado a `key` ou `default` se a chave não existir.
pub(super) fn dict_at(
    dict: IndexMap<EcoString, Value, FxBuildHasher>,
    args: Args,
) -> SourceResult<Value> {
    // Validar named args antes de consumir `args`.
    if let Some(bad) = args.named.keys().find(|k| k.as_str() != "default") {
        return Err(unexpected_named_diags(Span::detached(), bad));
    }
    let default = args.named.get("default").cloned();
    let key = expect_one_str(args, "dict.at()")?;
    match dict.get(&key) {
        Some(value) => Ok(value.clone()),
        None => match default {
            Some(value) => Ok(value),
            None => Err(key_diags(
                Span::detached(),
                MessageKey::DictMissingKeyNoDefault,
                vec![MessageArg::Repr(crate::compiler::eval::repr::repr_value(
                    &Value::Str(key.clone()),
                ))],
            )),
        },
    }
}

pub(super) fn dict_insert(
    mut dict: IndexMap<EcoString, Value, FxBuildHasher>,
    args: Args,
) -> SourceResult<Value> {
    let (key, value) = expect_str_value(args, "dict.insert()")?;
    dict.insert(key, value);
    Ok(Value::Dict(dict))
}

pub(super) fn dict_len(dict: IndexMap<EcoString, Value, FxBuildHasher>) -> Value {
    Value::Int(dict.len() as i64)
}

/// `dict.map(v => ...)` — aplica função a cada valor e preserva a chave.
pub(super) fn dict_map(
    dict: IndexMap<EcoString, Value, FxBuildHasher>,
    args: Args,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let func = expect_one_func(args, "dict.map()")?;
    let mut result = IndexMap::with_capacity_and_hasher(dict.len(), FxBuildHasher);
    for (key, value) in dict {
        let mapped =
            apply_func(func.clone(), Args::positional(vec![value]), scopes, ctx, engine)?;
        result.insert(key, mapped);
    }
    Ok(Value::Dict(result))
}

/// `dict.filter(v => bool)` — mantém pares cujo valor satisfaz o predicado.
pub(super) fn dict_filter(
    dict: IndexMap<EcoString, Value, FxBuildHasher>,
    args: Args,
    scopes: &mut Scopes<'_>,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    let func = expect_one_func(args, "dict.filter()")?;
    let mut result = IndexMap::with_capacity_and_hasher(dict.len(), FxBuildHasher);
    for (key, value) in dict {
        let keep = apply_func(
            func.clone(),
            Args::positional(vec![value.clone()]),
            scopes,
            ctx,
            engine,
        )?;
        match keep {
            Value::Bool(true) => {
                result.insert(key, value);
            }
            Value::Bool(false) => {}
            other => {
                return Err(vec![found_diag(Span::detached(), &["boolean"], &other)])
            }
        }
    }
    Ok(Value::Dict(result))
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
    fn script_evaluation_dictionary_from_module() {
        holds(r#"type(dictionary(sys).at("version")) == version"#);
        holds(r#"dictionary(calc).at("abs") == calc.abs"#);
        holds(r#"(calc,).map(dictionary).len() == 1"#);
    }
}

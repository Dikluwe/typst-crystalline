//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/semantic.md
//! @prompt-hash ed829daf
//! @layer L2
//! @updated 2026-12-03
//!
//! The semantic value projection of eval and query results (ADR-0109 atomization of `shell/cli.md`).

use typst_core::entities::value::Value;

mod content;

use content::{content_semantic_func_name, content_to_semantic};

#[derive(Clone)]
pub(super) enum SemanticValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Array(Vec<SemanticValue>),
    Object(Vec<(String, SemanticValue)>),
}

pub(super) fn semantic_field<'a>(
    value: &'a SemanticValue,
    field: &str,
) -> Option<&'a SemanticValue> {
    let SemanticValue::Object(fields) = value else { return None };
    fields.iter().find(|(name, _)| name == field).map(|(_, value)| value)
}

fn paint_to_semantic(paint: &typst_core::entities::paint::Paint) -> SemanticValue {
    use std::sync::Arc;
    use typst_core::entities::paint::Paint;
    match paint {
        Paint::Solid(color) => value_to_semantic(&Value::Color(color.clone())),
        Paint::Gradient(gradient) => {
            value_to_semantic(&Value::Gradient(gradient.clone()))
        }
        Paint::Tiling(tiling) => {
            value_to_semantic(&Value::Tiling(Arc::new(tiling.clone())))
        }
    }
}

fn shape_dimension_to_semantic(value: &Value) -> SemanticValue {
    use typst_core::entities::rel::Rel;

    match value {
        Value::Length(length) => {
            value_to_semantic(&Value::Relative(Rel { rel: 0.0, abs: *length }))
        }
        _ => value_to_semantic(value),
    }
}

pub(super) fn value_to_semantic(value: &Value) -> SemanticValue {
    match value {
        Value::None => SemanticValue::Null,
        Value::Bool(v) => SemanticValue::Bool(*v),
        Value::Int(v) => SemanticValue::Int(*v),
        Value::Float(v) => SemanticValue::Float(*v),
        Value::Str(v) => SemanticValue::String(v.to_string()),
        Value::Bytes(v) => {
            SemanticValue::String(format!("bytes({})", v.as_slice().len()))
        }
        Value::Symbol(v) => SemanticValue::String(v.value.to_string()),
        Value::Content(content) => content_to_semantic(content),
        Value::LocatedContent(content, _) => match content.fields() {
            Some(fields) => {
                let mut entries = vec![(
                    "func".to_string(),
                    SemanticValue::String(
                        content_semantic_func_name(content.content()).to_string(),
                    ),
                )];
                entries.extend(
                    fields
                        .iter()
                        .map(|(key, value)| (key.to_string(), value_to_semantic(value))),
                );
                SemanticValue::Object(entries)
            }
            None => content_to_semantic(content.content()),
        },
        Value::Array(values) => {
            SemanticValue::Array(values.iter().map(value_to_semantic).collect())
        }
        Value::Dict(values) => SemanticValue::Object(
            values
                .iter()
                .map(|(key, value)| (key.to_string(), value_to_semantic(value)))
                .collect(),
        ),
        other => SemanticValue::String(
            typst_core::compiler::eval::repr_value_for_serialization(other),
        ),
    }
}

/// The type name as the language shows it: the short names `int`, `str` and
/// `bool` are `integer`, `string` and `boolean` in the vanilla's messages.
pub(super) fn eval_type_name(value: &Value) -> &'static str {
    match value.type_name() {
        "int" => "integer",
        "str" => "string",
        "bool" => "boolean",
        other => other,
    }
}

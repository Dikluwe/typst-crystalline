//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/font_dict.md
//! @prompt-hash a7101dd3
//! @layer L1
//! @updated 2026-08-12
//!
//! Parsing do argumento `text.font`: formatos named fields (vanilla) e legacy
//! (cristalino). Extraído de `compiler/eval/rules.rs` no Passo 1011 conforme
//! ADR-0109 (atomização — forma B, free function no arquivo da unidade).

use ecow::EcoString;
use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;

use crate::compiler::eval::{eval_expr, EvalContext};
use crate::compiler::scopes::Scopes;
use crate::compiler::stdlib::{
    expected_diag, found_diags, key_diags, unexpected_key_diag,
};
use crate::entities::ast::expr::{Dict, DictItem, Expr};
use crate::entities::engine::Engine;
use crate::entities::source_result::{MessageKey, SourceResult};
use crate::entities::span::Span;
use crate::entities::value::Value;

/// P414: parsing do dict `text.font` no formato named fields vanilla.
///
/// Campos suportados: `family` (Str|Regex), `variant` (Str),
/// `weight` (Int|Str), `style` (Str), `fallback` (Bool, default true).
/// `stretch` e outros campos são rejeitados.
pub(crate) fn parse_font_dict_named_fields<'a>(
    dict_node: Dict<'a>,
    span: Span,
    scopes: &mut Scopes,
    ctx: &mut EvalContext,
    engine: &mut Engine,
) -> SourceResult<Vec<Value>> {
    use crate::entities::value::Value;

    let mut family: Option<Value> = None;
    let mut variant: Option<EcoString> = None;
    let mut weight: Option<EcoString> = None;
    let mut style: Option<EcoString> = None;
    let mut fallback = true;

    for item in dict_node.items() {
        let named = match item {
            DictItem::Named(n) => n,
            _ => {
                return Err(key_diags(span, MessageKey::FontDictFieldsNamed, vec![]));
            }
        };

        let field = named.name().as_str();
        let value = eval_expr(named.expr(), scopes, ctx, engine)?;

        match field {
            "family" => {
                if !matches!(value, Value::Str(_) | Value::Regex(_)) {
                    return Err(found_diags(span, &["string", "regex"], &value));
                }
                family = Some(value);
            }
            "variant" => match value {
                Value::Str(s) => variant = Some(s),
                other => {
                    return Err(found_diags(span, &["string"], &other));
                }
            },
            "weight" => {
                let s = match value {
                    Value::Int(n) => EcoString::from(n.to_string()),
                    Value::Str(s) => s,
                    other => {
                        return Err(found_diags(span, &["integer", "string"], &other));
                    }
                };
                weight = Some(s);
            }
            "style" => match value {
                Value::Str(s) => style = Some(s),
                other => {
                    return Err(found_diags(span, &["string"], &other));
                }
            },
            "fallback" => match value {
                Value::Bool(b) => fallback = b,
                other => {
                    return Err(found_diags(span, &["boolean"], &other));
                }
            },
            other => {
                return Err(vec![unexpected_key_diag(
                    span,
                    other,
                    &["family", "variant", "weight", "style", "fallback"],
                )]);
            }
        }
    }

    let family = family
        .ok_or_else(|| key_diags(span, MessageKey::FontDictFamilyMissing, vec![]))?;

    if !fallback {
        // `fallback: false` semanticamente força fonte única. Como a forma
        // named fields gera um único item, a verificação é documental; o
        // layout respeita a lista resultante.
    }

    let mut entry: IndexMap<EcoString, Value, FxBuildHasher> = IndexMap::default();
    entry.insert(EcoString::from("name"), family);
    entry.insert(EcoString::from("variants"), Value::Array(vec![]));
    if let Some(v) = variant {
        entry.insert(EcoString::from("variant"), Value::Str(v));
    }
    if let Some(w) = weight {
        entry.insert(EcoString::from("weight"), Value::Str(w));
    }
    if let Some(s) = style {
        entry.insert(EcoString::from("style"), Value::Str(s));
    }

    Ok(vec![Value::Dict(entry)])
}

/// P407: parsing do dict `text.font` no formato legado cristalino.
///
/// Chaves são nomes de família (string literal, identificador ou regex);
/// valores são variant names (string ou array de strings).
pub(crate) fn parse_font_dict_legacy<'a>(
    dict_node: Dict<'a>,
    span: Span,
    scopes: &mut Scopes,
    ctx: &mut EvalContext,
    engine: &mut Engine,
) -> SourceResult<Vec<Value>> {
    let mut items = Vec::new();
    for dict_item in dict_node.items() {
        let (name_val, variants_val) = match dict_item {
            DictItem::Keyed(keyed) => {
                let key_expr = keyed.key();
                let name_val = match key_expr {
                    Expr::Str(node) => Value::Str(EcoString::from(node.get()?)),
                    Expr::FuncCall(call) => {
                        // regex("...") avalia para Value::Regex.
                        match eval_expr(Expr::FuncCall(call), scopes, ctx, engine)? {
                            Value::Regex(re) => Value::Regex(re),
                            other => {
                                return Err(found_diags(
                                    span,
                                    &["string", "regex"],
                                    &other,
                                ));
                            }
                        }
                    }
                    _other => {
                        return Err(vec![expected_diag(span, &["string", "regex"])]);
                    }
                };
                let value = eval_expr(keyed.expr(), scopes, ctx, engine)?;
                let variants = variants_from_value(value, span)?;
                (name_val, variants)
            }
            DictItem::Named(named_item) => {
                // Identificador como key: "Name": value é syntax sugar
                // para string literal lowercased.
                let name = named_item.name().as_str();
                let name_val = Value::Str(EcoString::from(name));
                let value = eval_expr(named_item.expr(), scopes, ctx, engine)?;
                let variants = variants_from_value(value, span)?;
                (name_val, variants)
            }
            DictItem::Spread(_) => {
                return Err(key_diags(
                    span,
                    MessageKey::FontDictSpreadUnsupported,
                    vec![],
                ));
            }
        };
        let mut entry: IndexMap<EcoString, Value, FxBuildHasher> = IndexMap::default();
        entry.insert(EcoString::from("name"), name_val);
        entry.insert(EcoString::from("variants"), Value::Array(variants_val));
        items.push(Value::Dict(entry));
    }
    if items.is_empty() {
        return Err(key_diags(span, MessageKey::FontFallbackEmpty, vec![]));
    }
    Ok(items)
}

/// Helper partilhado entre os dois parsers de dict de fonte.
pub(crate) fn variants_from_value(value: Value, span: Span) -> SourceResult<Vec<Value>> {
    match value {
        Value::Str(s) => Ok(vec![Value::Str(s)]),
        Value::Array(arr) => {
            let mut vs = Vec::with_capacity(arr.len());
            for v in arr.iter() {
                if let Value::Str(s) = v {
                    vs.push(Value::Str(s.clone()));
                } else {
                    return Err(vec![expected_diag(span, &["string"])]);
                }
            }
            Ok(vs)
        }
        other => Err(found_diags(span, &["string", "array"], &other)),
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/html/elem.md
//! @prompt-hash 40e7c4e2
//! @layer L1
//! @updated 2026-09-30

use super::*;

pub fn native_html_elem(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if let Some((name, _)) = args.named.iter().find(|(name, _)| name.as_str() != "attrs")
    {
        return Err(unexpected_named_diags(args.span, name));
    }
    let (tag, body) = match args.items.as_slice() {
        [Value::Str(tag)] => (tag.clone(), None),
        [Value::Str(tag), Value::Content(body)] => (tag.clone(), Some(body.clone())),
        [Value::Str(_), other] => {
            return Err(found_diags(args.span, &["content"], other))
        }
        [other, ..] => {
            return Err(found_diags(args.span, &["string"], other))
        }
        [] => {
            return Err(missing_arg_diags(args.span, "tag"))
        }
    };
    validate_name(&tag, "tag", args.span)?;

    let attrs = match args.named.get("attrs") {
        None => None,
        Some(Value::Dict(dict)) => {
            let mut attrs = HtmlAttrs::default();
            for (name, value) in dict {
                validate_name(name, "attribute", args.span)?;
                let Value::Str(value) = value else {
                    return Err(found_diags(args.span, &["string"], value));
                };
                attrs.insert(name.clone(), value.clone());
            }
            Some(attrs)
        }
        Some(other) => {
            return Err(found_diags(args.span, &["dictionary"], other))
        }
    };

    Ok(Value::Content(Content::HtmlElem(Arc::new(HtmlElem::new(
        tag,
        attrs,
        body.map_or(HtmlBody::Unset, |body| HtmlBody::Content(Box::new(body))),
    )))))
}

pub(super) fn validate_name(
    name: &EcoString,
    kind: &str,
    span: Span,
) -> SourceResult<()> {
    if name.is_empty() {
        let key = if kind == "tag" {
            MessageKey::TagNameEmpty
        } else {
            MessageKey::AttributeNameEmpty
        };
        return Err(key_diags(span, key, vec![]));
    }
    if let Some(ch) = name.chars().find(|ch| {
        ch.is_ascii_whitespace() || matches!(ch, '"' | '\'' | '>' | '/' | '=' | '<')
    }) {
        let key = if kind == "tag" {
            MessageKey::CharInvalidInTagName
        } else {
            MessageKey::CharInvalidInAttributeName
        };
        return Err(key_diags(span, key, vec![MessageArg::Repr(format!("{ch:?}"))]));
    }
    Ok(())
}

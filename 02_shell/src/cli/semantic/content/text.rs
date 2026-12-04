//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/semantic/content/text.md
//! @prompt-hash 6a62d89b
//! @layer L2
//! @updated 2026-12-03
//!
//! The inline text families of the content projection (ADR-0109 atomization of `shell/cli/semantic/content.md`).

use typst_core::entities::content::Content;
use typst_core::entities::elements::smartquote::SmartQuoteElem;

use super::{content_to_semantic, value_to_semantic, Fields, SemanticValue};

pub(super) fn text(text: &str, fields: &mut Fields) {
    fields.push(("text".into(), SemanticValue::String(text.to_string())))
}

pub(super) fn body(body: &Content, fields: &mut Fields) {
    fields.push(("body".into(), content_to_semantic(body)))
}

pub(super) fn raw(content: &Content, fields: &mut Fields) {
    for name in ["text", "block", "lang"] {
        if let Some(value) = content.get_field(name) {
            fields.push((name.into(), value_to_semantic(&value)));
        }
    }
}

pub(super) fn smart_quote(content: &Content, e: &SmartQuoteElem, fields: &mut Fields) {
    for (name, present) in [
        ("double", e.double.is_some()),
        ("enabled", e.enabled.is_some()),
        ("alternative", e.alternative.is_some()),
        ("quotes", e.quotes.is_some()),
    ] {
        if present {
            fields.push((
                name.into(),
                value_to_semantic(
                    &content.get_field(name).expect("known quote field"),
                ),
            ));
        }
    }
}

#[cfg(test)]
mod smartquote_public_name_tests {
    use typst_core::entities::value::Value;
    use crate::cli::{EvalFormat, serialize_eval};
    #[test]
    fn smartquote_public_name_is_canonical() {
        let value =
            Value::Content(typst_core::entities::content::Content::smartquote(false));
        let encoded = serialize_eval(&value, EvalFormat::Json, false).unwrap();
        let json: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(json["func"], "smartquote");
    }
}

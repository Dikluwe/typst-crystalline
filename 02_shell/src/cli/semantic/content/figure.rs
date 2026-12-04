//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/semantic/content/figure.md
//! @prompt-hash a0af7667
//! @layer L2
//! @updated 2026-12-03
//!
//! The figure, caption and outline entry families of the content projection (ADR-0109 atomization of `shell/cli/semantic/content.md`).

use typst_core::entities::content::Content;
use typst_core::entities::elements::figure::FigureElem;
use typst_core::entities::elements::outline_entry::OutlineEntryElem;
use typst_core::entities::value::Value;

use super::{content_to_semantic, value_to_semantic, Fields, SemanticValue};

pub(super) fn caption(content: &Content, fields: &mut Fields) {
    for name in ["position", "separator", "body"] {
        if let Some(value) = content.get_field(name) {
            fields.push((name.into(), value_to_semantic(&value)));
        }
    }
}

pub(super) fn outline_entry(entry: &OutlineEntryElem, fields: &mut Fields) {
    fields.push(("level".into(), SemanticValue::Int(entry.level as i64)));
    fields.push(("element".into(), content_to_semantic(&entry.element)));
    fields.push((
        "fill".into(),
        entry
            .fill
            .as_ref()
            .map(content_to_semantic)
            .unwrap_or(SemanticValue::Null),
    ));
}

pub(super) fn figure(content: &Content, figure: &FigureElem, fields: &mut Fields) {
    fields.push(("body".into(), content_to_semantic(&figure.body)));
    fields.push(("alt".into(), SemanticValue::Null));
    fields.push(("placement".into(), SemanticValue::Null));
    fields.push(("scope".into(), SemanticValue::String("column".into())));
    let kind = content.get_field("kind");
    let supplement = content.get_field("supplement");
    let counter = match &kind {
        Some(value @ (Value::Func(_) | Value::Str(_))) => Some(format!(
            "counter(figure.where(kind: {}))",
            typst_core::compiler::eval::repr_value_for_serialization(value)
        )),
        _ => None,
    };
    fields.push((
        "caption".into(),
        figure
            .caption
            .as_ref()
            .map(|caption| {
                figure_caption_to_semantic(
                    caption,
                    kind.as_ref(),
                    supplement.as_ref(),
                    counter.as_deref(),
                )
            })
            .unwrap_or(SemanticValue::Null),
    ));
    if let Some(value) = kind {
        fields.push(("kind".into(), value_to_semantic(&value)));
    }
    if let Some(value) = supplement {
        fields.push(("supplement".into(), value_to_semantic(&value)));
    }
    fields.push(("numbering".into(), SemanticValue::String("1".into())));
    fields.push(("gap".into(), SemanticValue::String("0.65em".into())));
    fields.push(("outlined".into(), SemanticValue::Bool(true)));
    if let Some(counter) = counter {
        fields.push(("counter".into(), SemanticValue::String(counter)));
    }
}

fn figure_caption_to_semantic(
    body: &Content,
    kind: Option<&Value>,
    supplement: Option<&Value>,
    counter: Option<&str>,
) -> SemanticValue {
    let mut fields = vec![
        ("func".into(), SemanticValue::String("caption".into())),
        (
            "separator".into(),
            content_to_semantic(&Content::text(": ")),
        ),
        ("body".into(), content_to_semantic(body)),
    ];
    if let Some(value) = kind {
        fields.push(("kind".into(), value_to_semantic(value)));
    }
    if let Some(value) = supplement {
        fields.push(("supplement".into(), value_to_semantic(value)));
    }
    fields.push(("numbering".into(), SemanticValue::String("1".into())));
    if let Some(counter) = counter {
        fields.push(("counter".into(), SemanticValue::String(counter.into())));
    }
    SemanticValue::Object(fields)
}

#[cfg(test)]
mod v16_walk_entry_serialization_tests {
    use super::*;
    use crate::cli::{EvalFormat, QueryFormat, serialize_eval, serialize_query, serialize_query_with_format};
    use std::sync::Arc;
    use typst_core::entities::{
        content::{Content, LocatedContent, SourceContent},
        file_id::FileId,
        locator::Locator,
        span::Span,
        value::IntrospectedContent,
    };

    fn entry() -> Content {
        Content::outline_entry(
            2,
            Content::heading(2, Content::strong(Content::text("semantic"))),
            None,
        )
    }
    fn located_value() -> Value {
        Value::LocatedContent(
            IntrospectedContent::new(Content::label_auto("direct", entry()), None),
            Locator::new().next(),
        )
    }

    #[test]
    fn v16_walk_cli_entry_fields_survive_legacy_wrappers() {
        let sourced = Content::Source(Arc::new(SourceContent {
            body: entry(),
            span: Span::from_range(
                FileId::from_raw(std::num::NonZeroU16::new(1).unwrap()),
                2..5,
            ),
        }));
        let located = Content::Located(Arc::new(LocatedContent {
            location: Locator::new().next(),
            body: sourced,
        }));
        for content in [entry(), located, Content::label_auto("direct", entry())] {
            let bytes = serialize_eval(&Value::Content(content), EvalFormat::Json, false)
                .unwrap();
            let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(json["func"], "entry");
            assert_eq!(json["level"], 2);
            assert_eq!(json["element"]["func"], "heading");
            assert_eq!(json["element"]["body"]["func"], "strong");
            assert_eq!(json["element"]["body"]["body"]["text"], "semantic");
            assert!(json.get("fill").is_some());
            assert!(json["fill"].is_null());
        }
    }

    #[test]
    fn v16_walk_cli_entry_query_field_none_snapshot_keeps_json_yaml_and_one() {
        let value = located_value();
        for (format, expected) in
            [(QueryFormat::Json, "[2]\n"), (QueryFormat::Yaml, "- 2\n")]
        {
            let bytes = serialize_query_with_format(
                std::slice::from_ref(&value),
                Some("level"),
                false,
                false,
                format,
            )
            .unwrap();
            assert_eq!(String::from_utf8(bytes).unwrap(), expected);
            let bytes = serialize_query_with_format(
                std::slice::from_ref(&value),
                Some("level"),
                true,
                false,
                format,
            )
            .unwrap();
            assert_eq!(String::from_utf8(bytes).unwrap(), "2\n");
        }
    }

    #[test]
    fn v16_walk_cli_entry_present_snapshots_remain_authoritative() {
        let location = Locator::new().next();
        let empty = Value::LocatedContent(
            IntrospectedContent::new(entry(), Some(Default::default())),
            location,
        );
        assert_eq!(
            serialize_query(&[empty], Some("level"), false, false).unwrap(),
            b"[]\n"
        );
        let value = Value::LocatedContent(
            IntrospectedContent::new(
                entry(),
                Some([("level".into(), Value::Int(7))].into_iter().collect()),
            ),
            location,
        );
        assert_eq!(
            serialize_query(&[value], Some("level"), false, false).unwrap(),
            b"[7]\n"
        );
    }
}

#[cfg(test)]
mod caption_shape_tests {
    use super::*;
    use crate::cli::{EvalFormat, serialize_eval};
    #[test]
    fn caption_shape_cli_json_uses_public_name_and_known_payload() {
        use typst_core::entities::content::Content;
        use typst_core::entities::elements::figure_caption::CaptionPosition;
        let value = Value::Content(Content::figure_caption(
            Content::text("C"),
            Some(CaptionPosition::Top),
            Some(Content::text("S")),
        ));
        let encoded = serialize_eval(&value, EvalFormat::Json, false).unwrap();
        let actual: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(
            actual,
            serde_json::json!({"func":"caption","position":"top","separator":{"func":"text","text":"S"},"body":{"func":"text","text":"C"}})
        );
    }
}

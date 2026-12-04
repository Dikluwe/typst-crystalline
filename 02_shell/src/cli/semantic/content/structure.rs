//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/semantic/content/structure.md
//! @prompt-hash b4bbad3d
//! @layer L2
//! @updated 2026-12-03
//!
//! The structural and layout families of the content projection (ADR-0109 atomization of `shell/cli/semantic/content.md`).

use typst_core::compiler::lang::heading_supplement_for_lang;
use typst_core::entities::content::{Content, StyledContent};
use typst_core::entities::elements::heading::HeadingElem;
use typst_core::entities::elements::metadata::MetadataElem;
use typst_core::entities::elements::quote::QuoteElem;
use typst_core::entities::elements::shape::ShapeElem;
use typst_core::entities::value::Value;

use super::super::{paint_to_semantic, shape_dimension_to_semantic};
use super::{content_to_semantic, value_to_semantic, Fields, SemanticValue};

pub(super) fn children(children: &[Content], fields: &mut Fields) {
    fields.push((
        "children".into(),
        SemanticValue::Array(children.iter().map(content_to_semantic).collect()),
    ))
}

pub(super) fn body(body: &Content, fields: &mut Fields) {
    fields.push(("body".into(), content_to_semantic(body)))
}

pub(super) fn heading(heading: &HeadingElem, fields: &mut Fields) {
    fields.extend([
        ("level".into(), SemanticValue::Int(heading.level as i64)),
        ("depth".into(), SemanticValue::Int(heading.level as i64)),
        ("offset".into(), SemanticValue::Int(0)),
        ("numbering".into(), SemanticValue::Null),
        (
            "supplement".into(),
            content_to_semantic(&Content::text(heading_supplement_for_lang(None))),
        ),
        ("outlined".into(), SemanticValue::Bool(heading.outlined)),
        (
            "bookmarked".into(),
            heading
                .bookmarked
                .map(SemanticValue::Bool)
                .unwrap_or_else(|| SemanticValue::String("auto".into())),
        ),
        ("hanging-indent".into(), SemanticValue::String("auto".into())),
        ("body".into(), content_to_semantic(&heading.body)),
    ]);
}

pub(super) fn shape(shape: &ShapeElem, fields: &mut Fields) {
    fields.extend([
        (
            "width".into(),
            shape
                .width
                .as_deref()
                .map(shape_dimension_to_semantic)
                .unwrap_or_else(|| SemanticValue::String("auto".into())),
        ),
        (
            "height".into(),
            shape
                .height
                .as_deref()
                .map(shape_dimension_to_semantic)
                .unwrap_or_else(|| SemanticValue::String("auto".into())),
        ),
        (
            "fill".into(),
            shape
                .fill
                .as_ref()
                .map(paint_to_semantic)
                .unwrap_or(SemanticValue::Null),
        ),
    ]);
    if let Some(stroke) = &shape.stroke {
        fields.push((
            "stroke".into(),
            value_to_semantic(&Value::from(stroke.clone())),
        ));
    }
}

pub(super) fn metadata(metadata: &MetadataElem, fields: &mut Fields) {
    fields.push(("value".into(), value_to_semantic(metadata.value.as_ref())))
}

pub(super) fn styled(styled: &StyledContent, fields: &mut Fields) {
    fields.push(("child".into(), content_to_semantic(&styled.body)));
    fields.push(("styles".into(), SemanticValue::String("styles(..)".into())))
}

/// The residual body-probe class: only the optional public `body` getter.
pub(super) fn body_probe(content: &Content, fields: &mut Fields) {
    if let Some(body) = content.get_field("body") {
        fields.push(("body".into(), value_to_semantic(&body)));
    }
}

pub(super) fn quote(quote: &QuoteElem, fields: &mut Fields) {
    fields.push(("block".into(), SemanticValue::Bool(quote.block)));
    fields.push(("quotes".into(), SemanticValue::Bool(quote.quotes)));
    fields.push(("body".into(), content_to_semantic(&quote.body)));
    fields.push((
        "attribution".into(),
        quote
            .attribution
            .as_ref()
            .map(content_to_semantic)
            .unwrap_or(SemanticValue::Null),
    ));
}

/// Locatable elements parity (2026-12-04): the public fields a query returns
/// for elements that became locatable, read through their getters.
pub(super) fn declared(content: &Content, names: &[&str], fields: &mut Fields) {
    for name in names {
        if let Some(value) = content.get_field(name) {
            fields.push(((*name).into(), value_to_semantic(&value)));
        }
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/semantic/content.md
//! @prompt-hash 29a617bb
//! @layer L2
//! @updated 2026-12-03
//!
//! The content projection of the semantic value (ADR-0109 atomization of `shell/cli.md`).
//! The exhaustive dispatch lives here; the per-family field projections live in the
//! child units declared below.

mod figure;
mod math;
mod structure;
mod table;
mod text;

#[cfg(test)]
use typst_core::entities::value::Value;

use super::{value_to_semantic, SemanticValue};

type Fields = Vec<(String, SemanticValue)>;

pub(super) fn content_to_semantic(
    content: &typst_core::entities::content::Content,
) -> SemanticValue {
    use typst_core::entities::content::Content;
    match content {
        Content::Source(r) => return content_to_semantic(&r.body),
        Content::ShowRecipe(r) => return content_to_semantic(&r.body),
        Content::Located(r) => return content_to_semantic(&r.body),
        Content::Realized(r) => return content_to_semantic(&r.visual),
        Content::Empty
        | Content::Text(..)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Sequence(..)
        | Content::HtmlElem(..)
        | Content::HtmlFrame(..)
        | Content::Par { .. }
        | Content::Heading(..)
        | Content::Title(..)
        | Content::Strong(..)
        | Content::Emph(..)
        | Content::Raw(..)
        | Content::ListItem(..)
        | Content::EnumItem(..)
        | Content::Link(..)
        | Content::Equation(..)
        | Content::MathSequence(..)
        | Content::Symbol(..)
        | Content::MathIdent(..)
        | Content::MathText(..)
        | Content::MathFrac(..)
        | Content::MathAttach(..)
        | Content::MathPrimes(..)
        | Content::MathRoot(..)
        | Content::MathStretch(..)
        | Content::MathDelimited(..)
        | Content::MathLr(..)
        | Content::MathMid(..)
        | Content::MathOverbrace(..)
        | Content::MathUnderbrace(..)
        | Content::MathUnderbracket(..)
        | Content::MathUnderparen(..)
        | Content::MathUndershell(..)
        | Content::MathOverbracket(..)
        | Content::MathOverparen(..)
        | Content::MathOvershell(..)
        | Content::MathAlignPoint(..)
        | Content::Linebreak(..)
        | Content::MathMatrix(..)
        | Content::MathCases(..)
        | Content::MathAccent(..)
        | Content::MathCancel(..)
        | Content::MathUnderline(..)
        | Content::MathOverline(..)
        | Content::MathVec(..)
        | Content::MathClassOverride(..)
        | Content::MathLimitsOverride(..)
        | Content::MathUnderover(..)
        | Content::MathOp(..)
        | Content::MathStyled(..)
        | Content::Label(..)
        | Content::Ref(..)
        | Content::CounterDisplay(..)
        | Content::CounterUpdate(..)
        | Content::Outline(..)
        | Content::OutlineEntry(..)
        | Content::Figure(..)
        | Content::FigureCaption(..)
        | Content::Image(..)
        | Content::Shape(..)
        | Content::Curve(..)
        | Content::Transform(..)
        | Content::Grid(..)
        | Content::GridHeader(..)
        | Content::GridFooter(..)
        | Content::GridCell(..)
        | Content::SetPage(..)
        | Content::PageRun(..)
        | Content::Align(..)
        | Content::Place(..)
        | Content::Flush(..)
        | Content::Styled(..)
        | Content::Divider(..)
        | Content::Terms(..)
        | Content::TermItem(..)
        | Content::Quote(..)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::SmartQuote(..)
        | Content::PdfAttach(..)
        | Content::PdfArtifact(..)
        | Content::Underline(..)
        | Content::Strike(..)
        | Content::Overline(..)
        | Content::SmallCaps { .. }
        | Content::Pad(..)
        | Content::Hide(..)
        | Content::HSpace(..)
        | Content::VSpace(..)
        | Content::Pagebreak(..)
        | Content::Colbreak(..)
        | Content::Stack(..)
        | Content::Boxed(..)
        | Content::Block(..)
        | Content::TableCell(..)
        | Content::Bibliography(..)
        | Content::Cite(..)
        | Content::Footnote(..)
        | Content::FootnoteEntry(..)
        | Content::TableHeader(..)
        | Content::TableFooter(..)
        | Content::GridHLine(..)
        | Content::GridVLine(..)
        | Content::TableHLine(..)
        | Content::TableVLine(..)
        | Content::Table(..)
        | Content::Repeat(..)
        | Content::Columns(..)
        | Content::Metadata(..)
        | Content::State(..)
        | Content::StateUpdate(..)
        | Content::StateDisplay(..)
        | Content::CounterDisplayCallback(..)
        | Content::ContextBlock(..)
        | Content::Dynamic(..) => {}
    }
    if let Content::Label(label) = content {
        let mut value = content_to_semantic(&label.body);
        if let SemanticValue::Object(fields) = &mut value {
            fields.push((
                "label".into(),
                SemanticValue::String(format!("<{}>", label.name)),
            ));
        }
        return value;
    }

    let mut fields = vec![(
        "func".into(),
        SemanticValue::String(content_semantic_func_name(content).into()),
    )];
    match content {
        Content::Empty => fields.push(("children".into(), SemanticValue::Array(vec![]))),
        Content::FigureCaption(_) => figure::caption(content, &mut fields),
        Content::Raw(_) => text::raw(content, &mut fields),
        Content::MathMatrix(_) => math::matrix(content, &mut fields),
        Content::Text(value) => text::text(value, &mut fields),
        Content::Sequence(children) | Content::MathSequence(children) => {
            structure::children(children, &mut fields)
        }
        Content::Par { body } | Content::SmallCaps { body, .. } => {
            structure::body(body, &mut fields)
        }
        Content::Heading(heading) => structure::heading(heading, &mut fields),
        Content::OutlineEntry(entry) => figure::outline_entry(entry, &mut fields),
        Content::Title(title) => structure::body(&title.body, &mut fields),
        Content::Strong(elem) => text::body(&elem.body, &mut fields),
        Content::Emph(elem) => text::body(&elem.body, &mut fields),
        Content::Figure(figure) => figure::figure(content, figure, &mut fields),
        Content::TableCell(_) => table::cell(content, &mut fields),
        Content::Equation(equation) => math::equation(equation, &mut fields),
        Content::Symbol(value) | Content::MathIdent(value) | Content::MathText(value) => {
            math::symbol_text(value, &mut fields)
        }
        Content::MathAttach(attach) => math::attach(attach, &mut fields),
        Content::Shape(shape) => structure::shape(shape, &mut fields),
        Content::Metadata(metadata) => structure::metadata(metadata, &mut fields),
        Content::SmartQuote(e) => text::smart_quote(content, e, &mut fields),
        Content::Quote(quote) => structure::quote(quote, &mut fields),
        Content::Styled(_) if math::is_equation_constructor_content(content) => {
            math::equation_constructor(content, &mut fields)
        }
        Content::Styled(styled) if styled.styles.delta().highlight.is_some() => {
            structure::declared(content, &["body"], &mut fields)
        }
        Content::Styled(styled) => structure::styled(styled, &mut fields),
        // Locatable elements parity (2026-12-04).
        Content::Link(..) => structure::declared(content, &["dest", "body"], &mut fields),
        Content::Ref(..) => {
            structure::declared(content, &["target", "supplement"], &mut fields)
        }
        Content::Underline(..)
        | Content::Strike(..)
        | Content::Overline(..)
        | Content::Footnote(..) => structure::declared(content, &["body"], &mut fields),
        Content::FootnoteEntry(..) => {
            structure::declared(content, &["note"], &mut fields)
        }
        Content::Terms(terms) => structure::children(terms.children(), &mut fields),
        Content::MathStretch(..)
        | Content::MathLr(..)
        | Content::MathUnderbrace(..)
        | Content::MathUnderbracket(..)
        | Content::MathUnderparen(..)
        | Content::MathUndershell(..)
        | Content::Transform(..)
        | Content::PdfArtifact(..)
        | Content::Boxed(..)
        | Content::Block(..)
        | Content::Dynamic(..) => structure::body_probe(content, &mut fields),
        // These carriers and Label returned before field projection.
        Content::Source(..)
        | Content::ShowRecipe(..)
        | Content::Realized(..)
        | Content::Located(..)
        | Content::Label(..) => {}
        // Current legacy projection exposes no body getter for these variants.
        Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::HtmlElem(..)
        | Content::HtmlFrame(..)
        | Content::ListItem(..)
        | Content::EnumItem(..)
        | Content::MathFrac(..)
        | Content::MathPrimes(..)
        | Content::MathRoot(..)
        | Content::MathDelimited(..)
        | Content::MathMid(..)
        | Content::MathOverbrace(..)
        | Content::MathOverbracket(..)
        | Content::MathOverparen(..)
        | Content::MathOvershell(..)
        | Content::MathAlignPoint(..)
        | Content::Linebreak(..)
        | Content::MathCases(..)
        | Content::MathAccent(..)
        | Content::MathCancel(..)
        | Content::MathUnderline(..)
        | Content::MathOverline(..)
        | Content::MathVec(..)
        | Content::MathClassOverride(..)
        | Content::MathLimitsOverride(..)
        | Content::MathUnderover(..)
        | Content::MathOp(..)
        | Content::MathStyled(..)
        | Content::CounterDisplay(..)
        | Content::CounterUpdate(..)
        | Content::Outline(..)
        | Content::Image(..)
        | Content::Curve(..)
        | Content::Grid(..)
        | Content::GridHeader(..)
        | Content::GridFooter(..)
        | Content::GridCell(..)
        | Content::SetPage(..)
        | Content::PageRun(..)
        | Content::Align(..)
        | Content::Place(..)
        | Content::Flush(..)
        | Content::Divider(..)
        | Content::TermItem(..)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::PdfAttach(..)
        | Content::Pad(..)
        | Content::Hide(..)
        | Content::HSpace(..)
        | Content::VSpace(..)
        | Content::Pagebreak(..)
        | Content::Colbreak(..)
        | Content::Stack(..)
        | Content::Bibliography(..)
        | Content::Cite(..)
        | Content::TableHeader(..)
        | Content::TableFooter(..)
        | Content::GridHLine(..)
        | Content::GridVLine(..)
        | Content::TableHLine(..)
        | Content::TableVLine(..)
        | Content::Table(..)
        | Content::Repeat(..)
        | Content::Columns(..)
        | Content::State(..)
        | Content::StateUpdate(..)
        | Content::StateDisplay(..)
        | Content::CounterDisplayCallback(..)
        | Content::ContextBlock(..) => {}
    }
    SemanticValue::Object(fields)
}

pub(super) fn content_semantic_func_name(
    content: &typst_core::entities::content::Content,
) -> &'static str {
    use typst_core::entities::content::Content;
    use typst_core::entities::geometry::ShapeKind;
    match content {
        Content::Source(source) => content_semantic_func_name(&source.body),
        Content::ShowRecipe(recipe) => content_semantic_func_name(&recipe.body),
        Content::Located(located) => content_semantic_func_name(&located.body),
        Content::Realized(realized) => content_semantic_func_name(&realized.visual),
        Content::Empty => "sequence",
        Content::Shape(shape) => match shape.kind {
            ShapeKind::Rect | ShapeKind::RoundedRect { .. } => "rect",
            ShapeKind::Ellipse => "ellipse",
            ShapeKind::Line { .. } => "line",
            ShapeKind::Path(_) => "polygon",
        },
        // Crystalline keeps math graphemes in a dedicated variant, while
        // their public content shape is still text-like.
        Content::FigureCaption(_) => "caption",
        Content::FootnoteEntry(_) => "entry",
        Content::SmartQuote(_) => "smartquote",
        Content::MathAttach(_) => "attach",
        Content::MathText(_) => "text",
        Content::Symbol(_) | Content::MathIdent(_) => "symbol",
        Content::Text(..)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Sequence(..)
        | Content::HtmlElem(..)
        | Content::HtmlFrame(..)
        | Content::Par { .. }
        | Content::Heading(..)
        | Content::Title(..)
        | Content::Strong(..)
        | Content::Emph(..)
        | Content::Raw(..)
        | Content::ListItem(..)
        | Content::EnumItem(..)
        | Content::Link(..)
        | Content::Equation(..)
        | Content::MathSequence(..)
        | Content::MathFrac(..)
        | Content::MathPrimes(..)
        | Content::MathRoot(..)
        | Content::MathStretch(..)
        | Content::MathDelimited(..)
        | Content::MathLr(..)
        | Content::MathMid(..)
        | Content::MathOverbrace(..)
        | Content::MathUnderbrace(..)
        | Content::MathUnderbracket(..)
        | Content::MathUnderparen(..)
        | Content::MathUndershell(..)
        | Content::MathOverbracket(..)
        | Content::MathOverparen(..)
        | Content::MathOvershell(..)
        | Content::MathAlignPoint(..)
        | Content::Linebreak(..)
        | Content::MathMatrix(..)
        | Content::MathCases(..)
        | Content::MathAccent(..)
        | Content::MathCancel(..)
        | Content::MathUnderline(..)
        | Content::MathOverline(..)
        | Content::MathVec(..)
        | Content::MathClassOverride(..)
        | Content::MathLimitsOverride(..)
        | Content::MathUnderover(..)
        | Content::MathOp(..)
        | Content::MathStyled(..)
        | Content::Label(..)
        | Content::Ref(..)
        | Content::CounterDisplay(..)
        | Content::CounterUpdate(..)
        | Content::Outline(..)
        | Content::OutlineEntry(..)
        | Content::Figure(..)
        | Content::Image(..)
        | Content::Curve(..)
        | Content::Transform(..)
        | Content::Grid(..)
        | Content::GridHeader(..)
        | Content::GridFooter(..)
        | Content::GridCell(..)
        | Content::SetPage(..)
        | Content::PageRun(..)
        | Content::Align(..)
        | Content::Place(..)
        | Content::Flush(..)
        | Content::Styled(..)
        | Content::Divider(..)
        | Content::Terms(..)
        | Content::TermItem(..)
        | Content::Quote(..)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::PdfAttach(..)
        | Content::PdfArtifact(..)
        | Content::Underline(..)
        | Content::Strike(..)
        | Content::Overline(..)
        | Content::SmallCaps { .. }
        | Content::Pad(..)
        | Content::Hide(..)
        | Content::HSpace(..)
        | Content::VSpace(..)
        | Content::Pagebreak(..)
        | Content::Colbreak(..)
        | Content::Stack(..)
        | Content::Boxed(..)
        | Content::Block(..)
        | Content::TableCell(..)
        | Content::Bibliography(..)
        | Content::Cite(..)
        | Content::Footnote(..)
        | Content::TableHeader(..)
        | Content::TableFooter(..)
        | Content::GridHLine(..)
        | Content::GridVLine(..)
        | Content::TableHLine(..)
        | Content::TableVLine(..)
        | Content::Table(..)
        | Content::Repeat(..)
        | Content::Columns(..)
        | Content::Metadata(..)
        | Content::State(..)
        | Content::StateUpdate(..)
        | Content::StateDisplay(..)
        | Content::CounterDisplayCallback(..)
        | Content::ContextBlock(..)
        | Content::Dynamic(..) => content.elem_name(),
    }
}

#[cfg(test)]
mod content_serialization_regressions {
    use super::*;
    use crate::cli::{serialize_eval, serialize_query, EvalFormat};
    use typst_core::entities::content::Content;
    use typst_core::entities::file_id::FileId;
    use typst_core::entities::span::Span;
    use typst_core::entities::style::Styles;
    use typst_core::entities::value::IntrospectedContent;

    fn sourced(content: Content) -> Content {
        let file = FileId::from_raw(std::num::NonZeroU16::new(1).unwrap());
        Content::Source(std::sync::Arc::new(
            typst_core::entities::content::SourceContent {
                body: content,
                span: Span::from_range(file, 1..2),
            },
        ))
    }

    #[test]
    fn content_serialization_empty_is_sequence_in_eval_and_query() {
        for content in [Content::Empty, sourced(Content::Empty)] {
            let value = Value::Content(content);
            for pretty in [false, true] {
                let bytes = serialize_eval(&value, EvalFormat::Json, pretty).unwrap();
                assert_eq!(
                    serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
                    serde_json::json!({"func":"sequence","children":[]})
                );
            }
            let bytes = serialize_query(&[value], None, true, false).unwrap();
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
                serde_json::json!({"func":"sequence","children":[]})
            );
        }
    }

    #[test]
    fn content_serialization_nested_empty_keeps_structural_child() {
        let value =
            Value::Content(Content::styled(sourced(Content::Empty), Styles::new()));
        let bytes = serialize_eval(&value, EvalFormat::Json, false).unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
            serde_json::json!({"func":"styled","child":{"func":"sequence","children":[]},"styles":"styles(..)"})
        );
        let yaml =
            String::from_utf8(serialize_eval(&value, EvalFormat::Yaml, false).unwrap())
                .unwrap();
        assert!(yaml.contains("  func: sequence\n  children: []\n"));
    }

    #[test]
    fn content_serialization_raw_keeps_available_text_and_language() {
        let raw = Content::raw("é\n\"x\"", Some("typc".into()), false);
        for content in [raw.clone(), sourced(raw)] {
            let bytes = serialize_eval(&Value::Content(content), EvalFormat::Json, false)
                .unwrap();
            let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(json["func"], "raw");
            assert_eq!(json["text"], "é\n\"x\"");
            assert_eq!(json["lang"], "typc");
        }
    }

    #[test]
    fn content_serialization_snapshot_empty_remains_authoritative() {
        let mut locator = typst_core::entities::locator::Locator::new();
        for (content, name) in [
            (sourced(Content::Empty), "sequence"),
            (Content::raw("hidden", Some("typc".into()), false), "raw"),
        ] {
            let value = Value::LocatedContent(
                IntrospectedContent::new(content, Some(Default::default())),
                locator.next(),
            );
            let bytes = serialize_eval(&value, EvalFormat::Json, false).unwrap();
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
                serde_json::json!({"func":name})
            );
        }
    }

    #[test]
    fn raw_presence_cli_constructor_block_and_snapshot() {
        for snapshot in [None, Some(Default::default())] {
            let present = snapshot.is_some();
            let raw = sourced(Content::raw("x", None, false));
            let value = Value::LocatedContent(
                IntrospectedContent::new(raw, snapshot),
                typst_core::entities::locator::Locator::new().next(),
            );
            let bytes = serialize_eval(&value, EvalFormat::Json, false).unwrap();
            let expected = if present {
                serde_json::json!({"func":"raw"})
            } else {
                serde_json::json!({"func":"raw","text":"x","block":false})
            };
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
                expected
            );
            let bytes = serialize_query(&[value], None, true, false).unwrap();
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
                expected
            );
        }
    }
}

#[cfg(test)]
mod v16_e_serialization_tests {
    use super::*;
    use crate::catalog::Locale;
    use crate::cli::{
        serialize_eval, serialize_query_with_format, EvalFormat, QueryFormat,
    };
    use std::sync::Arc;
    use typst_core::entities::elements::math_attach::MathAttachSlot;
    use typst_core::entities::{
        content::{
            Content, LocatedContent, RealizedContent, ShowRecipeContent, SourceContent,
        },
        corners::Corners,
        elements::transform::{TransformElem, TransformOperation},
        file_id::FileId,
        geometry::ShapeKind,
        layout_types::{Length, TransformMatrix},
        locator::Locator,
        sides::Sides,
        span::Span,
        style_chain::StyleChain,
        value::IntrospectedContent,
    };

    fn carriers(body: Content) -> Content {
        let file = FileId::from_raw(std::num::NonZeroU16::new(1).unwrap());
        Content::Source(Arc::new(SourceContent {
            span: Span::from_range(file, 0..1),
            body: Content::ShowRecipe(Arc::new(ShowRecipeContent {
                body: Content::Located(Arc::new(LocatedContent {
                    location: Locator::new().next(),
                    body: Content::Realized(Arc::new(RealizedContent {
                        original: Content::text("original must stay hidden"),
                        visual: body,
                    })),
                })),
                textual: false,
                context_id_floor: 0,
                rules: Arc::from([]),
                styles: StyleChain::default_chain(),
                guards: vec![],
                file,
            })),
        }))
    }

    fn json(value: &Value) -> serde_json::Value {
        serde_json::from_slice(&serialize_eval(value, EvalFormat::Json, false).unwrap())
            .unwrap()
    }

    fn keys(value: &Value) -> Vec<String> {
        let SemanticValue::Object(fields) = value_to_semantic(value) else {
            panic!("expected a public content object");
        };
        fields.into_iter().map(|(name, _)| name).collect()
    }

    fn yaml(value: &Value) -> String {
        String::from_utf8(serialize_eval(value, EvalFormat::Yaml, false).unwrap())
            .unwrap()
    }

    fn decode_yaml(bytes: &[u8]) -> Value {
        use typst_core::contracts::world::World;
        use typst_core::entities::{
            args::Args,
            font_book::FontBook,
            source::Source,
            world_types::{Bytes, Datetime, FileResult, Font, Library},
        };
        #[derive(Default)]
        struct MemoryWorld {
            library: Library,
            book: FontBook,
        }
        impl World for MemoryWorld {
            fn library(&self) -> &Library {
                &self.library
            }
            fn book(&self) -> &FontBook {
                &self.book
            }
            fn main(&self) -> FileId {
                FileId::from_raw(std::num::NonZeroU16::new(1).unwrap())
            }
            fn source(&self, _: FileId) -> FileResult<Source> {
                panic!("YAML byte decoding must not read source")
            }
            fn file(&self, _: FileId) -> FileResult<Bytes> {
                panic!("YAML byte decoding must not read files")
            }
            fn font(&self, _: usize) -> Option<Font> {
                panic!("YAML byte decoding must not request fonts")
            }
            fn today(
                &self,
                _: Option<typst_core::entities::duration::Duration>,
            ) -> Option<Datetime> {
                panic!("YAML byte decoding must not request time")
            }
        }
        let world = MemoryWorld::default();
        typst_core::compiler::stdlib::native_yaml(
            &mut typst_core::compiler::eval::EvalContext::new(),
            &Args::positional(vec![Value::Bytes(
                typst_core::entities::bytes::Bytes::new(bytes.to_vec()),
            )]),
            &world,
            world.main(),
        )
        .unwrap()
    }

    #[test]
    fn v16_e_carriers_preserve_visual_morphology_and_label_order() {
        for body in [
            Content::Empty,
            Content::text("visible"),
            Content::raw("visible", Some("typ".into()), false),
            Content::heading(2, Content::text("visible")),
        ] {
            let direct = Value::Content(Content::label_auto("kept", body.clone()));
            let wrapped = Value::Content(carriers(Content::label_auto("kept", body)));
            assert_eq!(json(&wrapped), json(&direct));
            assert_eq!(keys(&wrapped).last().map(String::as_str), Some("label"));
            let encoded = yaml(&wrapped);
            let decoded = decode_yaml(encoded.as_bytes());
            let Value::Dict(fields) = decoded else {
                panic!("YAML content must be a mapping")
            };
            assert_eq!(fields.get("label"), Some(&Value::Str("<kept>".into())));
            assert!(!encoded.contains("original must stay hidden"));
            assert!(!encoded.contains("location:"));
            assert!(!encoded.contains("span:"));
        }
        let value =
            Value::Content(Content::label_auto("outside", carriers(Content::Empty)));
        assert_eq!(
            json(&value),
            serde_json::json!({"func":"sequence","children":[],"label":"<outside>"})
        );
        assert_eq!(keys(&value), ["func", "children", "label"]);
        assert!(yaml(&value).contains("children: []"));
    }

    #[test]
    fn v16_e_snapshots_are_authoritative_through_all_carriers() {
        let raw = || carriers(Content::raw("fallback", Some("typ".into()), false));
        let located = |fields| {
            Value::LocatedContent(
                IntrospectedContent::new(raw(), fields),
                Locator::new().next(),
            )
        };
        let absent = located(None);
        assert_eq!(json(&absent)["text"], "fallback");
        let empty = located(Some(Default::default()));
        assert_eq!(json(&empty), serde_json::json!({"func":"raw"}));
        assert_eq!(keys(&empty), ["func"]);
        assert!(!yaml(&empty).contains("text:"));
        let known = located(Some(
            [
                ("text".into(), Value::Str("snapshot".into())),
                ("payload".into(), Value::Content(Content::Empty)),
            ]
            .into_iter()
            .collect(),
        ));
        assert_eq!(
            json(&known),
            serde_json::json!({"func":"raw","text":"snapshot","payload":{"func":"sequence","children":[]}})
        );
        assert_eq!(keys(&known), ["func", "text", "payload"]);
        let encoded = yaml(&known);
        assert!(encoded.contains("text: snapshot"));
        assert!(encoded.contains("payload:\n  func: sequence\n  children: []"));
        assert!(!encoded.contains("lang:"));
        assert!(!encoded.contains("block:"));
        for format in [QueryFormat::Json, QueryFormat::Yaml] {
            assert_eq!(
                serialize_query_with_format(
                    std::slice::from_ref(&empty),
                    Some("text"),
                    true,
                    false,
                    format
                )
                .unwrap_err()
                .report(Locale::En),
                "error: no such field found for element\n"
            );
            let result = serialize_query_with_format(
                std::slice::from_ref(&known),
                Some("text"),
                true,
                false,
                format,
            )
            .unwrap();
            let result = String::from_utf8(result).unwrap();
            assert!(result.contains("snapshot"));
            assert!(!result.contains("fallback"));
        }
    }

    #[test]
    fn v16_e_legacy_body_probe_retains_conditional_absence() {
        let boxed = Content::boxed(
            Content::strong(Content::text("body")),
            Some(Length::pt(10.0)),
            None,
            Sides::uniform(Length::ZERO),
            Length::ZERO,
        );
        let boxed = Value::Content(boxed);
        assert_eq!(
            json(&boxed),
            serde_json::json!({"func":"box","body":{"func":"strong","body":{"func":"text","text":"body"}}})
        );
        assert_eq!(keys(&boxed), ["func", "body"]);
        assert!(!yaml(&boxed).contains("width:"));
        for (operation, name, has_body) in [
            (TransformOperation::Move { dx: None, dy: None }, "move", true),
            (TransformOperation::Matrix(TransformMatrix::identity()), "transform", false),
        ] {
            let value = Value::Content(Content::Transform(Arc::new(TransformElem {
                operation,
                body: Content::text("body"),
            })));
            let projected = json(&value);
            assert_eq!(projected["func"], name);
            assert_eq!(projected.get("body").is_some(), has_body);
            assert_eq!(yaml(&value).contains("body:"), has_body);
        }
        for content in [Content::Space, Content::SpaceFromNewline, Content::Parbreak] {
            let value = Value::Content(content);
            assert_eq!(keys(&value), ["func"]);
            assert!(!yaml(&value).contains("body:"));
        }
    }

    #[test]
    fn v16_e_specialized_fields_keep_order_and_recursive_values() {
        let entry = Value::Content(Content::outline_entry(
            2,
            Content::heading(2, Content::text("H")),
            None,
        ));
        assert_eq!(keys(&entry), ["func", "level", "element", "fill"]);
        assert_eq!(json(&entry)["element"]["body"]["text"], "H");
        assert!(json(&entry)["fill"].is_null());
        let caption = Value::Content(Content::figure_caption(
            Content::text("C"),
            None,
            Some(Content::text(": ")),
        ));
        assert_eq!(keys(&caption), ["func", "separator", "body"]);
        assert_eq!(json(&caption)["func"], "caption");
        assert!(!yaml(&caption).contains("counter:"));
        let cell = Value::Content(Content::table_cell(
            Content::Empty,
            Some(2),
            None,
            Some(3),
            None,
        ));
        assert_eq!(keys(&cell), ["func", "body", "x", "colspan"]);
        assert_eq!(
            json(&cell)["body"],
            serde_json::json!({"func":"sequence","children":[]})
        );
        assert!(!yaml(&cell).contains("rowspan:"));
        let matrix = Value::Content(Content::math_matrix(
            vec![vec![Content::text("M")]],
            ('(', ')'),
        ));
        assert_eq!(keys(&matrix), ["func", "delim", "rows"]);
        assert_eq!(json(&matrix)["rows"][0][0]["text"], "M");
        assert!(!yaml(&matrix).contains("row-gap:"));
    }

    #[test]
    fn v16_e_attachment_presence_distinguishes_omitted_none_and_empty() {
        for (primary, expected) in [
            (
                MathAttachSlot::Omitted,
                serde_json::json!({"func":"text","text":"fallback"}),
            ),
            (MathAttachSlot::ExplicitNone, serde_json::Value::Null),
            (
                MathAttachSlot::Present(Content::Empty),
                serde_json::json!({"func":"sequence","children":[]}),
            ),
        ] {
            let value = Value::Content(Content::math_attach(
                Content::MathIdent("x".into()),
                primary,
                MathAttachSlot::Omitted,
                MathAttachSlot::Omitted,
                MathAttachSlot::ExplicitNone,
                MathAttachSlot::Present(Content::text("fallback")),
                MathAttachSlot::Omitted,
            ));
            let projected = json(&value);
            assert_eq!(projected["func"], "attach");
            assert_eq!(projected["t"], expected);
            assert!(projected.get("b").is_none());
            assert!(projected.get("tl").is_none());
            assert!(projected["bl"].is_null());
            assert_eq!(keys(&value), ["func", "base", "t", "bl"]);
            assert!(yaml(&value).contains("bl: null"));
        }
    }

    #[test]
    fn v16_e_query_filters_fields_and_checks_cardinality_first() {
        let elements = [
            Value::Content(Content::Space),
            Value::Content(carriers(Content::raw("kept", None, false))),
        ];
        for format in [QueryFormat::Json, QueryFormat::Yaml] {
            let bytes = serialize_query_with_format(
                &elements,
                Some("text"),
                false,
                false,
                format,
            )
            .unwrap();
            if matches!(format, QueryFormat::Json) {
                assert_eq!(
                    serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
                    serde_json::json!(["kept"])
                );
            } else {
                assert!(String::from_utf8(bytes).unwrap().contains("- kept"));
            }
            assert_eq!(
                serialize_query_with_format(
                    &elements,
                    Some("missing"),
                    true,
                    false,
                    format
                )
                .unwrap_err()
                .report(Locale::En),
                "error: expected exactly one element, found 2\n"
            );
            assert_eq!(
                serialize_query_with_format(&[], Some("missing"), true, false, format)
                    .unwrap_err()
                    .report(Locale::En),
                "error: expected exactly one element, found 0\n"
            );
            assert_eq!(
                serialize_query_with_format(
                    &elements[..1],
                    Some("missing"),
                    true,
                    false,
                    format
                )
                .unwrap_err()
                .report(Locale::En),
                "error: no such field found for element\n"
            );
        }
    }

    #[test]
    fn v16_e_canonical_names_keep_shape_and_math_overrides() {
        for (kind, name) in [
            (ShapeKind::Rect, "rect"),
            (ShapeKind::RoundedRect { radii: Corners::uniform(Length::ZERO) }, "rect"),
            (ShapeKind::Ellipse, "ellipse"),
            (ShapeKind::Line { dx: 1.0, dy: 2.0 }, "line"),
            (ShapeKind::Path(vec![]), "polygon"),
        ] {
            let value =
                Value::Content(carriers(Content::shape(kind, None, None, None, None)));
            assert_eq!(json(&value)["func"], name);
            assert!(yaml(&value).contains(&format!("func: {name}\n")));
        }
        for (content, name) in [
            (Content::MathText("x".into()), "text"),
            (Content::MathIdent("x".into()), "symbol"),
            (Content::Empty, "sequence"),
            (Content::Space, "space"),
        ] {
            let value = Value::LocatedContent(
                IntrospectedContent::new(carriers(content), Some(Default::default())),
                Locator::new().next(),
            );
            assert_eq!(json(&value), serde_json::json!({"func":name}));
            assert_eq!(keys(&value), ["func"]);
        }
    }

    #[test]
    fn v16_e_marked_equation_serializes_known_fields_without_style_wrapper() {
        use typst_core::entities::style::Styles;
        let content = Content::styled(
            Content::equation(Content::text("x"), false),
            Styles::new()
                .push_custom("equation.numbering", Value::None)
                .push_custom("equation.alt", Value::Str("description".into()))
                .push_custom("equation.constructor", Value::Bool(true)),
        );
        let value = Value::Content(carriers(content.clone()));
        assert_eq!(
            json(&value),
            serde_json::json!({"func":"equation","block":false,"numbering":null,"alt":"description","body":{"func":"text","text":"x"}})
        );
        assert_eq!(keys(&value), ["func", "block", "numbering", "alt", "body"]);
        assert!(!yaml(&value).contains("styles:"));
        assert!(!yaml(&value).contains("supplement:"));
        for format in [QueryFormat::Json, QueryFormat::Yaml] {
            assert!(serialize_query_with_format(
                std::slice::from_ref(&value),
                Some("alt"),
                true,
                false,
                format
            )
            .is_ok());
        }
        let outer = Value::Content(Content::styled(content, Styles::new()));
        assert_eq!(keys(&outer), ["func", "child", "styles"]);
        assert_eq!(json(&outer)["func"], "styled");
        assert_eq!(json(&outer)["child"]["func"], "equation");
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/semantic/content.md
//! @prompt-hash 1558152e
//! @layer L2
//! @updated 2026-12-03
//!
//! The content projection of the semantic value (ADR-0109 atomization of `shell/cli.md`).

use typst_core::compiler::lang::heading_supplement_for_lang;
use typst_core::entities::elements::math_attach::MathAttachSlot;
use typst_core::entities::value::Value;

use super::{paint_to_semantic, shape_dimension_to_semantic, value_to_semantic, SemanticValue};

fn is_equation_constructor_content(
    content: &typst_core::entities::content::Content,
) -> bool {
    use typst_core::entities::content::Content;
    match content {
        Content::Equation(_) => true,
        Content::Source(e) => is_equation_constructor_content(&e.body),
        Content::ShowRecipe(e) => is_equation_constructor_content(&e.body),
        Content::Located(e) => is_equation_constructor_content(&e.body),
        Content::Realized(e) => is_equation_constructor_content(&e.visual),
        Content::Styled(styled) => {
            let marker = styled
                .styles
                .delta()
                .custom
                .iter()
                .rev()
                .find(|(key, _)| key.as_str() == "equation.constructor");
            matches!(marker, Some((_, Value::Bool(true))))
                && is_equation_constructor_content(&styled.body)
        }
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
        | Content::Dynamic(..) => false,
    }
}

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
        Content::FigureCaption(_) => {
            for name in ["position", "separator", "body"] {
                if let Some(value) = content.get_field(name) {
                    fields.push((name.into(), value_to_semantic(&value)));
                }
            }
        }
        Content::Raw(_) => {
            for name in ["text", "block", "lang"] {
                if let Some(value) = content.get_field(name) {
                    fields.push((name.into(), value_to_semantic(&value)));
                }
            }
        }
        Content::MathMatrix(_) => {
            for name in ["delim", "align", "augment", "row-gap", "column-gap", "rows"] {
                if let Some(value) = content.get_field(name) {
                    fields.push((name.into(), value_to_semantic(&value)));
                }
            }
        }
        Content::Text(text) => {
            fields.push(("text".into(), SemanticValue::String(text.to_string())))
        }
        Content::Sequence(children) | Content::MathSequence(children) => fields.push((
            "children".into(),
            SemanticValue::Array(children.iter().map(content_to_semantic).collect()),
        )),
        Content::Par { body } | Content::SmallCaps { body } => {
            fields.push(("body".into(), content_to_semantic(body)))
        }
        Content::Heading(heading) => {
            fields.extend([
                ("level".into(), SemanticValue::Int(heading.level as i64)),
                ("depth".into(), SemanticValue::Int(heading.level as i64)),
                ("offset".into(), SemanticValue::Int(0)),
                ("numbering".into(), SemanticValue::Null),
                (
                    "supplement".into(),
                    content_to_semantic(&Content::text(heading_supplement_for_lang(
                        None,
                    ))),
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
        Content::OutlineEntry(entry) => {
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
        Content::Title(title) => {
            fields.push(("body".into(), content_to_semantic(&title.body)))
        }
        Content::Strong(elem) => {
            fields.push(("body".into(), content_to_semantic(&elem.body)))
        }
        Content::Emph(elem) => {
            fields.push(("body".into(), content_to_semantic(&elem.body)))
        }
        Content::Figure(figure) => {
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
        Content::TableCell(_) => {
            for name in [
                "body",
                "x",
                "y",
                "colspan",
                "rowspan",
                "inset",
                "align",
                "fill",
                "stroke",
                "breakable",
            ] {
                if let Some(value) = content.get_field(name) {
                    fields.push((name.into(), value_to_semantic(&value)));
                }
            }
        }
        Content::Equation(equation) => fields.extend([
            ("block".into(), SemanticValue::Bool(equation.block)),
            ("numbering".into(), SemanticValue::Null),
            ("number-align".into(), SemanticValue::String("end + horizon".into())),
            ("supplement".into(), content_to_semantic(&Content::text("Equation"))),
            ("alt".into(), SemanticValue::Null),
            ("body".into(), content_to_semantic(&equation.body)),
        ]),
        Content::Symbol(text) | Content::MathIdent(text) | Content::MathText(text) => {
            fields.push(("text".into(), SemanticValue::String(text.to_string())))
        }
        Content::MathAttach(attach) => {
            fields.push(("base".into(), content_to_semantic(&attach.base)));
            // The crystalline layout model separates centred limits (`t`/`b`)
            // from right scripts (`tr`/`br`). The public content surface uses
            // `t`/`b` for both; normalize that mechanical distinction here.
            fn first_supplied<'a>(
                primary: &'a MathAttachSlot,
                fallback: &'a MathAttachSlot,
            ) -> &'a MathAttachSlot {
                match primary {
                    MathAttachSlot::Omitted => fallback,
                    supplied => supplied,
                }
            }
            for (name, slot) in [
                ("t", first_supplied(&attach.t, &attach.tr)),
                ("b", first_supplied(&attach.b, &attach.br)),
                ("tl", &attach.tl),
                ("bl", &attach.bl),
            ] {
                match slot {
                    MathAttachSlot::Omitted => {}
                    MathAttachSlot::ExplicitNone => {
                        fields.push((name.into(), SemanticValue::Null));
                    }
                    MathAttachSlot::Present(child) => {
                        fields.push((name.into(), content_to_semantic(child)));
                    }
                }
            }
        }
        Content::Shape(shape) => {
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
        Content::Metadata(metadata) => {
            fields.push(("value".into(), value_to_semantic(metadata.value.as_ref())))
        }
        Content::SmartQuote(e) => {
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
        Content::Quote(quote) => {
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
        Content::Styled(_) if is_equation_constructor_content(content) => {
            for name in
                ["block", "numbering", "number-align", "supplement", "alt", "body"]
            {
                if let Some(value) = content.get_field(name) {
                    fields.push((name.into(), value_to_semantic(&value)));
                }
            }
        }
        Content::Styled(styled) => {
            fields.push(("child".into(), content_to_semantic(&styled.body)));
            fields.push(("styles".into(), SemanticValue::String("styles(..)".into())))
        }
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
        | Content::Dynamic(..) => {
            if let Some(body) = content.get_field("body") {
                fields.push(("body".into(), value_to_semantic(&body)));
            }
        }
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
        | Content::Link(..)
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
        | Content::Ref(..)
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
        | Content::Terms(..)
        | Content::TermItem(..)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::PdfAttach(..)
        | Content::Underline(..)
        | Content::Strike(..)
        | Content::Overline(..)
        | Content::Pad(..)
        | Content::Hide(..)
        | Content::HSpace(..)
        | Content::VSpace(..)
        | Content::Pagebreak(..)
        | Content::Colbreak(..)
        | Content::Stack(..)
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
        | Content::Dynamic(..) => content.elem_name(),
    }
}

fn figure_caption_to_semantic(
    body: &typst_core::entities::content::Content,
    kind: Option<&Value>,
    supplement: Option<&Value>,
    counter: Option<&str>,
) -> SemanticValue {
    let mut fields = vec![
        ("func".into(), SemanticValue::String("caption".into())),
        (
            "separator".into(),
            content_to_semantic(&typst_core::entities::content::Content::text(": ")),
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
mod smartquote_public_name_tests {
    use super::*;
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

#[cfg(test)]
mod matrix_morphology_tests {
    use super::*;
    use crate::cli::serialize::semantic_to_json;
    #[test]
    fn matrix_morphology_json_keeps_rows_cells_and_empty_padding() {
        use typst_core::entities::content::Content;
        let matrix = Content::math_matrix(
            vec![
                vec![Content::text("a"), Content::text("b")],
                vec![Content::text("c"), Content::Empty],
            ],
            ('(', ')'),
        );
        let json = semantic_to_json(&content_to_semantic(&matrix));
        assert_eq!(
            json,
            serde_json::json!({"func":"mat","delim":["(",")"],"rows":[[{"func":"text","text":"a"},{"func":"text","text":"b"}],[{"func":"text","text":"c"},{"func":"sequence","children":[]}]]})
        );
    }
}

#[cfg(test)]
mod content_serialization_regressions {
    use super::*;
    use crate::cli::{EvalFormat, serialize_eval, serialize_query};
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

#[cfg(test)]
mod v16_e_serialization_tests {
    use super::*;
    use crate::catalog::Locale;
    use crate::cli::{EvalFormat, QueryFormat, serialize_eval, serialize_query_with_format};
    use std::sync::Arc;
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
                .unwrap_err().report(Locale::En),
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
                .unwrap_err().report(Locale::En),
                "error: expected exactly one element, found 2\n"
            );
            assert_eq!(
                serialize_query_with_format(&[], Some("missing"), true, false, format)
                    .unwrap_err().report(Locale::En),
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
                .unwrap_err().report(Locale::En),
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

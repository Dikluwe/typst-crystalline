//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/semantic/content/math.md
//! @prompt-hash 1794017b
//! @layer L2
//! @updated 2026-12-03
//!
//! The equation and math families of the content projection (ADR-0109 atomization of `shell/cli/semantic/content.md`).

use typst_core::entities::content::Content;
use typst_core::entities::elements::equation::EquationElem;
use typst_core::entities::elements::math_attach::{MathAttachElem, MathAttachSlot};
use typst_core::entities::value::Value;

use super::{content_to_semantic, value_to_semantic, Fields, SemanticValue};

pub(super) fn is_equation_constructor_content(content: &Content) -> bool {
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

pub(super) fn equation(equation: &EquationElem, fields: &mut Fields) {
    fields.extend([
        ("block".into(), SemanticValue::Bool(equation.block)),
        ("numbering".into(), SemanticValue::Null),
        ("number-align".into(), SemanticValue::String("end + horizon".into())),
        ("supplement".into(), content_to_semantic(&Content::text("Equation"))),
        ("alt".into(), SemanticValue::Null),
        ("body".into(), content_to_semantic(&equation.body)),
    ])
}

pub(super) fn equation_constructor(content: &Content, fields: &mut Fields) {
    for name in ["block", "numbering", "number-align", "supplement", "alt", "body"] {
        if let Some(value) = content.get_field(name) {
            fields.push((name.into(), value_to_semantic(&value)));
        }
    }
}

pub(super) fn matrix(content: &Content, fields: &mut Fields) {
    for name in ["delim", "align", "augment", "row-gap", "column-gap", "rows"] {
        if let Some(value) = content.get_field(name) {
            fields.push((name.into(), value_to_semantic(&value)));
        }
    }
}

pub(super) fn symbol_text(text: &str, fields: &mut Fields) {
    fields.push(("text".into(), SemanticValue::String(text.to_string())))
}

pub(super) fn attach(attach: &MathAttachElem, fields: &mut Fields) {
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

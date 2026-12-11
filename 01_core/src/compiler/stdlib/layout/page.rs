//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/layout/page.md
//! @prompt-hash e4b9867b
//! @layer L1
//! @updated 2026-09-30
//!
//! Comportamento de `stdlib/layout::page`.

use super::*;

pub(crate) fn is_positional_paper(name: &str, positional_len: usize) -> bool {
    positional_len >= 2
        && crate::entities::page_geometry::Paper::from_name(name).is_some()
}

pub(crate) fn is_horizontal_page_binding(
    align: crate::entities::layout_types::Align2D,
    horizontal: crate::entities::layout_types::HAlign,
) -> bool {
    align.v.is_none() && align.h == Some(horizontal)
}

/// The keys of a margin or bleed dictionary, in the language's order.
const MARGIN_KEYS: [&str; 9] =
    ["left", "top", "right", "bottom", "outside", "inside", "x", "y", "rest"];

/// The paper sizes the language knows, in its order.
const PAPER_NAMES: [&str; 107] = [
    "a0",
    "a1",
    "a2",
    "a3",
    "a4",
    "a5",
    "a6",
    "a7",
    "a8",
    "a9",
    "a10",
    "a11",
    "iso-b1",
    "iso-b2",
    "iso-b3",
    "iso-b4",
    "iso-b5",
    "iso-b6",
    "iso-b7",
    "iso-b8",
    "iso-c3",
    "iso-c4",
    "iso-c5",
    "iso-c6",
    "iso-c7",
    "iso-c8",
    "din-d3",
    "din-d4",
    "din-d5",
    "din-d6",
    "din-d7",
    "din-d8",
    "sis-g5",
    "sis-e5",
    "ansi-a",
    "ansi-b",
    "ansi-c",
    "ansi-d",
    "ansi-e",
    "arch-a",
    "arch-b",
    "arch-c",
    "arch-d",
    "arch-e1",
    "arch-e",
    "jis-b0",
    "jis-b1",
    "jis-b2",
    "jis-b3",
    "jis-b4",
    "jis-b5",
    "jis-b6",
    "jis-b7",
    "jis-b8",
    "jis-b9",
    "jis-b10",
    "jis-b11",
    "sac-d0",
    "sac-d1",
    "sac-d2",
    "sac-d3",
    "sac-d4",
    "sac-d5",
    "sac-d6",
    "iso-id-1",
    "iso-id-2",
    "iso-id-3",
    "asia-f4",
    "jp-shiroku-ban-4",
    "jp-shiroku-ban-5",
    "jp-shiroku-ban-6",
    "jp-kiku-4",
    "jp-kiku-5",
    "jp-business-card",
    "cn-business-card",
    "eu-business-card",
    "fr-tellière",
    "fr-couronne-écriture",
    "fr-couronne-édition",
    "fr-raisin",
    "fr-carré",
    "fr-jésus",
    "uk-brief",
    "uk-draft",
    "uk-foolscap",
    "uk-quarto",
    "uk-crown",
    "uk-book-a",
    "uk-book-b",
    "us-letter",
    "us-legal",
    "us-tabloid",
    "us-executive",
    "us-foolscap-folio",
    "us-statement",
    "us-ledger",
    "us-oficio",
    "us-gov-letter",
    "us-gov-legal",
    "us-business-card",
    "us-digest",
    "us-trade",
    "newspaper-compact",
    "newspaper-berliner",
    "newspaper-broadsheet",
    "presentation-16-9",
    "presentation-4-3",
];

/// The language's error for a paper that is not a known size: ``expected
/// "a0", ..., or "presentation-4-3"``, followed by `found {type}` for a value
/// that is not a string.
fn paper_error(span: Span, found: Option<&Value>) -> Vec<SourceDiagnostic> {
    let accepted =
        MessageArg::Types(PAPER_NAMES.iter().map(|name| format!("{name:?}")).collect());
    match found {
        None => key_diags(span, MessageKey::Expected, vec![accepted]),
        Some(value) => key_diags(
            span,
            MessageKey::ExpectedFound,
            vec![
                accepted,
                MessageArg::Type(
                    crate::compiler::eval::operators::error_formatting::vanilla_type_name(value)
                        .to_string(),
                ),
            ],
        ),
    }
}

/// P1140.26 — `page(paper?, ..named, body)` → page-run lexical.
pub fn native_page(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
    _scopes: &mut crate::compiler::scopes::Scopes<'_>,
    engine: &mut crate::entities::engine::Engine<'_>,
) -> SourceResult<Value> {
    use crate::entities::elements::page_run::PageRunElem;
    use crate::entities::layout_types::{HAlign, PageDimension, PageMarginSpec, VAlign};
    use crate::entities::page_canvas::{PageBleedSpec, PageFill};
    use crate::entities::page_geometry::{PageBinding, Paper};
    use crate::entities::page_running::{
        PageMarginal, PageNumberAlign, PageNumberVAlign,
    };
    use crate::entities::page_supplement::PageSupplement;
    use crate::entities::rel::Rel;
    use std::sync::Arc;

    const NAMED: &[&str] = &[
        "paper",
        "width",
        "height",
        "flipped",
        "margin",
        "bleed",
        "binding",
        "columns",
        "fill",
        "numbering",
        "supplement",
        "number-align",
        "header",
        "header-ascent",
        "footer",
        "footer-descent",
        "background",
        "foreground",
    ];
    for key in args.named.keys() {
        if !NAMED.contains(&key.as_str()) {
            return Err(unexpected_named_diags(args.span, key));
        }
    }

    let mut positional = args.items.as_slice();
    let positional_paper = match positional.first() {
        Some(Value::Str(name)) if is_positional_paper(name, positional.len()) => {
            positional = &positional[1..];
            Paper::from_name(name)
        }
        _ => None,
    };
    if positional.len() != 1 {
        return Err(if positional.is_empty() {
            missing_arg_diags(args.span, "body")
        } else {
            unexpected_arg_diags(args.span)
        });
    }
    let body = match &positional[0] {
        Value::Content(content) => content.clone(),
        Value::Str(text) => Content::text(text),
        other => return Err(found_diags(args.span, &["content"], other)),
    };
    let declared = crate::compiler::eval::rules::set_declarations("page", args);
    let body = if declared.is_empty() {
        body
    } else {
        Content::styled(body, crate::entities::style::Styles::new().declare(declared))
    };

    let named_paper = match args.named.get("paper") {
        Some(Value::Str(name)) => {
            Some(Paper::from_name(name).ok_or_else(|| paper_error(args.span, None))?)
        }
        Some(other) => return Err(paper_error(args.span, Some(other))),
        None => None,
    };
    if named_paper.is_some() && positional_paper.is_some() {
        return Err(unexpected_arg_diags(args.span));
    }
    let paper = named_paper.or(positional_paper);
    let size_pt = engine.styles.size();

    let dimension = |name: &str| -> SourceResult<Option<PageDimension>> {
        let Some(value) = args.named.get(name) else { return Ok(None) };
        match value {
            Value::Length(length) => {
                Ok(Some(PageDimension::Length(length.resolve_pt(size_pt))))
            }
            Value::Float(value) => Ok(Some(PageDimension::Length(*value))),
            Value::Int(value) => Ok(Some(PageDimension::Length(*value as f64))),
            Value::Auto => Ok(Some(PageDimension::Auto)),
            other => Err(vec![page_type_error(args.span, &["length", "auto"], other)]),
        }
    };
    let rel = |value: &Value| -> SourceResult<Rel<Length>> {
        match value {
            Value::Relative(value) => Ok(*value),
            Value::Ratio(value) => Ok(Rel { rel: value.get(), abs: Length::ZERO }),
            Value::Length(value) => Ok(Rel { rel: 0.0, abs: *value }),
            Value::Float(value) => Ok(Rel { rel: 0.0, abs: Length::pt(*value) }),
            Value::Int(value) => Ok(Rel { rel: 0.0, abs: Length::pt(*value as f64) }),
            other => Err(vec![page_type_error(args.span, &["relative length"], other)]),
        }
    };
    let absolute = |value: &Value| -> SourceResult<Option<f64>> {
        match value {
            Value::Length(value) => Ok(Some(value.resolve_pt(size_pt))),
            Value::Float(value) => Ok(Some(*value)),
            Value::Int(value) => Ok(Some(*value as f64)),
            Value::None => Ok(None),
            other => Err(vec![page_type_error(args.span, &["relative length"], other)]),
        }
    };

    let margin = match args.named.get("margin") {
        None => None,
        Some(Value::Auto) => Some(PageMarginSpec::auto()),
        Some(Value::Dict(dict)) => {
            if let Some(key) = dict.keys().find(|key| {
                !matches!(
                    key.as_str(),
                    "left"
                        | "right"
                        | "top"
                        | "bottom"
                        | "inside"
                        | "outside"
                        | "x"
                        | "y"
                        | "rest"
                )
            }) {
                return Err(vec![unexpected_key_diag(args.span, key, &MARGIN_KEYS)]);
            }
            let logical = dict.get("inside").is_some() || dict.get("outside").is_some();
            let physical = dict.get("left").is_some() || dict.get("right").is_some();
            if logical && physical {
                return Err(key_diags(
                    args.span,
                    MessageKey::InsideOutsideExclusive,
                    vec![],
                ));
            }
            let field = |key: &str| -> SourceResult<Option<f64>> {
                dict.get(key)
                    .filter(|value| !matches!(value, Value::Auto))
                    .map(&absolute)
                    .transpose()
                    .map(Option::flatten)
            };
            let x = field("x")?;
            let y = field("y")?;
            let rest = field("rest")?;
            Some(PageMarginSpec {
                left: field(if logical { "inside" } else { "left" })?.or(x).or(rest),
                right: field(if logical { "outside" } else { "right" })?.or(x).or(rest),
                top: field("top")?.or(y).or(rest),
                bottom: field("bottom")?.or(y).or(rest),
                two_sided: if logical || physical { Some(logical) } else { None },
            })
        }
        Some(value) => {
            if !matches!(
                value,
                Value::Length(_) | Value::Float(_) | Value::Int(_) | Value::None
            ) {
                return Err(vec![page_type_error(
                    args.span,
                    &["relative length", "auto", "dictionary"],
                    value,
                )]);
            }
            absolute(value)?.map(PageMarginSpec::uniform)
        }
    };

    let bleed = match args.named.get("bleed") {
        None => None,
        Some(Value::Dict(dict)) => {
            if let Some(key) = dict.keys().find(|key| {
                !matches!(
                    key.as_str(),
                    "left"
                        | "right"
                        | "top"
                        | "bottom"
                        | "inside"
                        | "outside"
                        | "x"
                        | "y"
                        | "rest"
                )
            }) {
                return Err(vec![unexpected_key_diag(args.span, key, &MARGIN_KEYS)]);
            }
            let logical = dict.get("inside").is_some() || dict.get("outside").is_some();
            let physical = dict.get("left").is_some() || dict.get("right").is_some();
            if logical && physical {
                return Err(key_diags(
                    args.span,
                    MessageKey::InsideOutsideExclusive,
                    vec![],
                ));
            }
            let field = |key: &str| -> SourceResult<Option<Rel<Length>>> {
                dict.get(key).map(&rel).transpose()
            };
            let x = field("x")?;
            let y = field("y")?;
            let rest = field("rest")?;
            Some(PageBleedSpec {
                left: field(if logical { "inside" } else { "left" })?.or(x).or(rest),
                right: field(if logical { "outside" } else { "right" })?.or(x).or(rest),
                top: field("top")?.or(y).or(rest),
                bottom: field("bottom")?.or(y).or(rest),
                two_sided: if logical || physical { Some(logical) } else { None },
            })
        }
        Some(Value::Auto) => {
            return Err(vec![page_type_error(
                args.span,
                &["relative length", "dictionary"],
                &Value::Auto,
            )])
        }
        Some(value) => Some(PageBleedSpec::uniform(rel(value)?)),
    };

    let flipped = match args.named.get("flipped") {
        Some(Value::Bool(value)) => Some(*value),
        Some(other) => return Err(vec![page_type_error(args.span, &["boolean"], other)]),
        None => None,
    };
    let binding = match args.named.get("binding") {
        Some(Value::Auto) => Some(PageBinding::Auto),
        Some(Value::Align(align)) if is_horizontal_page_binding(*align, HAlign::Left) => {
            Some(PageBinding::Left)
        }
        Some(Value::Align(align))
            if is_horizontal_page_binding(*align, HAlign::Right) =>
        {
            Some(PageBinding::Right)
        }
        Some(other) => {
            return Err(vec![page_type_error(args.span, &["alignment", "auto"], other)])
        }
        None => None,
    };
    let columns = match args.named.get("columns") {
        Some(Value::Int(value)) if *value >= 1 => Some(*value as usize),
        Some(Value::Int(_)) => {
            return Err(key_diags(args.span, MessageKey::NumberMustBePositive, vec![]))
        }
        Some(other) => return Err(vec![page_type_error(args.span, &["integer"], other)]),
        None => None,
    };
    let fill = match args.named.get("fill") {
        Some(Value::Auto) => Some(PageFill::Auto),
        Some(Value::None) => Some(PageFill::None),
        Some(Value::Color(value)) => Some(PageFill::Paint((value.clone()).into())),
        Some(Value::Gradient(value)) => Some(PageFill::Paint(value.clone().into())),
        Some(Value::Tiling(value)) => Some(PageFill::Paint((**value).clone().into())),
        Some(other) => {
            return Err(vec![page_type_error(
                args.span,
                &["color", "gradient", "tiling", "none", "auto"],
                other,
            )])
        }
        None => None,
    };
    if let Some(value) = args.named.get("numbering") {
        crate::compiler::stdlib::check_numbering_pattern(
            value,
            crate::compiler::stdlib::layout::named_value_span(args, "numbering"),
        )?;
    }
    let numbering = match args.named.get("numbering") {
        Some(Value::Str(value)) => {
            Some(Some(crate::entities::numbering::Numbering::Pattern(value.clone())))
        }
        Some(Value::Func(value)) => {
            Some(Some(crate::entities::numbering::Numbering::Func(value.clone())))
        }
        Some(Value::None) => Some(None),
        Some(other) => {
            return Err(vec![page_type_error(
                args.span,
                &["string", "function", "none"],
                other,
            )])
        }
        None => None,
    };
    let supplement = match args.named.get("supplement") {
        Some(Value::Auto) => Some(PageSupplement::Auto),
        Some(Value::None) => Some(PageSupplement::None),
        Some(Value::Content(value)) => {
            Some(PageSupplement::Content(Arc::new(value.clone())))
        }
        Some(Value::Str(value)) => {
            Some(PageSupplement::Content(Arc::new(Content::text(value))))
        }
        Some(other) => {
            return Err(vec![page_type_error(
                args.span,
                &["content", "none", "auto"],
                other,
            )])
        }
        None => None,
    };
    let number_align = match args.named.get("number-align") {
        Some(Value::Align(align)) => {
            let vertical = match align.v.unwrap_or(VAlign::Bottom) {
                VAlign::Top => PageNumberVAlign::Top,
                VAlign::Bottom => PageNumberVAlign::Bottom,
                VAlign::Horizon => {
                    return Err(key_diags(
                        args.span,
                        MessageKey::ExpectedTopBottomFound,
                        vec![MessageArg::Repr("horizon".into())],
                    ))
                }
            };
            Some(PageNumberAlign {
                horizontal: align.h.unwrap_or(HAlign::Center),
                vertical,
            })
        }
        Some(other) => {
            return Err(vec![page_type_error(args.span, &["alignment"], other)])
        }
        None => None,
    };
    let marginal = |name: &str| -> SourceResult<Option<PageMarginal>> {
        Ok(match args.named.get(name) {
            Some(Value::Auto) => Some(PageMarginal::Auto),
            Some(Value::None) => Some(PageMarginal::None),
            Some(Value::Content(value)) => {
                Some(PageMarginal::Content(Arc::new(value.clone())))
            }
            Some(other) => {
                return Err(vec![page_type_error(
                    args.span,
                    &["content", "none", "auto"],
                    other,
                )])
            }
            None => None,
        })
    };
    let layer = |name: &str| -> SourceResult<Option<Option<Content>>> {
        Ok(match args.named.get(name) {
            Some(Value::None) => Some(None),
            Some(Value::Content(value)) => Some(Some(value.clone())),
            Some(other) => {
                return Err(vec![page_type_error(args.span, &["content", "none"], other)])
            }
            None => None,
        })
    };

    Ok(Value::Content(Content::PageRun(Arc::new(PageRunElem {
        paper,
        flipped,
        binding,
        width: dimension("width")?,
        height: dimension("height")?,
        margin,
        numbering,
        number_align,
        header: marginal("header")?,
        header_ascent: args.named.get("header-ascent").map(&rel).transpose()?,
        footer: marginal("footer")?,
        footer_descent: args.named.get("footer-descent").map(&rel).transpose()?,
        supplement,
        columns,
        bleed,
        fill,
        background: layer("background")?,
        foreground: layer("foreground")?,
        body,
    }))))
}

#[cfg(test)]
mod value_cast_parity_tests {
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

    fn evaluate(expression: &str) -> Value {
        crate::compiler::eval::eval_expression(&TestWorld::default(), expression)
            .0
            .unwrap_or_else(|errors| panic!("{expression}: {errors:?}"))
    }

    fn holds(expression: &str) {
        assert_eq!(evaluate(expression), Value::Bool(true), "{expression}");
    }

    #[test]
    fn page_margin_dictionary_accepts_auto() {
        holds("type(page(margin: (top: 10pt, rest: auto))[x]) == content");
    }

    #[test]
    fn page_body_carries_the_declared_page_arguments() {
        use crate::entities::content::Content;
        let Value::Content(Content::PageRun(page)) = evaluate("page(margin: 10pt)[x]")
        else {
            panic!("page did not build a page run");
        };
        let Content::Styled(styled) = &page.body else {
            panic!("page body is not styled: {:?}", page.body);
        };
        let declared = &styled.styles.delta().declared;
        assert!(declared.iter().any(|(key, value)| key == "page.margin"
            && *value == Value::Length(crate::entities::layout_types::Length::pt(10.0))));
    }
}

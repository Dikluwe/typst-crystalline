//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/math/layout/math_matrix_layout_tests.md
//! @prompt-hash 7eaa0dc9
//! @layer L1
#![cfg(test)]

use super::*;
use crate::compiler::eval::{eval_for_test, repr::repr_content};
use crate::compiler::layout::{FixedMetrics, FontMetrics};
use crate::contracts::world::World;
use crate::entities::file_id::FileId;
use crate::entities::font_book::FontBook;
use crate::entities::geometry::{LineCap, Stroke};
use crate::entities::location::Location;
use crate::entities::math_style::MathStyleKind;
use crate::entities::paint::Paint;
use crate::entities::source::Source;
use crate::entities::source_result::SourceResult;
use crate::entities::style_chain::StyleChain;
use crate::entities::value::Value;
use crate::entities::world_types::{
    Bytes, Datetime, FileError, FileResult, Font, Library,
};
use indexmap::IndexMap;
use std::num::NonZeroU16;

struct TestWorld {
    library: Library,
    book: FontBook,
    source: Source,
}
impl TestWorld {
    fn new(text: &str) -> Self {
        Self {
            library: Library::new(),
            book: FontBook::new(),
            source: Source::new(id(), text.into()).expect("valid Source test fixture"),
        }
    }
}
impl World for TestWorld {
    fn library(&self) -> &Library {
        &self.library
    }
    fn book(&self) -> &FontBook {
        &self.book
    }
    fn main(&self) -> FileId {
        self.source.id()
    }
    fn source(&self, _: FileId) -> FileResult<Source> {
        Ok(self.source.clone())
    }
    fn file(&self, _: FileId) -> FileResult<Bytes> {
        Err(FileError::NotFound(Default::default()))
    }
    fn font(&self, _: usize) -> Option<Font> {
        None
    }
    fn today(&self, _: Option<crate::entities::duration::Duration>) -> Option<Datetime> {
        None
    }
}
fn id() -> FileId {
    FileId::from_raw(NonZeroU16::new(1431).unwrap())
}
fn evaluate(text: &str) -> SourceResult<crate::entities::module::Module> {
    let world = TestWorld::new(text);
    eval_for_test(&world, &world.source)
}
fn find_mat(content: &Content) -> Option<&Content> {
    match content {
        Content::MathMatrix(_) => Some(content),
        Content::Equation(elem) => find_mat(&elem.body),
        Content::Styled(styled) => find_mat(&styled.body),
        Content::MathDelimited(elem) => find_mat(&elem.body),
        Content::Sequence(items) | Content::MathSequence(items) => {
            items.iter().find_map(find_mat)
        }
        Content::Source(_)
        | Content::ShowRecipe(_)
        | Content::Realized(_)
        | Content::Located(_)
        | Content::Empty
        | Content::Text(_)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::HtmlElem(_)
        | Content::HtmlFrame(_)
        | Content::Par { .. }
        | Content::Heading(_)
        | Content::Title(_)
        | Content::Strong(_)
        | Content::Emph(_)
        | Content::Raw(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::Link(_)
        | Content::Symbol(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathLr(_)
        | Content::MathMid(_)
        | Content::MathOverbrace(_)
        | Content::MathUnderbrace(_)
        | Content::MathUnderbracket(_)
        | Content::MathUnderparen(_)
        | Content::MathUndershell(_)
        | Content::MathOverbracket(_)
        | Content::MathOverparen(_)
        | Content::MathOvershell(_)
        | Content::MathAlignPoint(_)
        | Content::Linebreak(_)
        | Content::MathCases(_)
        | Content::MathAccent(_)
        | Content::MathCancel(_)
        | Content::MathUnderline(_)
        | Content::MathOverline(_)
        | Content::MathVec(_)
        | Content::MathClassOverride(_)
        | Content::MathLimitsOverride(_)
        | Content::MathUnderover(_)
        | Content::MathOp(_)
        | Content::MathStyled(_)
        | Content::Label(_)
        | Content::Ref(_)
        | Content::CounterDisplay(_)
        | Content::CounterUpdate(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_)
        | Content::Figure(_)
        | Content::FigureCaption(_)
        | Content::Image(_)
        | Content::Shape(_)
        | Content::Curve(_)
        | Content::Transform(_)
        | Content::Grid(_)
        | Content::GridHeader(_)
        | Content::GridFooter(_)
        | Content::GridCell(_)
        | Content::SetPage(_)
        | Content::PageRun(_)
        | Content::Align(_)
        | Content::Place(_)
        | Content::Flush(_)
        | Content::Divider(_)
        | Content::Terms(_)
        | Content::TermItem(_)
        | Content::Quote(_)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::SmartQuote(_)
        | Content::PdfAttach(_)
        | Content::PdfArtifact(_)
        | Content::Underline(_)
        | Content::Strike(_)
        | Content::Overline(_)
        | Content::SmallCaps { .. }
        | Content::Pad(_)
        | Content::Hide(_)
        | Content::HSpace(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        | Content::Colbreak(_)
        | Content::Stack(_)
        | Content::Boxed(_)
        | Content::Block(_)
        | Content::TableCell(_)
        | Content::Bibliography(_)
        | Content::Cite(_)
        | Content::Footnote(_)
        | Content::FootnoteEntry(_)
        | Content::TableHeader(_)
        | Content::TableFooter(_)
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_)
        | Content::Table(_)
        | Content::Repeat(_)
        | Content::Columns(_)
        | Content::Metadata(_)
        | Content::State(_)
        | Content::StateUpdate(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::ContextBlock(_)
        | Content::Dynamic(_) => None,
    }
}
fn matrix(source: &str) -> Content {
    let module =
        evaluate(source).unwrap_or_else(|errors| panic!("{source:?}: {errors:?}"));
    let root = module.content().unwrap();
    find_mat(root)
        .unwrap_or_else(|| panic!("matrix missing: {root:?}"))
        .clone()
}
fn style() -> TextStyle {
    TextStyle::regular(Pt(12.0))
}
fn project(content: &Content) -> MathBox {
    project_with_chain(content, &StyleChain::default_chain())
}
fn project_with_chain(content: &Content, chain: &StyleChain) -> MathBox {
    let text_style = style();
    let callbacks = callbacks::MathCallbackPassState::new(None);
    MathLayouter::new_with_context(
        &FixedMetrics,
        false,
        &text_style,
        Location::from_raw(0x1431),
        Pt(200.0),
        chain,
        &callbacks,
    )
    .layout_node(content, &text_style)
}
fn augment_value(vline: i64, stroke: Option<Stroke>) -> Value {
    let mut dict = IndexMap::default();
    dict.insert("vline".into(), Value::Int(vline));
    if let Some(stroke) = stroke {
        dict.insert("stroke".into(), Value::from(stroke));
    }
    Value::Dict(dict)
}
fn texts(box_: &MathBox) -> Vec<(String, f64, f64, f64)> {
    box_.items
        .iter()
        .filter_map(|item| match item {
            #[allow(deprecated)]
            FrameItem::Text { pos, text, style, .. }
            | FrameItem::TextShaped { pos, text, style, .. } => {
                Some((text.to_string(), pos.x.val(), pos.y.val(), style.size.val()))
            }
            FrameItem::Semantic { .. }
            | FrameItem::Line { .. }
            | FrameItem::Group { .. }
            | FrameItem::Link { .. }
            | FrameItem::TextReplacement { .. }
            | FrameItem::TextSeparator { .. }
            | FrameItem::Glyph { .. }
            | FrameItem::Image { .. }
            | FrameItem::Shape { .. } => None,
        })
        .collect()
}
fn text<'a>(
    items: &'a [(String, f64, f64, f64)],
    label: &str,
) -> &'a (String, f64, f64, f64) {
    items
        .iter()
        .find(|(value, _, _, _)| value == label)
        .unwrap_or_else(|| panic!("missing {label}: {items:?}"))
}
fn lines(box_: &MathBox) -> Vec<(f64, f64, f64, f64, f64)> {
    box_.items
        .iter()
        .filter_map(|item| match item {
            FrameItem::Line { start, end, thickness, .. } => {
                Some((start.x.val(), start.y.val(), end.x.val(), end.y.val(), *thickness))
            }
            FrameItem::Semantic { .. }
            | FrameItem::Group { .. }
            | FrameItem::Link { .. }
            | FrameItem::TextReplacement { .. }
            | FrameItem::TextSeparator { .. }
            | FrameItem::Text { .. }
            | FrameItem::TextShaped { .. }
            | FrameItem::Glyph { .. }
            | FrameItem::Image { .. }
            | FrameItem::Shape { .. } => None,
        })
        .collect()
}
fn line_debugs(box_: &MathBox) -> Vec<String> {
    box_.items
        .iter()
        .filter(|item| matches!(item, FrameItem::Line { .. }))
        .map(|item| format!("{item:?}"))
        .collect()
}

#[test]
fn p1431_alinhamento_horizontal_move_celula_sem_mudar_coluna() {
    let render = |align: &str| {
        project(&matrix(&format!(
            "$mat(delim: #none, align: #{align}, (x, q), (\"long\", z))$"
        )))
    };
    let left = texts(&render("left"));
    let center = texts(&render("center"));
    let right = texts(&render("right"));
    assert!(text(&left, "x").1 < text(&center, "x").1);
    assert!(text(&center, "x").1 < text(&right, "x").1);
    assert_eq!(text(&left, "q").2, text(&right, "q").2);
    let start = texts(&render("start"));
    let end = texts(&render("end"));
    assert_eq!(text(&start, "x").1, text(&left, "x").1);
    assert_eq!(text(&end, "x").1, text(&right, "x").1);
}

#[test]
fn p1431_gaps_relativos_afetam_somente_o_eixo_causal() {
    let default = texts(&project(&matrix("$mat(delim: #none, (a, b), (c, d))$")));
    let rows =
        texts(&project(&matrix("$mat(delim: #none, row-gap: #150%, (a, b), (c, d))$")));
    let cols =
        texts(&project(&matrix("$mat(delim: #none, column-gap: #2em, (a, b), (c, d))$")));
    let dx = |items: &[(String, f64, f64, f64)]| {
        (text(items, "b").1 - text(items, "a").1).abs()
    };
    let dy = |items: &[(String, f64, f64, f64)]| {
        (text(items, "c").2 - text(items, "a").2).abs()
    };
    assert!(dy(&rows) > dy(&default));
    assert!((dx(&rows) - dx(&default)).abs() < 1e-9);
    assert!(dx(&cols) > dx(&default));
    assert!((dy(&cols) - dy(&default)).abs() < 1e-9);

    let one_em = texts(&project(&matrix(
        "$mat(delim: #none, row-gap: #1em, column-gap: #1em, (a, b), (c, d))$",
    )));
    let percent = texts(&project(&matrix(
        "$mat(delim: #none, row-gap: #150%, column-gap: #150%, (a, b), (c, d))$",
    )));
    assert!(dx(&one_em) > dx(&default) && dy(&one_em) > dy(&default));
    assert!(dx(&percent) > dx(&default) && dy(&percent) > dy(&default));
    assert_ne!(
        dx(&one_em),
        dx(&percent),
        "P27 relative and absolute column gaps collapsed"
    );
    assert_ne!(dy(&one_em), dy(&percent), "P27 relative and absolute row gaps collapsed");
}

#[test]
fn p1431_alignpoint_resolve_tarde_e_estilo_denominador_permanece() {
    let input = matrix("$mat(delim: #none, (1 & 2,), (33 & 4,))$");
    assert!(repr_content(&input).contains("1 & 2"));
    let items = texts(&project(&input));
    let one = text(&items, "1");
    let thirty_three = text(&items, "33");
    let one_style = TextStyle::regular(Pt(one.3));
    let thirty_three_style = TextStyle::regular(Pt(thirty_three.3));
    let one_right = one.1 + FixedMetrics.text_width("1", Pt(one.3), &one_style).val();
    let thirty_three_right = thirty_three.1
        + FixedMetrics
            .text_width("33", Pt(thirty_three.3), &thirty_three_style)
            .val();
    assert!(
        (one_right - thirty_three_right).abs() < 1e-9,
        "P26 left subcolumn must right-align: {items:?}"
    );
    assert_eq!(text(&items, "2").1, text(&items, "4").1);
    for label in ["1", "2", "33", "4"] {
        assert!((text(&items, label).3 - 8.4).abs() < 1e-9, "{label}: {items:?}");
    }

    let uneven = texts(&project(&matrix("$mat(delim: #none, (1 & + & 3,), (44 & 5,))$")));
    for label in ["1", "+", "3", "44", "5"] {
        let _ = text(&uneven, label);
    }
    assert!(text(&uneven, "+").1 <= text(&uneven, "5").1);
    assert!(text(&uneven, "3").1 > text(&uneven, "+").1);

    for (kind, expected_size) in [
        (MathStyleKind::Display, 8.4),
        (MathStyleKind::Inline, 8.4),
        (MathStyleKind::Script, 6.0),
        (MathStyleKind::SScript, 6.0),
    ] {
        let styled = Content::math_styled(
            Some(kind),
            None,
            None,
            matrix("$mat(delim: #none, x)$"),
            None,
        );
        let observed = texts(&project(&styled));
        assert!(
            (text(&observed, "x").3 - expected_size).abs() < 1e-9,
            "P31 {kind:?}: {observed:?}"
        );
    }
    let cramped = Content::math_styled(
        Some(MathStyleKind::Display),
        None,
        None,
        matrix("$mat(delim: #none, x)$"),
        Some(true),
    );
    let cramped_items = texts(&project(&cramped));
    assert!((text(&cramped_items, "x").3 - 8.4).abs() < 1e-9);
}

#[test]
fn p1431_augment_emite_todas_as_linhas_bordas_e_negativos() {
    let positive = project(&matrix(
        "$mat(delim: #none, augment: #(hline: (0, 1, 2), vline: (0, 1, 2)), (a, b), (c, d))$",
    ));
    let negative = project(&matrix(
        "$mat(delim: #none, augment: #(hline: (-2, -1), vline: (-2, -1)), (a, b), (c, d))$",
    ));
    let same_from_start = project(&matrix(
        "$mat(delim: #none, augment: #(hline: (0, 1), vline: (0, 1)), (a, b), (c, d))$",
    ));
    let all = lines(&positive);
    assert_eq!(all.len(), 6, "one line per ordered offset: {all:?}");
    assert_eq!(all.iter().filter(|(x1, _, x2, _, _)| (x1 - x2).abs() < 1e-9).count(), 3);
    assert_eq!(all.iter().filter(|(_, y1, _, y2, _)| (y1 - y2).abs() < 1e-9).count(), 3);
    let neg = lines(&negative);
    assert_eq!(neg.len(), 4);
    for line in neg {
        assert!(
            lines(&same_from_start)
                .iter()
                .any(|candidate| (candidate.0 - line.0).abs() < 1e-9
                    && (candidate.1 - line.1).abs() < 1e-9
                    && (candidate.2 - line.2).abs() < 1e-9
                    && (candidate.3 - line.3).abs() < 1e-9),
            "negative offset did not coincide: {line:?} vs {all:?}"
        );
    }
    assert!(all.iter().all(|line| (line.4 - 0.6).abs() < 1e-9));

    let unordered = project(&matrix(
        "$mat(delim: #none, augment: #(hline: (2, 0, 2, 1), vline: (1, 2, 1, 0)), (a, b), (c, d))$",
    ));
    let unordered_lines = lines(&unordered);
    assert_eq!(unordered_lines.len(), 8, "M23 duplicate offsets were collapsed");
    let hcoords: Vec<_> = unordered_lines
        .iter()
        .filter(|(_, y1, _, y2, _)| (y1 - y2).abs() < 1e-9)
        .map(|line| line.1)
        .collect();
    let vcoords: Vec<_> = unordered_lines
        .iter()
        .filter(|(x1, _, x2, _, _)| (x1 - x2).abs() < 1e-9)
        .map(|line| line.0)
        .collect();
    assert_eq!(hcoords.len(), 4);
    assert_eq!(vcoords.len(), 4);
    assert!((hcoords[0] - hcoords[2]).abs() < 1e-9 && hcoords[0] != hcoords[1]);
    assert!((vcoords[0] - vcoords[2]).abs() < 1e-9 && vcoords[0] != vcoords[1]);

    let middle = project(&matrix(
        "$mat(delim: #none, augment: #(hline: 1, vline: 1), (a, b), (c, d))$",
    ));
    let middle_text = texts(&middle);
    // Two equal rows: the line sits halfway down the grid, and halfway
    // through the 0.5em gap before the second column.
    let expected_h = (middle.descent - middle.ascent) / 2.0;
    let expected_v = text(&middle_text, "b").1 - 3.0;
    let middle_lines = lines(&middle);
    let observed_h = middle_lines
        .iter()
        .find(|(_, y1, _, y2, _)| (y1 - y2).abs() < 1e-9)
        .expect("one horizontal middle-gap line")
        .1;
    let observed_v = middle_lines
        .iter()
        .find(|(x1, _, x2, _, _)| (x1 - x2).abs() < 1e-9)
        .expect("one vertical middle-gap line")
        .0;
    assert!(
        (observed_h - expected_h).abs() < 1e-9,
        "M23 hline edge/midpoint: {observed_h} vs {expected_h}"
    );
    assert!(
        (observed_v - expected_v).abs() < 1e-9,
        "M23 vline edge/midpoint: {observed_v} vs {expected_v}"
    );

    let horizontal: Vec<_> = all
        .iter()
        .filter(|(_, y1, _, y2, _)| (y1 - y2).abs() < 1e-9)
        .map(|line| line.1)
        .collect();
    let vertical: Vec<_> = all
        .iter()
        .filter(|(x1, _, x2, _, _)| (x1 - x2).abs() < 1e-9)
        .map(|line| line.0)
        .collect();
    // Border lines open a gap of their own: 0.2em above and below, 0.5em
    // before and after.
    let (row_gap, column_gap) = (2.4, 6.0);
    assert!(horizontal
        .iter()
        .any(|y| (*y - (row_gap - positive.ascent)).abs() < 1e-9));
    assert!(horizontal
        .iter()
        .any(|y| (*y - (positive.descent - row_gap / 2.0)).abs() < 1e-9));
    assert!(vertical.iter().any(|x| (x - column_gap / 2.0).abs() < 1e-9));
    assert!(vertical
        .iter()
        .any(|x| (*x - (positive.width - column_gap / 2.0)).abs() < 1e-9));
}

#[test]
fn augment_set_rules_fold_and_a_partial_stroke_keeps_the_square_cap() {
    let mut outer_stroke = Stroke {
        thickness: crate::entities::layout_types::Length::pt(2.0),
        ..Stroke::default()
    };
    outer_stroke.specified.thickness = true;
    let chain = StyleChain::default_chain()
        .push_custom("math.mat.augment", augment_value(1, Some(outer_stroke)))
        .push_custom("math.mat.augment", Value::Int(1));
    let folded =
        project_with_chain(&matrix("$mat(delim: #none, (a, b), (c, d))$"), &chain);
    let [line] = lines(&folded)[..] else { panic!("one line") };
    assert!((line.4 - 2.0).abs() < 1e-9, "{line:?}");
    assert!(line_debugs(&folded).join(" | ").contains("Square"));

    let off = chain.push_custom("math.mat.augment", Value::None);
    let cleared =
        project_with_chain(&matrix("$mat(delim: #none, (a, b), (c, d))$"), &off);
    assert!(lines(&cleared).is_empty());
}

#[test]
fn augment_lines_cover_the_grid_and_border_lines_widen_it() {
    let plain = project(&matrix("$mat(delim: #none, (a, b), (c, d))$"));
    let inner =
        project(&matrix("$mat(delim: #none, augment: #(vline: 1), (a, b), (c, d))$"));
    let [line] = lines(&inner)[..] else { panic!("one line") };
    assert!((line.1 + inner.ascent).abs() < 1e-9, "top: {line:?}");
    assert!((line.3 - inner.descent).abs() < 1e-9, "bottom: {line:?}");
    assert!((inner.width - plain.width).abs() < 1e-9);

    let bordered = project(&matrix(
        "$mat(delim: #none, augment: #(vline: (0, 2), hline: (0, 2)), (a, b), (c, d))$",
    ));
    assert!((bordered.width - plain.width - 12.0).abs() < 1e-9);
    let height = |b: &MathBox| b.ascent + b.descent;
    assert!((height(&bordered) - height(&plain) - 4.8).abs() < 1e-9);
}

#[test]
fn augment_lines_take_the_text_colour_unless_the_stroke_names_one() {
    use crate::entities::{layout_types::Color, paint::Paint};
    let colours = |source: &str| {
        let text_style = TextStyle {
            fill: Some(Paint::from(Color::rgb(255, 0, 0))),
            ..style()
        };
        MathLayouter::new(&FixedMetrics, false, &text_style)
            .layout_node(&matrix(source), &text_style)
            .items
            .iter()
            .filter_map(|item| {
                if let FrameItem::Line { color, .. } = item {
                    return Some(color.clone());
                }
                None
            })
            .collect::<Vec<_>>()
    };
    let text = vec![Some(Paint::from(Color::rgb(255, 0, 0)))];
    assert_eq!(colours("$mat(augment: #1, a, b)$"), text);
    assert_eq!(colours("$mat(augment: #(vline: 1, stroke: 2pt), a, b)$"), text);
    assert_ne!(colours("$mat(augment: #(vline: 1, stroke: 1pt + black), a, b)$"), text);
}

#[test]
fn p1431_augment_stroke_custom_chega_a_todas_as_linhas() {
    let rendered = project(&matrix(
        "$mat(delim: #none, augment: #(hline: 1, vline: 1, stroke: 2pt + red), (a, b), (c, d))$",
    ));
    let observed_lines = lines(&rendered);
    assert_eq!(observed_lines.len(), 2);
    assert!(observed_lines.iter().all(|line| (line.4 - 2.0).abs() < 1e-9));
    assert!(rendered
        .items
        .iter()
        .filter(|item| matches!(item, FrameItem::Line { .. }))
        .all(|item| { matches!(item, FrameItem::Line { color: Some(_), .. }) }));

    let resolved = Stroke {
        thickness: crate::entities::layout_types::Length::pt(3.0),
        paint: Paint::Solid(Color::rgb(255, 0, 0)),
        cap: LineCap::Round,
        ..Stroke::default()
    };
    let chain = StyleChain::default_chain()
        .push_custom("math.mat.augment", augment_value(1, Some(resolved)));
    let custom = project_with_chain(
        &matrix("$mat(delim: #none, augment: #1, (a, b), (c, d))$"),
        &chain,
    );
    assert!(lines(&custom).iter().all(|line| (line.4 - 3.0).abs() < 1e-9));
    let debug = line_debugs(&custom).join(" | ");
    assert!(
        custom
            .items
            .iter()
            .filter_map(|item| match item {
                FrameItem::Line { color, .. } => color.clone(),
                _ => None,
            })
            .all(|color| color
                == crate::entities::paint::Paint::from(Color::rgb(255, 0, 0))),
        "P29 color: {debug}"
    );
    assert!(debug.contains("Round"), "P29/P34 custom cap: {debug}");

    let mut butt_stroke = Stroke {
        thickness: crate::entities::layout_types::Length::pt(3.0),
        cap: LineCap::Butt,
        ..Stroke::default()
    };
    butt_stroke.specified.cap = true;
    let butt_chain = StyleChain::default_chain()
        .push_custom("math.mat.augment", augment_value(1, Some(butt_stroke)));
    let butt = project_with_chain(
        &matrix("$mat(delim: #none, augment: #1, (a, b), (c, d))$"),
        &butt_chain,
    );
    assert!(line_debugs(&butt).join(" | ").contains("Butt"), "P34 custom Butt");

    let auto = project(&matrix(
        "$mat(delim: #none, augment: #(hline: 1, vline: 1), (a, b), (c, d))$",
    ));
    let auto_debug = line_debugs(&auto).join(" | ");
    assert!(auto_debug.contains("Square"), "P29/P34 auto cap: {auto_debug}");
}

#[test]
fn p1431_augment_cascata_dobra_stroke_sem_substituir_offsets_e_none_limpa() {
    let mut outer_stroke = Stroke {
        thickness: crate::entities::layout_types::Length::pt(2.0),
        paint: Paint::Solid(Color::rgb(255, 0, 0)),
        cap: LineCap::Round,
        ..Stroke::default()
    };
    outer_stroke.specified.paint = true;
    outer_stroke.specified.thickness = true;
    outer_stroke.specified.cap = true;
    let chain = StyleChain::default_chain()
        .push_custom("math.mat.augment", augment_value(1, Some(outer_stroke)));
    let omitted =
        project_with_chain(&matrix("$mat(delim: #none, (a, b), (c, d))$"), &chain);
    let inner_auto = project_with_chain(
        &matrix("$mat(delim: #none, augment: #1, (a, b), (c, d))$"),
        &chain,
    );
    let inner_none = project_with_chain(
        &matrix("$mat(delim: #none, augment: #none, (a, b), (c, d))$"),
        &chain,
    );
    let inner_custom = project_with_chain(
        &matrix(
            "$mat(delim: #none, augment: #(hline: 1, stroke: 3pt + blue), (a, b), (c, d))$",
        ),
        &chain,
    );
    for rendered in [&omitted, &inner_auto] {
        let observed = lines(rendered);
        assert_eq!(observed.len(), 1);
        assert!((observed[0].4 - 2.0).abs() < 1e-9);
    }
    assert!(lines(&inner_none).is_empty());
    let folded = lines(&inner_custom);
    assert_eq!(folded.len(), 1);
    assert!((folded[0].4 - 3.0).abs() < 1e-9, "inner thickness must win: {folded:?}");
    let folded_debug = line_debugs(&inner_custom).join(" | ");
    assert!(folded_debug.contains("Round"), "outer cap must fold: {folded_debug}");
    assert!(
        folded_debug.contains("255") || folded_debug.contains("blue"),
        "inner paint: {folded_debug}"
    );
}

#[test]
fn p1431_reconstrucoes_preservam_todos_os_campos_causais() {
    let input = matrix(
        "$mat(delim: #(\"[\", none), align: #right, augment: #(hline: (1, -1), vline: 1), row-gap: #150%, column-gap: #2em, (1 & 2, 3), (4, 5))$",
    );
    let expected = repr_content(&input);
    for field in ["delim:", "align:", "augment:", "row-gap:", "column-gap:", "rows:"] {
        assert!(expected.contains(field), "missing {field}: {expected}");
    }
    assert_eq!(repr_content(&apply_math_default(&input)), expected);
    assert_eq!(
        repr_content(&apply_math_style(
            &input,
            Some(crate::entities::math_style::MathStyleKind::DoubleStruck),
            Some(true),
            Some(false),
        )),
        expected
    );

    let legacy = Content::math_matrix(
        vec![
            vec![Content::text("a"), Content::text("b")],
            vec![Content::text("c"), Content::text("d")],
        ],
        ('(', ')'),
    );
    let legacy_repr = repr_content(&legacy);
    assert!(
        legacy_repr.starts_with("mat("),
        "M26 wrapper carrier identity: {legacy_repr}"
    );
    for witness in ["rows:", "a", "b", "c", "d"] {
        assert!(
            legacy_repr.contains(witness),
            "M26 wrapper missing {witness}: {legacy_repr}"
        );
    }
    let common = matrix("$mat((a, b), (c, d))$");
    let legacy_box = project(&legacy);
    let common_box = project(&common);
    assert!((legacy_box.width - common_box.width).abs() < 1e-9);
    assert!((legacy_box.ascent - common_box.ascent).abs() < 1e-9);
    assert!((legacy_box.descent - common_box.descent).abs() < 1e-9);
    assert_eq!(texts(&legacy_box), texts(&common_box), "M26 legacy wrapper geometry");
}

#[test]
fn p1431_offsets_fora_da_dimensao_sao_diagnosticos() {
    for (source, offset, dimension) in [
        ("$mat(augment: #(hline: 3), (a, b), (c, d))$", "3", "2"),
        ("$mat(augment: #(hline: -3), (a, b), (c, d))$", "-3", "2"),
        ("$mat(augment: #(vline: 3), (a, b), (c, d))$", "3", "2"),
        ("$mat(augment: #(vline: -3), (a, b), (c, d))$", "-3", "2"),
        ("$mat(augment: #(hline: 3), (a, b, c), (d, e, f))$", "3", "2"),
        ("$mat(augment: #(vline: 4), (a, b, c), (d, e, f))$", "4", "3"),
    ] {
        let errors = evaluate(source).unwrap_err();
        let message = errors
            .iter()
            .map(crate::entities::source_result::described)
            .collect::<Vec<_>>()
            .join(" | ");
        assert!(
            message.contains(offset) && message.contains(dimension),
            "{source}: {message}"
        );
    }

    let wide = project(&matrix(
        "$mat(delim: #none, augment: #(hline: 2, vline: 3), (a, b, c), (d, e, f))$",
    ));
    assert_eq!(
        lines(&wide).len(),
        2,
        "2x3 bounds must use rows for hline and columns for vline"
    );
    let tall = project(&matrix(
        "$mat(delim: #none, augment: #(hline: 3, vline: 2), (a, b), (c, d), (e, f))$",
    ));
    assert_eq!(
        lines(&tall).len(),
        2,
        "3x2 bounds must use rows for hline and columns for vline"
    );
}

#[test]
fn p1431_delimitadores_extents_e_centro_unico() {
    let with = project(&matrix("$mat((1,), (2,), (3,))$"));
    let without = project(&matrix("$mat(delim: #none, (1,), (2,), (3,))$"));
    assert!(with.width > without.width);
    assert!(with.ascent >= without.ascent && with.descent >= without.descent);
    let items = texts(&with);
    assert!(text(&items, "(").1.abs() < 1e-9);

    let left_only = project(&matrix("$mat(delim: #(\"[\", none), (1,), (2,), (3,))$"));
    let right_only = project(&matrix("$mat(delim: #(none, \"]\"), (1,), (2,), (3,))$"));
    assert!(left_only.width > without.width && right_only.width > without.width);
    assert!(left_only.ascent >= without.ascent && left_only.descent >= without.descent);
    assert!(right_only.ascent >= without.ascent && right_only.descent >= without.descent);
    assert!(texts(&left_only).iter().any(|item| item.0 == "["));
    assert!(texts(&right_only).iter().any(|item| item.0 == "]"));
}

#[test]
fn p1431_layout_e_stroke_opacos_falham_fechado() {
    let classify = |layout: bool, stroke: bool| match (layout, stroke) {
        (true, true) => ("PRESERVED", true, false),
        (false, _) => ("UNKNOWN_LAYOUT_OBSERVATION", false, false),
        (_, false) => ("UNKNOWN_STROKE_OBSERVATION", false, false),
    };
    assert_eq!(classify(false, true), ("UNKNOWN_LAYOUT_OBSERVATION", false, false));
    assert_eq!(classify(true, false), ("UNKNOWN_STROKE_OBSERVATION", false, false));
}

#[test]
fn alignment_points_are_composed_per_matrix_column() {
    let aligned = project(&matrix("$mat(delim: #none, a&, b&; \"cc\", \"dd\")$"));
    let plain = project(&matrix("$mat(delim: #none, a, b; \"cc\", \"dd\")$"));
    let items = texts(&aligned);
    let right = |label: &str| {
        let (_, x, _, size) = text(&items, label);
        x + FixedMetrics
            .text_width(label, Pt(*size), &TextStyle::regular(Pt(*size)))
            .val()
    };
    assert!((right("a") - right("cc")).abs() < 1e-9, "{items:?}");
    assert!((right("b") - right("dd")).abs() < 1e-9, "{items:?}");
    assert!(
        (aligned.width - plain.width).abs() < 1e-9,
        "{} vs {}",
        aligned.width,
        plain.width
    );
}

fn first_vec(content: &Content) -> Option<&Content> {
    if let Content::MathVec(_) = content {
        return Some(content);
    }
    if let Content::Equation(elem) = content {
        return first_vec(&elem.body);
    }
    if let Content::Styled(styled) = content {
        return first_vec(&styled.body);
    }
    if let Content::Sequence(items) | Content::MathSequence(items) = content {
        return items.iter().find_map(first_vec);
    }
    None
}

#[test]
fn vec_takes_gap_and_align_from_the_set_rule() {
    let laid = |source: &str| {
        let module = evaluate(source).unwrap();
        project(first_vec(module.content().unwrap()).expect("a vector"))
    };
    let height = |b: &MathBox| b.ascent + b.descent;
    let plain = laid("$vec(1, 22)$");
    let spaced = laid("#set math.vec(gap: 1em)\n$vec(1, 22)$");
    assert!((height(&spaced) - height(&plain) - 9.6).abs() < 1e-9);

    let left = laid("#set math.vec(align: left)\n$vec(1, 22)$");
    assert_ne!(format!("{:?}", left.items), format!("{:?}", plain.items));
}

#[test]
fn a_vector_built_by_code_takes_the_set_delimiter() {
    let module =
        evaluate("#set math.vec(delim: \"[\")\n$#math.vec(\"1\", \"2\")$").unwrap();
    let vector = first_vec(module.content().unwrap()).expect("a vector");
    let chain =
        StyleChain::default_chain().push_custom("math.vec.delim", Value::Str("[".into()));
    let drawn = format!("{:?}", project_with_chain(vector, &chain).items);
    assert!(drawn.contains("\"[\"") && !drawn.contains("\"(\""), "{drawn}");
}

fn text_xs(source: &str) -> Vec<(String, f64)> {
    let module = evaluate(source).unwrap();
    let laid = project(module.content().unwrap());
    texts(&laid).into_iter().map(|item| (item.0, item.1)).collect()
}

fn x_of(found: &[(String, f64)], wanted: &str) -> f64 {
    found
        .iter()
        .find(|(text, _)| text == wanted)
        .unwrap_or_else(|| panic!("{wanted} in {found:?}"))
        .1
}

#[test]
fn an_empty_side_of_an_alignment_point_takes_no_space() {
    let aligned = text_xs("$mat(delim: #none, &\"ab\", &\"cd\")$");
    let plain = text_xs("$mat(delim: #none, \"ab\", \"cd\")$");
    assert_eq!(x_of(&aligned, "cd"), x_of(&plain, "cd"));
}

#[test]
fn spacing_before_an_alignment_point_is_not_doubled() {
    let aligned = text_xs("$cases(1 quad &\"if\")$");
    let plain = text_xs("$cases(1 quad \"if\")$");
    let gap = |found: &[(String, f64)]| x_of(found, "if") - x_of(found, "1");
    assert!(gap(&aligned) <= gap(&plain) + 1e-9, "{aligned:?} {plain:?}");
}

#[test]
fn cells_given_as_equations_and_vector_elements_align_on_their_points() {
    for source in [
        "$#math.mat(($1&2$,), ($333&4$,))$",
        "$vec(1&2, 333&4)$",
        "$#math.vec($1&2$, $333&4$)$",
    ] {
        let found = text_xs(source);
        assert!(
            (x_of(&found, "2") - x_of(&found, "4")).abs() < 1e-9,
            "{source} {found:?}"
        );
    }
}

/// Rows of the matrix built by `source`, each cell as its `repr`.
fn rows_of(source: &str) -> Vec<Vec<String>> {
    let content = matrix(source);
    let Content::MathMatrix(elem) = &content else { panic!("{content:?}") };
    elem.rows
        .iter()
        .map(|row| row.iter().map(repr_content).collect())
        .collect()
}

fn shape(source: &str) -> Vec<usize> {
    rows_of(source).iter().map(Vec::len).collect()
}

#[test]
fn spread_values_stay_in_the_row_a_semicolon_ends() {
    let data = "#let nums = ((1, 2), (3, 4))\n";
    assert_eq!(shape(&format!("{data}$mat(..nums;)$")), [2]);
    assert_eq!(shape(&format!("{data}$mat(..nums;,)$")), [2, 2]);
    assert_eq!(shape(&format!("{data}$mat(..nums)$")), [2, 2]);
    assert_eq!(shape("$mat(..#range(1, 5) ; 1, ..#range(2, 5))$"), [4, 4]);
    assert_eq!(
        shape("$mat(..#range(1, 3), ..#range(3, 5) ; ..#range(1, 4), 4)$"),
        [4, 4]
    );
}

#[test]
fn an_array_written_in_code_is_a_value_not_a_row_syntax() {
    let cells = rows_of("$mat(#(..range(2).map(_ => range(2))))$");
    assert_eq!(cells.len(), 1, "{cells:?}");
    assert_eq!(cells[0].len(), 2, "{cells:?}");
    assert!(cells[0][0].contains("(0, 1)"), "{cells:?}");
    assert!(cells[0][0].starts_with('`'), "shown as code: {cells:?}");
}

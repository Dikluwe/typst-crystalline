//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/word_layout.md
//! @prompt-hash e52fec86
//! @layer L1
//! @updated 2026-10-24

#![allow(deprecated)] // Preserve the existing Text fallback emission.
use super::{
    break_selection::{self, Decision},
    text_measure, FontMetrics, ImageSizer, Layouter,
};
use crate::entities::{
    corners::Corners,
    geometry::ShapeKind,
    layout_types::{FrameItem, Point, Pt},
};

pub(super) fn word<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    text: &str,
) {
    super::text_baseline::admit(layouter);
    if super::word_segment::word_needs_line_segmentation(text) {
        return super::word_segment::layout_segmented_word(layouter, text);
    }
    let width = text_measure::word(&layouter.metrics, text, &layouter.style);
    let hyphenate = match layouter.chain.custom("text.hyphenate") {
        Some(crate::entities::value::Value::Bool(value)) => *value,
        _ => matches!(
            layouter.chain.custom("par.justify"),
            Some(crate::entities::value::Value::Bool(true))
        ),
    };
    let mut boundary = layouter
        .text_tracking_state
        .boundary(&layouter.regions.current.current_line, &layouter.style);
    let decision = break_selection::word(
        &layouter.metrics,
        &layouter.style,
        text,
        width,
        layouter.regions.current.cursor_x.0 + boundary.0,
        super::paragraph_indent::bounds(layouter).1,
        super::paragraph_indent::bounds(layouter).0,
        hyphenate,
    );
    let end = layouter.regions.current.cursor_x.0 + boundary.0 + width.0;
    if end > super::paragraph_indent::bounds(layouter).1 {
        let pieces = breakable_pieces(text);
        if pieces.len() > 1 {
            for piece in pieces {
                layouter.layout_word(piece);
            }
            return;
        }
    }
    match decision {
        Decision::Keep => {}
        Decision::Wrap => {
            boundary = Pt(0.0);
            layouter.flush_continued_line();
            super::text_baseline::admit(layouter);
        }
        Decision::Hyphenate { prefix, replacement, width, rest } => {
            layouter.regions.current.cursor_x += boundary;
            push_text(layouter, prefix.into(), width, Some(&replacement));
            layouter.regions.current.cursor_x += width;
            layouter.flush_continued_line();
            layouter.layout_word(&rest);
            return;
        }
    }
    layouter.regions.current.cursor_x += boundary;
    push_text(layouter, text.into(), width, None);
    layouter.regions.current.cursor_x += width;
}

fn breakable_pieces(word: &str) -> Vec<&str> {
    let start = match word.find("://") {
        Some(colon) => Some(
            word[..colon]
                .rfind(|c: char| !(c.is_ascii_alphanumeric() || "+-.".contains(c)))
                .map_or(0, |i| i + word[i..].chars().next().map_or(1, char::len_utf8)),
        ),
        None => word.find("www."),
    };
    let Some(start) = start else {
        return vec![word];
    };
    let (link, _) = crate::compiler::lexer::link_prefix(&word[start..]);
    let mut pieces = Vec::new();
    let mut from = 0;
    for end in link_breaks(link) {
        if start + end < word.len() && start + end > from {
            pieces.push(&word[from..start + end]);
            from = start + end;
        }
    }
    pieces.push(&word[from..]);
    pieces
}

fn link_breaks(link: &str) -> Vec<usize> {
    #[derive(Clone, Copy, PartialEq)]
    enum Class {
        Alphabetic,
        Digit,
        Open,
        Other,
    }
    let class = |c: char| {
        if c.is_alphabetic() {
            Class::Alphabetic
        } else if c.is_numeric() {
            Class::Digit
        } else if matches!(c, '(' | '[') {
            Class::Open
        } else {
            Class::Other
        }
    };
    let mut breaks = Vec::new();
    let mut offset = 0;
    let mut previous = Class::Other;
    for (end, c) in link.char_indices() {
        let current = class(c);
        let changes = if current == Class::Other {
            previous == Class::Other
        } else {
            current != previous
        };
        if end > 0 && previous != Class::Open && changes {
            let piece = &link[offset..end];
            if piece.len() < 16 {
                offset = end;
                breaks.push(offset);
            } else {
                for c in piece.chars() {
                    offset += c.len_utf8();
                    breaks.push(offset);
                }
            }
        }
        previous = current;
    }
    breaks
}

pub(super) fn chunk<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    text: &str,
) {
    super::text_baseline::admit(layouter);
    let width = text_measure::word(&layouter.metrics, text, &layouter.style);
    let mut boundary = layouter
        .text_tracking_state
        .boundary(&layouter.regions.current.current_line, &layouter.style);
    if break_selection::should_wrap(
        width,
        layouter.regions.current.cursor_x.0 + boundary.0,
        super::paragraph_indent::bounds(layouter).1,
        super::paragraph_indent::bounds(layouter).0,
    ) {
        boundary = Pt(0.0);
        layouter.flush_continued_line();
        super::text_baseline::admit(layouter);
    }
    layouter.regions.current.cursor_x += boundary;
    push_text(layouter, text.into(), width, None);
    layouter.regions.current.cursor_x += width;
}

fn push_text<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    text: ecow::EcoString,
    width: Pt,
    replacement: Option<&str>,
) {
    super::bibliography::emit_pending_prefix(layouter);
    if layouter.style.highlight.is_some() || layouter.style.highlight_stroke.is_some() {
        let fill = layouter.style.highlight.clone();
        let (ascender, line_height) = layouter
            .metrics
            .vertical_metrics(layouter.style.size, &layouter.style);
        let size_pt = layouter.style.size.val();
        let extent_pt = layouter
            .style
            .highlight_extent
            .map(|e| e.resolve_pt(size_pt))
            .unwrap_or(0.0);
        let shape_kind = match layouter.style.highlight_radius {
            Some(r) if r.resolve_pt(size_pt) > 0.0 => super::resolve_shape_kind(
                &ShapeKind::RoundedRect { radii: Corners::uniform(r) },
                layouter.style.size,
            ),
            _ => ShapeKind::Rect,
        };
        layouter.regions.current.current_line.push(FrameItem::Shape {
            pos: Point {
                x: Pt(layouter.regions.current.cursor_x.0 - extent_pt)
                    + layouter.text_horizontal_offset,
                y: layouter.baseline_y() - ascender,
            },
            kind: shape_kind,
            width: width.0 + 2.0 * extent_pt,
            height: line_height.0,
            fill: fill.map(crate::entities::frame_paint::FramePaint::Solid),
            stroke: None,
            fill_rule: Default::default(),
            parent_bbox_at_emit: None,
        });
    }
    if replacement.is_none() {
        kern_attached(layouter, &text, width);
    }
    let visual = FrameItem::Text {
        pos: Point {
            x: layouter.regions.current.cursor_x + layouter.text_horizontal_offset,
            y: layouter.baseline_y(),
        },
        text,
        style: layouter.style.clone(),
        bidi: layouter.text_bidi.clone(),
    };
    let item = match replacement {
        Some(text) => {
            FrameItem::TextReplacement { text: text.into(), items: vec![visual] }
        }
        None => visual,
    };
    layouter.line_optical_overhang = Some(!matches!(
        layouter.chain.custom("text.overhang"),
        Some(crate::entities::value::Value::Bool(false))
    ));
    layouter.regions.current.current_line.push(item);
    layouter.text_run_last = Some((
        layouter.regions.current.current_line.len() - 1,
        layouter.text_run_boundary,
        layouter.regions.current.cursor_x.0 + layouter.text_horizontal_offset.0,
    ));
    layouter.text_tracking_state.record();
}

/// Place text attached to the previous run of the same style as shaping one run would.
///
/// The previous item is never changed, so checkpoints that truncate the line stay
/// valid; the cursor moves by the pair adjustment the joined text measures.
// ref: lab/typst-original/crates/typst-layout/src/inline/collect.rs:409-415
fn kern_attached<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    text: &str,
    width: Pt,
) {
    if layouter.style.highlight.is_some()
        || layouter.style.highlight_stroke.is_some()
        || layouter.style.tracking.is_some()
        || layouter.text_bidi.is_some()
        || layouter.style.dir == Some(crate::entities::dir::Dir::RTL)
        || super::paragraph::line_direction(layouter)
            == Some(crate::entities::dir::Dir::RTL)
    {
        return;
    }
    let here = layouter.regions.current.cursor_x.0 + layouter.text_horizontal_offset.0;
    let line = layouter.regions.current.current_line.len();
    let Some(FrameItem::Text { pos, text: previous, style, bidi: None }) =
        layouter.regions.current.current_line.last()
    else {
        return;
    };
    if line == 0
        || layouter.text_run_last != Some((line - 1, layouter.text_run_boundary, pos.x.0))
        || *style != layouter.style
        || (pos.y.0 - layouter.baseline_y().0).abs() > 0.001
    {
        return;
    }
    let before = text_measure::word(&layouter.metrics, previous, style);
    if (pos.x.0 + before.0 - here).abs() > 0.01 {
        return;
    }
    let mut joined = previous.to_string();
    joined.push_str(text);
    let after = text_measure::word(&layouter.metrics, &joined, style);
    let adjustment = after.0 - before.0 - width.0;
    if adjustment.is_finite() {
        layouter.regions.current.cursor_x += Pt(adjustment);
    }
}

#[cfg(test)]
mod policy_tests {
    use super::*;
    use crate::entities::{content::Content, layout_types::TextStyle, value::Value};
    fn emitted_hyphen(policy: Option<Value>, justify: bool) -> bool {
        use comemo::Track;
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let mut l = Layouter::new(
            super::super::FixedMetrics,
            crate::entities::image_sizer::NullImageSizer,
            12.0,
            (&intr as &dyn crate::entities::introspector::Introspector).track(),
        );
        l.page_config.width = 70.0;
        l.page_config.height = 400.0;
        l.page_config.margin = crate::entities::layout_types::PageMargins::uniform(0.0);
        l.page_config.margin_spec =
            crate::entities::layout_types::PageMarginSpec::uniform(0.0);
        l.regions.current.width = 70.0;
        l.regions.current.height = 400.0;
        l.regions.current.cursor_x = Pt(0.0);
        l.regions.current.line_start_x = Pt(0.0);
        l.regions.current.cursor_y = Pt(0.0);
        l.style = TextStyle::regular(Pt(12.0));
        l.style.lang = Some("pt".parse().unwrap());
        l.chain = l.chain.push_custom("par.justify", Value::Bool(justify));
        if let Some(value) = policy {
            l.chain = l.chain.push_custom("text.hyphenate", value);
        }
        l.layout_content(&Content::text("xx representação"));
        let doc = l.finish();
        let text = doc.pages.iter().map(|p| p.plain_text()).collect::<Vec<_>>().join(" ");
        assert_eq!(
            text.replace('\u{ad}', "").split_whitespace().collect::<String>(),
            "xxrepresentação"
        );
        text.contains('\u{ad}')
    }
    #[test]
    fn break_policy_absent_and_auto_follow_justify() {
        assert!(!emitted_hyphen(None, false));
        assert!(!emitted_hyphen(Some(Value::Auto), false));
        assert!(emitted_hyphen(None, true));
        assert!(emitted_hyphen(Some(Value::Auto), true));
    }
    #[test]
    fn break_policy_explicit_boolean_overrides_justify() {
        assert!(!emitted_hyphen(Some(Value::Bool(false)), true));
        assert!(emitted_hyphen(Some(Value::Bool(true)), false));
    }
}

/// Emit a measured fragment without choosing another break.
pub(super) fn prepared<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    text: &str,
    width: Pt,
    style: &crate::entities::layout_types::TextStyle,
    replacement: Option<&str>,
) {
    let previous = layouter.style.clone();
    layouter.style = style.clone();
    layouter.ensure_text_baseline();
    super::paragraph_indent::admit(layouter);
    push_text(layouter, text.into(), width, replacement);
    layouter.regions.current.cursor_x += width;
    layouter.style = previous;
}

#[cfg(test)]
mod identity_tests {
    use super::super::FixedMetrics;
    use super::*;
    use crate::entities::{
        content::Content,
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{PageMarginSpec, PageMargins, TextStyle},
        value::Value,
    };
    use comemo::Track;

    fn selected_text(global: bool) -> String {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            12.0,
            (&intr as &dyn Introspector).track(),
        );
        l.page_config.width = 70.0;
        l.page_config.height = 400.0;
        l.page_config.margin = PageMargins::uniform(0.0);
        l.page_config.margin_spec = PageMarginSpec::uniform(0.0);
        l.regions.current.width = 70.0;
        l.regions.current.height = 400.0;
        l.regions.current.cursor_x = Pt(0.0);
        l.regions.current.line_start_x = Pt(0.0);
        l.regions.current.cursor_y = Pt(0.0);
        l.style = TextStyle::regular(Pt(12.0));
        l.style.lang = Some("pt".parse().unwrap());
        l.chain = l.chain.push_custom("text.hyphenate", Value::Bool(true));
        l.chain = l.chain.push_custom("par.linebreaks", Value::Str("simple".into()));
        if global {
            l.layout_content(&Content::text("xx representação"));
        } else {
            word(&mut l, "xx");
            l.regions.current.cursor_x += Pt(6.0);
            word(&mut l, "representação");
        }
        l.flush_line();
        chunk(&mut l, "literal-");
        let doc = l.finish();
        doc.pages.iter().map(|p| p.plain_text()).collect::<Vec<_>>().join(" ")
    }
    #[test]
    fn discretionary_identity_global_retains_shy_and_literal_hyphen() {
        let text = selected_text(true);
        assert!(text.contains('\u{ad}'), "{text:?}");
        assert_eq!(text.matches('-').count(), 1, "{text:?}");
        assert_eq!(
            text.replace('\u{ad}', "").split_whitespace().collect::<String>(),
            "xxrepresentaçãoliteral-"
        );
    }
    #[test]
    fn discretionary_identity_incremental_retains_shy_and_literal_hyphen() {
        let text = selected_text(false);
        assert!(text.contains('\u{ad}'), "{text:?}");
        assert_eq!(text.matches('-').count(), 1, "{text:?}");
        assert_eq!(
            text.replace('\u{ad}', "").split_whitespace().collect::<String>(),
            "xxrepresentaçãoliteral-"
        );
    }
}

#[cfg(test)]
mod tracking_boundary_tests {
    use super::*;
    use crate::entities::{
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{Length, PageMargins, TextSeparatorOrigin, TextStyle},
    };
    use comemo::Track;
    fn make(
        intr: &dyn Introspector,
    ) -> Layouter<'_, super::super::FixedMetrics, NullImageSizer> {
        let mut l =
            Layouter::new(super::super::FixedMetrics, NullImageSizer, 12.0, intr.track());
        l.style = TextStyle::regular(Pt(12.0));
        l.style.tracking = Some(Length::pt(0.2));
        l.page_config.margin = PageMargins::uniform(0.0);
        l.regions.current.width = 400.0;
        l.regions.current.cursor_x = Pt(0.0);
        l.regions.current.line_start_x = Pt(0.0);
        l
    }
    #[test]
    fn tracked_fragment_boundary_affects_selection_and_resets_after_wrap() {
        let intr = TagIntrospector::empty();
        let mut l = make(&intr);
        let w = text_measure::word(&l.metrics, "aa", &l.style).0;
        l.regions.current.width = 2.0 * w + 0.1;
        word(&mut l, "aa");
        let first_y = l.baseline_y();
        word(&mut l, "aa");
        assert!(l.baseline_y().0 > first_y.0);
        let FrameItem::Text { pos, .. } = l.regions.current.current_line.last().unwrap()
        else {
            panic!()
        };
        assert_eq!(pos.x, Pt(0.0));
        assert!((l.regions.current.cursor_x.0 - w).abs() < 1e-10);
    }
    #[test]
    fn tracked_repeated_spaces_and_adjacent_fragments_count_pairs_once() {
        let intr = TagIntrospector::empty();
        for t in [0.2, -0.2, 0.0] {
            for n in 0..=3 {
                let mut l = make(&intr);
                l.style.tracking = Some(Length::pt(t));
                let w = text_measure::word(&l.metrics, "aa", &l.style).0;
                let space = text_measure::space(&l.metrics, &l.style).0;
                word(&mut l, "aa");
                for _ in 0..n {
                    super::super::space::advance(&mut l, TextSeparatorOrigin::Literal);
                }
                chunk(&mut l, "aa");
                let FrameItem::Text { pos, .. } =
                    l.regions.current.current_line.last().unwrap()
                else {
                    panic!()
                };
                assert!(
                    (pos.x.0 - (w + n as f64 * space + (n + 1) as f64 * t)).abs() < 1e-10
                );
                assert!(
                    (l.regions.current.cursor_x.0
                        - (2.0 * w + n as f64 * space + (n + 1) as f64 * t))
                        .abs()
                        < 1e-10
                );
            }
        }
    }
}

#[cfg(test)]
mod link_break_tests {
    use super::breakable_pieces;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::content::Content;
    use crate::entities::image_sizer::NullImageSizer;
    use crate::entities::introspector::{Introspector, TagIntrospector};
    use crate::entities::layout_types::{FrameItem, Pt};
    use comemo::Track;

    fn lines(width: f64, text: &str) -> Vec<(String, f64)> {
        let intr = TagIntrospector::empty();
        let mut layouter = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn Introspector).track(),
        );
        layouter.page_config.width = width;
        layouter.page_config.margin =
            crate::entities::layout_types::PageMargins::uniform(0.0);
        layouter.regions.current.width = width;
        layouter.regions.current.cursor_x = Pt(0.0);
        layouter.regions.current.line_start_x = Pt(0.0);
        layouter.layout_content(&Content::text(text));
        let doc = layouter.finish();
        super::super::tests::frame_items_recursive(&doc.pages[0].items)
            .into_iter()
            .filter_map(|item| match item {
                FrameItem::Text { text, pos, .. } => Some((text.to_string(), pos.y.0)),
                _other => None,
            })
            .collect()
    }

    #[test]
    fn a_link_that_does_not_fit_breaks_into_lines() {
        let url = "https://example.com/aaaa/bbbb";
        let items = lines(70.0, url);
        assert!(items.iter().any(|item| item.1 > items[0].1), "{items:?}");
        assert_eq!(items.iter().map(|item| item.0.as_str()).collect::<String>(), url);
    }

    #[test]
    fn a_link_that_fits_stays_one_run() {
        let url = "https://example.com/a";
        assert_eq!(lines(900.0, url).len(), 1);
    }

    #[test]
    fn a_link_breaks_between_its_parts() {
        assert_eq!(
            breakable_pieces("https://example.com/a1"),
            vec!["https:", "/", "/", "example.", "com/", "a", "1"]
        );
        assert_eq!(breakable_pieces("example.com/abc"), vec!["example.com/abc"]);
    }
}

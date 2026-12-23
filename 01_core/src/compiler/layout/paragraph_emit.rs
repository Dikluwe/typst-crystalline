//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/paragraph_emit.md
//! @prompt-hash a7d99d58
//! @layer L1
//! @updated 2026-09-30

use super::{
    paragraph_prepare::{Gap, Prepared},
    paragraph_select::{before_gap, before_word, measure, Line},
    FontMetrics, ImageSizer, Layouter,
};
use crate::entities::layout_types::{FrameItem, Point, Pt};
fn emit_gap<M: FontMetrics, S: ImageSizer>(
    l: &mut Layouter<M, S>,
    gap: &Gap,
    width: f64,
) {
    let y = l.regions.current.cursor_y
        + Pt(gap.style.baseline_offset.resolve_pt(gap.style.size.val()));
    l.regions.current.current_line.push(FrameItem::TextSeparator {
        pos: Point { x: l.regions.current.cursor_x, y },
        advance: Pt(width),
        style: gap.style.clone(),
        origin: gap.origin,
        bidi: None,
    });
    l.regions.current.cursor_x += Pt(width);
    l.justify_opportunities.push(l.regions.current.cursor_x.0);
}
pub(super) fn emit_product<M: FontMetrics, S: ImageSizer>(
    l: &mut Layouter<M, S>,
    product: &super::paragraph_session::Product,
    width: f64,
    justify: bool,
) {
    let _ = emit_source_product(l, product, width, justify, false);
}

// Only the terminal line can hand its retained width to the source boundary.
pub(super) fn emit_source_product<M: FontMetrics, S: ImageSizer>(
    l: &mut Layouter<M, S>,
    product: &super::paragraph_session::Product,
    width: f64,
    justify: bool,
    lend: bool,
) -> Option<super::paragraph_paint::CloseTail> {
    let identity = product.paintable.then_some(&product.paint_id);
    match (&product.hyphenated, identity) {
        (Some(lines), Some(id)) => {
            emit_prepared_impl(l, lines, width, justify, Some(id), lend)
        }
        (None, Some(id)) => emit_impl(
            l,
            &product.prepared,
            &product.lines,
            width,
            justify,
            Some(id),
            lend,
        ),
        (Some(lines), None) => {
            emit_prepared_lines(l, lines, width, justify);
            None
        }
        (None, None) => {
            emit(l, &product.prepared, &product.lines, width, justify);
            None
        }
    }
}

pub(super) fn emit<M: FontMetrics, S: ImageSizer>(
    l: &mut Layouter<M, S>,
    p: &Prepared,
    lines: &[Line],
    width: f64,
    justify: bool,
) {
    let _ = emit_impl(l, p, lines, width, justify, None, false);
}
fn emit_impl<M: FontMetrics, S: ImageSizer>(
    l: &mut Layouter<M, S>,
    p: &Prepared,
    lines: &[Line],
    width: f64,
    justify: bool,
    identity: Option<&std::sync::Arc<()>>,
    lend: bool,
) -> Option<super::paragraph_paint::CloseTail> {
    super::paragraph_indent::start(l);
    let mut tail = None;
    let saved = l.style.clone();
    let pagination = super::paragraph_pagination::certify_selected(l, p, lines);
    for (index, &line) in lines.iter().enumerate() {
        super::paragraph_pagination::admit(l, pagination, index, lines.len());
        tail = emit_line(
            l,
            p,
            line,
            width,
            LineMode { justify, continued: index + 1 < lines.len(), lend },
            identity.map(|id| (id, index)),
        );
    }
    l.style = saved;
    tail
}
#[derive(Clone, Copy)]
struct LineMode {
    justify: bool,
    continued: bool,
    lend: bool,
}

fn emit_line<M: FontMetrics, S: ImageSizer>(
    l: &mut Layouter<M, S>,
    p: &Prepared,
    line: Line,
    width: f64,
    mode: LineMode,
    identity: Option<(&std::sync::Arc<()>, usize)>,
) -> Option<super::paragraph_paint::CloseTail> {
    let LineMode { justify, continued, lend } = mode;
    let width = super::paragraph_indent::current_width(l, width);
    let m = measure(p, line);
    let original_delta = width + p.right_overhang - m.width;
    let optical =
        if p.right_overhang == 0.0 && (original_delta < 0.0 || (justify && continued)) {
            p.words
                .get(line.end.saturating_sub(1))
                .and_then(|word| {
                    word.fragments.last().map(|fragment| {
                        if fragment.overhang {
                            super::optical_margin::text_amount(
                                &l.metrics,
                                &fragment.text,
                                &fragment.style,
                                line.end - line.start > 1 || word.fragments.len() > 1,
                            )
                        } else {
                            0.0
                        }
                    })
                })
                .unwrap_or(0.0)
        } else {
            0.0
        };
    let delta = original_delta + optical;
    let (proportional, extra) = if delta < 0.0 && m.spaces > 0.0 {
        ((delta / m.spaces).max(-1.0 / 3.0), 0.0)
    } else if justify && continued && m.count > 0 {
        let ratio = (delta / m.spaces).min(0.5);
        (ratio, (delta - ratio * m.spaces).max(0.0) / (m.count as f64))
    } else {
        (0.0, 0.0)
    };
    let next = if line.start < line.end {
        emit_word(l, p, line, line.start, proportional, extra);
        line.start + 1
    } else {
        line.start
    };
    let run = |l: &mut Layouter<M, S>| {
        for i in next..line.end {
            emit_word(l, p, line, i, proportional, extra);
        }
        let trailing = if line.end < p.words.len() {
            &p.words[line.end].before
        } else {
            &p.trailing
        };
        for gap in trailing {
            l.regions.current.cursor_x += Pt(p.tracking());
            emit_gap(l, gap, gap.width);
        }
    };
    let tail = if let Some((id, index)) = identity.filter(|_| next < line.end) {
        let language = p.words[next..line.end]
            .iter()
            .flat_map(|w| &w.fragments)
            .find_map(|f| f.style.lang);
        super::paragraph_paint::tail_with_close(
            l,
            id,
            index,
            [proportional, extra],
            language,
            lend && !continued,
            run,
        )
    } else {
        run(l);
        None
    };
    if continued {
        l.flush_selected_line(justify);
    }
    tail
}

fn emit_word<M: FontMetrics, S: ImageSizer>(
    l: &mut Layouter<M, S>,
    p: &Prepared,
    line: Line,
    i: usize,
    proportional: f64,
    extra: f64,
) {
    if i > line.start || line.start == 0 {
        for (gap_index, gap) in p.words[i].before.iter().enumerate() {
            l.regions.current.cursor_x += Pt(before_gap(p, line, i, gap_index));
            emit_gap(l, gap, gap.width * (1.0 + proportional) + extra);
        }
        l.regions.current.cursor_x += Pt(before_word(p, line, i));
    }
    for f in &p.words[i].fragments {
        if l.document_language.is_none() {
            l.document_language = f.style.lang;
        }
        super::word_layout::prepared(
            l,
            &f.text,
            Pt(f.width),
            &f.style,
            f.replacement.as_deref(),
        );
    }
}

pub(super) fn emit_prepared_lines<M: FontMetrics, S: ImageSizer>(
    l: &mut Layouter<M, S>,
    lines: &[Prepared],
    width: f64,
    justify: bool,
) {
    let _ = emit_prepared_impl(l, lines, width, justify, None, false);
}
fn emit_prepared_impl<M: FontMetrics, S: ImageSizer>(
    l: &mut Layouter<M, S>,
    lines: &[Prepared],
    width: f64,
    justify: bool,
    identity: Option<&std::sync::Arc<()>>,
    lend: bool,
) -> Option<super::paragraph_paint::CloseTail> {
    super::paragraph_indent::start(l);
    let mut tail = None;
    let saved = l.style.clone();
    let pagination = super::paragraph_pagination::certify_prepared(l, lines);
    for (i, p) in lines.iter().enumerate() {
        super::paragraph_pagination::admit(l, pagination, i, lines.len());
        tail = emit_line(
            l,
            p,
            Line { start: 0, end: p.words.len() },
            width,
            LineMode {
                justify: p.forced_end.unwrap_or(justify),
                continued: i + 1 < lines.len(),
                lend,
            },
            identity.map(|id| (id, i)),
        );
    }
    l.style = saved;
    tail
}

#[cfg(test)]
mod pagination_tests {
    use super::super::{FixedMetrics, Layouter};
    use crate::entities::{
        content::Content,
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{PageMarginSpec, PageMargins, Pt, Ratio},
        value::Value,
    };
    use comemo::Track;
    fn pages(
        count: usize,
        height: f64,
        prefix: bool,
        widow: Option<f64>,
        orphan: Option<f64>,
        explicit: bool,
    ) -> Vec<String> {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            12.0,
            (&intr as &dyn Introspector).track(),
        );
        l.page_config.width = 100.0;
        l.page_config.height = height;
        l.page_config.margin = PageMargins::uniform(0.0);
        l.page_config.margin_spec = PageMarginSpec::uniform(0.0);
        l.regions.current.width = 100.0;
        l.regions.current.height = height;
        l.regions.current.cursor_x = Pt(0.0);
        l.regions.current.line_start_x = Pt(0.0);
        l.regions.current.cursor_y = Pt(0.0);
        if explicit {
            l.chain = l.chain.push_custom("par.linebreaks", Value::Str("simple".into()));
        }
        l.chain = l.chain.push_custom("text.hyphenate", Value::Bool(false));
        for (key, value) in [("text.costs.widow", widow), ("text.costs.orphan", orphan)] {
            if let Some(value) = value {
                l.chain = l.chain.push_custom(key, Value::Ratio(Ratio(value)));
            }
        }
        if prefix {
            l.layout_content(&Content::text("prefix"));
            l.layout_content(&Content::Parbreak);
        }
        let words = ["aaaaaaaaaaaa", "bbbbbbbbbbbb", "cccccccccccc", "dddddddddddd"];
        l.layout_content(&Content::text(words[..count].join(" ")));
        let doc = l.finish();
        doc.pages
            .iter()
            .map(|p| p.plain_text().split_whitespace().collect::<Vec<_>>().join(" "))
            .collect()
    }
    #[test]
    fn pagination_widow_keeps_two_final_lines_with_positive_cost() {
        let disabled = pages(4, 45.0, false, Some(0.0), Some(0.0), true);
        let enabled = pages(4, 45.0, false, Some(1.0), Some(0.0), true);
        assert_eq!(
            disabled,
            vec!["aaaaaaaaaaaa bbbbbbbbbbbb cccccccccccc", "dddddddddddd"]
        );
        assert_eq!(
            enabled,
            vec!["aaaaaaaaaaaa bbbbbbbbbbbb", "cccccccccccc dddddddddddd"]
        );
        assert_eq!(pages(4, 45.0, false, Some(0.0001), Some(0.0), true), enabled);
        assert_eq!(pages(4, 45.0, false, Some(100.0), Some(0.0), true), enabled);
        assert_eq!(pages(4, 45.0, false, Some(-1.0), Some(0.0), true), disabled);
    }
    #[test]
    fn pagination_three_lines_with_both_protections_move_together() {
        assert_eq!(
            pages(3, 45.0, true, None, None, true),
            vec!["prefix", "aaaaaaaaaaaa bbbbbbbbbbbb cccccccccccc"]
        );
    }
    #[test]
    fn pagination_two_lines_orphan_switch_is_independent_of_widow() {
        assert_eq!(
            pages(2, 40.0, true, Some(1.0), Some(0.0), true),
            vec!["prefix aaaaaaaaaaaa", "bbbbbbbbbbbb"]
        );
        assert_eq!(
            pages(2, 40.0, true, Some(1.0), Some(1.0), true),
            vec!["prefix", "aaaaaaaaaaaa bbbbbbbbbbbb"]
        );
    }
    #[test]
    fn pagination_default_without_algorithm_flag_is_protected() {
        assert_eq!(
            pages(4, 45.0, false, None, None, false),
            vec!["aaaaaaaaaaaa bbbbbbbbbbbb", "cccccccccccc dddddddddddd"]
        );
    }
    #[test]
    fn pagination_oversized_group_progresses_without_blank_pages() {
        let result = pages(3, 25.0, false, None, None, true);
        assert_eq!(result, vec!["aaaaaaaaaaaa bbbbbbbbbbbb", "cccccccccccc"]);
        assert_eq!(pages(1, 15.0, false, None, None, true), vec!["aaaaaaaaaaaa"]);
    }
}

#[cfg(test)]
mod natural_width_tests {
    use super::super::{FixedMetrics, Layouter};
    use crate::entities::{
        content::Content,
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{PageMarginSpec, PageMargins, Pt},
        value::Value,
    };
    use comemo::Track;

    #[test]
    fn a_selected_ragged_line_does_not_measure_its_terminal_space() {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn Introspector).track(),
        );
        l.page_config.width = 120.0;
        l.page_config.margin = PageMargins::uniform(10.0);
        l.page_config.margin_spec = PageMarginSpec::uniform(10.0);
        l.regions.current.width = 120.0;
        l.regions.current.cursor_x = Pt(10.0);
        l.regions.current.line_start_x = Pt(10.0);
        l.chain = l.chain.push_custom("par.linebreaks", Value::Str("optimized".into()));
        l.flow_frame_extent = (10.0, 0.0);
        l.layout_content(&Content::text("aaa bbb ccc ddd eee fff ggg hhh iii jjj kkk"));
        let lines = l.regions.current.current_items.len();
        assert!(lines > 0);
        let right = super::super::helpers::line_content_right(
            l.regions.current.current_items.iter(),
            &l.metrics,
        );
        assert!(
            l.flow_frame_extent.1 <= right - 10.0 + 1e-9,
            "extent {} beyond the content right {}",
            l.flow_frame_extent.1,
            right - 10.0
        );
    }
}

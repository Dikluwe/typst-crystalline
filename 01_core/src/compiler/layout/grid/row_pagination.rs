//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/grid/row_pagination.md
//! @prompt-hash 429b2f3d
//! @layer L1
//! @updated 2026-10-24
//!
//! Paginação conservadora de uma linha de grid.

use super::*;
use crate::compiler::layout::{helpers::offset_frame_item, html_frame};
use crate::entities::layout_types::{
    FrameItem, Pt, SemanticKind, TextStyle, TransformMatrix,
};

pub(super) struct NoteSpace {
    pub(super) first: usize,
    pub(super) heights: Vec<f64>,
    pub(super) overhead: f64,
}

impl NoteSpace {
    fn cost(&self, notes: &[usize]) -> f64 {
        if notes.is_empty() {
            return 0.0;
        }
        self.overhead + notes.iter().map(|&note| self.heights[note]).sum::<f64>()
    }
}

/// The lines of one cell, laid out once and handed out region by region.
struct CellLines {
    fill: Option<FrameItem>,
    items: Vec<FrameItem>,
    lines: Vec<Line>,
    widow: bool,
    orphan: bool,
    top_pad: f64,
    taken: usize,
    anchors: Vec<(Option<f64>, usize)>,
}

/// A row being cut across pages.
pub(super) struct RowFragments {
    cells: Vec<CellLines>,
    bottom_pad: f64,
    notes: NoteSpace,
}

struct Line {
    baseline: f64,
    top: f64,
    paragraph: usize,
    empty: bool,
}

type Placement<'a> = (f64, Option<(&'a TextStyle, bool)>);

fn placement(item: &FrameItem) -> Option<Placement<'_>> {
    match item {
        FrameItem::Text { pos, style, text, .. }
        | FrameItem::TextShaped { pos, style, text, .. } => {
            Some((pos.y.0, Some((style, text.is_empty()))))
        }
        FrameItem::TextSeparator { pos, .. } => Some((pos.y.0, None)),
        FrameItem::TextReplacement { items, .. } => items.iter().find_map(placement),
        FrameItem::Semantic { kind, items, .. } => match kind {
            SemanticKind::ExplicitLinebreakBoundary | SemanticKind::ParbreakBoundary => {
                items.iter().find_map(placement).map(|(y, _)| (y, None))
            }
            _ => {
                let mut found: Option<Placement<'_>> = None;
                for child in items {
                    if html_frame::is_context_marker(child) {
                        continue;
                    }
                    let next = placement(child)?;
                    match found {
                        Some((y, Some(_))) if next.1.is_some() => {
                            if (next.0 - y).abs() > 1e-6 {
                                return None;
                            }
                        }
                        Some((_, Some(_))) => {}
                        _ => found = Some(next),
                    }
                }
                found
            }
        },
        FrameItem::Group { .. }
        | FrameItem::Link { .. }
        | FrameItem::Glyph { .. }
        | FrameItem::Line { .. }
        | FrameItem::Shape { .. }
        | FrameItem::Image { .. } => None,
    }
}

fn flatten(item: &FrameItem, out: &mut Vec<(FrameItem, bool)>) {
    match item {
        FrameItem::Group {
            paint_root, matrix, clip_mask: None, pos, items, ..
        } if *matrix == TransformMatrix::identity() => {
            for child in items {
                let mut child = child.clone();
                offset_frame_item(&mut child, pos.x.0, pos.y.0);
                flatten(&child, out);
            }
            if *paint_root {
                if let Some(last) = out.last_mut() {
                    last.1 = true;
                }
            }
        }
        other => out.push((other.clone(), false)),
    }
}

fn formula_extent(item: &FrameItem) -> Option<(f64, f64)> {
    let FrameItem::Semantic { kind: SemanticKind::Formula, items, .. } = item else {
        return None;
    };
    let mut extent: Option<(f64, f64)> = None;
    for child in items {
        let next = match child {
            FrameItem::Group { pos, inner_height, .. } => {
                (pos.y.0, pos.y.0 + inner_height)
            }
            _ => continue,
        };
        extent = Some(extent.map_or(next, |(top, bottom): (f64, f64)| {
            (top.min(next.0), bottom.max(next.1))
        }));
    }
    extent
}

fn note_anchors(item: &FrameItem, out: &mut Vec<usize>) {
    if let Some(note) = html_frame::note_anchor(item) {
        out.push(note);
        return;
    }
    match item {
        FrameItem::Semantic { items, .. }
        | FrameItem::TextReplacement { items, .. }
        | FrameItem::Group { items, .. } => {
            for child in items {
                note_anchors(child, out);
            }
        }
        FrameItem::Text { .. }
        | FrameItem::TextShaped { .. }
        | FrameItem::TextSeparator { .. }
        | FrameItem::Link { .. }
        | FrameItem::Glyph { .. }
        | FrameItem::Line { .. }
        | FrameItem::Shape { .. }
        | FrameItem::Image { .. } => {}
    }
}

impl CellLines {
    fn notes_in(&self, count: usize) -> impl Iterator<Item = usize> + '_ {
        let from = self.taken;
        self.anchors.iter().filter_map(move |&(baseline, note)| {
            let line = baseline.map_or(0, |y| {
                self.lines
                    .iter()
                    .position(|line| line.top - 1e-6 <= y && y <= line.baseline + 1e-6)
                    .unwrap_or(0)
            });
            (from..from + count).contains(&line).then_some(note)
        })
    }

    fn may_cut(&self, at: usize) -> bool {
        let Some(paragraph) = self.lines.get(at).map(|line| line.paragraph) else {
            return true;
        };
        let start = self.lines[..at]
            .iter()
            .rposition(|line| line.paragraph != paragraph)
            .map_or(0, |i| i + 1);
        let end = self.lines[at..]
            .iter()
            .position(|line| line.paragraph != paragraph)
            .map_or(self.lines.len(), |i| at + i);
        let (len, before) = (end - start, at - start);
        if before == 0 {
            return true;
        }
        let orphan = self.orphan && !self.lines[start + 1].empty;
        let widow = self.widow && !self.lines[end - 2].empty;
        !(orphan && widow && len == 3
            || orphan && before == 1
            || widow && before == len - 1)
    }
}

impl RowFragments {
    /// `cells` are the items each cell produced for a row of height `row_h`
    /// whose top is `origin`. `None` when a cell holds anything but text lines.
    pub(super) fn new<M: FontMetrics>(
        metrics: &M,
        cells: &[Vec<FrameItem>],
        origin: f64,
        row_h: f64,
        (widow, orphan): (bool, bool),
        notes: NoteSpace,
    ) -> Option<Self> {
        let mut out = Vec::with_capacity(cells.len());
        let mut lowest = 0.0_f64;
        for produced in cells {
            let mut fill = None;
            let mut items = Vec::new();
            let mut lines: Vec<Line> = Vec::new();
            let mut paragraph = 0;
            let mut anchors = Vec::new();
            let mut boxes = Vec::new();
            let mut last_baseline = None;
            let mut flat = Vec::new();
            for item in produced {
                flatten(item, &mut flat);
            }
            for (item, closes_block) in &flat {
                if matches!(item, FrameItem::Shape { pos, height, .. }
                    if items.is_empty() && fill.is_none()
                        && (pos.y.0 - origin).abs() < 1e-6
                        && (*height - row_h).abs() < 1e-6)
                {
                    fill = Some(item.clone());
                    continue;
                }
                let mut found = Vec::new();
                note_anchors(item, &mut found);
                if html_frame::note_anchor(item).is_some() {
                    anchors.extend(found.iter().map(|&note| (last_baseline, note)));
                    continue;
                }
                if let Some((top, bottom)) = formula_extent(item) {
                    boxes.push((top, bottom));
                    lowest = lowest.max(bottom - origin);
                } else if !html_frame::is_context_marker(item) {
                    let (y, style) = placement(item)?;
                    if let Some((style, empty)) = style {
                        let top = y - metrics.text_edges(style.size, style).0 .0;
                        match lines.iter_mut().find(|l| (l.baseline - y).abs() < 1e-6) {
                            Some(line) => {
                                line.top = line.top.min(top);
                                line.empty &= empty;
                            }
                            None => {
                                lines.push(Line { baseline: y, top, paragraph, empty })
                            }
                        }
                        lowest = lowest.max(y - origin);
                        last_baseline = Some(y);
                    }
                }
                if matches!(
                    item,
                    FrameItem::Semantic { kind: SemanticKind::ParbreakBoundary, .. }
                ) {
                    paragraph += 1;
                }
                if *closes_block {
                    paragraph += 1;
                }
                anchors.extend(found.iter().map(|&note| (last_baseline, note)));
                items.push(item.clone());
            }
            for (top, bottom) in boxes {
                let middle = (top + bottom) / 2.0;
                match lines.iter_mut().find(|l| l.top <= middle && middle <= l.baseline) {
                    Some(line) => {
                        line.top = line.top.min(top);
                        line.empty = false;
                    }
                    None => lines.push(Line {
                        baseline: bottom,
                        top,
                        paragraph,
                        empty: false,
                    }),
                }
            }
            lines.sort_by(|a, b| a.baseline.total_cmp(&b.baseline));
            let top_pad = lines.first().map_or(0.0, |line| line.top - origin);
            out.push(CellLines {
                fill,
                items,
                lines,
                widow,
                orphan,
                top_pad,
                taken: 0,
                anchors: anchors
                    .into_iter()
                    .filter_map(|(baseline, note): (Option<f64>, usize)| {
                        let note = note.checked_sub(notes.first)?;
                        (note < notes.heights.len()).then_some((baseline, note))
                    })
                    .collect(),
            });
        }
        let bottom_pad = (row_h - lowest).max(0.0);
        out.iter().any(|cell| cell.lines.len() > 1).then_some(Self {
            cells: out,
            bottom_pad,
            notes,
        })
    }

    pub(super) fn note_space(&self) -> f64 {
        let all: Vec<usize> = (0..self.notes.heights.len()).collect();
        self.notes.cost(&all)
    }

    /// Height the next fragment needs before it may start in a region.
    pub(super) fn minimum(&self) -> f64 {
        let mut notes = Vec::new();
        let text = self
            .cells
            .iter()
            .filter_map(|cell| {
                let rest = &cell.lines[cell.taken..];
                let first = rest.first()?;
                let needed = (1..rest.len())
                    .find(|&n| cell.may_cut(cell.taken + n))
                    .unwrap_or(rest.len());
                notes.extend(cell.notes_in(needed));
                let last = rest[needed - 1].baseline;
                Some(last - first.top + cell.top_pad + self.bottom_pad)
            })
            .fold(0.0, f64::max);
        text + self.notes.cost(&notes)
    }

    fn fit(&self, cell: &CellLines, available: f64) -> usize {
        let rest = &cell.lines[cell.taken..];
        let start = rest.first().map_or(0.0, |line| line.top);
        let height = |y: f64| y - start + cell.top_pad + self.bottom_pad;
        let room = rest
            .iter()
            .take_while(|l| height(l.baseline) <= available + 1e-6)
            .count();
        let mut fit = room;
        if fit < rest.len() {
            while fit > 0 && !cell.may_cut(cell.taken + fit) {
                fit -= 1;
            }
            // A region that holds no line would never end the row.
            if fit == 0 {
                fit = room.max(1);
            }
        }
        fit
    }

    /// Takes the lines that fit `available` into a fragment whose top is `top`.
    /// Returns its items, its height and whether the row is complete.
    pub(super) fn take(
        &mut self,
        top: f64,
        available: f64,
    ) -> (Vec<FrameItem>, f64, Vec<usize>, bool) {
        let mut budget = available;
        let (fits, notes) = loop {
            let fits: Vec<usize> =
                self.cells.iter().map(|cell| self.fit(cell, budget)).collect();
            let mut notes = Vec::new();
            let mut content = 0.0_f64;
            for (cell, &fit) in self.cells.iter().zip(&fits) {
                notes.extend(cell.notes_in(fit));
                if let Some(last) = fit.checked_sub(1) {
                    let first = cell.lines[cell.taken].top;
                    let last = cell.lines[cell.taken + last].baseline;
                    content = content.max(last - first + cell.top_pad + self.bottom_pad);
                }
            }
            let cost = self.notes.cost(&notes);
            let next = available - cost;
            if content + cost <= available + 1e-6 || next >= budget - 1e-6 {
                notes.sort_unstable();
                break (fits, notes);
            }
            budget = next;
        };
        let mut parts = Vec::with_capacity(self.cells.len());
        let (mut done, mut content) = (true, 0.0_f64);
        for (cell, &fit) in self.cells.iter_mut().zip(&fits) {
            let rest = &cell.lines[cell.taken..];
            let start = rest.first().map_or(0.0, |line| line.top);
            let shift = top + cell.top_pad - start;
            let height = |y: f64| y - start + cell.top_pad + self.bottom_pad;
            done &= fit == rest.len();
            let low = if cell.taken == 0 { f64::NEG_INFINITY } else { start };
            let high = rest.get(fit).map_or(f64::INFINITY, |line| line.top);
            if let Some(last) = fit.checked_sub(1).map(|i| rest[i].baseline) {
                content = content.max(height(last));
            }
            let mut items = Vec::new();
            for item in &cell.items {
                let y = formula_extent(item)
                    .map(|(top, bottom)| (top + bottom) / 2.0)
                    .or_else(|| placement(item).map(|found| found.0))
                    .unwrap_or(start);
                // A finished cell has nothing left; one without lines is emitted once.
                let here = if rest.is_empty() {
                    cell.taken == 0
                } else {
                    y >= low - 1e-6 && y < high - 1e-6
                };
                if here {
                    let mut item = item.clone();
                    offset_frame_item(&mut item, 0.0, shift);
                    items.push(item);
                }
            }
            cell.taken += fit;
            parts.push((cell.fill.clone(), items));
        }
        let cost = self.notes.cost(&notes);
        let height = if done { content } else { available - cost };
        let mut out = Vec::new();
        for (fill, items) in parts {
            if let Some(mut fill) = fill {
                if let FrameItem::Shape { pos, height: h, .. } = &mut fill {
                    pos.y = Pt(top);
                    *h = height;
                }
                out.push(fill);
            }
            out.extend(items);
        }
        (out, height, notes, done)
    }
}

impl<'a, M: FontMetrics, S: ImageSizer> super::super::Layouter<'a, M, S> {
    pub(super) fn grid_row_breaks(&self, cursor_y: f64, row_h: f64) -> bool {
        cursor_y + row_h > self.page_bottom_limit()
            && row_h <= self.regions.current.height - self.page_config.margin.vertical()
    }

    pub(super) fn paginate_grid_row(
        &mut self,
        row_h: f64,
        open_vsegments: &mut BorderState,
    ) {
        // Quebra durante a emissão se a linha individual não cabe
        // (caso conservador: começar a linha no topo da página seguinte).
        // Se a linha for maior que uma página inteira, aceitar overflow.
        // P234 nota: cells com rowspan > 1 cruzando pagination =
        // out-of-scope (Categoria C.2 multi-region span futura).
        if self.grid_row_breaks(self.regions.current.cursor_y.0, row_h) {
            open_vsegments.close_region(self);
            flush_all_vsegments(open_vsegments, self);
            self.new_page();
        }
    }
}

#[cfg(test)]
mod smoke {
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::elements::align::AlignElem;
    use crate::entities::elements::block::BlockElem;
    use crate::entities::layout_types::{Align2D, VAlign};
    use crate::entities::{
        content::Content,
        elements::{
            grid::{GridElem, GridSpec},
            grid_cell::GridCellElem,
            grid_footer::GridFooterElem,
            grid_header::GridHeaderElem,
            shape::ShapeElem,
        },
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{FrameItem, Length, PageMarginSpec, PageMargins, TrackSizing},
    };
    use comemo::Track;
    use std::sync::Arc;

    /// Baselines of the words of each page of a grid on a short page.
    fn pages(
        cells: Vec<Content>,
        header: Option<Content>,
        footer: Option<Content>,
    ) -> Vec<Vec<f64>> {
        laid_out(None, (vec![], vec![]), cells, header, footer)
    }

    fn block_of(height: f64) -> Content {
        Content::Shape(Arc::new(ShapeElem {
            extra: Default::default(),
            origin: crate::entities::elements::shape::ShapeOrigin::Geometry,
            rect_radius: None,
            rect_stroke: None,
            relative_line: None,
            kind: crate::entities::geometry::ShapeKind::Rect,
            width: Some(Box::new(crate::entities::value::Value::Length(Length::pt(
                10.0,
            )))),
            height: Some(Box::new(crate::entities::value::Value::Length(Length::pt(
                height,
            )))),
            fill: None,
            stroke: None,
            fill_rule: Default::default(),
        }))
    }

    fn words(pages: &[Vec<f64>]) -> Vec<usize> {
        pages.iter().map(Vec::len).collect()
    }

    fn texts(count: usize) -> Vec<Content> {
        (0..count).map(|_| Content::text("w")).collect()
    }

    fn laid_out(
        lead: Option<f64>,
        (columns, rows): (Vec<TrackSizing>, Vec<TrackSizing>),
        cells: Vec<Content>,
        header: Option<Content>,
        footer: Option<Content>,
    ) -> Vec<Vec<f64>> {
        rendered(lead, (columns, rows), cells, header, footer, Kept::No)
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Kept {
        No,
        ByBlock,
        ByRule,
    }

    fn rendered(
        lead: Option<f64>,
        (columns, rows): (Vec<TrackSizing>, Vec<TrackSizing>),
        cells: Vec<Content>,
        header: Option<Content>,
        footer: Option<Content>,
        kept: Kept,
    ) -> Vec<Vec<f64>> {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn Introspector).track(),
        );
        l.page_config.width = 120.0;
        l.page_config.height = 100.0;
        l.page_config.margin = PageMargins::uniform(10.0);
        l.page_config.margin_spec = PageMarginSpec::uniform(10.0);
        l.regions.current.width = 120.0;
        l.regions.current.height = 100.0;
        l.regions.current.cursor_x = crate::entities::layout_types::Pt(10.0);
        l.regions.current.line_start_x = crate::entities::layout_types::Pt(10.0);
        l.regions.current.cursor_y = crate::entities::layout_types::Pt(10.0);
        let grid = Content::Grid(Arc::new(GridElem {
            spec: Some(Arc::new(GridSpec::default())),
            source_order: None,
            columns,
            rows,
            cells,
            hlines: vec![],
            vlines: vec![],
            gutter: None,
            align: None,
            inset: crate::entities::sides::Sides::uniform(Length::ZERO),
            header,
            footer,
            stroke: None,
            fill: None,
        }));
        if let Some(height) = lead {
            l.layout_content(&block_of(height));
        }
        if kept == Kept::ByRule {
            l.chain = l.chain.push_custom(
                "block.breakable",
                crate::entities::value::Value::Bool(false),
            );
        }
        let grid = match kept {
            Kept::ByBlock => block(grid, false),
            Kept::No | Kept::ByRule => grid,
        };
        l.layout_content(&grid);
        l.finish()
            .pages
            .iter()
            .map(|page| {
                page.items
                    .iter()
                    .filter_map(|item| match item {
                        FrameItem::Text { pos, text, .. } if !text.trim().is_empty() => {
                            Some(pos.y.0)
                        }
                        FrameItem::Text { .. }
                        | FrameItem::TextShaped { .. }
                        | FrameItem::TextSeparator { .. }
                        | FrameItem::TextReplacement { .. }
                        | FrameItem::Semantic { .. }
                        | FrameItem::Group { .. }
                        | FrameItem::Link { .. }
                        | FrameItem::Glyph { .. }
                        | FrameItem::Line { .. }
                        | FrameItem::Shape { .. }
                        | FrameItem::Image { .. } => None,
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn a_row_taller_than_the_page_continues_on_the_next_pages() {
        let words = vec!["word"; 60].join(" ");
        let pages = pages(vec![Content::text(words)], None, None);
        assert!(pages.len() > 1, "{pages:?}");
        assert_eq!(pages.iter().map(Vec::len).sum::<usize>(), 60);
        assert!(pages.iter().flatten().all(|&y| y <= 90.0), "{pages:?}");
    }

    #[test]
    fn a_region_holding_only_headers_does_not_break_before_the_first_row() {
        let header = Content::GridHeader(Arc::new(GridHeaderElem {
            body: Content::text("H"),
            repeat: true,
            level: 1,
        }));
        let footer = Content::GridFooter(Arc::new(GridFooterElem {
            body: Content::text("F"),
            repeat: true,
        }));
        let point = |pt: f64| {
            Some(Box::new(crate::entities::value::Value::Length(Length::pt(pt))))
        };
        let tall = Content::Shape(Arc::new(ShapeElem {
            extra: Default::default(),
            origin: crate::entities::elements::shape::ShapeOrigin::Geometry,
            rect_radius: None,
            rect_stroke: None,
            relative_line: None,
            kind: crate::entities::geometry::ShapeKind::Rect,
            width: point(10.0),
            height: point(75.0),
            fill: None,
            stroke: None,
            fill_rule: Default::default(),
        }));
        let pages = pages(vec![tall], Some(header), Some(footer));
        assert_eq!(pages.len(), 1, "{pages:?}");
        assert!(pages[0].iter().all(|&y| y <= 90.0), "{pages:?}");
    }

    fn broken(count: usize, each: usize) -> Content {
        let mut parts = Vec::new();
        for paragraph in 0..count {
            if paragraph > 0 {
                parts.push(Content::Parbreak);
            }
            for line in 0..each {
                if line > 0 {
                    parts.push(Content::linebreak());
                }
                parts.push(Content::text("w"));
            }
        }
        Content::sequence(parts)
    }

    #[test]
    fn a_cell_with_linebreaks_continues_on_the_next_page() {
        let pages = pages(vec![broken(1, 14)], None, None);
        assert_eq!(pages.len(), 3, "{pages:?}");
        assert_eq!(pages.iter().map(Vec::len).sum::<usize>(), 14, "{pages:?}");
        assert!(pages.iter().flatten().all(|&y| (10.0..=90.0).contains(&y)), "{pages:?}");
    }

    #[test]
    fn widows_and_orphans_are_prevented_in_each_paragraph() {
        let split = |paragraphs, each| {
            pages(vec![broken(paragraphs, each)], None, None)
                .iter()
                .map(Vec::len)
                .collect::<Vec<_>>()
        };
        let whole = split(1, 14);
        let room = whole[0];
        for each in [2, 3] {
            let counts = split(8, each);
            assert_eq!(counts.iter().sum::<usize>(), 8 * each, "{counts:?}");
            assert!(counts.len() > 1, "{counts:?}");
            assert!(
                counts[..counts.len() - 1].iter().all(|n| n % each == 0),
                "{counts:?} {room}"
            );
        }
    }

    #[test]
    fn a_cell_with_bottom_aligned_content_stays_whole() {
        let body = Content::Align(Arc::new(AlignElem {
            alignment: Align2D { h: None, v: Some(VAlign::Bottom) },
            body: broken(1, 14),
        }));
        assert_eq!(pages(vec![body], None, None).len(), 1);
    }

    fn block(body: Content, breakable: bool) -> Content {
        let mut element = BlockElem::plain(body);
        element.breakable = breakable;
        Content::Block(Arc::new(element))
    }

    #[test]
    fn lines_inside_blocks_continue_on_the_next_page() {
        let items = (0..14).map(|_| block(Content::text("w"), true)).collect::<Vec<_>>();
        let pages = pages(vec![Content::sequence(items)], None, None);
        assert!(pages.len() > 1, "{pages:?}");
        assert_eq!(pages.iter().map(Vec::len).sum::<usize>(), 14, "{pages:?}");
        assert!(pages.iter().flatten().all(|&y| (10.0..=90.0).contains(&y)), "{pages:?}");
    }

    #[test]
    fn a_cell_with_an_unbreakable_block_stays_whole() {
        assert_eq!(pages(vec![block(broken(1, 14), false)], None, None).len(), 1);
    }

    #[test]
    fn a_grid_that_does_not_fit_the_rest_starts_there() {
        let pages = laid_out(Some(40.0), Default::default(), texts(8), None, None);
        assert_eq!(pages.len(), 2, "{pages:?}");
        assert!(!pages[0].is_empty(), "{pages:?}");
        assert_eq!(words(&pages).iter().sum::<usize>(), 8, "{pages:?}");
    }

    #[test]
    fn stacked_headers_are_not_left_alone_at_the_end_of_a_page() {
        let level = |level| {
            Content::GridHeader(Arc::new(GridHeaderElem {
                body: Content::text("H"),
                repeat: true,
                level,
            }))
        };
        let mut cells = vec![level(1), level(2)];
        cells.extend(texts(30));
        let pages = laid_out(Some(45.0), Default::default(), cells, None, None);
        assert_eq!(pages[0].len(), 0, "{pages:?}");
    }

    #[test]
    fn rows_covered_by_a_rowspan_move_together() {
        let span = Content::GridCell(Arc::new(GridCellElem {
            body: Content::text("s"),
            x: None,
            y: None,
            colspan: None,
            rowspan: Some(2),
            stroke: None,
            side_strokes: None,
            fill: None,
            inset: None,
            align: None,
            breakable: None,
        }));
        let columns = vec![TrackSizing::Auto, TrackSizing::Auto];
        let rows = vec![TrackSizing::Fixed(20.0)];
        let mut cells = vec![span];
        cells.extend(texts(30));
        let pages = laid_out(Some(45.0), (columns, rows), cells, None, None);
        assert_eq!(pages[0].len(), 0, "{pages:?}");
    }

    fn kept_pages(count: usize, header: Option<Content>, kept: Kept) -> Vec<usize> {
        let tracks = Default::default();
        words(&rendered(Some(40.0), tracks, texts(count), header, None, kept))
    }

    fn one_header() -> Content {
        Content::GridHeader(Arc::new(GridHeaderElem {
            body: Content::text("H"),
            repeat: true,
            level: 1,
        }))
    }

    #[test]
    fn a_grid_in_an_unbreakable_block_moves_whole() {
        assert_eq!(kept_pages(8, None, Kept::ByBlock), vec![0, 8]);
        assert_eq!(kept_pages(8, Some(one_header()), Kept::ByBlock), vec![0, 9]);
    }

    #[test]
    fn a_grid_under_an_unbreakable_block_rule_moves_whole() {
        assert_eq!(kept_pages(8, None, Kept::ByRule), vec![0, 8]);
        assert_eq!(kept_pages(8, Some(one_header()), Kept::ByRule), vec![0, 9]);
    }

    #[test]
    fn an_unbreakable_grid_taller_than_the_page_loses_nothing() {
        for kept in [Kept::ByBlock, Kept::ByRule] {
            assert_eq!(kept_pages(30, None, kept).iter().sum::<usize>(), 30);
        }
    }

    #[test]
    fn automatic_rows_covered_by_a_rowspan_may_separate() {
        let span = Content::GridCell(Arc::new(GridCellElem {
            body: Content::text("s"),
            x: None,
            y: None,
            colspan: None,
            rowspan: Some(3),
            stroke: None,
            side_strokes: None,
            fill: None,
            inset: None,
            align: None,
            breakable: None,
        }));
        let columns = vec![TrackSizing::Auto, TrackSizing::Auto];
        let mut cells = vec![span];
        cells.extend(texts(12));
        let pages = laid_out(Some(55.0), (columns, vec![]), cells, None, None);
        assert!(!pages[0].is_empty(), "{pages:?}");
    }

    #[test]
    fn an_unbreakable_cell_taller_than_the_page_starts_on_the_next_one() {
        let cell = Content::GridCell(Arc::new(GridCellElem {
            body: broken(1, 14),
            x: None,
            y: None,
            colspan: None,
            rowspan: None,
            stroke: None,
            side_strokes: None,
            fill: None,
            inset: None,
            align: None,
            breakable: Some(false),
        }));
        let pages = laid_out(Some(40.0), Default::default(), vec![cell], None, None);
        assert!(pages[0].is_empty(), "{pages:?}");
    }
}

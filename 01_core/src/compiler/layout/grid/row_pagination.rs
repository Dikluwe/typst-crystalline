//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/grid/row_pagination.md
//! @prompt-hash d95d9d36
//! @layer L1
//! @updated 2026-10-24
//!
//! Paginação conservadora de uma linha de grid.

use super::*;
use crate::compiler::layout::{helpers::offset_frame_item, html_frame};
use crate::entities::layout_types::{FrameItem, Pt, TextStyle};

/// The lines of one cell, laid out once and handed out region by region.
pub(super) struct CellLines {
    fill: Option<FrameItem>,
    items: Vec<FrameItem>,
    /// `(baseline, top)` of each line, in order, at the layout origin.
    lines: Vec<(f64, f64)>,
    top_pad: f64,
    taken: usize,
}

/// A row being cut across pages.
pub(super) struct RowFragments {
    cells: Vec<CellLines>,
    bottom_pad: f64,
}

fn baseline(item: &FrameItem) -> Option<(f64, Option<&TextStyle>)> {
    match item {
        FrameItem::Text { pos, style, .. } | FrameItem::TextShaped { pos, style, .. } => {
            Some((pos.y.0, Some(style)))
        }
        FrameItem::TextSeparator { pos, .. } => Some((pos.y.0, None)),
        FrameItem::TextReplacement { items, .. } => items.iter().find_map(baseline),
        FrameItem::Semantic { .. }
        | FrameItem::Group { .. }
        | FrameItem::Link { .. }
        | FrameItem::Glyph { .. }
        | FrameItem::Line { .. }
        | FrameItem::Shape { .. }
        | FrameItem::Image { .. } => None,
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
    ) -> Option<Self> {
        let mut out = Vec::with_capacity(cells.len());
        let mut lowest = 0.0_f64;
        for produced in cells {
            let mut fill = None;
            let mut items = Vec::new();
            let mut lines: Vec<(f64, f64)> = Vec::new();
            for item in produced {
                if matches!(item, FrameItem::Shape { pos, height, .. }
                    if items.is_empty() && fill.is_none()
                        && (pos.y.0 - origin).abs() < 1e-6
                        && (*height - row_h).abs() < 1e-6)
                {
                    fill = Some(item.clone());
                    continue;
                }
                if !html_frame::is_context_marker(item) {
                    let (y, style) = baseline(item)?;
                    if let Some(style) = style {
                        let top = y - metrics.text_edges(style.size, style).0 .0;
                        match lines.iter_mut().find(|line| (line.0 - y).abs() < 1e-6) {
                            Some(line) => line.1 = line.1.min(top),
                            None => lines.push((y, top)),
                        }
                        lowest = lowest.max(y - origin);
                    }
                }
                items.push(item.clone());
            }
            lines.sort_by(|a, b| a.0.total_cmp(&b.0));
            let top_pad = lines.first().map_or(0.0, |line| line.1 - origin);
            out.push(CellLines { fill, items, lines, top_pad, taken: 0 });
        }
        let bottom_pad = (row_h - lowest).max(0.0);
        out.iter()
            .any(|cell| cell.lines.len() > 1)
            .then_some(Self { cells: out, bottom_pad })
    }

    /// Height the next fragment needs before it may start in a region.
    pub(super) fn minimum(&self) -> f64 {
        self.cells
            .iter()
            .filter_map(|cell| {
                let rest = &cell.lines[cell.taken..];
                let first = rest.first()?;
                let needed = if rest.len() <= 3 { rest.len() } else { 2 };
                Some(rest[needed - 1].0 - first.1 + cell.top_pad + self.bottom_pad)
            })
            .fold(0.0, f64::max)
    }

    /// Takes the lines that fit `available` into a fragment whose top is `top`.
    /// Returns its items, its height and whether the row is complete.
    pub(super) fn take(
        &mut self,
        top: f64,
        available: f64,
    ) -> (Vec<FrameItem>, f64, bool) {
        let mut parts = Vec::with_capacity(self.cells.len());
        let (mut done, mut content) = (true, 0.0_f64);
        for cell in &mut self.cells {
            let rest = &cell.lines[cell.taken..];
            let start = rest.first().map_or(0.0, |line| line.1);
            let shift = top + cell.top_pad - start;
            let height = |y: f64| y - start + cell.top_pad + self.bottom_pad;
            let mut fit =
                rest.iter().take_while(|l| height(l.0) <= available + 1e-6).count();
            if fit < rest.len() {
                if rest.len() - fit == 1 {
                    fit = fit.saturating_sub(1);
                }
                if fit == 1 && cell.taken == 0 {
                    fit = 0;
                }
                // A region that holds no line would never end the row.
                if fit == 0 {
                    fit = 1;
                }
                done &= fit == rest.len();
            }
            let low = if cell.taken == 0 { f64::NEG_INFINITY } else { start };
            let high = rest.get(fit).map_or(f64::INFINITY, |line| line.1);
            if let Some(last) = fit.checked_sub(1).map(|i| rest[i].0) {
                content = content.max(height(last));
            }
            let mut items = Vec::new();
            for item in &cell.items {
                let y = baseline(item).map_or(start, |line| line.0);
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
        let height = if done { content } else { available };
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
        (out, height, done)
    }
}

impl<'a, M: FontMetrics, S: ImageSizer> super::super::Layouter<'a, M, S> {
    pub(super) fn grid_row_breaks(&self, cursor_y: f64, row_h: f64) -> bool {
        cursor_y + row_h > self.page_bottom_limit()
            && row_h <= self.regions.current.height - self.page_config.margin.vertical()
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn paginate_grid_row(
        &mut self,
        row_h: f64,
        open_vsegments: &mut [Option<(f64, f64, Stroke)>],
        col_starts: &[f64],
        resolved_widths: &[f64],
        num_cols: usize,
    ) {
        // Quebra durante a emissão se a linha individual não cabe
        // (caso conservador: começar a linha no topo da página seguinte).
        // Se a linha for maior que uma página inteira, aceitar overflow.
        // P234 nota: cells com rowspan > 1 cruzando pagination =
        // out-of-scope (Categoria C.2 multi-region span futura).
        if self.grid_row_breaks(self.regions.current.cursor_y.0, row_h) {
            flush_all_vsegments(
                open_vsegments,
                col_starts,
                resolved_widths,
                num_cols,
                self,
            );
            self.new_page();
        }
    }
}

#[cfg(test)]
mod smoke {
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        content::Content,
        elements::{
            grid::{GridElem, GridSpec},
            grid_footer::GridFooterElem,
            grid_header::GridHeaderElem,
            shape::ShapeElem,
        },
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{FrameItem, Length, PageMarginSpec, PageMargins},
    };
    use comemo::Track;
    use std::sync::Arc;

    /// Baselines of the words of each page of a grid on a short page.
    fn pages(
        cells: Vec<Content>,
        header: Option<Content>,
        footer: Option<Content>,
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
        l.layout_content(&Content::Grid(Arc::new(GridElem {
            spec: Some(Arc::new(GridSpec::default())),
            source_order: None,
            columns: vec![],
            rows: vec![],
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
        })));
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
}

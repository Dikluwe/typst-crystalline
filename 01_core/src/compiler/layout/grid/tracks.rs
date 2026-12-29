//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/grid/tracks.md
//! @prompt-hash 1999bf5d
//! @layer L1
//! @updated 2026-11-01

use super::*;

/// Tracks of a grid about to be laid out, checked for an infinite size.
pub(super) struct GridExtent<'b> {
    pub cells: &'b [super::super::grid_placement::PlacedCell],
    pub widths: &'b [f64],
    pub column_gaps: &'b [f64],
    pub row_heights: &'b [f64],
    pub row_tracks: &'b [TrackSizing],
    pub row_gaps: &'b [f64],
    pub rows: usize,
}

/// Vanilla's refusal of a grid that cannot be laid out at a finite size: a cell in
/// an infinite column, then an infinite width, then an infinite row or row gutter.
pub(super) fn infinite_grid_diagnostic(
    extent: GridExtent<'_>,
    grid_span: crate::entities::span::Span,
) -> Option<crate::entities::source_result::SourceDiagnostic> {
    use crate::entities::source_result::{Message, MessageKey, SourceDiagnostic};
    if extent.rows == 0 {
        return None;
    }
    let error =
        |span, key| Some(SourceDiagnostic::error(span, Message::new(key, vec![])));
    // Vanilla fills every empty slot with a cell and lays them out row by row.
    for row in 0..extent.rows {
        for (column, width) in extent.widths.iter().enumerate() {
            if width.is_finite() {
                continue;
            }
            let covering = extent.cells.iter().find(|cell| {
                (cell.row..cell.row + cell.rowspan.max(1)).contains(&row)
                    && (cell.col..cell.col + cell.colspan.max(1)).contains(&column)
            });
            // An empty slot is a cell vanilla makes up, so its error has no span.
            let span = match covering.map(|cell| cell_span(&cell.body)) {
                Some(CellSpan::Spanned(span)) => span,
                Some(CellSpan::Unspanned) => grid_span,
                Some(CellSpan::Empty) | None => crate::entities::span::Span::detached(),
            };
            return error(span, MessageKey::CannotExpandIntoInfiniteWidth);
        }
    }
    let width: f64 = extent.widths.iter().chain(extent.column_gaps).sum();
    if !width.is_finite() {
        return error(grid_span, MessageKey::GridInfiniteWidth);
    }
    let rows = extent.row_heights.iter().take(extent.rows);
    let gaps = extent.row_gaps.iter().take(extent.rows.saturating_sub(1));
    let fixed =
        extent
            .row_tracks
            .iter()
            .take(extent.rows)
            .filter_map(|track| match track {
                TrackSizing::Fixed(height) => Some(height),
                TrackSizing::Auto
                | TrackSizing::Fraction(_)
                | TrackSizing::Relative(_) => None,
            });
    if rows.chain(gaps).chain(fixed).any(|height| !height.is_finite()) {
        return error(grid_span, MessageKey::GridInfiniteHeight);
    }
    None
}

enum CellSpan {
    Spanned(crate::entities::span::Span),
    Unspanned,
    Empty,
}

/// The source span of a placed cell: its own, else the first one of its body.
/// First column and span of a cell that covers more than one column.
fn spanning(
    positions: &[Option<super::GridCellPosition>],
    index: usize,
    cell: &Content,
) -> Option<(usize, usize)> {
    let (column, colspan) = match positions.get(index).and_then(|position| *position) {
        Some(position) => (position.column, position.colspan),
        None => {
            let Content::TableCell(cell) = cell else {
                return None;
            };
            let resolved = cell.resolved.as_ref()?;
            (resolved.x, resolved.colspan)
        }
    };
    (colspan > 1).then_some((column, colspan))
}

fn cell_span(cell: &Content) -> CellSpan {
    let mut current = cell;
    loop {
        if let Content::Source(origin) = current {
            if !origin.span.is_detached() {
                return CellSpan::Spanned(origin.span);
            }
            current = &origin.body;
        } else if let Content::TableCell(e) = current {
            if !e.source_span.is_detached() {
                return CellSpan::Spanned(e.source_span);
            }
            current = &e.body;
        } else if let Content::GridCell(e) = current {
            current = &e.body;
        } else if let Content::Empty = current {
            return CellSpan::Empty;
        } else {
            return CellSpan::Unspanned;
        }
    }
}

impl<'a, M: FontMetrics, S: ImageSizer> super::super::Layouter<'a, M, S> {
    fn measure_grid_sub_frame(
        &mut self,
        content: &Content,
        region: super::super::sub_frame::SubLayoutRegion,
    ) -> measurement_cache::Product {
        let mut note = false;
        content.visit_content_static(&mut |node| {
            if matches!(node, Content::Footnote(_)) {
                note = true;
            }
            !note
        });
        let checkpoint = note.then(|| self.capture_flow_suffix_checkpoint());
        let seed = self.locator.checkpoint();
        self.cell_frame_request = true;
        let mut block_equation = false;
        content.visit_content_static(&mut |node| {
            if matches!(node, Content::Equation(e) if e.block) {
                block_equation = true;
            }
            !block_equation
        });
        // A block equation is as wide as itself in an automatic column.
        let product = if block_equation {
            self.layout_box_child(content, region, None, true)
        } else {
            self.layout_sub_frame(content, region)
        };
        self.locator = crate::entities::locator::Locator::from_seed(seed);
        if let Some(checkpoint) = checkpoint {
            let results = (
                self.last_sub_frame_width,
                self.last_sub_frame_bottom,
                self.last_sub_frame_flow_width,
                self.last_sub_frame_baseline,
                self.last_sub_frame_inline_extents,
            );
            self.restore_measurement_checkpoint(checkpoint);
            (
                self.last_sub_frame_width,
                self.last_sub_frame_bottom,
                self.last_sub_frame_flow_width,
                self.last_sub_frame_baseline,
                self.last_sub_frame_inline_extents,
            ) = results;
        }
        product
    }

    /// Resolve larguras e origens das colunas antes de medir linhas.
    pub(super) fn resolve_grid_columns(
        &mut self,
        cols: &[TrackSizing],
        cells: &[Content],
        measurement: GridMeasurementInput<'_>,
        available_width: f64,
    ) -> (Vec<f64>, Vec<f64>) {
        let inset = measurement.inset;
        let num_cols = cols.len();
        // ── Resolução de larguras (Passo 80, inalterado) ──────
        let mut cols_cells: Vec<Vec<usize>> = vec![vec![]; num_cols];
        for (idx, cell) in cells.iter().enumerate() {
            let col = if let Some(position) =
                measurement.positions.get(idx).and_then(|position| *position)
            {
                position.column
            } else {
                match cell {
                    Content::TableCell(e) if e.resolved.is_some() => {
                        e.resolved.as_ref().unwrap().x
                    }
                    _ => idx % num_cols,
                }
            };
            // A span over every fraction column of a finite region takes its
            // width from them and widens no automatic column.
            let fraction = |i: usize| matches!(cols[i], TrackSizing::Fraction(_));
            if available_width.is_finite()
                && spanning(measurement.positions, idx, cell).is_some_and(
                    |(column, colspan)| {
                        (0..num_cols).any(fraction)
                            && (0..num_cols)
                                .filter(|i| fraction(*i))
                                .all(|i| (column..column + colspan).contains(&i))
                    },
                )
            {
                continue;
            }
            // A spanning cell widens the last automatic column it covers.
            let col = spanning(measurement.positions, idx, cell)
                .and_then(|(column, colspan)| {
                    (column..(column + colspan).min(num_cols))
                        .rev()
                        .find(|i| matches!(cols[*i], TrackSizing::Auto))
                })
                .unwrap_or(col);
            cols_cells[col].push(idx);
        }

        let mut resolved_widths = vec![0.0_f64; num_cols];
        let mut total_fixed_w = 0.0_f64;
        let mut total_fr_w = 0.0_f64;
        let fixed_w: f64 = cols
            .iter()
            .map(|t| if let TrackSizing::Fixed(w) = t { *w } else { 0.0 })
            .sum();
        let available_for_auto = available_width - fixed_w;
        for (width, sizing) in resolved_widths.iter_mut().zip(cols) {
            if let TrackSizing::Fixed(w) = sizing {
                *width = *w;
            }
        }

        for (i, sizing) in cols.iter().enumerate() {
            match sizing {
                TrackSizing::Fixed(w) => {
                    resolved_widths[i] = *w;
                    total_fixed_w += *w;
                }
                TrackSizing::Auto | TrackSizing::Relative(_) => {
                    if available_for_auto < 0.0 {
                        continue;
                    }
                    let safe = available_for_auto;
                    let mut max_w = 0.0_f64;
                    for &ci in &cols_cells[i] {
                        let saved_alignment = self.cell_align;
                        self.cell_align = measurement.alignment_at(i, saved_alignment);
                        let cell_inset = match &cells[ci] {
                            Content::TableCell(e) => {
                                if e.resolved.is_some() {
                                    cell_body::prepared_default(&cells[ci])
                                        .map(|r| &r.inset)
                                } else {
                                    e.inset.as_ref()
                                }
                            }
                            Content::GridCell(e) => e.inset.as_ref(),
                            Content::Source(..)
                            | Content::ShowRecipe(..)
                            | Content::Realized(..)
                            | Content::Located(..)
                            | Content::Empty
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
                            | Content::Dynamic(..) => None,
                        };
                        let eff_inset = cell_inset.cloned().unwrap_or_else(|| {
                            if matches!(&cells[ci],Content::TableCell(e) if e.resolved.is_some()) {
                                Sides::uniform(Length::pt(0.0))
                            } else {
                                inset
                            }
                        });
                        let inset_l = eff_inset.left.resolve_pt(self.style.size.0);
                        let inset_r = eff_inset.right.resolve_pt(self.style.size.0);
                        let body = (safe - inset_l - inset_r).max(0.0);
                        let visual = match &cells[ci] {
                            Content::TableCell(e) if e.resolved.is_some() => {
                                measurement_visual(&e.resolved.as_ref().unwrap().visual)
                            }
                            c => c.clone(),
                        };
                        let mut nested_table = false;
                        let _ = visual.map_content_pre(&mut |c| {
                            if matches!(
                                c,
                                Content::Table(_)
                                    | Content::Grid(_)
                                    | Content::Raw(_)
                                    | Content::Terms(_)
                            ) || matches!(c, Content::Equation(e) if e.block)
                            {
                                nested_table = true;
                                return Ok(Some(c.clone()));
                            }
                            Ok(None)
                        });
                        let composed = nested_table || composed_visual(&visual);
                        let mut aligned = matches!(
                            super::super::paragraph::chain_direction(&self.chain),
                            crate::entities::dir::Dir::RTL
                        );
                        visual.visit_content_static(&mut |c| {
                            aligned |= matches!(c, Content::Align(_) | Content::Pad(_));
                            !aligned
                        });
                        let line_alignment = self.explicit_line_alignment;
                        let (w, _) = if composed || !(aligned || plain_text(&visual)) {
                            if !composed {
                                self.explicit_line_alignment = None;
                                self.cell_align = None;
                            }
                            let product = self.measure_grid_sub_frame(
                                &visual,
                                super::super::sub_frame::SubLayoutRegion {
                                    origin_x: 0.0,
                                    width: body,
                                    height: None,
                                    align_rtl: composed,
                                    unconstrained_height: true,
                                },
                            );
                            let refs = product.1.iter().collect::<Vec<_>>();
                            (
                                self.metrics
                                    .line_content_right(&refs)
                                    .max(self.last_sub_frame_width),
                                product.0,
                            )
                        } else {
                            self.measure_content_constrained(&visual, body)
                        };
                        self.explicit_line_alignment = line_alignment;
                        self.cell_align = saved_alignment;
                        // The other tracks of a span already cover part of it.
                        let covered = spanning(measurement.positions, ci, &cells[ci])
                            .map_or(0.0, |(column, colspan)| {
                                let end = (column + colspan).min(num_cols);
                                let tracks: f64 = (column..end)
                                    .filter(|other| *other != i)
                                    .map(|other| resolved_widths[other])
                                    .sum();
                                let gaps: f64 = (column..end - 1)
                                    .filter_map(|gap| measurement.column_gaps.get(gap))
                                    .sum();
                                tracks + gaps
                            });
                        max_w = max_w.max(w + inset_l + inset_r - covered);
                    }
                    if max_w.is_finite()
                        && max_w > 0.0
                        && cells.iter().all(
                            |c| matches!(c,Content::TableCell(e) if e.resolved.is_some()),
                        )
                    {
                        // An infinite available width gives no rounding scale.
                        let available_scale = if available_width.is_finite() {
                            available_width.abs()
                        } else {
                            0.0
                        };
                        max_w += f64::EPSILON
                            * (available_scale
                                + self.regions.current.line_start_x.0.abs()
                                + max_w.abs());
                    }
                    resolved_widths[i] = max_w;
                    total_fixed_w += max_w;
                }
                TrackSizing::Fraction(fr) => {
                    total_fr_w += fr;
                }
            }
        }

        let auto_w = total_fixed_w - fixed_w;
        if available_for_auto >= 0.0 && auto_w > available_for_auto {
            shrink_auto_columns(cols, &mut resolved_widths, available_for_auto);
            total_fixed_w = resolved_widths.iter().sum();
        }
        let remaining_w = (available_width - total_fixed_w).max(0.0);
        // ref: lab/typst-original/crates/typst-library/src/layout/fr.rs:56-63
        // A share of an infinite remaining width is zero.
        if total_fr_w > 0.0 && remaining_w.is_finite() {
            let per_fr = remaining_w / total_fr_w;
            for (i, sizing) in cols.iter().enumerate() {
                if let TrackSizing::Fraction(fr) = sizing {
                    resolved_widths[i] = fr * per_fr;
                }
            }
        }

        // X de cada coluna.
        let mut col_starts = vec![0.0_f64; num_cols];
        {
            use crate::entities::{dir::Dir, layout_types::HAlign};
            let rtl = super::super::paragraph::chain_direction(&self.chain) == Dir::RTL;
            let offset =
                if (num_cols == 1 || rtl || self.explicit_line_alignment.is_some())
                    && available_width.is_finite()
                {
                    let free =
                        (available_width - resolved_widths.iter().sum::<f64>()).max(0.0);
                    match self.explicit_line_alignment.unwrap_or(HAlign::Start) {
                        HAlign::Left => 0.0,
                        HAlign::Right => free,
                        HAlign::Center => free / 2.0,
                        HAlign::Start => {
                            if rtl {
                                free
                            } else {
                                0.0
                            }
                        }
                        HAlign::End => {
                            if rtl {
                                0.0
                            } else {
                                free
                            }
                        }
                    }
                } else {
                    0.0
                };
            let mut x = self.regions.current.line_start_x.0 + offset;
            for i in 0..num_cols {
                col_starts[i] = x;
                x += resolved_widths[i];
            }
        }

        (resolved_widths, col_starts)
    }

    /// Mede linhas e fixa a página antes de distribuir frações verticais.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_grid_rows(
        &mut self,
        row_tracks: &[TrackSizing],
        cells: &[Content],
        num_cols: usize,
        resolved_widths: &[f64],
        col_starts: &[f64],
        measurement: GridMeasurementInput<'_>,
    ) -> (Vec<f64>, usize, measurement_cache::MeasuredCells) {
        let inset = measurement.inset;
        // ── Particionar items em linhas ──────────────────────
        let num_rows_produced = cells
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if let Some(position) =
                    measurement.positions.get(i).and_then(|position| *position)
                {
                    position.row + position.rowspan
                } else {
                    match c {
                        Content::TableCell(e) if e.resolved.is_some() => {
                            let r = e.resolved.as_ref().unwrap();
                            r.y + r.rowspan
                        }
                        _ => i / num_cols + 1,
                    }
                }
            })
            .max()
            .unwrap_or(0);
        #[derive(Clone, Copy)]
        struct RowCell<'a> {
            cell_index: usize,
            content: &'a Content,
            column: usize,
            colspan: usize,
            rowspan: usize,
        }
        let mut rows_of_items: Vec<Vec<RowCell<'_>>> = vec![vec![]; num_rows_produced];
        for (index, c) in cells.iter().enumerate() {
            let (row, col, cs, rs) = if let Some(position) =
                measurement.positions.get(index).and_then(|position| *position)
            {
                (position.row, position.column, position.colspan, position.rowspan)
            } else {
                match c {
                    Content::TableCell(e) if e.resolved.is_some() => {
                        let r = e.resolved.as_ref().unwrap();
                        (r.y, r.x, r.colspan, r.rowspan)
                    }
                    _ => (index / num_cols, index % num_cols, 1, 1),
                }
            };
            rows_of_items[row].push(RowCell {
                cell_index: index,
                content: c,
                column: col,
                colspan: cs,
                rowspan: rs,
            });
        }

        // ── Resolução de alturas (Passo 83): 3 passagens ─────
        // Fase 1 — Fixed e Auto numa travessia. Auto mede via
        // layout_sub_frame.
        //
        // Keep eligible measured products in this grid invocation only.
        // The cache owner proves placement, body and environment equivalence.
        let mut measured_cells =
            measurement_cache::MeasuredCells::new(self, cells, num_cols);
        let mut row_heights: Vec<f64> = vec![0.0; num_rows_produced];
        let mut total_fixed_and_auto: f64 = 0.0;
        let mut fraction_indices: Vec<(usize, f64)> = Vec::new();

        let mut spans: Vec<(usize, usize, f64)> = Vec::new();

        for (row_idx, row_items) in rows_of_items.iter().enumerate() {
            match TrackSizing::at(row_tracks, row_idx).unwrap_or(&TrackSizing::Auto) {
                TrackSizing::Fixed(pt) => {
                    row_heights[row_idx] = *pt;
                    total_fixed_and_auto += *pt;
                }
                TrackSizing::Auto | TrackSizing::Relative(_) => {
                    let mut max_h = 0.0_f64;
                    for &RowCell {
                        cell_index,
                        content: item,
                        column: col_idx,
                        colspan,
                        rowspan,
                    } in row_items
                    {
                        if col_idx >= num_cols {
                            break;
                        }
                        // A span covers the gutters between its columns.
                        let last = col_idx + colspan.max(1) - 1;
                        let cell_w = col_starts[last] + resolved_widths[last]
                            - col_starts[col_idx];
                        let cell_x = col_starts[col_idx];

                        // P1050 — considerar inset no cálculo da altura de linha da célula
                        let cell_inset = match item {
                            Content::TableCell(e) => {
                                if e.resolved.is_some() {
                                    cell_body::prepared_default(item).map(|r| &r.inset)
                                } else {
                                    e.inset.as_ref()
                                }
                            }
                            Content::GridCell(e) => e.inset.as_ref(),
                            Content::Source(..)
                            | Content::ShowRecipe(..)
                            | Content::Realized(..)
                            | Content::Located(..)
                            | Content::Empty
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
                            | Content::Dynamic(..) => None,
                        };
                        let eff_inset: crate::entities::sides::Sides<
                            crate::entities::layout_types::Length,
                        > = cell_inset.cloned().unwrap_or_else(|| {
                            if matches!(item,Content::TableCell(e) if e.resolved.is_some()) {
                                Sides::uniform(Length::pt(0.0))
                            } else {
                                inset
                            }
                        });
                        let inset_l = eff_inset.left.resolve_pt(self.style.size.0);
                        let inset_t = eff_inset.top.resolve_pt(self.style.size.0);
                        let inset_r = eff_inset.right.resolve_pt(self.style.size.0);
                        let inset_b = eff_inset.bottom.resolve_pt(self.style.size.0);
                        let body_w = (cell_w - inset_l - inset_r).max(0.0);

                        let saved_alignment = self.cell_align;
                        self.cell_align =
                            measurement.alignment_at(col_idx, saved_alignment);
                        let product = self.measure_grid_sub_frame(
                            item,
                            super::super::sub_frame::SubLayoutRegion {
                                origin_x: cell_x + inset_l,
                                width: body_w,
                                height: None,
                                align_rtl: true,
                                unconstrained_height: true,
                            },
                        );
                        let cell_eff_h = product.0 + inset_t + inset_b;
                        measured_cells.capture(
                            self,
                            cell_index,
                            item,
                            cell_x + inset_l,
                            body_w,
                            product,
                        );
                        self.cell_align = saved_alignment;
                        if rowspan > 1 {
                            spans.push((row_idx, rowspan, cell_eff_h));
                        } else if cell_eff_h > max_h {
                            max_h = cell_eff_h;
                        }
                    }
                    row_heights[row_idx] = max_h;
                    total_fixed_and_auto += max_h;
                }
                TrackSizing::Fraction(fr) => {
                    fraction_indices.push((row_idx, *fr));
                }
            }
        }

        let auto = |row: usize| {
            matches!(TrackSizing::at(row_tracks, row), None | Some(TrackSizing::Auto))
        };
        let last_auto = |&(start, rowspan, _): &(usize, usize, f64)| {
            (start..start + rowspan).rev().find(|&row| auto(row))
        };
        spans.sort_by_key(last_auto);
        for span in &spans {
            let Some(target) = last_auto(span) else {
                continue;
            };
            let (start, rowspan, height) = *span;
            let others: f64 = (start..start + rowspan)
                .filter(|&row| row != target)
                .map(|row| row_heights[row])
                .sum();
            let gaps: f64 = (start..start + rowspan - 1)
                .map(|row| self.grid_row_gaps.get(row).copied().unwrap_or(0.0))
                .sum();
            measured_cells.span_heights.push((start, height));
            let needed = height - others - gaps;
            if needed > row_heights[target] {
                total_fixed_and_auto += needed - row_heights[target];
                row_heights[target] = needed;
            }
        }

        // Garantir linha limpa antes do Grid.
        self.flush_line();

        // P750/P761/P762 — quando a baseline inicial ainda está pendente,
        // `cursor_y` representa o topo da área disponível (margem) e
        // `ensure_initial_baseline()` ainda vai adicionar o offset do top-edge.
        // Nesse caso o Grid alinha-se directamente com esse topo. Quando
        // a baseline já foi fixada, `cursor_y` representa a baseline e o
        // topo do Grid é baseline − top-edge.
        if !self.initial_baseline_pending {
            let (top, _) = self.metrics.text_edges(self.style.size, &self.style);
            self.regions.current.cursor_y = Pt(self.regions.current.cursor_y.0 - top.0);
        }

        // Fase 1.5 — paginação ANTES da fase 2 de Fraction.
        // Se Fixed+Auto não cabe no resto da página actual mas cabe
        // numa página vazia, quebrar agora — assim cursor_y fica
        // estabilizado e a fase 2 calcula `fr` com o available_below
        // correcto. Se o Grid é maior que uma página inteira, aceita
        // overflow (não chama new_page() em loop).
        let space_left =
            f64::max(0.0, self.page_bottom_limit() - self.regions.current.cursor_y.0);
        let kept_whole =
            self.block_inline_region.is_some_and(|region| region.unbreakable)
                || self.chain.custom("block.breakable")
                    == Some(&crate::entities::value::Value::Bool(false));
        if total_fixed_and_auto > space_left
            && (kept_whole || !fraction_indices.is_empty())
        {
            // rationale: PageConfig::margin é escalar único (f64) — left=right=top=bottom por definição do tipo (entities/layout_types.rs). 2.0 * margin é verdade algébrica estrutural. P1066.
            let page_usable_height =
                self.regions.current.height - self.page_config.margin.vertical();
            if total_fixed_and_auto <= page_usable_height {
                self.new_page();
            }
        }

        // Fase 2 — resolver Fraction com cursor_y estabilizado.
        if !fraction_indices.is_empty() {
            let grid_top_y = self.regions.current.cursor_y.0;
            // **P904 (Item 1)** — sob `height: auto`, `page_bottom_limit()`
            // é `f64::INFINITY` (mesmo sentinel de P867 usado por outros
            // achados desta frente, P895-903); sem esta guarda,
            // `available_below`/`remaining_v` ficavam infinitos e cada
            // linha `fr` recebia `f64::INFINITY` de altura — não só
            // "diverge do vanilla", produzia uma `MediaBox` malformada
            // (`0 0 W inf`), mesma classe do crash original de P894/895.
            // Paridade vanilla confirmada por compilação directa
            // (`lab/typst-original`): `fr` numa página `auto` degenera a 0pt
            // — não há espaço "restante" para distribuir quando a altura é
            // indefinida. `f64::MAX` no lugar de `INFINITY` faz o ramo
            // `total_fixed_and_auto > available_below` abaixo nunca
            // disparar por engano (comparação com infinito real seria
            // sempre falsa para qualquer largura finita, o que já bastava,
            // mas usar um tecto finito explícito é mais robusto a somas
            // subsequentes que poderiam produzir `NaN` a partir de
            // `INFINITY - INFINITY` em casos futuros).
            let page_bottom = self.page_bottom_limit();
            let available_below = if page_bottom.is_finite() {
                f64::max(0.0, page_bottom - grid_top_y)
            } else {
                total_fixed_and_auto
            };
            if total_fixed_and_auto > available_below {
                // Caso patológico residual (Grid > página inteira):
                // não distribuir espaço negativo, atribuir 0pt aos fr.
                for (row_idx, _fr) in &fraction_indices {
                    row_heights[*row_idx] = 0.0;
                }
            } else {
                let remaining_v = available_below - total_fixed_and_auto;
                let total_fr: f64 = fraction_indices.iter().map(|(_, fr)| fr).sum();
                if total_fr > 0.0 {
                    for (row_idx, fr) in &fraction_indices {
                        row_heights[*row_idx] = remaining_v * (fr / total_fr);
                    }
                }
            }
        }

        (row_heights, num_rows_produced, measured_cells)
    }
}

#[cfg(test)]
mod smoke {
    #[test]
    fn modulo_compila_e_carrega() {}

    fn word_positions(
        cells: Vec<crate::entities::content::Content>,
        inset: crate::entities::layout_types::Length,
    ) -> Vec<(String, f64)> {
        use crate::compiler::layout::{FixedMetrics, Layouter};
        use crate::entities::{
            content::Content,
            elements::grid::{GridElem, GridSpec},
            image_sizer::NullImageSizer,
            introspector::{Introspector, TagIntrospector},
            layout_types::{FrameItem, TrackSizing},
        };
        use comemo::Track;
        use std::sync::Arc;

        fn walk(items: &[FrameItem], out: &mut Vec<(String, f64)>) {
            for item in items {
                match item {
                    FrameItem::Text { pos, text, .. } if !text.is_empty() => {
                        out.push((text.to_string(), pos.x.0))
                    }
                    FrameItem::Semantic { items, .. }
                    | FrameItem::Link { items, .. }
                    | FrameItem::TextReplacement { items, .. }
                    | FrameItem::Group { items, .. } => walk(items, out),
                    FrameItem::Text { .. }
                    | FrameItem::TextShaped { .. }
                    | FrameItem::TextSeparator { .. }
                    | FrameItem::Glyph { .. }
                    | FrameItem::Line { .. }
                    | FrameItem::Shape { .. }
                    | FrameItem::Image { .. } => {}
                }
            }
        }
        let intr = TagIntrospector::empty();
        let mut layouter = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn Introspector).track(),
        );
        layouter.layout_content(&Content::Grid(Arc::new(GridElem {
            spec: Some(Arc::new(GridSpec::default())),
            source_order: None,
            columns: vec![TrackSizing::Auto, TrackSizing::Auto],
            rows: vec![],
            cells,
            hlines: vec![],
            vlines: vec![],
            gutter: None,
            align: None,
            inset: crate::entities::sides::Sides::uniform(inset),
            header: None,
            footer: None,
            stroke: None,
            fill: None,
        })));
        let mut out = Vec::new();
        for page in &layouter.finish().pages {
            walk(&page.items, &mut out);
        }
        out
    }

    #[test]
    fn an_automatic_column_holds_underlined_text() {
        use crate::entities::{content::Content, layout_types::Length};
        let underlined = Content::underline(Content::text("abcdef"), None, None, None);
        let words = word_positions(vec![underlined, Content::text("z")], Length::ZERO);
        let x = |wanted: &str| words.iter().find(|w| w.0 == wanted).unwrap().1;
        assert!(x("z") > x("abcdef") + 20.0, "{words:?}");
    }

    #[test]
    fn a_cell_inset_in_em_follows_the_font_size() {
        use crate::entities::{content::Content, layout_types::Length};
        let cells = || vec![Content::text("a"), Content::text("z")];
        let gap = |inset| {
            let words = word_positions(cells(), inset);
            words[1].1 - words[0].1
        };
        assert!(gap(Length::em(1.0)) > gap(Length::ZERO) + 15.0);
    }

    #[test]
    fn a_row_span_grows_only_the_last_auto_row_it_covers() {
        use crate::compiler::layout::{FixedMetrics, Layouter};
        use crate::entities::{
            content::Content,
            elements::{
                grid::{GridElem, GridSpec},
                grid_cell::GridCellElem,
            },
            image_sizer::NullImageSizer,
            introspector::{Introspector, TagIntrospector},
            layout_types::{FrameItem, TrackSizing},
        };
        use comemo::Track;
        use std::sync::Arc;

        let spanning = Content::GridCell(Arc::new(GridCellElem {
            body: Content::sequence(vec![
                Content::text("a"),
                Content::linebreak(),
                Content::text("b"),
                Content::linebreak(),
                Content::text("c"),
                Content::linebreak(),
                Content::text("d"),
            ]),
            x: None,
            y: None,
            colspan: None,
            rowspan: Some(2),
            stroke: None,
            side_strokes: None,
            fill: None,
            align: None,
            inset: None,
            breakable: None,
        }));
        let grid = Content::Grid(Arc::new(GridElem {
            spec: Some(Arc::new(GridSpec::default())),
            source_order: None,
            columns: vec![TrackSizing::Auto, TrackSizing::Auto],
            rows: vec![],
            cells: vec![spanning, Content::text("p"), Content::text("q")],
            hlines: vec![],
            vlines: vec![],
            gutter: None,
            align: None,
            inset: crate::entities::sides::Sides::uniform(
                crate::entities::layout_types::Length::ZERO,
            ),
            header: None,
            footer: None,
            stroke: None,
            fill: None,
        }));
        let intr = TagIntrospector::empty();
        let mut layouter = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn Introspector).track(),
        );
        layouter.layout_content(&Content::sequence(vec![grid, Content::text("z")]));
        let document = layouter.finish();
        let y = |wanted: &str| {
            document.pages[0]
                .items
                .iter()
                .find_map(|item| match item {
                    FrameItem::Text { pos, text, .. } if text.as_str() == wanted => {
                        Some(pos.y.0)
                    }
                    _ => None,
                })
                .unwrap()
        };
        assert!(y("q") - y("p") < y("b") - y("a") + 1e-6, "{} {}", y("p"), y("q"));
        assert!(y("z") > y("d"), "{} {}", y("d"), y("z"));
    }
}

#[cfg(test)]
mod rtl_anchor_regression {
    use super::*;
    use comemo::Track;
    #[test]
    fn one_column_rtl_uses_the_outer_right_anchor() {
        use crate::entities::{
            dir::Dir,
            image_sizer::NullImageSizer,
            introspector::{Introspector, TagIntrospector},
            layout_types::TextStyle,
            value::Value,
        };
        let intr = TagIntrospector::empty();
        let mut l = super::super::super::Layouter::new(
            super::super::super::FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        l.chain = l.chain.push_custom("text.dir", Value::Dir(Dir::RTL));
        l.style = TextStyle::from(&l.chain);
        let available = l.available_width();
        let (widths, starts) = l.resolve_grid_columns(
            &[TrackSizing::Fixed(50.0)],
            &[Content::text("ABC")],
            GridMeasurementInput::uniform(Sides::uniform(Length::ZERO)),
            available,
        );
        assert!(
            (starts[0] + widths[0] - (l.page_config.margin.left + available)).abs()
                < 1e-6
        );
    }
}

fn shrink_auto_columns(cols: &[TrackSizing], widths: &mut [f64], available: f64) {
    let auto = |i: &usize| matches!(cols[*i], TrackSizing::Auto);
    let mut fair = f64::NEG_INFINITY;
    let mut redistribute = available;
    let mut overlarge = (0..cols.len()).filter(auto).count();
    let mut changed = true;
    while changed && overlarge > 0 {
        changed = false;
        let last = fair;
        fair = redistribute / overlarge as f64;
        for i in (0..cols.len()).filter(auto) {
            if widths[i] <= fair && widths[i] > last {
                redistribute -= widths[i];
                overlarge -= 1;
                changed = true;
            }
        }
    }
    for i in (0..cols.len()).filter(auto) {
        if widths[i] > fair {
            widths[i] = fair;
        }
    }
}

fn measurement_visual(c: &Content) -> Content {
    c.map_content_pre(&mut |node| {
        Ok(match node {
            Content::Table(_) => Some(node.clone()),
            Content::TableCell(e) => {
                if e.stage().is_some() {
                    Some(measurement_visual(e.visual()))
                } else {
                    None
                }
            }
            Content::ShowRecipe(e) => Some(measurement_visual(&e.body)),
            Content::Source(..)
            | Content::Realized(..)
            | Content::Located(..)
            | Content::Empty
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
            | Content::Repeat(..)
            | Content::Columns(..)
            | Content::Metadata(..)
            | Content::State(..)
            | Content::StateUpdate(..)
            | Content::StateDisplay(..)
            | Content::CounterDisplayCallback(..)
            | Content::ContextBlock(..)
            | Content::Dynamic(..) => None,
        })
    })
    .expect("pure measurement visual projection")
}

fn plain_text(c: &Content) -> bool {
    match c.source_body() {
        Content::Empty | Content::Text(_) => true,
        Content::GridCell(e) => plain_text(&e.body),
        Content::TableCell(e) => plain_text(&e.body),
        Content::Located(e) => plain_text(&e.body),
        Content::Realized(e) => plain_text(&e.visual),
        _ => false,
    }
}

fn composed_visual(c: &Content) -> bool {
    fn zero(c: &Content) -> bool {
        match c.source_body() {
            Content::Empty | Content::Metadata(_) => true,
            Content::Located(e) => zero(&e.body),
            Content::Realized(e) => zero(&e.visual),
            _ => false,
        }
    }
    match c.source_body() {
        Content::Sequence(parts) => parts.iter().filter(|c| !zero(c)).take(2).count() > 1,
        Content::Styled(s) => composed_visual(&s.body),
        Content::Located(s) => composed_visual(&s.body),
        Content::Realized(s) => composed_visual(&s.visual),
        _ => false,
    }
}

#[cfg(test)]
mod v16_d_boundaries {

    use super::*;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        elements::table_cell::{TableCellResolved, TableCellStage},
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
    };
    use comemo::Track;
    use std::sync::Arc;
    fn prepared(visual: Content) -> Content {
        let mut cell =
            match Content::table_cell(Content::text("HIDDEN"), None, None, None, None) {
                Content::TableCell(cell) => cell.as_ref().clone(),
                _ => unreachable!("table_cell constructor"),
            };
        cell.resolved = Some(Arc::new(TableCellResolved {
            x: 0,
            y: 0,
            colspan: 1,
            rowspan: 1,
            fill: None,
            stroke: None,
            side_strokes: None,
            align: None,
            inset: Sides::uniform(Length::pt(17.0)),
            breakable: true,
            visual,
            stage: TableCellStage::Complete,
            guards: vec![],
        }));
        Content::TableCell(Arc::new(cell))
    }

    #[test]
    fn v16_d_track_inheritance_keeps_raw_inset_and_replaced_plan_zero_inset() {
        let intr = TagIntrospector::empty();
        let measure = |body: Content, inset| {
            let mut l = Layouter::new(
                FixedMetrics,
                NullImageSizer,
                12.0,
                (&intr as &dyn Introspector).track(),
            );
            let (widths, _) = l.resolve_grid_columns(
                &[TrackSizing::Auto],
                std::slice::from_ref(&body),
                GridMeasurementInput::uniform(inset),
                300.0,
            );
            let (heights, rows, _) = l.resolve_grid_rows(
                &[TrackSizing::Auto],
                &[body],
                1,
                &[200.0],
                &[10.0],
                GridMeasurementInput::uniform(inset),
            );
            assert_eq!(rows, 1);
            (widths[0], heights[0])
        };
        let zero = Sides::uniform(Length::ZERO);
        let inset = Sides::uniform(Length::pt(7.0));
        let base = measure(Content::text("Visible"), zero);
        let raw = measure(Content::text("Visible"), inset);
        let replaced = measure(prepared(Content::text("Visible")), inset);
        assert!((raw.0 - base.0 - 14.0).abs() < 1e-8);
        assert!((raw.1 - base.1 - 14.0).abs() < 1e-8);
        assert!((replaced.0 - base.0).abs() < 1e-8);
        assert!((replaced.1 - base.1).abs() < 1e-8);
    }
    #[test]
    fn v16_d_measurement_projection_keeps_styles_origins_and_unstaged_cells() {
        use crate::entities::{file_id::FileId, span::Span, style::Styles, value::Value};
        let id = FileId::from_raw(std::num::NonZeroU16::new(1).unwrap());
        let span = Span::from_range(id, 2..7);
        let styles =
            Styles::new().push_custom("text.tracking", Value::Length(Length::pt(2.0)));
        let input = Content::styled(prepared(Content::text("Visible")), styles.clone())
            .with_source_span(span);
        let output = measurement_visual(&input);
        assert_eq!(output.source_span(), span);
        let Content::Styled(outer) = output.source_body() else {
            panic!("style wrapper must survive")
        };
        assert_eq!(outer.styles, styles);
        assert_eq!(outer.body.plain_text(), "Visible");
        assert_eq!(outer.body.elem_name(), "text");
        let unprepared_cell =
            Content::table_cell(Content::text("Raw"), None, None, None, None);
        let output = measurement_visual(&unprepared_cell);
        assert_eq!(output.elem_name(), "cell");
        assert_eq!(output.plain_text(), "Raw");
    }
    #[test]
    fn v16_d_nested_table_is_a_measurement_projection_barrier() {
        use crate::entities::elements::table::{TableElem, TableGridResolved};
        let child = prepared(Content::text("Visible"));
        let table = Arc::new(TableElem {
            spec: None,
            omitted: 0,
            items: None,
            source_span: crate::entities::span::Span::detached(),
            rows_explicit: false,
            resolved: Some(Arc::new(TableGridResolved {
                header_groups: Vec::new(),
                cells: vec![child.clone()],
                num_cols: 1,
                num_rows: 1,
                header_rows: 0,
                footer_start: 1,
                complete: true,
            })),
            columns: vec![TrackSizing::Auto],
            rows: vec![TrackSizing::Auto],
            children: vec![child],
            hlines: vec![],
            vlines: vec![],
            header: None,
            footer: None,
            stroke: None,
            fill: None,
            caption: None,
            summary: None,
            inset: Sides::uniform(Length::ZERO),
            align: None,
        });
        let output = measurement_visual(&Content::Table(table.clone()));
        let Content::Table(output) = output else {
            panic!("nested table must remain atomic")
        };
        assert!(
            Arc::ptr_eq(&output, &table),
            "projection must not extract or reconstruct nested table cells"
        );
        assert_eq!(output.resolved.as_ref().unwrap().cells[0].elem_name(), "cell");
    }
}

#[cfg(test)]
mod issue_8935_tests {
    use super::*;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
    };
    use comemo::Track;

    fn note_cell() -> Content {
        Content::sequence(vec![
            Content::text("a"),
            Content::footnote(Content::text("NOTE")),
        ])
    }

    #[test]
    fn issue_8935_intrinsic_measurement_cannot_emit_a_note() {
        for columns in [true, false] {
            let intr = TagIntrospector::empty();
            let mut l = Layouter::new(
                FixedMetrics,
                NullImageSizer,
                11.0,
                (&intr as &dyn Introspector).track(),
            );
            let body = note_cell();
            let input = GridMeasurementInput::uniform(Sides::uniform(Length::ZERO));
            if columns {
                l.resolve_grid_columns(&[TrackSizing::Auto], &[body], input, 120.0);
            } else {
                l.resolve_grid_rows(
                    &[TrackSizing::Auto],
                    &[body],
                    1,
                    &[120.0],
                    &[10.0],
                    input,
                );
            }
            let text = l.finish().plain_text();
            assert!(
                !text.contains("NOTE"),
                "measurement painted a note (columns={columns}): {text:?}"
            );
        }
    }

    #[test]
    fn issue_8935_actual_table_note_is_emitted_once() {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        l.layout_content(&Content::table(
            vec![TrackSizing::Auto],
            vec![TrackSizing::Auto],
            vec![note_cell(), Content::text("c"), Content::text("d")],
        ));
        let text = l.finish().plain_text();
        assert_eq!(text.matches("NOTE").count(), 1, "actual emission: {text:?}");
    }
}

#[cfg(test)]
mod measurement_location_tests {
    use super::*;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        locator::Locator,
    };
    use comemo::Track;

    fn strong_cell() -> Content {
        Content::sequence(vec![Content::text("a"), Content::strong(Content::text("b"))])
    }

    #[test]
    fn measuring_a_locatable_cell_allocates_no_location() {
        for columns in [true, false] {
            let intr = TagIntrospector::empty();
            let mut l = Layouter::new(
                FixedMetrics,
                NullImageSizer,
                11.0,
                (&intr as &dyn Introspector).track(),
            );
            let before = l.locator.checkpoint();
            let body = Content::table(
                vec![TrackSizing::Auto],
                vec![TrackSizing::Auto],
                vec![strong_cell()],
            );
            let input = GridMeasurementInput::uniform(Sides::uniform(Length::ZERO));
            if columns {
                l.resolve_grid_columns(&[TrackSizing::Auto], &[body], input, 120.0);
            } else {
                l.resolve_grid_rows(
                    &[TrackSizing::Auto],
                    &[body],
                    1,
                    &[120.0],
                    &[10.0],
                    input,
                );
            }
            assert_eq!(l.locator.checkpoint(), before, "columns={columns}");
        }
    }

    #[test]
    fn emitted_cell_takes_the_first_location_after_its_table() {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        l.layout_content(&Content::table(
            vec![TrackSizing::Auto],
            vec![TrackSizing::Auto],
            vec![strong_cell()],
        ));
        let mut expected = Locator::new();
        expected.next();
        expected.next();
        assert_eq!(l.locator.checkpoint(), expected.checkpoint());
        assert_eq!(l.runtime.positions.len(), 2);
    }
}

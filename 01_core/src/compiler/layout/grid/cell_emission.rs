//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/grid/cell_emission.md
//! @prompt-hash d90fd3a0
//! @layer L1
//! @updated 2026-10-24
//!
//! Emissão de células de grid, paginação e segmentos de borda por linha.

use super::*;
use crate::compiler::layout::footnote_fragments::HeldNote;

type RowCut = (row_pagination::RowFragments, Vec<Option<HeldNote>>);

fn holds_footnote(cell: &Content) -> bool {
    let mut found = false;
    cell.visit_content_static(&mut |content| {
        found |= matches!(content, Content::Footnote(_));
        !found
    });
    found
}

fn unbreakable_cell(cell: &Content) -> bool {
    match cell {
        Content::TableCell(e) => e.breakable == Some(false),
        Content::GridCell(e) => e.breakable == Some(false),
        Content::Source(e) => unbreakable_cell(&e.body),
        Content::Located(e) => unbreakable_cell(&e.body),
        Content::Realized(e) => unbreakable_cell(&e.visual),
        other => {
            let source = other.source_body();
            !std::ptr::eq(source, other) && unbreakable_cell(source)
        }
    }
}

fn stays_in_one_region(cell: &Content) -> bool {
    let mut found = false;
    cell.visit_content_static(&mut |content| {
        if let Content::Block(e) = content {
            found |= !e.breakable;
        }
        if let Content::Align(e) = content {
            found |= matches!(
                e.alignment.v,
                Some(
                    crate::entities::layout_types::VAlign::Horizon
                        | crate::entities::layout_types::VAlign::Bottom
                )
            );
        }
        !found
    });
    found
}

/// Content that vanilla lets overflow its region instead of breaking.
fn overflows_in_place(cell: &Content) -> bool {
    match cell {
        Content::TableCell(e) => overflows_in_place(&e.body),
        Content::GridCell(e) => overflows_in_place(&e.body),
        Content::Text(_) | Content::Shape(_) | Content::Empty => true,
        Content::Source(e) => overflows_in_place(&e.body),
        Content::Located(e) => overflows_in_place(&e.body),
        Content::Realized(e) => overflows_in_place(&e.visual),
        other => {
            let source = other.source_body();
            !std::ptr::eq(source, other) && overflows_in_place(source)
        }
    }
}

struct TrialRow<'b> {
    measured_cells: &'b mut measurement_cache::MeasuredCells,
    placed_cells: &'b [PlacedCell],
    cells: &'b [usize],
    row_h: f64,
    local_start_y: f64,
    col_starts: &'b [f64],
    resolved_widths: &'b [f64],
    row_heights: &'b [f64],
    row_tracks: &'b [TrackSizing],
    inset: Sides<Length>,
    table_alignment: Option<&'b crate::entities::elements::table::TableAlignment>,
    stroke: Option<&'b Stroke>,
    fill: Option<&'b Color>,
    mirror: Option<f64>,
    routes: Option<&'b [Option<super::super::page_running_requests::Cursor>]>,
}

fn spanned_block(cells: &[PlacedCell], row: usize) -> Option<usize> {
    let mut end = cells
        .iter()
        .filter(|cell| cell.row == row && cell.rowspan > 1)
        .map(|cell| cell.row + cell.rowspan)
        .max()?;
    while let Some(longer) = cells
        .iter()
        .filter(|cell| cell.row > row && cell.row < end && cell.row + cell.rowspan > end)
        .map(|cell| cell.row + cell.rowspan)
        .max()
    {
        end = longer;
    }
    Some(end)
}

fn replaced_at_once(
    groups: &[crate::entities::elements::table::TableHeaderRange],
    group: &crate::entities::elements::table::TableHeaderRange,
) -> bool {
    groups
        .iter()
        .any(|next| next.start == group.end && next.level <= group.level)
}

pub(super) struct GridEmissionInput<'b> {
    pub(super) paint_borders: bool,
    pub(super) header_groups: &'b [crate::entities::elements::table::TableHeaderRange],
    /// First footer row and whether the footer repeats in every region.
    pub(super) footer_group: Option<(usize, bool)>,
    pub(super) measured_cells: &'b mut measurement_cache::MeasuredCells,
    pub(super) placed_cells: &'b [PlacedCell],
    pub(super) cells_per_row: &'b [Vec<usize>],
    pub(super) num_rows_produced_final: usize,
    pub(super) num_cols: usize,
    pub(super) row_heights: &'b [f64],
    pub(super) col_starts: &'b [f64],
    pub(super) resolved_widths: &'b [f64],
    pub(super) row_tracks: &'b [TrackSizing],
    pub(super) inset: Sides<Length>,
    pub(super) table_alignment:
        Option<&'b crate::entities::elements::table::TableAlignment>,
    pub(super) stroke: Option<&'b Stroke>,
    pub(super) fill: Option<&'b Color>,
    pub(super) routes: Option<&'b [Option<super::super::page_running_requests::Cursor>]>,
    pub(super) lines: &'b GridLines,
}

impl<'a, M: FontMetrics, S: ImageSizer> super::super::Layouter<'a, M, S> {
    fn row_may_be_cut(
        &self,
        row: usize,
        row_tracks: &[TrackSizing],
        placed_cells: &[PlacedCell],
        cells: &[usize],
    ) -> bool {
        matches!(TrackSizing::at(row_tracks, row), None | Some(TrackSizing::Auto))
            && self.page_config.height.is_finite()
            && !self.is_sub_frame
            && !self.column_mode
            && self.page_columns.is_none()
            && !placed_cells
                .iter()
                .any(|p| p.rowspan > 1 && p.row <= row && row < p.row + p.rowspan)
            && !cells.iter().any(|&i| unbreakable_cell(&placed_cells[i].body))
            && !cells.iter().any(|&i| stays_in_one_region(&placed_cells[i].body))
            && self.decoration_lines_collector.is_none()
    }

    fn trial_row_fragments(&mut self, input: TrialRow<'_>) -> Option<RowCut> {
        let TrialRow {
            measured_cells,
            placed_cells,
            cells,
            row_h,
            local_start_y,
            col_starts,
            resolved_widths,
            row_heights,
            row_tracks,
            inset,
            table_alignment,
            stroke,
            fill,
            mirror,
            routes,
        } = input;
        let origin = self.regions.current.cursor_y.0;
        let notes = self.pending_footnote_bodies.len();
        let height = self.regions.current.height;
        self.regions.current.height = f64::MAX;
        let trial_before = std::mem::replace(&mut self.row_trial, true);
        let mut produced = Vec::new();
        for &index in cells {
            let placed = &placed_cells[index];
            let saved_alignment = self.cell_align;
            if let Some(alignment) = table_alignment {
                self.cell_align =
                    crate::compiler::stdlib::table_alignment_at(alignment, placed.col);
            }
            let first = self.regions.current.current_items.len();
            if let Some(cursor) =
                routes.and_then(|routes| routes.get(index)).and_then(Option::as_ref)
            {
                self.emit_grid_cell_body_planned(cell_body::CellBodyInput {
                    measured_cells: &mut *measured_cells,
                    placed,
                    row_start_y: origin,
                    local_start_y,
                    col_starts,
                    resolved_widths,
                    row_heights,
                    row_tracks,
                    inset,
                    stroke,
                    fill,
                    cursor: Some(cursor.clone()),
                    mirror,
                });
            } else {
                self.emit_grid_cell_body(
                    measured_cells,
                    placed,
                    origin,
                    local_start_y,
                    col_starts,
                    resolved_widths,
                    row_heights,
                    row_tracks,
                    inset,
                    stroke,
                    fill,
                    mirror,
                );
            }
            self.cell_align = saved_alignment;
            produced.push(self.regions.current.current_items.split_off(first));
        }
        self.regions.current.height = height;
        self.row_trial = trial_before;
        let held = self.hold_footnotes(notes);
        let overhead = if self.pending_footnote_bodies.is_empty() {
            held.iter().filter_map(|note| note.frame.as_ref()).next().map_or(
                0.0,
                |frame| {
                    frame.entry.clearance + frame.entry.separator_height.unwrap_or(0.0)
                },
            )
        } else {
            0.0
        };
        let heights = held
            .iter()
            .map(|note| {
                note.frame
                    .as_ref()
                    .map_or(0.0, |frame| frame.height + frame.entry.gap)
            })
            .collect();
        let fragments = row_pagination::RowFragments::new(
            &self.metrics,
            &produced,
            origin,
            row_h,
            crate::compiler::text_costs::prevention(&self.chain),
            row_pagination::NoteSpace { first: notes, heights, overhead },
        )?;
        Some((fragments, held.into_iter().map(Some).collect()))
    }

    pub(super) fn emit_grid_cells_planned(
        &mut self,
        input: GridEmissionInput<'_>,
    ) -> Vec<f64> {
        let GridEmissionInput {
            lines,
            paint_borders,
            header_groups,
            footer_group,
            measured_cells,
            placed_cells,
            cells_per_row,
            num_rows_produced_final,
            num_cols,
            row_heights,
            col_starts,
            resolved_widths,
            row_tracks,
            inset,
            stroke,
            fill,
            routes,
            table_alignment,
        } = input;
        // ── Emissão linha a linha (P234 — placed cells iteration) ──
        let local_start_y = {
            let (ascender, _) =
                self.metrics.vertical_metrics(self.style.size, &self.style);
            ascender.0
        };

        // P512 — guarda o Y real de cada linha emitida (afectado por
        // paginação) para posicionar hlines/vlines depois das células.
        let mut emitted_row_starts = vec![0.0_f64; num_rows_produced_final];

        // P888 (achado 3 de P885, secção 7 de P887) — mapa (linha, coluna)
        // → índice em `placed_cells`, cobrindo colspan/rowspan (uma célula
        // ocupa todas as posições no seu range, não só a de início).
        // Permite resolver, para qualquer fronteira de linha vertical
        // (mesmo em linhas cobertas por rowspan, que não aparecem em
        // `cells_per_row`), qual célula está de cada lado — necessário
        // para a fusão de segmentos de borda em `emit_row_borders`.
        let mut grid_owner: Vec<Vec<Option<usize>>> =
            vec![vec![None; num_cols]; num_rows_produced_final];
        for (i, p) in placed_cells.iter().enumerate() {
            for row in grid_owner
                .iter_mut()
                .take((p.row + p.rowspan).min(num_rows_produced_final))
                .skip(p.row)
            {
                for owner in
                    row.iter_mut().take((p.col + p.colspan).min(num_cols)).skip(p.col)
                {
                    *owner = Some(i);
                }
            }
        }

        // P888 — segmentos verticais "abertos" (a acumular enquanto o
        // stroke resolvido numa fronteira de coluna se mantém igual ao
        // longo de linhas consecutivas). `None` = fronteira sem stroke
        // nesta linha ou ainda por iniciar. Descarregado (emitido) quando
        // o stroke muda, há quebra de página, ou no fim da função —
        // ver `emit_row_borders`/`flush_all_vsegments`.
        // Right to left, columns are mirrored within the grid when painted.
        let mirror = (super::super::paragraph::chain_direction(&self.chain)
            == crate::entities::dir::Dir::RTL)
            .then(|| {
                let first = col_starts.first()?;
                Some(first + col_starts.last()? + resolved_widths.last()?)
            })
            .flatten();
        let painted_starts: Vec<f64> = {
            let mut starts: Vec<f64> = col_starts
                .iter()
                .zip(resolved_widths)
                .map(|(x, width)| super::borders::mirrored(mirror, *x, *width))
                .collect();
            starts.sort_by(f64::total_cmp);
            starts
        };
        let painted_widths: Vec<f64> = if mirror.is_some() {
            resolved_widths.iter().rev().copied().collect()
        } else {
            resolved_widths.to_vec()
        };
        let mut open_vsegments = BorderState::new(num_cols + 1).mirrored(mirror);

        // With gutters every cell owns its whole outline: no edge is shared.
        let gapped = super::borders::is_gapped(
            col_starts,
            resolved_widths,
            &self.grid_row_gaps,
            num_rows_produced_final,
        );
        let uniform_stroke = if paint_borders && !gapped && lines.is_empty() {
            uniform_table_stroke(
                placed_cells,
                &grid_owner,
                col_starts,
                resolved_widths,
                row_heights,
                stroke,
                self.style.size.0,
            )
        } else {
            None
        };
        let mut border_boundaries = Vec::new();
        // Grid lines package — the last row whose borders were emitted, its
        // page and whether it left its bottom to the next row.
        let mut previous_border: Option<(usize, usize, bool)> = None;

        if header_groups.iter().enumerate().any(|(i, g)| {
            g.level == 0
                || g.start >= g.end
                || g.end > num_rows_produced_final
                || (i > 0 && header_groups[i - 1].end > g.start)
        }) {
            self.layout_errors
                .push(crate::entities::source_result::SourceDiagnostic::error(
                self.current_source_span,
                crate::entities::source_result::Message::new(
                    crate::entities::source_result::MessageKey::TableHeaderRangesInvalid,
                    vec![],
                ),
            ));
            return emitted_row_starts;
        }
        let mut active: Vec<usize> = Vec::new();
        let mut capture: Option<(usize, usize, crate::entities::locator::LocatorSeed)> =
            None;
        let mut header_seeds = vec![None; header_groups.len()];
        let mut too_large = vec![false; header_groups.len()];
        // ref: lab/typst-original/crates/typst-layout/src/grid/repeated.rs:471-570
        // A repeating footer is reserved in every region and emitted right
        // after the region's last row; its final occurrence ends the grid.
        let repeated_footer = footer_group
            .filter(|(start, repeat)| *repeat && *start < num_rows_produced_final)
            .map(|(start, _)| start);
        let footer_height: f64 = repeated_footer.map_or(0.0, |start| {
            row_heights[start..num_rows_produced_final].iter().sum::<f64>()
                + (start..num_rows_produced_final.saturating_sub(1))
                    .map(|row| self.grid_row_gaps.get(row).copied().unwrap_or(0.0))
                    .sum::<f64>()
        });
        let mut rows_in_region = false;
        let mut region_page = self.pages.len();
        // Whether the region holds header rows and, separately, a body row.
        let (mut headers_in_region, mut body_in_region) = (false, false);
        let mut cut: Option<RowCut> = None;
        let mut anchored = vec![None; num_rows_produced_final];
        let body_end = footer_group.map_or(num_rows_produced_final, |(start, _)| start);
        let mut covered = 0;
        let capacity = self.regions.current.height - self.page_config.margin.vertical();
        for group in header_groups {
            if group.start < covered {
                continue;
            }
            let mut last = group;
            let mut short_lived = replaced_at_once(header_groups, last);
            while let Some(next) =
                header_groups.iter().find(|next| next.start == last.end)
            {
                last = next;
                short_lived |= replaced_at_once(header_groups, last);
            }
            if short_lived {
                continue;
            }
            let end = last.end;
            let mut height: f64 = (group.start..end)
                .map(|row| {
                    row_heights[row] + self.grid_row_gaps.get(row).copied().unwrap_or(0.0)
                })
                .sum();
            if end >= body_end {
                continue;
            }
            {
                let mut first = measured_cells
                    .span_heights
                    .iter()
                    .filter(|(start, _)| *start == end)
                    .fold(row_heights[end], |need, (_, span)| need.max(*span));
                if self.row_may_be_cut(end, row_tracks, placed_cells, &cells_per_row[end])
                {
                    let trial = self.capture_flow_suffix_checkpoint();
                    let fragments = self.trial_row_fragments(TrialRow {
                        measured_cells: &mut *measured_cells,
                        placed_cells,
                        cells: &cells_per_row[end],
                        row_h: row_heights[end],
                        local_start_y,
                        col_starts,
                        resolved_widths,
                        row_heights,
                        row_tracks,
                        inset,
                        table_alignment,
                        stroke,
                        fill,
                        mirror,
                        routes,
                    });
                    if let Some((fragments, _)) = fragments {
                        first = fragments.minimum();
                    }
                    self.restore_measurement_checkpoint(trial);
                }
                height += first;
            }
            covered = end;
            if height <= capacity {
                anchored[group.start] = Some(height);
            }
        }
        let mut row_idx = 0;
        while row_idx < num_rows_produced_final {
            let mut row_h = row_heights[row_idx];
            if self.pages.len() != region_page {
                rows_in_region = false;
                (headers_in_region, body_in_region) = (false, false);
            }
            let header_row =
                header_groups.iter().any(|g| g.start <= row_idx && row_idx < g.end);
            let footer_row = footer_group.is_some_and(|(start, _)| row_idx >= start);
            let auto_row = !header_row
                && !footer_row
                && matches!(
                    TrackSizing::at(row_tracks, row_idx),
                    None | Some(TrackSizing::Auto)
                )
                && self.page_config.height.is_finite()
                && !self.is_sub_frame
                && !self.column_mode
                && self.page_columns.is_none();
            let spanned = placed_cells.iter().any(|p| {
                p.rowspan > 1 && p.row <= row_idx && row_idx < p.row + p.rowspan
            });
            let too_tall = self.regions.current.cursor_y.0 + row_h + footer_height
                > self.page_bottom_limit() + 1e-6;
            let noted = cells_per_row[row_idx]
                .iter()
                .any(|&i| holds_footnote(&placed_cells[i].body));
            if cut.is_none()
                && (too_tall || noted)
                && !header_row
                && !footer_row
                && self.row_may_be_cut(
                    row_idx,
                    row_tracks,
                    placed_cells,
                    &cells_per_row[row_idx],
                )
            {
                // The cells are laid out on trial: a row that stays whole leaves no trace.
                let trial = self.capture_flow_suffix_checkpoint();
                cut = self.trial_row_fragments(TrialRow {
                    measured_cells: &mut *measured_cells,
                    placed_cells,
                    cells: &cells_per_row[row_idx],
                    row_h,
                    local_start_y,
                    col_starts,
                    resolved_widths,
                    row_heights,
                    row_tracks,
                    inset,
                    table_alignment,
                    stroke,
                    fill,
                    mirror,
                    routes,
                });
                let left = self.page_bottom_limit()
                    - self.regions.current.cursor_y.0
                    - footer_height;
                cut = cut.filter(|(fragments, _)| {
                    row_h + fragments.note_space() > left + 1e-6
                });
                if cut.is_none() {
                    self.restore_measurement_checkpoint(trial);
                }
            }
            // Under repeated headers alone a new region gives no more room.
            let stays = auto_row
                && !spanned
                && (cut.is_some()
                    || cells_per_row[row_idx]
                        .iter()
                        .all(|&i| overflows_in_place(&placed_cells[i].body)));
            let only_headers = stays && headers_in_region && !body_in_region;
            // What must fit here: the next fragment, or the whole row.
            if let Some((fragments, _)) = &cut {
                row_h = fragments.minimum();
            } else if only_headers && auto_row && too_tall {
                row_h = (self.page_bottom_limit()
                    - self.regions.current.cursor_y.0
                    - footer_height)
                    .max(0.0);
            }
            if let Some(start) = repeated_footer.filter(|start| row_idx < *start) {
                let required = anchored[row_idx].unwrap_or_else(|| {
                    header_groups
                        .iter()
                        .find(|g| {
                            g.start == row_idx && !replaced_at_once(header_groups, g)
                        })
                        .map_or(row_h, |g| {
                            row_heights[g.start..g.end].iter().sum::<f64>()
                                + row_heights.get(g.end).copied().unwrap_or(0.0)
                        })
                });
                let cursor = self.regions.current.cursor_y.0;
                if rows_in_region
                    && !only_headers
                    && self.grid_row_breaks(cursor, required + footer_height)
                    && footer_height <= self.page_bottom_limit() - cursor + 1e-8
                {
                    open_vsegments.settle(self);
                    flush_all_vsegments(&mut open_vsegments, self);
                    let starts = match self.replay_grid_rows(
                        start..num_rows_produced_final,
                        GridReplayInput {
                            paint_borders: uniform_stroke.is_none(),
                            measured_cells: &mut *measured_cells,
                            placed_cells,
                            num_cols,
                            row_heights,
                            col_starts,
                            resolved_widths,
                            row_tracks,
                            inset,
                            table_alignment,
                            stroke,
                            fill,
                            routes,
                            lines,
                        },
                    ) {
                        Ok(starts) => starts,
                        Err(()) => return emitted_row_starts,
                    };
                    if uniform_stroke.is_some() {
                        for (offset, row_start) in starts.iter().enumerate() {
                            if border_boundaries.is_empty() {
                                border_boundaries.push(*row_start);
                            }
                            border_boundaries
                                .push(row_start + row_heights[start + offset]);
                        }
                    }
                    // The next row now starts in the following region.
                    let limit = self.page_bottom_limit();
                    if self.regions.current.cursor_y.0 + required <= limit {
                        self.regions.current.cursor_y = Pt(limit + 1e-6);
                    }
                }
            }

            if self.grid_row_breaks(self.regions.current.cursor_y.0, row_h) {
                if let Some(stroke) = &uniform_stroke {
                    emit_uniform_table_borders(
                        self,
                        &mut border_boundaries,
                        &painted_starts,
                        &painted_widths,
                        stroke,
                    );
                }
            }

            let starting = header_groups.iter().position(|g| g.start == row_idx);
            if let Some(index) = starting {
                active
                    .retain(|old| header_groups[*old].level < header_groups[index].level);
                flush_all_vsegments(&mut open_vsegments, self);
            }
            let header_height: f64 = starting.map_or(row_h, |i| {
                row_heights[header_groups[i].start..header_groups[i].end].iter().sum()
            });
            let required = anchored[row_idx].unwrap_or_else(|| {
                header_groups
                    .iter()
                    .find(|g| g.start == row_idx && !replaced_at_once(header_groups, g))
                    .map_or(row_h, |g| {
                        row_heights[g.start..g.end].iter().sum::<f64>()
                            + row_heights.get(g.end).copied().unwrap_or(0.0)
                    })
            });
            let capacity =
                self.regions.current.height - self.page_config.margin.vertical();
            // ref: lab/typst-original/crates/typst-layout/src/grid/repeated.rs:24-33
            // A header taller than a region is laid out once, without moving
            // to a new region and without repeating.
            let oversized = starting.is_some()
                && (!header_height.is_finite() || header_height > capacity);
            if let Some(index) = starting.filter(|_| oversized) {
                too_large[index] = true;
            }
            let opens_region = !rows_in_region
                && (starting.is_none() || anchored[row_idx].is_some())
                && repeated_footer.is_some_and(|start| row_idx < start);
            let held = required + if opens_region { footer_height } else { 0.0 };
            let below_top =
                self.regions.current.cursor_y.0 > self.page_config.margin.top + 1e-6;
            if (!header_groups.is_empty() || repeated_footer.is_some())
                && !oversized
                && !only_headers
                && below_top
                && self.grid_row_breaks(self.regions.current.cursor_y.0, held)
            {
                open_vsegments.close_region(self);
                flush_all_vsegments(&mut open_vsegments, self);
                if let Some(stroke) = &uniform_stroke {
                    emit_uniform_table_borders(
                        self,
                        &mut border_boundaries,
                        &painted_starts,
                        &painted_widths,
                        stroke,
                    );
                }
                self.new_page();
                body_in_region = false;
                let repeat_height: f64 = active
                    .iter()
                    .map(|i| {
                        let group = &header_groups[*i];
                        row_heights[group.start..group.end].iter().sum::<f64>()
                    })
                    .sum();
                // Headers that would leave no room for the next row are not
                // repeated in this region.
                let repeats =
                    if self.regions.current.cursor_y.0 + repeat_height + required
                        > self.page_bottom_limit() + 1e-8
                    {
                        Vec::new()
                    } else {
                        active.clone()
                    };
                headers_in_region = !repeats.is_empty();
                if headers_in_region {
                    open_vsegments.below_header();
                }
                for index in &repeats {
                    let group = &header_groups[*index];
                    let source_indices: Vec<_> = placed_cells
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| group.start <= p.row && p.row < group.end)
                        .map(|(i, _)| i)
                        .collect();
                    let repeated: Vec<_> = source_indices
                        .iter()
                        .map(|i| {
                            let mut cell = placed_cells[*i].clone();
                            cell.row -= group.start;
                            cell
                        })
                        .collect();
                    let count = group.end - group.start;
                    let repeated_tracks: Vec<_> = (group.start..group.end)
                        .map(|row| {
                            TrackSizing::at(row_tracks, row)
                                .cloned()
                                .unwrap_or(TrackSizing::Auto)
                        })
                        .collect();
                    let mut by_row = vec![Vec::new(); count];
                    for (i, cell) in repeated.iter().enumerate() {
                        by_row[cell.row].push(i);
                    }
                    let repeated_routes = if let Some(routes) = routes {
                        let mut replay = Vec::with_capacity(source_indices.len());
                        for index in &source_indices {
                            let cursor = if let Some(cursor) = &routes[*index] {
                                match self.table_header_replay_cursor(cursor) {
                                    Ok(cursor) => Some(cursor),
                                    Err(errors) => {
                                        self.layout_errors.extend(errors);
                                        return emitted_row_starts;
                                    }
                                }
                            } else {
                                None
                            };
                            replay.push(cursor);
                        }
                        Some(replay)
                    } else {
                        None
                    };
                    let legacy = if routes.is_none() {
                        let Some((start, end)) = header_seeds[*index] else {
                            self.layout_errors.push(crate::entities::source_result::SourceDiagnostic::error(self.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::TableHeaderReplayNoScope, vec![])));
                            return emitted_row_starts;
                        };
                        let live = self.locator.checkpoint();
                        self.locator =
                            crate::entities::locator::Locator::from_seed(start);
                        Some((live, end))
                    } else {
                        None
                    };
                    let location = self.current_location;
                    let transported = self.transported_root_location;
                    let starts = self.emit_grid_cells_planned(GridEmissionInput {
                        paint_borders: uniform_stroke.is_none(),
                        header_groups: &[],
                        footer_group: None,
                        measured_cells: &mut *measured_cells,
                        placed_cells: &repeated,
                        cells_per_row: &by_row,
                        num_rows_produced_final: count,
                        num_cols,
                        row_heights: &row_heights[group.start..group.end],
                        col_starts,
                        resolved_widths,
                        row_tracks: &repeated_tracks,
                        inset,
                        table_alignment,
                        stroke,
                        fill,
                        routes: repeated_routes.as_deref(),
                        lines: &lines.slice(group.start..group.end),
                    });
                    self.current_location = location;
                    self.transported_root_location = transported;
                    // The repeated header keeps the gutter that follows it.
                    if let Some(gap) = self
                        .grid_row_gaps
                        .get(group.end - 1)
                        .copied()
                        .filter(|gap| *gap != 0.0)
                    {
                        self.regions.current.cursor_y += Pt(gap);
                    }
                    if let Some((live, expected)) = legacy {
                        let end = self.locator.checkpoint();
                        self.locator = crate::entities::locator::Locator::from_seed(live);
                        if end != expected {
                            self.layout_errors.push(crate::entities::source_result::SourceDiagnostic::error(self.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::TableHeaderReplayFootprintChanged, vec![])));
                            return emitted_row_starts;
                        }
                    }
                    if uniform_stroke.is_some() {
                        for (offset, start) in starts.iter().enumerate() {
                            if border_boundaries.is_empty() {
                                border_boundaries.push(*start);
                            }
                            border_boundaries
                                .push(start + row_heights[group.start + offset]);
                        }
                    }
                }
            } else if !only_headers {
                let capacity =
                    self.regions.current.height - self.page_config.margin.vertical();
                let spanned_need = measured_cells
                    .span_heights
                    .iter()
                    .filter(|(start, _)| *start == row_idx)
                    .fold(row_h, |need, (_, height)| need.max(height.min(capacity)));
                let block = spanned_block(placed_cells, row_idx)
                    .filter(|end| *end <= num_rows_produced_final)
                    .filter(|end| {
                        !(row_idx..*end).any(|row| {
                            matches!(
                                TrackSizing::at(row_tracks, row),
                                None | Some(TrackSizing::Auto)
                            )
                        }) || cells_per_row[row_idx].iter().any(|&i| {
                            placed_cells[i].rowspan > 1
                                && unbreakable_cell(&placed_cells[i].body)
                        })
                    })
                    .map(|end| {
                        row_heights[row_idx..end].iter().sum::<f64>()
                            + (row_idx..end - 1)
                                .filter_map(|row| self.grid_row_gaps.get(row))
                                .sum::<f64>()
                    })
                    .filter(|height| *height <= capacity);
                let need = block.map_or(spanned_need, |height| spanned_need.max(height));
                let moves = self.regions.current.cursor_y.0
                    > self.page_config.margin.top + 1e-6
                    && (cut.is_some()
                        || cells_per_row[row_idx]
                            .iter()
                            .any(|&i| unbreakable_cell(&placed_cells[i].body)));
                self.paginate_grid_row(
                    if moves { need.min(capacity) } else { need },
                    &mut open_vsegments,
                );
            }
            if let Some(index) = starting {
                capture = Some((index, self.pages.len(), self.locator.checkpoint()));
            }

            let row_start_y = self.regions.current.cursor_y.0;
            emitted_row_starts[row_idx] = row_start_y;

            let mut complete = true;
            // Under repeated headers an uncut row takes what the region has left.
            let left = self.page_bottom_limit() - row_start_y - footer_height;
            if cut.is_none()
                && stays
                && headers_in_region
                && !body_in_region
                && row_h > left
            {
                row_h = left.max(0.0);
            }
            if let Some((fragments, held)) = &mut cut {
                let available = self.page_bottom_limit() - row_start_y - footer_height;
                let (items, height, notes, done) = fragments.take(row_start_y, available);
                self.regions.current.current_items.extend(items);
                for note in notes {
                    if let Some(note) = held[note].take() {
                        self.release_footnote(note);
                    }
                }
                (row_h, complete) = (height, done);
            }
            let whole: &[usize] =
                if cut.is_some() { &[] } else { &cells_per_row[row_idx] };
            for &placed_idx in whole {
                let placed = &placed_cells[placed_idx];
                let saved_alignment = self.cell_align;
                if let Some(alignment) = table_alignment {
                    self.cell_align = crate::compiler::stdlib::table_alignment_at(
                        alignment, placed.col,
                    );
                }
                if let Some(cursor) = routes
                    .and_then(|routes| routes.get(placed_idx))
                    .and_then(Option::as_ref)
                {
                    self.emit_grid_cell_body_planned(cell_body::CellBodyInput {
                        measured_cells: &mut *measured_cells,
                        placed,
                        row_start_y,
                        local_start_y,
                        col_starts,
                        resolved_widths,
                        row_heights,
                        row_tracks,
                        inset,
                        stroke,
                        fill,
                        cursor: Some(cursor.clone()),
                        mirror,
                    });
                } else {
                    self.emit_grid_cell_body(
                        measured_cells,
                        placed,
                        row_start_y,
                        local_start_y,
                        col_starts,
                        resolved_widths,
                        row_heights,
                        row_tracks,
                        inset,
                        stroke,
                        fill,
                        mirror,
                    );
                }
                self.cell_align = saved_alignment;
            }

            if uniform_stroke.is_some() {
                if border_boundaries.is_empty() {
                    border_boundaries.push(row_start_y);
                }
                border_boundaries.push(row_start_y + row_h);
            } else if paint_borders {
                // With gutters every cell side is its own boundary.
                let gap = gapped
                    .then(|| self.grid_row_gaps.get(row_idx).copied().unwrap_or(0.0));
                let next_on_same_page = complete
                    && !header_groups.iter().any(|g| g.end == row_idx + 1)
                    && row_heights.get(row_idx + 1).is_some_and(|height| {
                        let required = anchored[row_idx + 1].unwrap_or(*height);
                        !self.grid_row_breaks(
                            row_start_y + row_h + gap.unwrap_or(0.0),
                            required,
                        )
                    });
                let prev_on_same_page = row_idx > 0
                    && previous_border == Some((row_idx - 1, self.pages.len(), true));
                emit_placed_row_borders(
                    self,
                    row_idx,
                    row_start_y,
                    row_h,
                    &cells_per_row[row_idx],
                    placed_cells,
                    &grid_owner,
                    &mut open_vsegments,
                    col_starts,
                    resolved_widths,
                    num_cols,
                    stroke,
                    next_on_same_page,
                    prev_on_same_page,
                    lines,
                    gap,
                );
                previous_border = Some((row_idx, self.pages.len(), next_on_same_page));
            }

            if capture
                .as_ref()
                .is_some_and(|(index, _, _)| header_groups[*index].end == row_idx + 1)
            {
                let (index, page, start) = capture.take().unwrap();
                if page != self.pages.len() && !too_large[index] {
                    self.layout_errors.push(
                        crate::entities::source_result::SourceDiagnostic::error(self.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::TableHeaderGroupFragmented, vec![])),
                    );
                    return emitted_row_starts;
                }
                flush_all_vsegments(&mut open_vsegments, self);
                header_seeds[index] = Some((start, self.locator.checkpoint()));
                if header_groups[index].repeat && !too_large[index] {
                    active.push(index);
                }
            }

            rows_in_region = true;
            region_page = self.pages.len();
            if header_row {
                headers_in_region |= header_groups.iter().enumerate().any(|(i, g)| {
                    g.repeat && !too_large[i] && g.start <= row_idx && row_idx < g.end
                });
            } else {
                body_in_region = true;
            }
            // Avançar cursor para o fim da linha (altura conhecida).
            self.regions.current.cursor_y = Pt(row_start_y + row_h);
            self.record_flow_placement_end(row_start_y + row_h);
            if complete && row_idx + 1 < num_rows_produced_final {
                if let Some(gap) =
                    self.grid_row_gaps.get(row_idx).copied().filter(|g| *g != 0.0)
                {
                    self.regions.current.cursor_y += Pt(gap);
                }
            }
            let right = col_starts
                .iter()
                .zip(resolved_widths)
                .map(|(start, width)| start + width)
                .fold(self.flow_frame_extent.0, f64::max);
            self.record_flow_width_at(right, 0.0);
            if complete {
                cut = None;
                row_idx += 1;
            }
        }

        if let Some(stroke) = &uniform_stroke {
            emit_uniform_table_borders(
                self,
                &mut border_boundaries,
                &painted_starts,
                &painted_widths,
                stroke,
            );
        }

        // P888 — descarregar quaisquer segmentos verticais ainda abertos
        // no fim da última linha (nenhuma quebra de página os fechou).
        open_vsegments.settle(self);
        flush_all_vsegments(&mut open_vsegments, self);

        emitted_row_starts
    }
}

pub(super) struct GridReplayInput<'b> {
    pub(super) paint_borders: bool,
    pub(super) measured_cells: &'b mut measurement_cache::MeasuredCells,
    pub(super) placed_cells: &'b [PlacedCell],
    pub(super) num_cols: usize,
    pub(super) row_heights: &'b [f64],
    pub(super) col_starts: &'b [f64],
    pub(super) resolved_widths: &'b [f64],
    pub(super) row_tracks: &'b [TrackSizing],
    pub(super) inset: Sides<Length>,
    pub(super) table_alignment:
        Option<&'b crate::entities::elements::table::TableAlignment>,
    pub(super) stroke: Option<&'b Stroke>,
    pub(super) fill: Option<&'b Color>,
    pub(super) routes: Option<&'b [Option<super::super::page_running_requests::Cursor>]>,
    pub(super) lines: &'b GridLines,
}

impl<'a, M: FontMetrics, S: ImageSizer> super::super::Layouter<'a, M, S> {
    /// Emits a copy of `rows` at the cursor. The copy does not consume the
    /// source's location allocation: the original occurrence keeps it.
    pub(super) fn replay_grid_rows(
        &mut self,
        rows: std::ops::Range<usize>,
        input: GridReplayInput<'_>,
    ) -> Result<Vec<f64>, ()> {
        let source_indices: Vec<_> = input
            .placed_cells
            .iter()
            .enumerate()
            .filter(|(_, p)| rows.start <= p.row && p.row < rows.end)
            .map(|(i, _)| i)
            .collect();
        let repeated: Vec<_> = source_indices
            .iter()
            .map(|i| {
                let mut cell = input.placed_cells[*i].clone();
                cell.row -= rows.start;
                cell
            })
            .collect();
        let count = rows.end - rows.start;
        let tracks: Vec<_> = rows
            .clone()
            .map(|row| input.row_tracks[row % input.row_tracks.len()].clone())
            .collect();
        let mut by_row = vec![Vec::new(); count];
        for (i, cell) in repeated.iter().enumerate() {
            by_row[cell.row].push(i);
        }
        let replay_routes = match input.routes {
            Some(routes) => {
                let mut replay = Vec::with_capacity(source_indices.len());
                for index in &source_indices {
                    let cursor = match &routes[*index] {
                        Some(cursor) => match self.table_header_replay_cursor(cursor) {
                            Ok(cursor) => Some(cursor),
                            Err(errors) => {
                                self.layout_errors.extend(errors);
                                return Err(());
                            }
                        },
                        None => None,
                    };
                    replay.push(cursor);
                }
                Some(replay)
            }
            None => None,
        };
        let live = self.locator.checkpoint();
        let location = self.current_location;
        let transported = self.transported_root_location;
        let starts = self.emit_grid_cells_planned(GridEmissionInput {
            paint_borders: input.paint_borders,
            header_groups: &[],
            footer_group: None,
            measured_cells: input.measured_cells,
            placed_cells: &repeated,
            cells_per_row: &by_row,
            num_rows_produced_final: count,
            num_cols: input.num_cols,
            row_heights: &input.row_heights[rows.clone()],
            col_starts: input.col_starts,
            resolved_widths: input.resolved_widths,
            row_tracks: &tracks,
            inset: input.inset,
            table_alignment: input.table_alignment,
            stroke: input.stroke,
            fill: input.fill,
            routes: replay_routes.as_deref(),
            lines: &input.lines.slice(rows.clone()),
        });
        self.current_location = location;
        self.transported_root_location = transported;
        self.locator = crate::entities::locator::Locator::from_seed(live);
        Ok(starts)
    }
}

#[cfg(test)]
mod smoke {
    #[test]
    fn modulo_compila_e_carrega() {}
}

#[cfg(test)]
mod intersection_tests {
    use super::*;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        geometry::PathItem,
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
    };
    use comemo::Track;

    fn contains(kind: &ShapeKind<Pt>, x: f64, y: f64, thickness: f64) -> bool {
        match kind {
            ShapeKind::Line { dx, dy } if *dy == 0.0 => {
                x >= 0.0 && x < *dx && y >= -thickness / 2.0 && y < thickness / 2.0
            }
            ShapeKind::Line { dx, dy } if *dx == 0.0 => {
                y >= 0.0 && y < *dy && x >= -thickness / 2.0 && x < thickness / 2.0
            }
            ShapeKind::Path(path) => {
                let mut winding = 0;
                let mut first = Point::ZERO;
                let mut prev = Point::ZERO;
                for item in path {
                    let next = match item {
                        PathItem::MoveTo(p) => {
                            first = *p;
                            prev = *p;
                            continue;
                        }
                        PathItem::LineTo(p) => *p,
                        PathItem::ClosePath => first,
                        PathItem::CubicTo(..) => panic!("unexpected curved table border"),
                    };
                    let cross = (next.x.0 - prev.x.0) * (y - prev.y.0)
                        - (x - prev.x.0) * (next.y.0 - prev.y.0);
                    if prev.y.0 <= y && next.y.0 > y && cross > 0.0 {
                        winding += 1;
                    }
                    if prev.y.0 > y && next.y.0 <= y && cross < 0.0 {
                        winding -= 1;
                    }
                    prev = next;
                }
                winding != 0
            }
            _ => panic!("unexpected table border geometry"),
        }
    }

    // Rasterize each operation separately, then composite its fractional
    // coverage. This observes repeated antialiasing without prescribing paths.
    fn coverage(items: &[FrameItem], x: f64, y: f64) -> f64 {
        let mut result = 0.0;
        for item in items {
            if let FrameItem::Shape { pos, kind, stroke, .. } = item {
                let thickness = stroke.as_ref().map_or(0.0, |s| s.thickness);
                let mut hits = 0;
                for ix in 0..32 {
                    for iy in 0..32 {
                        if contains(
                            kind,
                            x + (ix as f64 + 0.5) / 32.0 - 0.5 - pos.x.0,
                            y + (iy as f64 + 0.5) / 32.0 - 0.5 - pos.y.0,
                            thickness,
                        ) {
                            hits += 1;
                        }
                    }
                }
                let alpha = hits as f64 / 1024.0;
                result = alpha + result * (1.0 - alpha);
            }
        }
        result
    }

    #[test]
    fn issue_8777_outer_edge_does_not_darken_at_intersections() {
        for thickness in [0.5, 1.0, 3.0] {
            let intr = TagIntrospector::empty();
            let mut l = Layouter::new(
                FixedMetrics,
                NullImageSizer,
                11.0,
                (&intr as &dyn Introspector).track(),
            );
            use crate::entities::elements::{
                table::TableGridResolved,
                table_cell::{TableCellResolved, TableCellStage},
            };
            use std::sync::Arc;
            let stroke = Stroke {
                thickness: crate::entities::layout_types::Length::pt(thickness),
                ..Stroke::default()
            };
            let cells: Vec<_> = (0..6)
                .map(|i| {
                    let body = Content::text("cell");
                    let mut cell =
                        Content::table_cell(body.clone(), None, None, None, None);
                    let Content::TableCell(c) = &mut cell else { unreachable!() };
                    Arc::make_mut(c).resolved = Some(Arc::new(TableCellResolved {
                        x: i % 2,
                        y: i / 2,
                        colspan: 1,
                        rowspan: 1,
                        fill: None,
                        stroke: Some(stroke.clone()),
                        side_strokes: None,
                        align: None,
                        inset: Sides::uniform(Length::pt(5.0)),
                        breakable: false,
                        visual: body,
                        stage: TableCellStage::Complete,
                        guards: vec![],
                    }));
                    cell
                })
                .collect();
            let mut table = Content::table(
                vec![TrackSizing::Fixed(30.0); 2],
                vec![TrackSizing::Fixed(20.0); 3],
                cells.clone(),
            );
            let Content::Table(t) = &mut table else { unreachable!() };
            let t = Arc::make_mut(t);
            t.stroke = Some(stroke);
            t.resolved = Some(Arc::new(TableGridResolved {
                header_groups: Vec::new(),
                cells,
                num_cols: 2,
                num_rows: 3,
                header_rows: 0,
                footer_start: 3,
                complete: true,
            }));
            l.layout_content(&table);
            let items = &l.regions.current.current_items;
            let shapes: Vec<_> = items
                .iter()
                .filter_map(|i| match i {
                    FrameItem::Shape { pos, .. } => Some(*pos),
                    _ => None,
                })
                .collect();
            let x = shapes.iter().map(|p| p.x.0).fold(f64::INFINITY, f64::min);
            let y = shapes.iter().map(|p| p.y.0).fold(f64::INFINITY, f64::min)
                + thickness / 2.0;
            // Left ink edge: same fractional coverage at the T and between rows.
            let straight = coverage(items, x, y + 10.0);
            let junction = coverage(items, x, y + 20.0);
            assert!(
                (junction - straight).abs() < 0.001,
                "stroke {thickness}: edge {straight}, intersection {junction}"
            );
            assert!((straight - 0.5).abs() < 0.001, "outer edge must stay put");
        }
    }
    #[test]
    fn issue_8954_header_keeps_horizontal_borders_and_coverage() {
        for thickness in [0.5, 1.0, 3.0] {
            let intr = TagIntrospector::empty();
            let mut l = Layouter::new(
                FixedMetrics,
                NullImageSizer,
                11.0,
                (&intr as &dyn Introspector).track(),
            );
            use crate::entities::elements::{
                table::TableGridResolved,
                table_cell::{TableCellResolved, TableCellStage},
            };
            use std::sync::Arc;
            let stroke = Stroke {
                thickness: crate::entities::layout_types::Length::pt(thickness),
                ..Stroke::default()
            };
            let cells: Vec<_> = (0..6)
                .map(|i| {
                    let body = Content::text("cell");
                    let mut cell =
                        Content::table_cell(body.clone(), None, None, None, None);
                    let Content::TableCell(c) = &mut cell else { unreachable!() };
                    Arc::make_mut(c).resolved = Some(Arc::new(TableCellResolved {
                        x: i % 2,
                        y: i / 2,
                        colspan: 1,
                        rowspan: 1,
                        fill: None,
                        stroke: Some(stroke.clone()),
                        side_strokes: None,
                        align: None,
                        inset: Sides::uniform(Length::pt(5.0)),
                        breakable: false,
                        visual: body,
                        stage: TableCellStage::Complete,
                        guards: vec![],
                    }));
                    cell
                })
                .collect();
            let mut table = Content::table(
                vec![TrackSizing::Fixed(30.0); 2],
                vec![TrackSizing::Fixed(20.0); 3],
                cells.clone(),
            );
            let Content::Table(t) = &mut table else { unreachable!() };
            let t = Arc::make_mut(t);
            t.stroke = Some(stroke);
            t.resolved = Some(Arc::new(TableGridResolved {
                header_groups: vec![crate::entities::elements::table::TableHeaderRange {
                    start: 0,
                    end: 1,
                    level: 1,
                    repeat: true,
                }],
                cells,
                num_cols: 2,
                num_rows: 3,
                header_rows: 0,
                footer_start: 3,
                complete: true,
            }));
            l.layout_content(&table);
            let items = &l.regions.current.current_items;
            let shapes: Vec<_> = items
                .iter()
                .filter_map(|i| match i {
                    FrameItem::Shape { pos, .. } => Some(*pos),
                    _ => None,
                })
                .collect();
            let x = shapes.iter().map(|p| p.x.0).fold(f64::INFINITY, f64::min);
            let y = shapes.iter().map(|p| p.y.0).fold(f64::INFINITY, f64::min)
                + thickness / 2.0;
            // Left ink edge: same fractional coverage at the T and between rows.
            let straight = coverage(items, x, y + 10.0);
            let junction = coverage(items, x, y + 20.0);
            assert!(
                (junction - straight).abs() < 0.001,
                "stroke {thickness}: edge {straight}, intersection {junction}"
            );
            assert!((straight - 0.5).abs() < 0.001, "outer edge must stay put");
            assert!(
                coverage(items, x + 15.0, y + 60.0) > 0.4,
                "the bottom horizontal border must remain visible"
            );
        }
    }
}

#[cfg(test)]
mod issue_8935_legacy_tests {
    use super::*;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::elements::{
        table::{TableGridResolved, TableHeaderRange},
        table_cell::{TableCellResolved, TableCellStage},
    };
    use crate::entities::{
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{PageMarginSpec, PageMargins},
    };
    use comemo::Track;
    use std::sync::Arc;

    #[test]
    fn issue_8935_legacy_header_copies_do_not_allocate_new_source_positions() {
        let mut counts = Vec::new();
        for repeat in [false, true] {
            let intr = TagIntrospector::empty();
            let mut l = Layouter::new(
                FixedMetrics,
                NullImageSizer,
                11.0,
                (&intr as &dyn Introspector).track(),
            );
            l.page_config.width = 200.0;
            l.page_config.height = 150.0;
            l.regions.current.width = 200.0;
            l.regions.current.height = 150.0;
            l.page_config.margin = PageMargins::uniform(10.0);
            l.page_config.margin_spec = PageMarginSpec::uniform(10.0);
            l.regions.current.cursor_x = Pt(10.0);
            l.regions.current.line_start_x = Pt(10.0);
            l.regions.current.cursor_y = Pt(10.0);
            l.initial_baseline_pending = true;
            let cells = (0..11)
                .map(|row| {
                    let body = if row == 0 {
                        Content::sequence(vec![
                            Content::text("H"),
                            Content::footnote(Content::text("NOTE")),
                        ])
                    } else {
                        Content::text("body")
                    };
                    let mut cell =
                        Content::table_cell(body.clone(), None, None, None, None);
                    let Content::TableCell(value) = &mut cell else { unreachable!() };
                    Arc::make_mut(value).resolved = Some(Arc::new(TableCellResolved {
                        x: 0,
                        y: row,
                        colspan: 1,
                        rowspan: 1,
                        fill: None,
                        stroke: None,
                        side_strokes: None,
                        align: None,
                        inset: Sides::uniform(Length::pt(2.0)),
                        breakable: false,
                        visual: body,
                        stage: TableCellStage::Complete,
                        guards: vec![],
                    }));
                    cell
                })
                .collect();
            let mut table = Content::table(
                vec![TrackSizing::Fixed(100.0)],
                vec![TrackSizing::Fixed(20.0)],
                vec![],
            );
            let Content::Table(value) = &mut table else { unreachable!() };
            Arc::make_mut(value).resolved = Some(Arc::new(TableGridResolved {
                cells,
                num_cols: 1,
                num_rows: 11,
                header_rows: 1,
                footer_start: 11,
                complete: true,
                header_groups: vec![TableHeaderRange {
                    start: 0,
                    end: 1,
                    level: 1,
                    repeat,
                }],
            }));
            l.layout_content(&table);
            let doc = l.finish();
            assert!(doc.pages.len() > 1);
            if repeat {
                assert!(doc.plain_text().matches('H').count() > 1);
            }
            counts.push(doc.extracted_positions.len());
        }
        assert_eq!(
            counts[1], counts[0],
            "physical header aliases created extra source positions: {counts:?}"
        );
    }
}

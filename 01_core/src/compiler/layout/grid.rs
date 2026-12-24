//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/grid.md
//! @prompt-hash 36e01891
//! @layer L1
//! @updated 2026-10-24
//!
//! Braço `Content::Grid` do `layout_content`. Extraído de `layout/mod.rs`
//! no Passo 96.7 conforme ADR-0037.

mod borders;
mod cell_body;
mod cell_emission;
mod measurement_cache;
pub(super) mod row_groups;
mod row_pagination;
mod rules;
mod tracks;
use self::borders::*;
use crate::entities::elements::grid::GridSpec;

use super::PendingAlignYEntry;
use crate::entities::elements::grid_hline::GridHLineElem;
use crate::entities::elements::grid_vline::GridVLineElem;
use crate::entities::elements::table_hline::TableHLineElem;
use crate::entities::elements::table_vline::TableVLineElem;
use crate::entities::{
    content::Content,
    elements::grid::GridElem,
    geometry::{ShapeKind, Stroke},
    image_sizer::ImageSizer,
    layout_types::{Align2D, Color, FrameItem, Length, Point, Pt, TrackSizing},
    sides::Sides,
};

use super::grid_placement::PlacedCell;
use super::metrics::FontMetrics;
use super::{item_pos, translate_frame_item};

/// Trait privado para desenhar hlines tanto de grid como de table com o
/// mesmo algoritmo (`layout_grid`).
pub(super) trait LayoutHLine {
    fn start(&self) -> usize;
    fn end(&self) -> Option<usize>;
    fn row(&self) -> usize;
    /// **P739A** — `None` = `stroke: none` (linha não desenhada; paridade
    /// vanilla, medido).
    fn stroke(&self) -> Option<&Stroke>;
    fn position(&self) -> &str;
}

impl LayoutHLine for GridHLineElem {
    fn start(&self) -> usize {
        self.start
    }
    fn end(&self) -> Option<usize> {
        self.end
    }
    fn row(&self) -> usize {
        self.row
    }
    fn stroke(&self) -> Option<&Stroke> {
        self.stroke.as_ref()
    }
    fn position(&self) -> &str {
        self.position.as_str()
    }
}

impl LayoutHLine for TableHLineElem {
    fn start(&self) -> usize {
        self.start
    }
    fn end(&self) -> Option<usize> {
        self.end
    }
    fn row(&self) -> usize {
        self.row
    }
    fn stroke(&self) -> Option<&Stroke> {
        self.stroke.as_ref()
    }
    fn position(&self) -> &str {
        self.position.as_str()
    }
}

/// Trait privado para desenhar vlines tanto de grid como de table com o
/// mesmo algoritmo (`layout_grid`).
pub(super) trait LayoutVLine {
    fn start(&self) -> usize;
    fn end(&self) -> Option<usize>;
    fn col(&self) -> usize;
    fn stroke(&self) -> Option<&Stroke>;
    fn position(&self) -> &str;
}

impl LayoutVLine for GridVLineElem {
    fn start(&self) -> usize {
        self.start
    }
    fn end(&self) -> Option<usize> {
        self.end
    }
    fn col(&self) -> usize {
        self.col
    }
    fn stroke(&self) -> Option<&Stroke> {
        self.stroke.as_ref()
    }
    fn position(&self) -> &str {
        self.position.as_str()
    }
}

impl LayoutVLine for TableVLineElem {
    fn start(&self) -> usize {
        self.start
    }
    fn end(&self) -> Option<usize> {
        self.end
    }
    fn col(&self) -> usize {
        self.col
    }
    fn stroke(&self) -> Option<&Stroke> {
        self.stroke.as_ref()
    }
    fn position(&self) -> &str {
        self.position.as_str()
    }
}

pub(super) struct GridLayoutInput<'b, H: LayoutHLine, V: LayoutVLine> {
    pub(super) header_groups: &'b [crate::entities::elements::table::TableHeaderRange],
    /// First footer row and whether the footer repeats in every region.
    pub(super) footer_group: Option<(usize, bool)>,
    pub(super) columns: &'b [TrackSizing],
    pub(super) rows: &'b [TrackSizing],
    pub(super) cells: &'b [Content],
    pub(super) hlines: &'b [H],
    pub(super) vlines: &'b [V],
    pub(super) column_gutter: &'b [crate::entities::rel::Rel<Length>],
    pub(super) row_gutter: &'b [crate::entities::rel::Rel<Length>],
    pub(super) align: Option<Align2D>,
    pub(super) table_alignment:
        Option<&'b crate::entities::elements::table::TableAlignment>,
    pub(super) inset: Sides<Length>,
    pub(super) header: Option<&'b Content>,
    pub(super) footer: Option<&'b Content>,
    pub(super) stroke: Option<&'b Stroke>,
    pub(super) fill: Option<&'b Color>,
}

#[derive(Clone, Copy)]
struct GridCellPosition {
    row: usize,
    column: usize,
    colspan: usize,
    rowspan: usize,
}

#[derive(Clone, Copy)]
struct GridMeasurementInput<'b> {
    inset: Sides<Length>,
    table_alignment: Option<&'b crate::entities::elements::table::TableAlignment>,
    positions: &'b [Option<GridCellPosition>],
}

impl GridMeasurementInput<'_> {
    #[cfg(test)]
    fn uniform(inset: Sides<Length>) -> Self {
        Self { inset, table_alignment: None, positions: &[] }
    }
    fn alignment_at(&self, column: usize, fallback: Option<Align2D>) -> Option<Align2D> {
        self.table_alignment.map_or(fallback, |alignment| {
            crate::compiler::stdlib::table_alignment_at(alignment, column)
        })
    }
}

/// Layout de `grid(...)` (atomização ADR-0109 P380): delega ao motor
/// `layout_grid` (cluster Grid+Table). Content-preserving — era inline no
/// `layout_content`.
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut super::Layouter<M, S>,
    e: &GridElem,
) {
    // Elements built outside the constructor carry one uniform gutter.
    let legacy: Vec<_> = e
        .gutter
        .map(|abs| crate::entities::rel::Rel { rel: 0.0, abs })
        .into_iter()
        .collect();
    let (column_gutter, row_gutter) = match &e.spec {
        Some(spec) => (spec.column_gutter.as_slice(), spec.row_gutter.as_slice()),
        None => (legacy.as_slice(), legacy.as_slice()),
    };
    // Children kept in document order carry their own row groups.
    let ordered = e.cells.iter().any(|c| {
        matches!(c.source_body(), Content::GridHeader(_) | Content::GridFooter(_))
    });
    let mut header_groups = Vec::new();
    let mut footer_group = None;
    let mut positioned = Vec::new();
    let mut hlines = Vec::new();
    let mut vlines = Vec::new();
    if ordered {
        let columns = e.columns.len().max(1);
        match super::grid_placement::place_grid_items_with_lines(&e.cells, columns) {
            Ok((placed, groups, footer_start, lines)) => {
                for line in lines {
                    if let Content::GridHLine(h) = line {
                        hlines.push(h.as_ref().clone());
                    } else if let Content::GridVLine(v) = line {
                        vlines.push(v.as_ref().clone());
                    }
                }
                let rows = placed.iter().map(|p| p.row + p.rowspan).max().unwrap_or(0);
                let repeat = e.cells.iter().find_map(|c| match c.source_body() {
                    Content::GridFooter(footer) => Some(footer.repeat),
                    _ => None,
                });
                footer_group =
                    repeat.filter(|_| footer_start < rows).map(|r| (footer_start, r));
                header_groups = groups;
                positioned = placed.into_iter().map(positioned_cell).collect();
            }
            Err(errors) => {
                layouter.layout_errors.extend(errors);
                return;
            }
        }
    }
    let block = e.spec.is_some().then(|| begin_source_block(layouter));
    let right = layouter.layout_grid(GridLayoutInput {
        header_groups: &header_groups,
        footer_group,
        columns: &e.columns,
        rows: &e.rows,
        cells: if ordered { &positioned } else { &e.cells },
        hlines: if ordered { &hlines } else { &e.hlines },
        vlines: if ordered { &vlines } else { &e.vlines },
        column_gutter,
        row_gutter,
        align: e.align,
        table_alignment: None,
        inset: e.inset,
        header: e.header.as_ref(),
        footer: e.footer.as_ref(),
        stroke: e.stroke.as_ref(),
        fill: e.fill.as_ref(),
    });
    if let Some(block) = block {
        end_source_block(layouter, block, right);
    }
}

pub(super) struct SourceBlock {
    indent: super::paragraph_indent::State,
    frame: Option<(usize, usize, f64)>,
}

pub(super) fn begin_source_block<M: FontMetrics, S: ImageSizer>(
    layouter: &mut super::Layouter<M, S>,
) -> SourceBlock {
    super::paragraph_indent::end(layouter);
    let indent = std::mem::replace(
        &mut layouter.paragraph_indent,
        super::paragraph_indent::State::inline(),
    );
    let frame = (!super::block::admit_prepared_top(layouter)).then_some((
        layouter.regions.current.current_items.len(),
        layouter.pending_align_centering.len(),
        layouter.regions.current.cursor_y.0,
    ));
    layouter.initial_baseline_pending = true;
    layouter.block_chain_active = false;
    layouter.prev_margin_is_parbreak = false;
    SourceBlock { indent, frame }
}

pub(super) fn end_source_block<M: FontMetrics, S: ImageSizer>(
    layouter: &mut super::Layouter<M, S>,
    block: SourceBlock,
    right: Option<f64>,
) {
    let end = layouter.regions.current.cursor_y.0;
    if let Some((items_before, pending_before, top)) = block.frame {
        let items_before = items_before.min(layouter.regions.current.current_items.len());
        let mut items: Vec<FrameItem> =
            layouter.regions.current.current_items.drain(items_before..).collect();
        let width = layouter
            .metrics
            .line_content_right(&items.iter().collect::<Vec<_>>())
            .max(right.unwrap_or(0.0));
        for item in &mut items {
            super::helpers::shift_frame_item_y(item, -top);
        }
        let pending_from = pending_before.min(layouter.pending_align_centering.len());
        for entry in &mut layouter.pending_align_centering[pending_from..] {
            entry.0[0] -= items_before;
            entry.0.insert(0, items_before);
        }
        layouter.regions.current.current_items.push(FrameItem::Group {
            paint_root: true,
            pos: Point { x: Pt::ZERO, y: Pt(top) },
            matrix: crate::entities::layout_types::TransformMatrix::identity(),
            clip_mask: None,
            inner_width: width,
            inner_height: (end - top).max(0.0),
            items,
        });
    }
    layouter.prev_line_baseline = end;
    layouter.prev_block_equation_descent = 0.0;
    layouter.last_equation_descent = 0.0;
    layouter.last_block_descent_y = Some(end);
    layouter.last_flush_advance = 0.0;
    layouter.line_assumed_ascent = None;
    layouter.initial_baseline_pending = false;
    let below = super::block::declared_margin(layouter, "block.below");
    layouter.prev_block_below_pending = below.unwrap_or_else(|| {
        super::paragraph::spacing_for_size(&layouter.chain, layouter.style.size.0)
    });
    layouter.block_chain_active = true;
    layouter.prev_margin_is_parbreak = below.is_none();
    layouter.record_flow_placement_end(end);
    layouter.paragraph_indent = block.indent;
}

/// A placed cell with its position written back, so the shared engine
/// places it at the same row and column.
fn positioned_cell(placed: PlacedCell) -> Content {
    let mut cell = match placed.body.source_body() {
        Content::GridCell(cell) => cell.as_ref().clone(),
        _ => crate::entities::elements::grid_cell::GridCellElem {
            body: placed.body.clone(),
            x: None,
            y: None,
            colspan: None,
            rowspan: None,
            stroke: None,
            side_strokes: None,
            fill: None,
            align: None,
            inset: None,
            breakable: None,
        },
    };
    cell.x = Some(placed.col);
    cell.y = Some(placed.row);
    cell.colspan = Some(placed.colspan);
    cell.rowspan = Some(placed.rowspan);
    Content::GridCell(std::sync::Arc::new(cell))
}

impl<'a, M: FontMetrics, S: ImageSizer> super::Layouter<'a, M, S> {
    /// Layout de `Content::Grid` — algoritmo de tracks (Passo 80, 83, 84.2,
    /// 84.6). Extraído no Passo 96.7. **P224 refino** — signature expandida
    /// com 5 fields (`gutter`/`align`/`inset`/`header`/`footer`); semantic
    /// real adiada para gutter/align/inset (paridade ADR-0054 graded;
    /// algoritmo placement via `grid_placement::place_cells` em sub-fase
    /// futura quando integração for substantiva). `_align`/`_inset`
    /// armazenados mas ignorados nesta versão — `gutter` aplicado
    /// horizontalmente como soma a col_starts (graded).
    pub(super) fn layout_grid<H: LayoutHLine, V: LayoutVLine>(
        &mut self,
        input: GridLayoutInput<'_, H, V>,
    ) -> Option<f64> {
        let GridLayoutInput {
            header_groups,
            footer_group,
            columns,
            rows,
            cells,
            hlines,
            vlines,
            column_gutter,
            row_gutter,
            align,
            table_alignment,
            inset,
            header,
            footer,
            stroke,
            fill,
        } = input;
        // P232 — save/restore cell_align Grid-level para Place
        // herdar via `.or()` per eixo no arm Content::Place. Paridade
        // pattern cell_origin_* P84.6 mas com scope Grid-level (não
        // per-cell — align uniforme aplica-se a todas as cells do Grid).
        let saved_cell_align = self.cell_align;
        self.cell_align = align;
        let available_width = self.available_width();

        // Guarda Passo 83 — colunas vazias caem em [Auto].
        let size = self.style.size.0;
        let cols: Vec<TrackSizing> = if columns.is_empty() {
            vec![TrackSizing::Auto]
        } else {
            columns.iter().map(|t| t.resolve(size, available_width)).collect()
        };
        let num_cols = cols.len();

        let combined_cells =
            match row_groups::combine_cells(cells, header, footer, num_cols) {
                Ok(cells) => cells,
                Err(row) => {
                    self.layout_errors.push(super::grid_placement::header_conflict_diag(
                        crate::entities::span::Span::detached(),
                        row,
                    ));
                    self.cell_align = saved_cell_align;
                    return None;
                }
            };
        let source_routes = match row_groups::planned_sources(
            self.page_running_pass.as_ref().and_then(|pass| pass.cursor.clone()),
            cells,
            header,
            footer,
            num_cols,
        ) {
            Ok(routes) => routes,
            Err(errors) => {
                self.layout_errors.extend(errors);
                self.cell_align = saved_cell_align;
                return None;
            }
        };
        if source_routes
            .as_ref()
            .is_some_and(|routes| routes.len() != combined_cells.len())
        {
            self.layout_errors
                .push(crate::entities::source_result::SourceDiagnostic::error(
                self.current_source_span,
                crate::entities::source_result::Message::new(
                    crate::entities::source_result::MessageKey::GridProjectionMismatch,
                    vec![],
                ),
            ));
            self.cell_align = saved_cell_align;
            return None;
        }
        let cells: &[Content] = &combined_cells;

        // Guarda Passo 83 — rows vazias caem em [Auto] para evitar
        // panic por divisão por zero em N % rows.len() quando o AST
        // é construído manualmente (testes que ignoram a stdlib).
        let row_base = self.regions.current.height - self.page_config.margin.vertical();
        let row_tracks: Vec<TrackSizing> = if rows.is_empty() {
            vec![TrackSizing::Auto]
        } else {
            rows.iter().map(|t| t.resolve(size, row_base)).collect()
        };

        let prepared = cells
            .iter()
            .all(|c| matches!(c,Content::TableCell(c) if c.resolved.is_some()));
        let mut raw_table_placed = if table_alignment.is_some() && !prepared {
            match super::grid_placement::place_table_cells_indexed(cells, num_cols, 0) {
                Ok(placed) => Some(placed),
                Err(errors) => {
                    self.layout_errors.extend(errors);
                    self.cell_align = saved_cell_align;
                    return None;
                }
            }
        } else if !prepared {
            // Tracks are measured at the cells' actual positions.
            match super::grid_placement::place_cells_indexed(cells, num_cols) {
                Ok(placed) => Some(placed),
                Err(errors) => {
                    self.layout_errors.extend(errors);
                    self.cell_align = saved_cell_align;
                    return None;
                }
            }
        } else {
            None
        };
        let mut measurement_positions = Vec::new();
        if let Some(placed) = &raw_table_placed {
            measurement_positions.resize(cells.len(), None);
            for (index, cell) in placed {
                if let Some(index) = index {
                    measurement_positions[*index] = Some(GridCellPosition {
                        row: cell.row,
                        column: cell.col,
                        colspan: cell.colspan,
                        rowspan: cell.rowspan,
                    });
                }
            }
        }
        let measurement = GridMeasurementInput {
            inset,
            table_alignment,
            positions: &measurement_positions,
        };
        // Gutters sit between tracks; relative ones resolve against the region.
        let column_gaps: Vec<f64> = (0..num_cols.saturating_sub(1))
            .map(|i| GridSpec::gutter_at(column_gutter, i, size, available_width))
            .collect();
        let tracks_available =
            (available_width - column_gaps.iter().sum::<f64>()).max(0.0);
        let (resolved_widths, mut col_starts) =
            self.resolve_grid_columns(&cols, cells, measurement, tracks_available);
        let mut shift = 0.0;
        for (index, start) in col_starts.iter_mut().enumerate() {
            *start += shift;
            shift += column_gaps.get(index).copied().unwrap_or(0.0);
        }
        let region_height =
            self.regions.current.height - self.page_config.margin.vertical();
        let row_gaps: Vec<f64> = (0..row_tracks.len().max(cells.len()))
            .map(|i| GridSpec::gutter_at(row_gutter, i, size, region_height))
            .collect();
        let saved_row_gaps = std::mem::replace(&mut self.grid_row_gaps, row_gaps);
        let (mut row_heights, num_rows_produced, mut measured_cells) = self
            .resolve_grid_rows(
                &row_tracks,
                cells,
                num_cols,
                &resolved_widths,
                &col_starts,
                measurement,
            );

        // ── P234 — Placement algorítmico via place_cells (B.2). ───
        // `layout_grid` consumer geometric integration: itera
        // `Vec<PlacedCell>` em vez de `rows_of_items` chunks direct.
        // Cells com `colspan: None / rowspan: None` resolved como
        // `colspan: 1, rowspan: 1` em `PlacedCell` → comportamento
        // sequencial preservado paridade pré-P234. Cells com
        // colspan/rowspan > 1 ocupam bounds reais.
        //
        // Error path: place_cells retorna Err em conflito explicit/
        // explicit, colspan a exceder as colunas disponíveis ou coluna
        // inválida (mensagens vanilla, P822). P647: propagar como erro
        // de layout em vez de renderizar grid vazia em silêncio.
        let indexed_placed: Vec<(Option<usize>, PlacedCell)> = if prepared {
            cells
                .iter()
                .enumerate()
                .map(|(source_index, c)| {
                    let Content::TableCell(c) = c else { unreachable!() };
                    let r = c.resolved.as_ref().unwrap();
                    (
                        Some(source_index),
                        PlacedCell {
                            body: Content::TableCell(c.clone()),
                            row: r.y,
                            col: r.x,
                            colspan: r.colspan,
                            rowspan: r.rowspan,
                        },
                    )
                })
                .collect()
        } else if let Some(placed) = raw_table_placed.take() {
            placed
        } else {
            match super::grid_placement::place_cells_indexed(cells, num_cols) {
                Ok(placed) => placed,
                Err(diagnostics) => {
                    self.layout_errors.extend(diagnostics);
                    self.cell_align = saved_cell_align;
                    self.grid_row_gaps = saved_row_gaps;
                    return None;
                }
            }
        };

        let mut placed_cells = Vec::with_capacity(indexed_placed.len());
        let mut placed_routes = source_routes
            .as_ref()
            .map(|_| Vec::with_capacity(indexed_placed.len()));
        for (source_index, cell) in indexed_placed {
            if let (Some(routes), Some(output)) = (&source_routes, &mut placed_routes) {
                let route = if let Some(index) = source_index {
                    let Some(route) = routes.get(index) else {
                        self.layout_errors.push(
                            crate::entities::source_result::SourceDiagnostic::error(self.current_source_span, crate::entities::source_result::Message::new(crate::entities::source_result::MessageKey::GridCellSourceIndexOutside, vec![])),
                        );
                        self.cell_align = saved_cell_align;
                        self.grid_row_gaps = saved_row_gaps;
                        return None;
                    };
                    route.clone()
                } else {
                    None
                };
                output.push(route);
            }
            placed_cells.push(cell);
        }

        // An absent `rows` is stored as one `auto` track, which yields no row alone.
        let explicit_rows =
            if matches!(rows, [] | [TrackSizing::Auto]) { 0 } else { rows.len() };
        let extent = tracks::GridExtent {
            cells: &placed_cells,
            widths: &resolved_widths,
            column_gaps: &column_gaps,
            row_heights: &row_heights,
            row_tracks: &row_tracks,
            row_gaps: &self.grid_row_gaps,
            rows: placed_cells
                .iter()
                .map(|p| p.row + p.rowspan)
                .max()
                .unwrap_or(0)
                .max(explicit_rows),
        };
        if let Some(error) =
            tracks::infinite_grid_diagnostic(extent, self.current_source_span)
        {
            self.layout_errors.push(error);
            self.cell_align = saved_cell_align;
            self.grid_row_gaps = saved_row_gaps;
            return None;
        }

        // Derive num_rows_produced_final do placed (pode estender
        // além de rows_of_items.len() para cells explicit com y > N).
        let num_rows_from_placed =
            placed_cells.iter().map(|p| p.row + p.rowspan).max().unwrap_or(0);
        let num_rows_produced_final = num_rows_from_placed.max(num_rows_produced).max(1);

        // Pad row_heights se placed estende além de chunks-derived
        // (cells explicit com y maior ou cells com rowspan estendem
        // para rows não-covered por chunks). Extra rows: Fixed
        // resolved literal de row_tracks; Auto/Fraction = 0pt
        // (sem cells a medir → refino futuro candidato).
        while row_heights.len() < num_rows_produced_final {
            let row_idx = row_heights.len();
            let h = match TrackSizing::at(&row_tracks, row_idx) {
                Some(TrackSizing::Fixed(pt)) => *pt,
                // A row that only explicitly placed cells reach is as tall
                // as its single-row cells.
                _ => {
                    let font = self.style.size.0;
                    let mut tallest: f64 = 0.0;
                    for placed in
                        placed_cells.iter().filter(|p| p.row == row_idx && p.rowspan == 1)
                    {
                        let (body, own_inset) = match &placed.body {
                            Content::GridCell(cell) => (&cell.body, cell.inset),
                            other => (other, None),
                        };
                        let pad = own_inset.unwrap_or(inset);
                        let last =
                            (placed.col + placed.colspan.max(1) - 1).min(num_cols - 1);
                        let width = col_starts[last] + resolved_widths[last]
                            - col_starts[placed.col]
                            - pad.left.resolve_pt(font)
                            - pad.right.resolve_pt(font);
                        let (_, height) =
                            self.measure_content_constrained(body, width.max(0.0));
                        tallest = tallest.max(
                            height
                                + pad.top.resolve_pt(font)
                                + pad.bottom.resolve_pt(font),
                        );
                    }
                    tallest
                }
            };
            row_heights.push(h);
        }

        // Group placed cells por start row para per-row pagination
        // preservada (cells starting in row r emitidas conjunto
        // após pagination check de row r).
        let mut cells_per_row: Vec<Vec<usize>> = vec![vec![]; num_rows_produced_final];
        for (i, p) in placed_cells.iter().enumerate() {
            if p.row < num_rows_produced_final {
                cells_per_row[p.row].push(i);
            }
        }

        // A single leading header or a trailing footer given outside the
        // ordered children still forms a row group.
        let synthesized_header;
        let header_groups = if header_groups.is_empty() {
            synthesized_header = header
                .and_then(|h| row_groups::header_range(h, num_cols))
                .into_iter()
                .collect::<Vec<_>>();
            synthesized_header.as_slice()
        } else {
            header_groups
        };
        let footer_group = footer_group.or_else(|| {
            footer.and_then(|f| {
                row_groups::footer_range(f, num_cols, num_rows_produced_final)
            })
        });
        let grid_lines = rules::explicit_lines(
            hlines,
            vlines,
            num_rows_produced_final,
            num_cols,
            super::paragraph::chain_direction(&self.chain)
                == crate::entities::dir::Dir::RTL,
        );
        let gapped = is_gapped(
            &col_starts,
            &resolved_widths,
            &self.grid_row_gaps,
            num_rows_produced_final,
        );
        let emitted_row_starts =
            self.emit_grid_cells_planned(cell_emission::GridEmissionInput {
                lines: &grid_lines,
                paint_borders: true,
                header_groups,
                footer_group,
                measured_cells: &mut measured_cells,
                placed_cells: &placed_cells,
                cells_per_row: &cells_per_row,
                num_rows_produced_final,
                num_cols,
                row_heights: &row_heights,
                col_starts: &col_starts,
                resolved_widths: &resolved_widths,
                row_tracks: &row_tracks,
                inset,
                stroke,
                fill,
                table_alignment,
                routes: placed_routes.as_deref(),
            });

        rules::emit_explicit_rules(
            hlines,
            vlines,
            num_rows_produced_final,
            num_cols,
            &emitted_row_starts,
            &row_heights,
            &col_starts,
            &resolved_widths,
            gapped,
            self,
        );

        // P232 — restore cell_align ao sair de Grid context (paridade
        // cell_origin_* save/restore pattern P84.6).
        self.cell_align = saved_cell_align;
        self.grid_row_gaps = saved_row_gaps;
        col_starts
            .iter()
            .zip(&resolved_widths)
            .map(|(start, width)| start + width)
            .next_back()
    }
}

#[cfg(test)]
mod smoke {
    #[test]
    fn module_compila_e_carrega() {
        // V2 smoke test — submódulo extraído no Passo 96.7 (ADR-0037).
        // A cobertura funcional vive em `layout/tests.rs`.
    }

    use super::*;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::image_sizer::NullImageSizer;
    use crate::entities::introspector::{Introspector, TagIntrospector};
    use comemo::Track;

    fn source_grid() -> Content {
        Content::Grid(std::sync::Arc::new(GridElem {
            spec: Some(std::sync::Arc::new(GridSpec::default())),
            source_order: None,
            columns: vec![crate::entities::layout_types::TrackSizing::Auto],
            rows: vec![],
            cells: vec![Content::text("x"), Content::text("y")],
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
        }))
    }

    fn layouter(intr: &TagIntrospector) -> Layouter<'_, FixedMetrics, NullImageSizer> {
        Layouter::new(
            FixedMetrics,
            NullImageSizer,
            11.0,
            (intr as &dyn Introspector).track(),
        )
    }

    #[test]
    fn source_grid_keeps_following_prose_one_block_spacing_below() {
        let intr = TagIntrospector::empty();
        let mut l = layouter(&intr);
        l.layout_content(&source_grid());
        let bottom = l.regions.current.cursor_y.0;
        l.layout_content(&Content::text("AFTER"));
        let top = l.metrics.text_edges(l.style.size, &l.style).0 .0;
        assert!((l.regions.current.cursor_y.0 - bottom - 13.2 - top).abs() < 1e-8);
    }

    #[test]
    fn source_grid_starts_one_block_spacing_below_preceding_prose() {
        let intr = TagIntrospector::empty();
        let mut alone = layouter(&intr);
        let start = alone.regions.current.cursor_y.0;
        alone.layout_content(&source_grid());
        let mut after = layouter(&intr);
        after.layout_content(&Content::text("BEFORE"));
        let line = after.regions.current.cursor_y.0;
        after.layout_content(&source_grid());
        let height = alone.regions.current.cursor_y.0 - start;
        let gap = after.regions.current.cursor_y.0 - height - line;
        assert!(gap > 13.2 - 1e-8, "gap {gap}");
    }

    fn declare(l: &mut Layouter<'_, FixedMetrics, NullImageSizer>, key: &str, pt: f64) {
        l.chain = l.chain.push_custom(
            key,
            crate::entities::value::Value::Length(
                crate::entities::layout_types::Length::pt(pt),
            ),
        );
    }

    #[test]
    fn source_grid_keeps_the_declared_block_below() {
        let intr = TagIntrospector::empty();
        let mut l = layouter(&intr);
        declare(&mut l, "block.below", 30.0);
        l.layout_content(&source_grid());
        let bottom = l.regions.current.cursor_y.0;
        l.layout_content(&Content::text("AFTER"));
        let top = l.metrics.text_edges(l.style.size, &l.style).0 .0;
        assert!((l.regions.current.cursor_y.0 - bottom - 30.0 - top).abs() < 1e-8);
    }

    #[test]
    fn source_grid_starts_the_declared_block_above_below_preceding_prose() {
        let intr = TagIntrospector::empty();
        let gap = |above: Option<f64>| {
            let mut l = layouter(&intr);
            if let Some(above) = above {
                declare(&mut l, "block.spacing", above);
            }
            l.layout_content(&Content::text("BEFORE"));
            let line = l.regions.current.cursor_y.0;
            l.layout_content(&source_grid());
            l.regions.current.cursor_y.0 - line
        };
        assert!((gap(None) - gap(Some(5.0)) - 8.2).abs() < 1e-8);
    }

    fn texts(items: &[FrameItem], at: Point, out: &mut Vec<(String, Point)>) {
        for item in items {
            if let FrameItem::Text { pos, text, .. }
            | FrameItem::TextShaped { pos, text, .. } = item
            {
                out.push((text.to_string(), Point { x: at.x + pos.x, y: at.y + pos.y }));
            } else if let FrameItem::Group { pos, items, .. } = item {
                texts(items, Point { x: at.x + pos.x, y: at.y + pos.y }, out);
            }
        }
    }

    fn text_points(
        l: &Layouter<'_, FixedMetrics, NullImageSizer>,
    ) -> Vec<(String, Point)> {
        let mut out = Vec::new();
        let origin = Point { x: Pt::ZERO, y: Pt::ZERO };
        texts(&l.regions.current.current_items, origin, &mut out);
        out
    }

    fn text_ys(l: &Layouter<'_, FixedMetrics, NullImageSizer>) -> Vec<(String, f64)> {
        text_points(l).into_iter().map(|(text, at)| (text, at.y.0)).collect()
    }

    fn first_text_y(l: &Layouter<'_, FixedMetrics, NullImageSizer>) -> f64 {
        text_ys(l).first().expect("text").1
    }

    #[test]
    fn source_grid_at_the_top_of_a_cell_makes_the_cell_as_tall_as_itself() {
        let Content::Grid(grid) = source_grid() else { unreachable!() };
        let mut outer = grid.as_ref().clone();
        outer.cells = vec![source_grid(), Content::text("z")];
        let intr = TagIntrospector::empty();
        let mut l = layouter(&intr);
        l.layout_content(&Content::Grid(std::sync::Arc::new(outer)));
        let ys = text_ys(&l);
        let y = |t: &str| ys.iter().find(|(s, _)| s == t).expect(t).1;
        assert!((y("z") - y("y") - (y("y") - y("x"))).abs() < 1e-8, "{ys:?}");
    }

    #[test]
    fn source_grid_in_an_auto_column_is_as_wide_as_itself() {
        let row = |first: Content| {
            let Content::Grid(grid) = source_grid() else { unreachable!() };
            let mut grid = grid.as_ref().clone();
            grid.columns = vec![
                crate::entities::layout_types::TrackSizing::Auto,
                crate::entities::layout_types::TrackSizing::Auto,
            ];
            grid.cells = vec![first, Content::text("z")];
            let intr = TagIntrospector::empty();
            let mut l = layouter(&intr);
            l.layout_content(&Content::Grid(std::sync::Arc::new(grid)));
            let points = text_points(&l);
            let x = |t: &str| points.iter().find(|(s, _)| s == t).expect(t).1.x.0;
            x("z") - x("x")
        };
        assert!((row(source_grid()) - row(Content::text("x"))).abs() < 1e-8);
    }

    fn columns_x(
        columns: Vec<TrackSizing>,
        cells: Vec<Content>,
    ) -> (Vec<(String, Point)>, f64) {
        let Content::Grid(grid) = source_grid() else { unreachable!() };
        let mut grid = grid.as_ref().clone();
        grid.columns = columns;
        grid.cells = cells;
        let intr = TagIntrospector::empty();
        let mut l = layouter(&intr);
        let available = l.available_width();
        l.layout_content(&Content::Grid(std::sync::Arc::new(grid)));
        (text_points(&l), available)
    }

    fn long(first: &str) -> Content {
        Content::text(format!("{first}{}", " word".repeat(200)))
    }

    fn x_of(points: &[(String, Point)], first: &str) -> f64 {
        points.iter().find(|(s, _)| s.starts_with(first)).expect(first).1.x.0
    }

    #[test]
    fn auto_column_beside_a_fraction_is_measured_in_the_whole_width() {
        let (points, available) = columns_x(
            vec![TrackSizing::Auto, TrackSizing::Fraction(1.0)],
            vec![long("P"), Content::text("Q")],
        );
        assert!(x_of(&points, "Q") - x_of(&points, "P") > 0.75 * available, "{points:?}");
    }

    #[test]
    fn overlarge_auto_columns_share_the_width_fairly() {
        let (points, available) = columns_x(
            vec![TrackSizing::Auto, TrackSizing::Auto],
            vec![long("P"), long("Q")],
        );
        let gap = x_of(&points, "Q") - x_of(&points, "P");
        assert!((gap - available / 2.0).abs() < 1e-6, "{gap} {available}");
    }

    #[test]
    fn source_grid_at_the_top_of_a_cell_keeps_its_rows_at_the_top() {
        let outer = |cell: Content| {
            let Content::Grid(grid) = source_grid() else { unreachable!() };
            let mut grid = grid.as_ref().clone();
            grid.cells = vec![cell];
            Content::Grid(std::sync::Arc::new(grid))
        };
        let intr = TagIntrospector::empty();
        let mut nested = layouter(&intr);
        nested.layout_content(&outer(source_grid()));
        let mut plain = layouter(&intr);
        plain.layout_content(&outer(Content::text("x")));
        assert!((first_text_y(&nested) - first_text_y(&plain)).abs() < 1e-8);
    }

    #[test]
    fn p1043_grid_stroke_top_coalesce_isolada() {
        // C1=T, C2=T: rs == s && contiguous -> top_run funde as células
        let stroke = Stroke {
            paint: Color::luma(0.0).into(),
            thickness: crate::entities::layout_types::Length::pt(1.0),
            overhang: false,
            ..Stroke::default()
        };
        let cells = vec![
            PlacedCell {
                body: Content::Empty,
                col: 0,
                row: 0,
                colspan: 1,
                rowspan: 1,
            },
            PlacedCell {
                body: Content::Empty,
                col: 1,
                row: 0,
                colspan: 1,
                rowspan: 1,
            },
        ];
        let intr = TagIntrospector::empty();
        let intr: &dyn Introspector = &intr;
        let mut layouter =
            Layouter::new(FixedMetrics, NullImageSizer, 12.0, intr.track());
        let mut open_v = BorderState::new(3);
        let grid_owner = vec![vec![Some(0), Some(1)]];
        emit_row_borders(
            &mut layouter,
            0,
            0.0,
            20.0,
            &[0, 1],
            &cells,
            &grid_owner,
            &mut open_v,
            &[0.0, 50.0],
            &[50.0, 50.0],
            2,
            Some(&stroke),
            false,
            false,
            &GridLines::default(),
        );
        let h_lines: Vec<_> = layouter
            .regions
            .current
            .current_items
            .iter()
            .filter(|i| {
                matches!(i, FrameItem::Shape { kind: ShapeKind::Line { .. }, .. })
            })
            .collect();
        assert!(h_lines.len() >= 2);
    }

    #[test]
    fn p1043_grid_stroke_top_non_contiguous_isolada() {
        // C1=T, C2=F: rs == s && !contiguous (gap) -> flushes run e inicia novo
        let stroke = Stroke {
            paint: Color::luma(0.0).into(),
            thickness: crate::entities::layout_types::Length::pt(1.0),
            overhang: false,
            ..Stroke::default()
        };
        let cells = vec![
            PlacedCell {
                body: Content::Empty,
                col: 0,
                row: 0,
                colspan: 1,
                rowspan: 1,
            },
            PlacedCell {
                body: Content::Empty,
                col: 1,
                row: 0,
                colspan: 1,
                rowspan: 1,
            },
        ];
        let intr = TagIntrospector::empty();
        let intr: &dyn Introspector = &intr;
        let mut layouter =
            Layouter::new(FixedMetrics, NullImageSizer, 12.0, intr.track());
        let mut open_v = BorderState::new(3);
        let grid_owner = vec![vec![Some(0), Some(1)]];
        // Gap: col 0 ends at 50, col 1 starts at 60
        emit_row_borders(
            &mut layouter,
            0,
            0.0,
            20.0,
            &[0, 1],
            &cells,
            &grid_owner,
            &mut open_v,
            &[0.0, 60.0],
            &[50.0, 50.0],
            2,
            Some(&stroke),
            false,
            false,
            &GridLines::default(),
        );
        let h_lines: Vec<_> = layouter
            .regions
            .current
            .current_items
            .iter()
            .filter(|i| {
                matches!(i, FrameItem::Shape { kind: ShapeKind::Line { .. }, .. })
            })
            .collect();
        assert!(h_lines.len() >= 4);
    }

    #[test]
    fn p1043_grid_stroke_top_diff_stroke_isolada() {
        // C1=F, C2=_: rs != s -> flushes run e inicia novo
        let stroke1 = Stroke {
            paint: Color::luma(0.0).into(),
            thickness: crate::entities::layout_types::Length::pt(1.0),
            overhang: false,
            ..Stroke::default()
        };
        let stroke2 = Stroke {
            paint: Color::luma(0.0).into(),
            thickness: crate::entities::layout_types::Length::pt(2.0),
            overhang: false,
            ..Stroke::default()
        };
        use crate::entities::elements::grid_cell::GridCellElem;
        use std::sync::Arc;
        let cell1 = Content::GridCell(Arc::new(GridCellElem {
            body: Content::Empty,
            x: None,
            y: None,
            colspan: None,
            rowspan: None,
            stroke: Some(stroke1),
            side_strokes: None,
            fill: None,
            align: None,
            inset: None,
            breakable: None,
        }));
        let cell2 = Content::GridCell(Arc::new(GridCellElem {
            body: Content::Empty,
            x: None,
            y: None,
            colspan: None,
            rowspan: None,
            stroke: Some(stroke2),
            side_strokes: None,
            fill: None,
            align: None,
            inset: None,
            breakable: None,
        }));
        let cells = vec![
            PlacedCell {
                body: cell1,
                col: 0,
                row: 0,
                colspan: 1,
                rowspan: 1,
            },
            PlacedCell {
                body: cell2,
                col: 1,
                row: 0,
                colspan: 1,
                rowspan: 1,
            },
        ];
        let intr = TagIntrospector::empty();
        let intr: &dyn Introspector = &intr;
        let mut layouter =
            Layouter::new(FixedMetrics, NullImageSizer, 12.0, intr.track());
        let mut open_v = BorderState::new(3);
        let grid_owner = vec![vec![Some(0), Some(1)]];
        emit_row_borders(
            &mut layouter,
            0,
            0.0,
            20.0,
            &[0, 1],
            &cells,
            &grid_owner,
            &mut open_v,
            &[0.0, 50.0],
            &[50.0, 50.0],
            2,
            None,
            false,
            false,
            &GridLines::default(),
        );
        let h_lines: Vec<_> = layouter
            .regions
            .current
            .current_items
            .iter()
            .filter(|i| {
                matches!(i, FrameItem::Shape { kind: ShapeKind::Line { .. }, .. })
            })
            .collect();
        assert!(h_lines.len() >= 4);
    }

    fn grid_with(
        columns: Vec<crate::entities::layout_types::TrackSizing>,
        rows: Vec<crate::entities::layout_types::TrackSizing>,
        cells: &[&str],
    ) -> Content {
        Content::Grid(std::sync::Arc::new(GridElem {
            spec: Some(std::sync::Arc::new(GridSpec::default())),
            source_order: None,
            columns,
            rows,
            cells: cells.iter().map(|c| Content::text(*c)).collect(),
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
        }))
    }

    fn origins(l: Layouter<'_, FixedMetrics, NullImageSizer>) -> Vec<(String, f64, f64)> {
        fn walk(
            items: &[crate::entities::layout_types::FrameItem],
            out: &mut Vec<(String, f64, f64)>,
        ) {
            use crate::entities::layout_types::FrameItem;
            for item in items {
                match item {
                    FrameItem::Text { text, pos, .. } if !text.is_empty() => {
                        out.push((text.to_string(), pos.x.0, pos.y.0))
                    }
                    FrameItem::TextReplacement { items, .. }
                    | FrameItem::Semantic { items, .. }
                    | FrameItem::Group { items, .. }
                    | FrameItem::Link { items, .. } => walk(items, out),
                    FrameItem::TextSeparator { .. }
                    | FrameItem::Text { .. }
                    | FrameItem::TextShaped { .. }
                    | FrameItem::Line { .. }
                    | FrameItem::Glyph { .. }
                    | FrameItem::Image { .. }
                    | FrameItem::Shape { .. } => {}
                }
            }
        }
        let mut out = Vec::new();
        for page in &l.finish().pages {
            walk(&page.items, &mut out);
        }
        out
    }

    #[test]
    fn relative_columns_resolve_em_and_ratio_against_the_available_width() {
        use crate::entities::layout_types::{Abs, Length, TrackSizing};
        use crate::entities::rel::Rel;
        let em = |em: f64| Length { abs: Abs::ZERO, em };
        let intr = TagIntrospector::empty();
        let mut l = layouter(&intr);
        let width = l.available_width();
        let font = l.style.size.0;
        l.layout_content(&grid_with(
            vec![
                TrackSizing::Relative(Rel { rel: 0.0, abs: em(3.0) }),
                TrackSizing::Relative(Rel { rel: 0.25, abs: em(1.0) }),
                TrackSizing::Auto,
            ],
            vec![],
            &["A", "B", "C"],
        ));
        let p = origins(l);
        assert_eq!(p.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), ["A", "B", "C"]);
        assert!((p[1].1 - p[0].1 - 3.0 * font).abs() < 1e-8, "{p:?}");
        assert!((p[2].1 - p[1].1 - (font + 0.25 * width)).abs() < 1e-8, "{p:?}");
        assert_eq!(p[0].2, p[2].2);
    }

    #[test]
    fn rows_past_the_given_tracks_repeat_the_last_track() {
        use crate::entities::layout_types::TrackSizing;
        let intr = TagIntrospector::empty();
        let mut l = layouter(&intr);
        l.layout_content(&grid_with(
            vec![TrackSizing::Auto],
            vec![TrackSizing::Fixed(12.0), TrackSizing::Fixed(25.0)],
            &["A", "B", "C", "D"],
        ));
        let p = origins(l);
        let ys: Vec<f64> = p.iter().map(|p| p.2).collect();
        assert_eq!(ys.len(), 4, "{p:?}");
        for (pair, expected) in ys.windows(2).zip([12.0, 25.0, 25.0]) {
            assert!((pair[1] - pair[0] - expected).abs() < 1e-8, "{ys:?}");
        }
    }
}

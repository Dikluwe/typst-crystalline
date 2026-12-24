//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/grid/borders.md
//! @prompt-hash 10494938
//! @layer L1
//! @updated 2026-10-24

use super::*;

/// An explicit line at boundary `at`, over the tracks `start..end`.
#[derive(Debug, Clone)]
pub(super) struct ExplicitLine {
    pub(super) at: usize,
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) stroke: Option<Stroke>,
}

/// Explicit horizontal and vertical lines, in declaration order.
#[derive(Debug, Clone, Default)]
pub(super) struct GridLines {
    pub(super) horizontal: Vec<ExplicitLine>,
    pub(super) vertical: Vec<ExplicitLine>,
}

impl GridLines {
    pub(super) fn is_empty(&self) -> bool {
        self.horizontal.is_empty() && self.vertical.is_empty()
    }

    /// The lines of a copy of `rows`, renumbered from its first row.
    pub(super) fn slice(&self, rows: std::ops::Range<usize>) -> GridLines {
        let horizontal = self
            .horizontal
            .iter()
            .filter(|line| (rows.start..=rows.end).contains(&line.at))
            .map(|line| ExplicitLine { at: line.at - rows.start, ..line.clone() })
            .collect();
        let vertical = self
            .vertical
            .iter()
            .filter(|line| line.start < rows.end && line.end > rows.start)
            .map(|line| ExplicitLine {
                start: line.start.saturating_sub(rows.start),
                end: line.end.min(rows.end) - rows.start,
                ..line.clone()
            })
            .collect();
        GridLines { horizontal, vertical }
    }
}

/// The stroke of one segment: the explicit lines at boundary `at` over
/// `track` fold in declaration order and then over the cells' stroke; a line
/// without stroke removes it.
// ref: lab/typst-original/crates/typst-layout/src/grid/lines.rs:96-360
fn with_lines(
    lines: &[ExplicitLine],
    at: usize,
    track: usize,
    cells: Option<Stroke>,
) -> Option<Stroke> {
    use crate::entities::elements::table_cell::TableCellProperties;
    let line = lines
        .iter()
        .filter(|line| line.at == at && (line.start..line.end).contains(&track))
        .map(|line| line.stroke.clone())
        .reduce(|under, over| match (over, under) {
            (Some(over), Some(under)) => {
                Some(TableCellProperties::fold_stroke(&over, Some(&under)))
            }
            (over, _) => over,
        });
    match line {
        None => cells,
        Some(line) => {
            line.map(|line| TableCellProperties::fold_stroke(&line, cells.as_ref()))
        }
    }
}

/// Drawing priorities: the grid stroke below a cell's own stroke, below an
/// explicit line.
// ref: lab/typst-original/crates/typst-layout/src/grid/lines.rs:11-28
const GRID_STROKE: u8 = 0;
const CELL_STROKE: u8 = 1;
const EXPLICIT_LINE: u8 = 2;

fn priority(lines: &[ExplicitLine], at: usize, track: usize, overridden: bool) -> u8 {
    if lines
        .iter()
        .any(|line| line.at == at && (line.start..line.end).contains(&track))
    {
        EXPLICIT_LINE
    } else if overridden {
        CELL_STROKE
    } else {
        GRID_STROKE
    }
}

/// A border segment already in the frame, and its drawing order key.
struct Drawn {
    page: usize,
    index: usize,
    thickness: f64,
    priority: u8,
}

/// Borders of one grid emission: the vertical segments still growing and the
/// segments to draw by thickness and then priority.
pub(super) struct BorderState {
    open: Vec<Option<(f64, f64, Stroke, u8)>>,
    drawn: Vec<Drawn>,
}

impl BorderState {
    pub(super) fn new(boundaries: usize) -> Self {
        Self { open: vec![None; boundaries], drawn: Vec::new() }
    }

    fn record<M: FontMetrics, S: ImageSizer>(
        &mut self,
        layouter: &super::super::Layouter<M, S>,
        before: usize,
        thickness: f64,
        priority: u8,
    ) {
        for index in before..layouter.regions.current.current_items.len() {
            let page = layouter.pages.len();
            self.drawn.push(Drawn { page, index, thickness, priority });
        }
    }

    /// Moves the segments of this page to its top, thinner and lower priority
    /// first, so that fills never cover them.
    fn raise<M: FontMetrics, S: ImageSizer>(
        &mut self,
        layouter: &mut super::super::Layouter<M, S>,
    ) {
        let page = layouter.pages.len();
        let items = &mut layouter.regions.current.current_items;
        self.drawn.retain(|drawn| {
            drawn.page == page
                && matches!(
                    items.get(drawn.index),
                    Some(FrameItem::Shape { kind: ShapeKind::Line { .. }, .. })
                )
        });
        self.drawn.sort_by_key(|drawn| drawn.index);
        let mut raised: Vec<(Drawn, FrameItem)> = std::mem::take(&mut self.drawn)
            .into_iter()
            .rev()
            .map(|drawn| {
                let item = items.remove(drawn.index);
                (drawn, item)
            })
            .collect();
        raised.reverse();
        raised.sort_by(|(a, _), (b, _)| {
            a.thickness.total_cmp(&b.thickness).then(a.priority.cmp(&b.priority))
        });
        for (mut drawn, item) in raised {
            drawn.index = items.len();
            items.push(item);
            self.drawn.push(drawn);
        }
    }
}

/// Whether gutters separate the cells, so that no edge is shared.
pub(super) fn is_gapped(
    col_starts: &[f64],
    resolved_widths: &[f64],
    row_gaps: &[f64],
    num_rows: usize,
) -> bool {
    (1..col_starts.len().min(resolved_widths.len())).any(|i| {
        (col_starts[i] - col_starts[i - 1] - resolved_widths[i - 1]).abs() > 1e-9
    }) || row_gaps
        .iter()
        .take(num_rows.saturating_sub(1))
        .any(|gap| *gap != 0.0)
}

/// P234 — Bounds reais per `PlacedCell` × tracks resolved.
///
/// `current_row_start_y` é o cursor_y no início da emissão da row
/// `placed.row` (já considerou pagination). Para cells com
/// `rowspan > 1`, height = sum(row_heights[row..row+rowspan])
/// estende para baixo a partir de current_row_start_y.
pub(super) fn cell_bounds(
    placed: &PlacedCell,
    col_starts: &[f64],
    resolved_widths: &[f64],
    row_heights: &[f64],
    current_row_start_y: f64,
) -> (f64, f64, f64, f64) {
    let x0 = col_starts.get(placed.col).copied().unwrap_or(0.0);
    let y0 = current_row_start_y;
    // A span covers the gutters between its tracks.
    let last = placed.col + placed.colspan.max(1) - 1;
    let cell_w = match (col_starts.get(last), resolved_widths.get(last)) {
        (Some(start), Some(width)) => start + width - x0,
        _ => (placed.col..placed.col + placed.colspan)
            .map(|i| resolved_widths.get(i).copied().unwrap_or(0.0))
            .sum(),
    };
    let cell_h: f64 = (placed.row..placed.row + placed.rowspan)
        .map(|i| row_heights.get(i).copied().unwrap_or(0.0))
        .sum();
    (x0, y0, cell_w, cell_h)
}

/// P888 (achado 3 de P885, secção 7 de P887) — extrai o `stroke` de uma
/// célula (`TableCell`/`GridCell`), com fallback para o `grid_stroke`
/// (default do `table()`/`grid()`). Mesmo padrão de precedência já usado
/// inline no loop principal (`cell_stroke.or(stroke)`), extraído para
/// reuso pela fusão de segmentos de borda (`generate_row_border_segments`/
/// `update_vline_segments`, abaixo).
pub(super) fn cell_effective_stroke(
    cell: &Content,
    grid_stroke: Option<&Stroke>,
) -> Option<Stroke> {
    let cell_stroke = match cell {
        Content::TableCell(e) if e.resolved.is_some() => {
            return e.resolved.as_ref().and_then(|r| r.stroke.clone())
        }
        Content::TableCell(e) => e.stroke.as_ref(),
        Content::GridCell(e) => e.stroke.as_ref(),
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
    cell_stroke.or(grid_stroke).cloned()
}

/// P888 — coordenada X da posição de linha vertical `x_idx` (0..=num_cols).
pub(super) fn vline_x(
    x_idx: usize,
    col_starts: &[f64],
    resolved_widths: &[f64],
    num_cols: usize,
) -> f64 {
    if x_idx < num_cols {
        col_starts.get(x_idx).copied().unwrap_or(0.0)
    } else {
        col_starts.get(num_cols.saturating_sub(1)).copied().unwrap_or(0.0)
            + resolved_widths
                .get(num_cols.saturating_sub(1))
                .copied()
                .unwrap_or(0.0)
    }
}

/// Prove a complete, uniform, nonfragmenting Table lattice before changing
/// its coverage operation. Raw/Grid and rich/heterogeneous strokes stay legacy.
pub(super) fn uniform_table_stroke(
    cells: &[PlacedCell],
    owners: &[Vec<Option<usize>>],
    starts: &[f64],
    widths: &[f64],
    heights: &[f64],
    grid_stroke: Option<&Stroke>,
    font_size: f64,
) -> Option<Stroke> {
    use crate::entities::{geometry::LineCap, paint::Paint};
    if widths.is_empty()
        || heights.is_empty()
        || starts.len() != widths.len()
        || owners.len() != heights.len()
        || cells.len() != widths.len().checked_mul(heights.len())?
        || starts.iter().any(|x| !x.is_finite())
        || widths.iter().chain(heights).any(|v| !v.is_finite() || *v <= 0.0)
        || (1..starts.len()).any(|i| starts[i] != starts[i - 1] + widths[i - 1])
    {
        return None;
    }
    let mut uniform = None;
    for (row, slots) in owners.iter().enumerate() {
        if slots.len() != widths.len() {
            return None;
        }
        for (col, owner) in slots.iter().enumerate() {
            let placed = cells.get((*owner)?)?;
            if placed.row != row
                || placed.col != col
                || placed.rowspan != 1
                || placed.colspan != 1
            {
                return None;
            }
            let Content::TableCell(cell) = &placed.body else {
                return None;
            };
            if cell.resolved.as_ref()?.breakable {
                return None;
            }
            let stroke = cell_effective_stroke(&placed.body, grid_stroke)?;
            // Grid lines package — per-side strokes leave the uniform path.
            let sides = cell_sides(&placed.body, grid_stroke).strokes;
            if [&sides.left, &sides.top, &sides.right, &sides.bottom]
                .iter()
                .any(|side| side.as_ref() != Some(&stroke))
            {
                return None;
            }
            let thickness = stroke.thickness.resolve_pt(font_size);
            if !matches!(stroke.paint, Paint::Solid(_))
                || stroke.cap != LineCap::Butt
                || stroke.dash.is_some()
                || !thickness.is_finite()
                || thickness <= 0.0
                || uniform.as_ref().is_some_and(|s| *s != stroke)
            {
                return None;
            }
            uniform = Some(stroke);
        }
    }
    uniform
}

/// Same-winding bands form a union under NonZero filling. Overlapping bands
/// have one coverage/alpha operation, including fractional outer-edge pixels.
pub(super) fn emit_uniform_table_borders<M: FontMetrics, S: ImageSizer>(
    layouter: &mut super::super::Layouter<M, S>,
    boundaries: &mut Vec<f64>,
    starts: &[f64],
    widths: &[f64],
    stroke: &Stroke,
) {
    use crate::entities::geometry::PathItem;
    let Some(&top) = boundaries.first() else {
        return;
    };
    let bottom = *boundaries.last().unwrap();
    let thickness = stroke.thickness.resolve_pt(layouter.style.size.0);
    let half = thickness / 2.0;
    let left = starts[0] - half;
    let right = starts[starts.len() - 1] + widths[widths.len() - 1] + half;
    let mut path = Vec::new();
    let mut band = |x0: f64, y0: f64, x1: f64, y1: f64| {
        let point = |x, y| Point { x: Pt(x - left), y: Pt(y - top + half) };
        path.extend([
            PathItem::MoveTo(point(x0, y0)),
            PathItem::LineTo(point(x1, y0)),
            PathItem::LineTo(point(x1, y1)),
            PathItem::LineTo(point(x0, y1)),
            PathItem::ClosePath,
        ]);
    };
    for &y in boundaries.iter() {
        band(left, y - half, right, y + half);
    }
    for x in starts.iter().copied().chain(std::iter::once(right - half)) {
        band(x - half, top - half, x + half, bottom + half);
    }
    let fill = super::super::tiling::resolve_paint(layouter, Some(&stroke.paint));
    layouter.regions.current.current_items.push(FrameItem::Shape {
        pos: Point { x: Pt(left), y: Pt(top - half) },
        kind: ShapeKind::Path(path),
        width: right - left,
        height: bottom - top + thickness,
        fill,
        stroke: None,
        fill_rule: Default::default(),
        parent_bbox_at_emit: None,
    });
    boundaries.clear();
}

/// P888 — emite um segmento horizontal (borda de topo/fundo de uma
/// célula, ou run fundido de várias) se tiver comprimento > 0.
pub(super) fn emit_hsegment<M: FontMetrics, S: ImageSizer>(
    layouter: &mut super::super::Layouter<M, S>,
    x0: f64,
    x1: f64,
    y: f64,
    stroke: Stroke,
) {
    if x1 > x0 {
        let prepared_stroke =
            super::super::tiling::resolve_stroke(layouter, Some(&stroke));
        layouter.regions.current.current_items.push(FrameItem::Shape {
            pos: Point {
                // rationale: centered borders extend half the resolved width at each end.
                x: Pt(x0 - stroke.thickness.resolve_pt(layouter.style.size.val()) / 2.0),
                y: Pt(y),
            },
            kind: ShapeKind::Line {
                dx: x1 - x0 + stroke.thickness.resolve_pt(layouter.style.size.val()),
                dy: 0.0,
            },
            width: x1 - x0 + stroke.thickness.resolve_pt(layouter.style.size.val()),
            height: 0.0,
            fill: None,
            stroke: prepared_stroke,
            fill_rule: Default::default(),
            parent_bbox_at_emit: None,
        });
    }
}

/// P888 — emite um segmento vertical (borda de coluna, possivelmente
/// fundida ao longo de várias linhas) se tiver comprimento > 0.
pub(super) fn emit_vsegment<M: FontMetrics, S: ImageSizer>(
    layouter: &mut super::super::Layouter<M, S>,
    x: f64,
    y0: f64,
    y1: f64,
    stroke: Stroke,
) {
    if y1 > y0 {
        let prepared_stroke =
            super::super::tiling::resolve_stroke(layouter, Some(&stroke));
        layouter.regions.current.current_items.push(FrameItem::Shape {
            pos: Point {
                x: Pt(x),
                // rationale: centered borders extend half the resolved width at each end.
                y: Pt(y0 - stroke.thickness.resolve_pt(layouter.style.size.val()) / 2.0),
            },
            kind: ShapeKind::Line {
                dx: 0.0,
                dy: y1 - y0 + stroke.thickness.resolve_pt(layouter.style.size.val()),
            },
            width: 0.0,
            height: y1 - y0 + stroke.thickness.resolve_pt(layouter.style.size.val()),
            fill: None,
            stroke: prepared_stroke,
            fill_rule: Default::default(),
            parent_bbox_at_emit: None,
        });
    }
}

/// P888 — descarrega (emite) todos os segmentos verticais abertos em
/// `open`. Chamado antes de uma quebra de página (uma linha vertical não
/// pode atravessar páginas) e no fim da emissão do grid/table.
pub(super) fn flush_all_vsegments<M: FontMetrics, S: ImageSizer>(
    state: &mut BorderState,
    col_starts: &[f64],
    resolved_widths: &[f64],
    num_cols: usize,
    layouter: &mut super::super::Layouter<M, S>,
) {
    for x_idx in 0..state.open.len() {
        if let Some(done) = state.open[x_idx].take() {
            let x = vline_x(x_idx, col_starts, resolved_widths, num_cols);
            draw_vsegment(layouter, state, x, done);
        }
    }
    state.raise(layouter);
}

/// Resolved per-side strokes of a cell and which sides the cell itself gave
/// (grid lines package, `typst-layout/src/grid/lines.rs:276-530`).
pub(super) struct CellSides {
    pub(super) strokes: Sides<Option<Stroke>>,
    pub(super) overridden: Sides<bool>,
}

/// The cell own side folds over the grid side; an own side marks the side as
/// overridden, which gives it priority at a boundary.
pub(super) fn cell_sides(cell: &Content, grid_stroke: Option<&Stroke>) -> CellSides {
    use crate::entities::elements::table_cell::TableCellProperties;
    let (spec, own_single) = if let Content::TableCell(e) = cell {
        match &e.resolved {
            Some(r) => (r.side_strokes.as_deref(), None),
            None => (e.side_strokes.as_deref(), e.stroke.as_ref()),
        }
    } else if let Content::GridCell(e) = cell {
        (e.side_strokes.as_deref(), e.stroke.as_ref())
    } else {
        (None, None)
    };
    let Some(spec) = spec else {
        let stroke = cell_effective_stroke(cell, grid_stroke);
        let overridden = own_single.is_some();
        return CellSides {
            strokes: Sides::new(stroke.clone(), stroke.clone(), stroke.clone(), stroke),
            overridden: Sides::new(overridden, overridden, overridden, overridden),
        };
    };
    let own_splat = own_single.map(|s| {
        let side = Some(Some(s.clone()));
        Sides::new(side.clone(), side.clone(), side.clone(), side)
    });
    let own = spec.own.as_ref().or(own_splat.as_ref());
    let side = |pick: fn(
        &crate::entities::elements::table_cell::StrokeSides,
    ) -> &Option<Option<Stroke>>| {
        let grid = match &spec.grid {
            Some(grid) => pick(grid).clone().flatten(),
            None => grid_stroke.cloned(),
        };
        match own.map(pick) {
            Some(Some(Some(stroke))) => {
                (Some(TableCellProperties::fold_stroke(stroke, grid.as_ref())), true)
            }
            Some(Some(None)) => (None, true),
            Some(None) | None => (grid, false),
        }
    };
    let (left, left_o) = side(|s| &s.left);
    let (top, top_o) = side(|s| &s.top);
    let (right, right_o) = side(|s| &s.right);
    let (bottom, bottom_o) = side(|s| &s.bottom);
    CellSides {
        strokes: Sides::new(left, top, right, bottom),
        overridden: Sides::new(left_o, top_o, right_o, bottom_o),
    }
}

/// The stroke of a boundary between two cell sides: the prioritized side
/// folds over the other, and a missing side yields to the other
/// (`fold_or`). `first` wins only when it is overridden and `second` is not.
fn boundary_stroke(
    first: Option<(Option<Stroke>, bool)>,
    second: Option<(Option<Stroke>, bool)>,
) -> Option<Stroke> {
    use crate::entities::elements::table_cell::TableCellProperties;
    let (first, first_o) = first.unwrap_or((None, false));
    let (second, second_o) = second.unwrap_or((None, false));
    let (prioritized, other) =
        if first_o && !second_o { (first, second) } else { (second, first) };
    match (prioritized, other) {
        // A stroke that marks no field as given (a plain stroke value) is
        // complete and does not take fields from the other side.
        (Some(a), Some(_)) if a.specified == Default::default() => Some(a),
        (Some(a), Some(b)) => Some(TableCellProperties::fold_stroke(&a, Some(&b))),
        (Some(a), None) => Some(a),
        (None, other) => other,
    }
}

/// Emits merged horizontal runs of per-column strokes at `y`; a run keeps one
/// stroke and one priority.
fn emit_hruns<M: FontMetrics, S: ImageSizer>(
    layouter: &mut super::super::Layouter<M, S>,
    state: &mut BorderState,
    strokes: Vec<Option<(Stroke, u8)>>,
    col_starts: &[f64],
    resolved_widths: &[f64],
    y: f64,
) {
    let mut run: Option<(f64, f64, (Stroke, u8))> = None;
    let mut draw =
        |layouter: &mut super::super::Layouter<M, S>,
         (x0, x1, (stroke, priority)): (f64, f64, (Stroke, u8))| {
            let before = layouter.regions.current.current_items.len();
            let thickness = stroke.thickness.resolve_pt(layouter.style.size.val());
            emit_hsegment(layouter, x0, x1, y, stroke);
            state.record(layouter, before, thickness, priority);
        };
    for (col, stroke) in strokes.into_iter().enumerate() {
        let x0 = col_starts.get(col).copied().unwrap_or(0.0);
        let x1 = x0 + resolved_widths.get(col).copied().unwrap_or(0.0);
        let extends = matches!(
            (&run, &stroke),
            (Some((_, end, current)), Some(stroke)) if current == stroke && (end - x0).abs() < 1e-6
        );
        if extends {
            if let Some((_, end, _)) = run.as_mut() {
                *end = x1;
            }
            continue;
        }
        if let Some(done) = run.take() {
            draw(layouter, done);
        }
        run = stroke.map(|stroke| (x0, x1, stroke));
    }
    if let Some(done) = run {
        draw(layouter, done);
    }
}

/// P888 / grid lines package — emits the borders of row `row_idx`.
///
/// Horizontal borders are resolved per column at the top of the row (folded
/// with the row above when it is on the same page) and, when the next row is
/// not on the same page, at its bottom (folded with the row below). A
/// boundary inside a rowspan draws nothing. Vertical borders fold the right
/// side of the left cell with the left side of the right cell, and merge
/// across rows through `open_vsegments`, which persists across the call and
/// is flushed on stroke changes, page breaks and at the end.
#[allow(clippy::too_many_arguments)]
pub(super) fn emit_row_borders<M: FontMetrics, S: ImageSizer>(
    layouter: &mut super::super::Layouter<M, S>,
    row_idx: usize,
    row_start_y: f64,
    row_h: f64,
    _row_cells_sorted: &[usize],
    placed_cells: &[PlacedCell],
    grid_owner: &[Vec<Option<usize>>],
    state: &mut BorderState,
    col_starts: &[f64],
    resolved_widths: &[f64],
    num_cols: usize,
    grid_stroke: Option<&Stroke>,
    next_on_same_page: bool,
    prev_on_same_page: bool,
    lines: &GridLines,
) {
    let sides = |owner: Option<usize>| {
        owner
            .and_then(|i| placed_cells.get(i))
            .map(|placed| cell_sides(&placed.body, grid_stroke))
    };
    let row_owners = grid_owner.get(row_idx);
    let owner_at = |row: usize, col: usize| {
        grid_owner
            .get(row)
            .and_then(|owners| owners.get(col))
            .copied()
            .flatten()
    };

    // ── Top of the row ──
    let mut top = Vec::with_capacity(num_cols);
    for col in 0..num_cols {
        let owner = row_owners.and_then(|o| o.get(col)).copied().flatten();
        let spanned = owner.is_some()
            && row_idx > 0
            && prev_on_same_page
            && owner_at(row_idx - 1, col) == owner;
        let mut overridden = false;
        let cells = if owner.is_none() || spanned {
            None
        } else {
            let below = sides(owner).map(|s| (s.strokes.top, s.overridden.top));
            let above = if row_idx == 0 {
                None
            } else if prev_on_same_page {
                sides(owner_at(row_idx - 1, col))
                    .map(|s| (s.strokes.bottom, s.overridden.bottom))
            } else {
                // At the top of a later page, the line folds with the top
                // border stroke of the first row.
                sides(owner_at(0, col)).map(|s| (s.strokes.top, s.overridden.top))
            };
            overridden =
                above.iter().chain(below.iter()).any(|(_, overridden)| *overridden);
            boundary_stroke(above, below)
        };
        let order = priority(&lines.horizontal, row_idx, col, overridden);
        top.push(if spanned {
            None
        } else {
            with_lines(&lines.horizontal, row_idx, col, cells).map(|s| (s, order))
        });
    }
    emit_hruns(layouter, state, top, col_starts, resolved_widths, row_start_y);

    // ── Bottom of the row, when the next row does not draw it ──
    if !next_on_same_page {
        let mut bottom = Vec::with_capacity(num_cols);
        for col in 0..num_cols {
            let owner = row_owners.and_then(|o| o.get(col)).copied().flatten();
            let spanned = owner.is_some() && owner_at(row_idx + 1, col) == owner;
            let mut overridden = false;
            let cells = if owner.is_none() {
                None
            } else {
                let above = sides(owner).map(|s| (s.strokes.bottom, s.overridden.bottom));
                let below = sides(owner_at(row_idx + 1, col))
                    .filter(|_| owner_at(row_idx + 1, col) != owner)
                    .map(|s| (s.strokes.top, s.overridden.top));
                overridden =
                    above.iter().chain(below.iter()).any(|(_, overridden)| *overridden);
                boundary_stroke(above, below)
            };
            let order = priority(&lines.horizontal, row_idx + 1, col, overridden);
            bottom.push(if spanned {
                cells.map(|s| (s, order))
            } else {
                with_lines(&lines.horizontal, row_idx + 1, col, cells).map(|s| (s, order))
            });
        }
        emit_hruns(
            layouter,
            state,
            bottom,
            col_starts,
            resolved_widths,
            row_start_y + row_h,
        );
    }

    // ── Vertical borders, merged across rows via `open_vsegments` ──
    let row_end_y = row_start_y + row_h;
    let mut closed = Vec::new();
    for (x_idx, open) in state.open.iter_mut().enumerate().take(num_cols + 1) {
        let left_owner = if x_idx > 0 { owner_at(row_idx, x_idx - 1) } else { None };
        let right_owner = if x_idx < num_cols { owner_at(row_idx, x_idx) } else { None };
        // Inside a colspan nothing is drawn (`lines.rs::vline_stroke_at_row`).
        let resolved: Option<(Stroke, u8)> = if left_owner.is_some()
            && left_owner == right_owner
        {
            None
        } else {
            let left = sides(left_owner).map(|s| (s.strokes.right, s.overridden.right));
            let right = sides(right_owner).map(|s| (s.strokes.left, s.overridden.left));
            let overridden =
                left.iter().chain(right.iter()).any(|(_, overridden)| *overridden);
            let order = priority(&lines.vertical, x_idx, row_idx, overridden);
            let cells = boundary_stroke(left, right);
            with_lines(&lines.vertical, x_idx, row_idx, cells).map(|s| (s, order))
        };

        let continues = matches!(
            (&*open, &resolved),
            (Some((_, _, open_stroke, open_order)), Some((stroke, order)))
                if open_stroke == stroke && open_order == order
        );
        if continues {
            if let Some(slot) = open.as_mut() {
                slot.1 = row_end_y;
            }
        } else {
            if let Some(done) = open.take() {
                let x = vline_x(x_idx, col_starts, resolved_widths, num_cols);
                closed.push((x, done));
            }
            *open =
                resolved.map(|(stroke, order)| (row_start_y, row_end_y, stroke, order));
        }
    }
    for (x, done) in closed {
        draw_vsegment(layouter, state, x, done);
    }
}

fn draw_vsegment<M: FontMetrics, S: ImageSizer>(
    layouter: &mut super::super::Layouter<M, S>,
    state: &mut BorderState,
    x: f64,
    (y0, y1, stroke, priority): (f64, f64, Stroke, u8),
) {
    let before = layouter.regions.current.current_items.len();
    let thickness = stroke.thickness.resolve_pt(layouter.style.size.val());
    emit_vsegment(layouter, x, y0, y1, stroke);
    state.record(layouter, before, thickness, priority);
}

/// Ordena as células da linha por coluna antes de fundir bordas.
#[allow(clippy::too_many_arguments)]
pub(super) fn emit_placed_row_borders<M: FontMetrics, S: ImageSizer>(
    layouter: &mut super::super::Layouter<M, S>,
    row_idx: usize,
    row_start_y: f64,
    row_h: f64,
    row_cells: &[usize],
    placed_cells: &[PlacedCell],
    grid_owner: &[Vec<Option<usize>>],
    state: &mut BorderState,
    col_starts: &[f64],
    resolved_widths: &[f64],
    num_cols: usize,
    stroke: Option<&Stroke>,
    next_on_same_page: bool,
    prev_on_same_page: bool,
    lines: &GridLines,
) {
    let mut sorted = row_cells.to_vec();
    sorted.sort_by_key(|&idx| placed_cells[idx].col);
    emit_row_borders(
        layouter,
        row_idx,
        row_start_y,
        row_h,
        &sorted,
        placed_cells,
        grid_owner,
        state,
        col_starts,
        resolved_widths,
        num_cols,
        stroke,
        next_on_same_page,
        prev_on_same_page,
        lines,
    );
}

#[cfg(test)]
mod corner_regression {
    use super::*;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::image_sizer::NullImageSizer;
    use crate::entities::introspector::{Introspector, TagIntrospector};
    use comemo::Track;

    #[test]
    fn border_segments_cover_half_thickness_at_both_ends() {
        for thickness in [0.5, 1.0, 3.0] {
            let stroke = Stroke {
                thickness: crate::entities::layout_types::Length::pt(thickness),
                ..Stroke::default()
            };
            let intr = TagIntrospector::empty();
            let intr: &dyn Introspector = &intr;
            let mut layouter =
                Layouter::new(FixedMetrics, NullImageSizer, 12.0, intr.track());
            emit_hsegment(&mut layouter, 20.0, 60.0, 30.0, stroke.clone());
            emit_vsegment(&mut layouter, 20.0, 30.0, 70.0, stroke.clone());
            let items = &layouter.regions.current.current_items;
            assert_eq!(items.len(), 2);
            if let FrameItem::Shape {
                pos,
                kind: ShapeKind::Line { dx, dy },
                width,
                height,
                stroke: emitted,
                ..
            } = &items[0]
            {
                assert_eq!(pos.x.0, 20.0 - thickness / 2.0);
                assert_eq!(pos.y.0, 30.0);
                assert_eq!(*dx, 40.0 + thickness);
                assert_eq!(*dy, 0.0);
                assert_eq!(*width, 40.0 + thickness);
                assert_eq!(*height, 0.0);
                let emitted = emitted.as_ref().unwrap();
                assert_eq!(emitted.thickness, stroke.thickness.resolve_pt(12.0));
                assert_eq!(emitted.cap, stroke.cap);
                assert_eq!(emitted.join, stroke.join);
                assert_eq!(emitted.dash, stroke.dash);
                assert_eq!(emitted.miter_limit, stroke.miter_limit);
                assert_eq!(emitted.specified, stroke.specified);
                assert_eq!(emitted.overhang, stroke.overhang);
                let crate::entities::frame_paint::FramePaint::Solid(color) =
                    &emitted.paint
                else {
                    panic!("solid stroke changed paint kind")
                };
                assert_eq!(color, &Color::rgb(0, 0, 0));
            } else {
                panic!("expected horizontal shape");
            }
            if let FrameItem::Shape {
                pos,
                kind: ShapeKind::Line { dx, dy },
                width,
                height,
                stroke: emitted,
                ..
            } = &items[1]
            {
                assert_eq!(pos.x.0, 20.0);
                assert_eq!(pos.y.0, 30.0 - thickness / 2.0);
                assert_eq!(*dx, 0.0);
                assert_eq!(*dy, 40.0 + thickness);
                assert_eq!(*width, 0.0);
                assert_eq!(*height, 40.0 + thickness);
                let emitted = emitted.as_ref().unwrap();
                assert_eq!(emitted.thickness, stroke.thickness.resolve_pt(12.0));
                assert_eq!(emitted.cap, stroke.cap);
                assert_eq!(emitted.join, stroke.join);
                assert_eq!(emitted.dash, stroke.dash);
                assert_eq!(emitted.miter_limit, stroke.miter_limit);
                assert_eq!(emitted.specified, stroke.specified);
                assert_eq!(emitted.overhang, stroke.overhang);
                let crate::entities::frame_paint::FramePaint::Solid(color) =
                    &emitted.paint
                else {
                    panic!("solid stroke changed paint kind")
                };
                assert_eq!(color, &Color::rgb(0, 0, 0));
            } else {
                panic!("expected vertical shape");
            }
        }
    }

    #[test]
    fn empty_segments_do_not_acquire_a_stroke_extent() {
        let intr = TagIntrospector::empty();
        let intr: &dyn Introspector = &intr;
        let mut layouter =
            Layouter::new(FixedMetrics, NullImageSizer, 12.0, intr.track());
        emit_hsegment(&mut layouter, 20.0, 20.0, 30.0, Stroke::default());
        emit_vsegment(&mut layouter, 20.0, 30.0, 30.0, Stroke::default());
        assert!(layouter.regions.current.current_items.is_empty());
    }
}

#[cfg(test)]
mod d08b3c_tests {
    use super::*;
    #[test]
    fn d08b3c_border_reads_known_stroke_and_known_none() {
        use crate::entities::elements::table_cell::{TableCellResolved, TableCellStage};
        use std::sync::Arc;
        for stroke in [
            Some(Stroke {
                paint: Color::rgb(255, 0, 0).into(),
                thickness: crate::entities::layout_types::Length::pt(2.0),
                ..Stroke::default()
            }),
            None,
        ] {
            let Content::TableCell(c) =
                Content::table_cell(Content::text("a"), None, None, None, None)
            else {
                unreachable!()
            };
            let known = TableCellResolved {
                x: 0,
                y: 0,
                colspan: 1,
                rowspan: 1,
                fill: None,
                stroke: stroke.clone(),
                side_strokes: None,
                align: None,
                inset: Sides::uniform(Length::pt(5.0)),
                breakable: true,
                visual: c.body.clone(),
                stage: TableCellStage::Complete,
                guards: vec![],
            };
            let mut outer = c.as_ref().clone();
            let mut plan = known;
            plan.visual = Content::text("REPLACED");
            outer.resolved = Some(Arc::new(plan));
            assert_eq!(
                cell_effective_stroke(
                    &Content::TableCell(Arc::new(outer)),
                    Some(&Stroke::default())
                ),
                stroke
            );
        }
    }
}

#[cfg(test)]
mod v16_d_boundaries {
    use super::*;
    #[test]
    fn v16_d_raw_wrappers_inherit_without_borrowing_nested_cell_stroke() {
        let grid = Stroke {
            thickness: crate::entities::layout_types::Length::pt(7.0),
            ..Stroke::default()
        };
        let mut nested =
            match Content::table_cell(Content::text("body"), None, None, None, None) {
                Content::TableCell(cell) => cell.as_ref().clone(),
                _ => unreachable!("table_cell constructor"),
            };
        nested.stroke = Some(Stroke {
            thickness: crate::entities::layout_types::Length::pt(2.0),
            ..Stroke::default()
        });
        let nested = Content::TableCell(std::sync::Arc::new(nested));
        assert_eq!(
            cell_effective_stroke(&nested, Some(&grid)).unwrap().thickness,
            crate::entities::layout_types::Length::pt(2.0)
        );
        for body in [
            Content::Empty,
            Content::text("body"),
            Content::styled(nested, Default::default()),
        ] {
            assert_eq!(
                cell_effective_stroke(&body, Some(&grid)).unwrap().thickness,
                crate::entities::layout_types::Length::pt(7.0)
            );
            assert!(cell_effective_stroke(&body, None).is_none());
        }
    }
}

#[cfg(test)]
mod r5_paint_tests {
    use super::*;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::image_sizer::NullImageSizer;
    use crate::entities::introspector::{Introspector, TagIntrospector};
    use comemo::Track;

    #[test]
    fn r5_shared_border_has_one_alpha_contribution_and_outer_edges_survive() {
        let intr = TagIntrospector::empty();
        let intr: &dyn Introspector = &intr;
        let mut layouter =
            Layouter::new(FixedMetrics, NullImageSizer, 12.0, intr.track());
        let cells: Vec<_> = (0..2)
            .map(|row| PlacedCell {
                body: Content::Empty,
                row,
                col: 0,
                colspan: 1,
                rowspan: 1,
            })
            .collect();
        let owners = vec![vec![Some(0)], vec![Some(1)]];
        let stroke = Stroke {
            paint: Color::rgba(0, 0, 0, 128).into(),
            ..Stroke::default()
        };
        let mut open = BorderState::new(2);
        for row in 0..2 {
            emit_row_borders(
                &mut layouter,
                row,
                20.0 + row as f64 * 20.0,
                20.0,
                &[row],
                &cells,
                &owners,
                &mut open,
                &[10.0],
                &[50.0],
                1,
                Some(&stroke),
                row == 0,
                false,
                &GridLines::default(),
            );
        }
        for y in [20.0, 40.0, 60.0] {
            let mut white = 1.0f32;
            for item in &layouter.regions.current.current_items {
                if let FrameItem::Shape {
                    pos,
                    kind: ShapeKind::Line { dx, dy },
                    stroke: Some(s),
                    ..
                } = item
                {
                    if *dy == 0.0 && pos.y.0 == y && pos.x.0 < 30.0 && pos.x.0 + dx > 30.0
                    {
                        let crate::entities::frame_paint::FramePaint::Solid(c) = &s.paint
                        else {
                            panic!("solid border")
                        };
                        white *= 1.0 - c.to_rgba_f32().3;
                    }
                }
            }
            assert!(
                (white - 127.0 / 255.0).abs() < 1e-6,
                "wrong alpha coverage at y={y}: {white}"
            );
        }
    }
}

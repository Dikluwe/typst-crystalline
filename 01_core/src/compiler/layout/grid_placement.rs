//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/grid_placement.md
//! @prompt-hash 2287cb0f
//! @layer L1
//! @updated 2026-10-07
//!
//! P224.C — Placement algorítmico Grid completo.
//! **Fecha DEBT-34e** (colspan/rowspan placement); DEBT-34d (Auto track
//! sizing greediness) FECHADO P233.
//!
//! P234 — `PlacedCell.body` preserva outer cell (`Content::GridCell {...}`
//! ou raw) em vez de strip wrapper. Permite consumer geometric P234
//! `layout_grid` extrair per-cell stroke/fill via match em `placed.body`
//! preservando precedência P230.
//!
//! Algoritmo paridade vanilla `layout/grid/cells.rs`:
//! - Cells `Content::GridCell` com `x`/`y` explícitos → posição fixada.
//! - Cells com `x: None` + `y: None` → auto-placement linear (left-to-right,
//!   top-to-bottom) procurando próxima posição livre.
//! - `colspan: Some(n)` / `rowspan: Some(n)` ocupam N colunas/linhas
//!   adjacentes (default 1).
//! - Conflito (2 cells na mesma posição) → erro hard.
//! - Cells "raw" (não-`GridCell`) tratadas como `colspan=1, rowspan=1`,
//!   sem placement explícito (auto-placement linear).
//!
//! Trabalho L1 puro (algorítmico; não toca layout geometric).
//! Layouter consome `Vec<PlacedCell>` para iteração.

use crate::entities::content::Content;
use crate::entities::source_result::{
    Message, MessageArg, MessageKey, SourceDiagnostic, SourceResult,
};

fn plain(key: MessageKey) -> Message {
    Message::new(key, vec![])
}

fn at(key: MessageKey, line_or_row: usize, column_or_row: usize) -> Message {
    Message::new(
        key,
        vec![MessageArg::Int(line_or_row as i64), MessageArg::Int(column_or_row as i64)],
    )
}

/// `cell would conflict with header also spanning row {row}` with its hint.
pub(super) fn header_conflict_diag(
    span: crate::entities::span::Span,
    row: usize,
) -> SourceDiagnostic {
    SourceDiagnostic::error(
        span,
        Message::new(
            MessageKey::CellConflictsWithHeader,
            vec![MessageArg::Int(row as i64)],
        ),
    )
    .with_hint(plain(MessageKey::TryMovingCellOrHeader))
}
use crate::entities::span::Span;

/// Célula com posição resolvida pós-placement.
///
/// **P234** — `body` preserva outer cell (`Content::GridCell {...}` ou
/// raw) em vez de strip wrapper inner body. Consumer (P234 `layout_grid`)
/// extrai per-cell stroke/fill via match em `body` preservando
/// precedência P230. Para layout do conteúdo interno, consumer faz
/// `match &placed.body { GridCell { body, .. } => body.as_ref(),
/// other => other }`.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedCell {
    /// Outer cell preservado (`Content::GridCell {...}` ou raw).
    pub body: Content,
    /// Linha 0-indexed onde a célula começa.
    pub row: usize,
    /// Coluna 0-indexed onde a célula começa.
    pub col: usize,
    /// Número de colunas ocupadas (>= 1).
    pub colspan: usize,
    /// Número de linhas ocupadas (>= 1).
    pub rowspan: usize,
}

/// Resolve placement de cells dentro de grid de `num_cols` colunas.
///
/// Algoritmo:
/// 1. Pass 1 — placement explicit: cells `GridCell` com `x` ou `y` Some
///    são posicionadas literalmente. Conflito 2-cells na mesma área → erro.
/// 2. Pass 2 — placement auto: cells restantes (sem x/y) são posicionadas
///    em ordem linear procurando primeira posição livre.
///
/// `num_cols` validação: cells com `colspan` excedendo `num_cols` rejeitadas.
#[derive(Clone, Copy)]
enum PlacementPolicy {
    GridExplicitFirst,
    TableDocumentOrder,
    /// Grid cells in document order, as row groups require.
    GridDocumentOrder,
}

#[cfg(test)]
pub(crate) fn place_cells(
    cells: &[Content],
    num_cols: usize,
) -> SourceResult<Vec<PlacedCell>> {
    place_cells_indexed(cells, num_cols)
        .map(|cells| cells.into_iter().map(|(_, cell)| cell).collect())
}

/// Source index, column and row of each placed grid cell.
/// Also lists the free slots of the occupied rows as `(None, column, row)`.
pub(crate) fn place_grid_cells(
    cells: &[Content],
    num_cols: usize,
) -> SourceResult<Vec<(Option<usize>, usize, usize)>> {
    let placed = place_cells_indexed(cells, num_cols)?;
    let rows = placed.iter().map(|(_, p)| p.row + p.rowspan).max().unwrap_or(0);
    let mut taken = vec![vec![false; num_cols]; rows];
    for (_, p) in &placed {
        for row in taken.iter_mut().take(p.row + p.rowspan).skip(p.row) {
            for slot in row.iter_mut().take((p.col + p.colspan).min(num_cols)).skip(p.col)
            {
                *slot = true;
            }
        }
    }
    let mut out: Vec<_> = placed
        .into_iter()
        .filter_map(|(index, p)| index.map(|index| (Some(index), p.col, p.row)))
        .collect();
    for (row, slots) in taken.iter().enumerate() {
        for (col, used) in slots.iter().enumerate() {
            if !used {
                out.push((None, col, row));
            }
        }
    }
    Ok(out)
}

pub(super) fn place_cells_indexed(
    cells: &[Content],
    num_cols: usize,
) -> SourceResult<Vec<(Option<usize>, PlacedCell)>> {
    place_indexed(cells, num_cols, 0, PlacementPolicy::GridExplicitFirst, &mut [])
}

pub(super) fn place_table_cells_indexed(
    cells: &[Content],
    num_cols: usize,
    minimum_rows: usize,
) -> SourceResult<Vec<(Option<usize>, PlacedCell)>> {
    place_indexed(
        cells,
        num_cols,
        minimum_rows,
        PlacementPolicy::TableDocumentOrder,
        &mut [],
    )
}

pub(crate) fn place_table_cells(
    cells: &[Content],
    num_cols: usize,
    minimum_rows: usize,
) -> SourceResult<Vec<PlacedCell>> {
    place(cells, num_cols, minimum_rows, PlacementPolicy::TableDocumentOrder)
}

pub(crate) fn place_table_items(
    items: &[Content],
    columns: usize,
    minimum_rows: usize,
) -> SourceResult<(
    Vec<PlacedCell>,
    Vec<crate::entities::elements::table::TableHeaderRange>,
    usize,
)> {
    place_items(items, columns, minimum_rows, PlacementPolicy::TableDocumentOrder)
}

/// Grid children in document order, headers and footer included.
pub(crate) fn place_grid_items(
    items: &[Content],
    columns: usize,
) -> SourceResult<(
    Vec<PlacedCell>,
    Vec<crate::entities::elements::table::TableHeaderRange>,
    usize,
)> {
    place_items(items, columns, 0, PlacementPolicy::GridDocumentOrder)
}

fn place_items(
    items: &[Content],
    columns: usize,
    minimum_rows: usize,
    policy: PlacementPolicy,
) -> SourceResult<(
    Vec<PlacedCell>,
    Vec<crate::entities::elements::table::TableHeaderRange>,
    usize,
)> {
    let (cells, mut groups) = super::grid::row_groups::ordered_groups(items)?;
    let placed = place_indexed(&cells, columns, minimum_rows, policy, &mut groups)?;
    let rows = placed.iter().map(|(_, c)| c.row + c.rowspan).max().unwrap_or(0);
    let footer = groups.iter().find(|g| g.header.is_none()).map_or(rows, |g| g.start);
    let headers = groups
        .into_iter()
        .filter_map(|g| {
            g.header.map(|(level, repeat)| {
                crate::entities::elements::table::TableHeaderRange {
                    start: g.start,
                    end: g.end,
                    level,
                    repeat,
                }
            })
        })
        .collect();
    Ok((placed.into_iter().map(|(_, cell)| cell).collect(), headers, footer))
}

fn place(
    cells: &[Content],
    num_cols: usize,
    minimum_rows: usize,
    policy: PlacementPolicy,
) -> SourceResult<Vec<PlacedCell>> {
    place_indexed(cells, num_cols, minimum_rows, policy, &mut [])
        .map(|cells| cells.into_iter().map(|(_, cell)| cell).collect())
}

fn place_indexed(
    cells: &[Content],
    num_cols: usize,
    minimum_rows: usize,
    policy: PlacementPolicy,
    groups: &mut [super::grid::row_groups::OrderedGroup],
) -> SourceResult<Vec<(Option<usize>, PlacedCell)>> {
    if num_cols == 0 {
        return Err(vec![SourceDiagnostic::error(
            Span::detached(),
            plain(MessageKey::GridNeedsColumn),
        )]);
    }
    let table = matches!(policy, PlacementPolicy::TableDocumentOrder);
    let document_order = !matches!(policy, PlacementPolicy::GridExplicitFirst);
    let fields = |c: &Content| match c {
        Content::TableCell(e) => {
            if table {
                let (x, y, c, r) = e.placement();
                (x, y, c, r, e.source_span)
            } else {
                (None, None, None, None, Span::detached())
            }
        }
        Content::GridCell(e) => {
            if table {
                (None, None, None, None, Span::detached())
            } else {
                (e.x, e.y, e.colspan, e.rowspan, Span::detached())
            }
        }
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
        | Content::Dynamic(..) => (None, None, None, None, Span::detached()),
    };
    let mut ordered = cells.iter().enumerate().collect::<Vec<_>>();
    if !document_order {
        ordered.sort_by_key(|(_, c)| {
            let (x, y, _, _, _) = fields(c);
            x.is_none() && y.is_none()
        });
    }
    let mut occupied: Vec<Vec<bool>> = Vec::new();
    let mut placed = Vec::new();
    let mut cursor = 0usize;
    let mut group_cursor = None;
    for (source_index, cell) in ordered {
        if let Some(group) = groups.iter_mut().find(|g| g.first == source_index) {
            let mut row = cursor.div_ceil(num_cols);
            while row < occupied.len() && occupied[row].iter().any(|used| *used) {
                row += 1;
            }
            group_cursor = Some((cursor, false));
            group.start = usize::MAX;
            group.end = 0;
            cursor = row.checked_mul(num_cols).ok_or_else(|| {
                vec![SourceDiagnostic::error(
                    Span::detached(),
                    plain(MessageKey::CellPositionTooLarge),
                )]
            })?;
        }
        let group_index = groups
            .iter()
            .position(|g| g.first <= source_index && source_index < g.last);

        let (x, y, cs, rs, span) = fields(cell);
        let colspan = cs.unwrap_or(1).max(1);
        let rowspan = rs.unwrap_or(1).max(1);
        let fail = |message: Message| vec![SourceDiagnostic::error(span, message)];
        if group_index.is_none() {
            if let Some(row) = y {
                let end = row
                    .checked_add(rowspan)
                    .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?;
                if let Some(group) = groups
                    .iter()
                    .find(|g| g.last <= source_index && row < g.end && end > g.start)
                {
                    return Err(vec![header_conflict_diag(span, row.max(group.start))]);
                }
            }
        }
        if x.is_some_and(|c| c >= num_cols) {
            return Err(fail(Message::new(
                MessageKey::CellInvalidColumn,
                vec![MessageArg::Int(x.unwrap() as i64)],
            )));
        }
        let badspan = || {
            vec![SourceDiagnostic::error(span, plain(MessageKey::CellColspanExceeds))
                .with_hint(plain(MessageKey::TryPlacingCellElsewhere))]
        };
        if colspan > num_cols
            || x.is_some_and(|c| c.checked_add(colspan).is_none_or(|end| end > num_cols))
        {
            return Err(badspan());
        }
        let (row, col) = match (x, y) {
            (Some(c), Some(r)) => (r, c),
            (Some(c), None) => (
                if let Some(index) = group_index {
                    let start = if groups[index].start == usize::MAX {
                        cursor / num_cols
                    } else {
                        groups[index].start
                    };
                    start
                        + find_next_free_row(&occupied[start.min(occupied.len())..], c, 1)
                } else {
                    find_next_free_row(&occupied, c, if table { 1 } else { colspan })
                },
                c,
            ),
            (None, Some(r)) => {
                let c = if table {
                    (0..num_cols).find(|&c| r >= occupied.len() || !occupied[r][c])
                } else {
                    Some(0)
                };
                let c = if table {
                    c.ok_or_else(|| {
                        vec![SourceDiagnostic::error(
                            span,
                            Message::new(
                                MessageKey::CellRowFull,
                                vec![MessageArg::Int(r as i64)],
                            ),
                        )
                        .with_hint(plain(MessageKey::TrySpecifyingCellOrder))]
                    })?
                } else {
                    c.unwrap_or(0)
                };
                if c + colspan > num_cols {
                    return Err(badspan());
                }
                (r, c)
            }
            (None, None) => loop {
                let r = cursor / num_cols;
                let c = cursor % num_cols;
                if table {
                    if r >= occupied.len() || !occupied[r][c] {
                        if c + colspan > num_cols {
                            return Err(badspan());
                        }
                        break (r, c);
                    }
                    cursor = cursor
                        .checked_add(1)
                        .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?;
                    continue;
                }
                if c + colspan > num_cols {
                    cursor = cursor
                        .checked_add(num_cols - c)
                        .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?;
                    continue;
                }
                let end = r
                    .checked_add(rowspan)
                    .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?;
                let fits = (r..end).all(|rr| {
                    (c..c + colspan).all(|cc| rr >= occupied.len() || !occupied[rr][cc])
                });
                if fits {
                    break (r, c);
                }
                cursor = cursor
                    .checked_add(1)
                    .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?;
            },
        };
        let end = row
            .checked_add(rowspan)
            .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?;
        end.checked_mul(num_cols)
            .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?;
        if let Some(index) = group_index {
            groups[index].start = groups[index].start.min(row);
            groups[index].end = groups[index].end.max(end);
            if x.is_none() && y.is_none() {
                if let Some((_, automatic)) = &mut group_cursor {
                    *automatic = true;
                }
            }
        } else if let Some(group) = groups
            .iter()
            .find(|g| g.last <= source_index && row < g.end && end > g.start)
        {
            return Err(vec![header_conflict_diag(span, row.max(group.start))]);
        }

        occupied
            .try_reserve(end.saturating_sub(occupied.len()))
            .map_err(|_| fail(plain(MessageKey::CellPositionTooLarge)))?;
        ensure_rows(&mut occupied, end, num_cols);
        for (row_offset, slots) in occupied[row..end].iter().enumerate() {
            let r = row + row_offset;
            for (col_offset, &used) in slots[col..col + colspan].iter().enumerate() {
                let c = col + col_offset;
                if used {
                    let diag = if r == row && c == col {
                        SourceDiagnostic::error(
                            span,
                            at(MessageKey::SecondCellAtPosition, c, r),
                        )
                        .with_hint(plain(MessageKey::TrySpecifyingCellOrder))
                    } else {
                        SourceDiagnostic::error(
                            span,
                            at(MessageKey::CellSpansPlacedCell, c, r),
                        )
                        .with_hint(plain(MessageKey::TrySpecifyingOrderOrSpan))
                    };
                    return Err(vec![diag]);
                }
            }
        }
        for slots in &mut occupied[row..end] {
            slots[col..col + colspan].fill(true);
        }
        placed.push((
            Some(source_index),
            PlacedCell { body: cell.clone(), row, col, colspan, rowspan },
        ));
        if x.is_none() && y.is_none() {
            cursor = row
                .checked_mul(num_cols)
                .and_then(|n| {
                    n.checked_add(if table && colspan == num_cols {
                        colspan.checked_mul(rowspan)?
                    } else {
                        col + colspan
                    })
                })
                .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?;
        }
        if let Some(index) = group_index.filter(|&i| groups[i].last == source_index + 1) {
            let group = &groups[index];
            if placed.iter().any(|(source, p)| {
                source.is_some_and(|source| {
                    (source < group.first || source >= group.last)
                        && p.row < group.end
                        && p.row + p.rowspan > group.start
                })
            }) {
                return Err(fail(plain(MessageKey::HeaderRowsConflictEarlierCell)));
            }
            if groups[..index].iter().any(|g| g.end > group.start) {
                return Err(fail(plain(MessageKey::HeaderGroupsOverlap)));
            }
            for (row_offset, slots) in
                occupied[group.start..group.end].iter_mut().enumerate()
            {
                for (col, used) in slots.iter_mut().enumerate() {
                    if !*used {
                        placed.push((
                            None,
                            PlacedCell {
                                body: Content::Empty,
                                row: group.start + row_offset,
                                col,
                                colspan: 1,
                                rowspan: 1,
                            },
                        ));
                        *used = true;
                    }
                }
            }
            let (outer, automatic) = group_cursor.take().unwrap();
            cursor = if automatic {
                group
                    .end
                    .checked_mul(num_cols)
                    .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?
            } else {
                outer
            };
        }
    }
    if table {
        occupied
            .try_reserve(minimum_rows.saturating_sub(occupied.len()))
            .map_err(|_| {
                vec![SourceDiagnostic::error(
                    Span::detached(),
                    plain(MessageKey::CellPositionTooLarge),
                )]
            })?;
        ensure_rows(&mut occupied, minimum_rows, num_cols);
        for (row, line) in occupied.iter().enumerate() {
            for (col, &used) in line.iter().enumerate() {
                if !used {
                    placed.push((
                        None,
                        PlacedCell {
                            body: Content::Empty,
                            row,
                            col,
                            colspan: 1,
                            rowspan: 1,
                        },
                    ));
                }
            }
        }
        placed.sort_by_key(|(_, c)| (c.row, c.col));
    }
    Ok(placed)
}

/// Procura próxima linha livre na coluna `col_start` (com `colspan` colunas
/// contíguas). Usado pelo pass 1 quando `y: None` mas `x: Some`.
fn find_next_free_row(occupied: &[Vec<bool>], col_start: usize, colspan: usize) -> usize {
    for r in 0..=occupied.len() {
        if r == occupied.len() {
            return r; // próxima linha não-ocupada.
        }
        let mut all_free = true;
        for c in col_start..col_start + colspan {
            if c < occupied[r].len() && occupied[r][c] {
                all_free = false;
                break;
            }
        }
        if all_free {
            return r;
        }
    }
    occupied.len()
}

/// Garante que `occupied` tem pelo menos `target_rows` linhas; expande
/// preenchendo com `false`.
fn ensure_rows(occupied: &mut Vec<Vec<bool>>, target_rows: usize, num_cols: usize) {
    while occupied.len() < target_rows {
        occupied.push(vec![false; num_cols]);
    }
}

pub(crate) fn table_groups(
    e: &crate::entities::elements::table::TableElem,
    cols: usize,
) -> SourceResult<(Vec<Content>, usize, usize)> {
    super::grid::row_groups::table_groups(e, cols)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p224_placement_auto_linear() {
        // 4 cells raw → posicionadas (0,0) (0,1) (1,0) (1,1) em 2 cols.
        let cells = vec![
            Content::text("A"),
            Content::text("B"),
            Content::text("C"),
            Content::text("D"),
        ];
        let placed = place_cells(&cells, 2).unwrap();
        assert_eq!(placed.len(), 4);
        assert_eq!((placed[0].row, placed[0].col), (0, 0));
        assert_eq!((placed[1].row, placed[1].col), (0, 1));
        assert_eq!((placed[2].row, placed[2].col), (1, 0));
        assert_eq!((placed[3].row, placed[3].col), (1, 1));
    }

    #[test]
    fn p224_placement_explicit_x_y() {
        // GridCell { x: Some(1), y: Some(1) } → posicionada literal.
        let cells = vec![Content::GridCell(std::sync::Arc::new(
            crate::entities::elements::grid_cell::GridCellElem {
                body: Content::text("X"),
                x: Some(1),
                y: Some(1),
                colspan: None,
                rowspan: None,
                stroke: None,
                side_strokes: None,
                fill: None,
                align: None,
                inset: None,
                breakable: None,
            },
        ))];
        let placed = place_cells(&cells, 2).unwrap();
        assert_eq!(placed.len(), 1);
        assert_eq!((placed[0].row, placed[0].col), (1, 1));
    }

    #[test]
    fn p224_placement_colspan_ocupa_adjacente() {
        // GridCell colspan=2 ocupa 2 colunas; cell auto seguinte vai p/ row 1.
        let cells = vec![
            Content::GridCell(std::sync::Arc::new(
                crate::entities::elements::grid_cell::GridCellElem {
                    body: Content::text("WIDE"),
                    x: None,
                    y: None,
                    colspan: Some(2),
                    rowspan: None,
                    stroke: None,
                    side_strokes: None,
                    fill: None,
                    align: None,
                    inset: None,
                    breakable: None,
                },
            )),
            Content::text("next"),
        ];
        let placed = place_cells(&cells, 2).unwrap();
        assert_eq!(placed.len(), 2);
        assert_eq!(placed[0].colspan, 2);
        assert_eq!((placed[0].row, placed[0].col), (0, 0));
        assert_eq!((placed[1].row, placed[1].col), (1, 0));
    }

    #[test]
    fn p224_placement_rowspan_ocupa_linhas() {
        // GridCell rowspan=2 + cell raw em (1,0) conflito? Não — cell raw
        // wrap para (1,1) porque (1,0) está ocupada por rowspan.
        // Wait — placement auto: cursor avança col por col. Após cell 1
        // (rowspan=2 em (0,0)+(1,0)), cursor está em col=1. cell 2 vai
        // p/ (0,1). cell 3 vai p/ (1,1).
        let cells = vec![
            Content::GridCell(std::sync::Arc::new(
                crate::entities::elements::grid_cell::GridCellElem {
                    body: Content::text("TALL"),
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
                },
            )),
            Content::text("b"),
            Content::text("c"),
        ];
        let placed = place_cells(&cells, 2).unwrap();
        assert_eq!(placed.len(), 3);
        assert_eq!(placed[0].rowspan, 2);
        assert_eq!((placed[0].row, placed[0].col), (0, 0));
        assert_eq!((placed[1].row, placed[1].col), (0, 1));
        assert_eq!((placed[2].row, placed[2].col), (1, 1));
    }

    #[test]
    fn p224_placement_conflito_explicit_explicit_rejeita() {
        let cells = vec![
            Content::GridCell(std::sync::Arc::new(
                crate::entities::elements::grid_cell::GridCellElem {
                    body: Content::text("X"),
                    x: Some(0),
                    y: Some(0),
                    colspan: None,
                    rowspan: None,
                    stroke: None,
                    side_strokes: None,
                    fill: None,
                    align: None,
                    inset: None,
                    breakable: None,
                },
            )),
            Content::GridCell(std::sync::Arc::new(
                crate::entities::elements::grid_cell::GridCellElem {
                    body: Content::text("Y"),
                    x: Some(0),
                    y: Some(0),
                    colspan: None,
                    rowspan: None,
                    stroke: None,
                    side_strokes: None,
                    fill: None,
                    align: None,
                    inset: None,
                    breakable: None,
                },
            )),
        ];
        let r = place_cells(&cells, 2);
        assert!(r.is_err(), "conflito 2-cells em (0,0) deve falhar");
    }

    #[test]
    fn p224_placement_colspan_excede_num_cols_rejeita() {
        let cells = vec![Content::GridCell(std::sync::Arc::new(
            crate::entities::elements::grid_cell::GridCellElem {
                body: Content::text("HUGE"),
                x: None,
                y: None,
                colspan: Some(5),
                rowspan: None,
                stroke: None,
                side_strokes: None,
                fill: None,
                align: None,
                inset: None,
                breakable: None,
            },
        ))];
        let r = place_cells(&cells, 2);
        assert!(r.is_err(), "colspan=5 > num_cols=2 deve falhar");
    }

    #[test]
    fn p224_placement_mistura_auto_e_explicit() {
        // (0,0) raw → cell A
        // (0,1) explicit → cell B
        // auto next → (1,0) cell C
        let cells = vec![
            Content::text("A"),
            Content::GridCell(std::sync::Arc::new(
                crate::entities::elements::grid_cell::GridCellElem {
                    body: Content::text("B"),
                    x: Some(1),
                    y: Some(0),
                    colspan: None,
                    rowspan: None,
                    stroke: None,
                    side_strokes: None,
                    fill: None,
                    align: None,
                    inset: None,
                    breakable: None,
                },
            )),
            Content::text("C"),
        ];
        let placed = place_cells(&cells, 2).unwrap();
        assert_eq!(placed.len(), 3);
        // Pass 1: explicit cell B em (0,1).
        // Pass 2: auto A em (0,0), C em (1,0).
        let positions: Vec<(usize, usize)> =
            placed.iter().map(|p| (p.row, p.col)).collect();
        // Order of placed depends on processing order: explicit first then auto.
        assert!(positions.contains(&(0, 1)), "B em (0,1)");
        assert!(positions.contains(&(0, 0)), "A em (0,0)");
        assert!(positions.contains(&(1, 0)), "C em (1,0)");
    }

    // ── P822 — mensagens de erro em paridade verbatim com o vanilla ─────
    // Achado #9(b) de P810. Referências vanilla
    // (`typst-library/src/layout/grid/resolve.rs`):
    // - conflito célula↔célula: resolve.rs:1500-1504;
    // - span sobre célula prévia: resolve.rs:1522-1530;
    // - coluna inválida: resolve.rs:2221-2225;
    // - colspan overflow: resolve.rs:1413-1419.
    // Mensagens e hints medidos nos dois binários (sonda P822, temp/p822/).

    /// Helper local dos testes P822: constrói `Content::GridCell` com os
    /// campos de placement pedidos (cosméticos a None).
    fn p822_cell(
        x: Option<usize>,
        y: Option<usize>,
        colspan: Option<usize>,
        rowspan: Option<usize>,
    ) -> Content {
        Content::GridCell(std::sync::Arc::new(
            crate::entities::elements::grid_cell::GridCellElem {
                body: Content::text("C"),
                x,
                y,
                colspan,
                rowspan,
                stroke: None,
                side_strokes: None,
                fill: None,
                align: None,
                inset: None,
                breakable: None,
            },
        ))
    }

    #[test]
    fn p822_conflito_segunda_celula_mensagem_vanilla() {
        let cells = vec![
            p822_cell(Some(0), Some(0), None, None),
            p822_cell(Some(0), Some(0), None, None),
        ];
        let err = place_cells(&cells, 2).unwrap_err();
        assert_eq!(
            err[0].described(),
            "SecondCellAtPosition(0, 0)",
            "paridade vanilla resolve.rs:1502"
        );
        assert_eq!(
            err[0].described_hints(),
            vec!["TrySpecifyingCellOrder".to_string()],
            "hint em paridade vanilla resolve.rs:1503"
        );
    }

    #[test]
    fn p822_span_sobre_celula_previa_mensagem_vanilla() {
        // A em (1,0); B em (0,0) com colspan=2 — a origem de B está livre,
        // mas a posição spanned (1,0) está ocupada.
        let cells = vec![
            p822_cell(Some(1), Some(0), None, None),
            p822_cell(Some(0), Some(0), Some(2), None),
        ];
        let err = place_cells(&cells, 2).unwrap_err();
        assert_eq!(
            err[0].described(),
            "CellSpansPlacedCell(1, 0)",
            "paridade vanilla resolve.rs:1524-1526"
        );
        assert_eq!(
            err[0].described_hints(),
            vec!["TrySpecifyingOrderOrSpan".to_string()],
            "hint em paridade vanilla resolve.rs:1527-1528"
        );
    }

    #[test]
    fn p822_coluna_invalida_mensagem_vanilla() {
        // x explícito fora da grid: erro dedicado, sem hint (medido no
        // vanilla — sonda P822, caso e_invalid_column).
        let cells = vec![p822_cell(Some(5), Some(0), None, None)];
        let err = place_cells(&cells, 2).unwrap_err();
        assert_eq!(
            err[0].described(),
            "CellInvalidColumn(5)",
            "paridade vanilla resolve.rs:2223"
        );
        assert!(err[0].described_hints().is_empty(), "vanilla não emite hint aqui");
    }

    #[test]
    fn p822_colspan_overflow_explicito_mensagem_vanilla() {
        // x=1 + colspan=2 em grid de 2 colunas (cabe a coluna, não o span).
        let cells = vec![p822_cell(Some(1), None, Some(2), None)];
        let err = place_cells(&cells, 2).unwrap_err();
        assert_eq!(
            err[0].described(),
            "CellColspanExceeds",
            "paridade vanilla resolve.rs:1415"
        );
        assert_eq!(
            err[0].described_hints(),
            vec!["TryPlacingCellElsewhere".to_string()],
            "hint em paridade vanilla resolve.rs:1416-1417"
        );
    }

    #[test]
    fn p822_colspan_overflow_auto_mensagem_vanilla() {
        let cells = vec![p822_cell(None, None, Some(5), None)];
        let err = place_cells(&cells, 2).unwrap_err();
        assert_eq!(
            err[0].described(),
            "CellColspanExceeds",
            "paridade vanilla resolve.rs:1415"
        );
        assert_eq!(
            err[0].described_hints(),
            vec!["TryPlacingCellElsewhere".to_string()],
            "hint em paridade vanilla resolve.rs:1416-1417"
        );
    }

    // ── P1043: Pares de independência testcase() para grid_placement.rs:85 ───

    #[test]
    fn p1043_grid_placement_x_only_isolada() {
        // C1=T, C2=F: e.x.is_some() && e.y.is_none() -> explicit
        let cells = vec![p822_cell(Some(1), None, None, None)];
        let placed = place_cells(&cells, 2).unwrap();
        assert_eq!(placed[0].col, 1);
        assert_eq!(placed[0].row, 0);
    }

    #[test]
    fn p1043_grid_placement_y_only_isolada() {
        // C1=F, C2=T: e.x.is_none() && e.y.is_some() -> explicit
        let cells = vec![p822_cell(None, Some(1), None, None)];
        let placed = place_cells(&cells, 2).unwrap();
        assert_eq!(placed[0].col, 0);
        assert_eq!(placed[0].row, 1);
    }

    #[test]
    fn p1043_grid_placement_auto_isolada() {
        // C1=F, C2=F: e.x.is_none() && e.y.is_none() -> auto
        let cells = vec![p822_cell(None, None, None, None)];
        let placed = place_cells(&cells, 2).unwrap();
        assert_eq!(placed[0].col, 0);
        assert_eq!(placed[0].row, 0);
    }
}

#[cfg(test)]
mod v16_d_boundaries {
    use super::*;
    use crate::entities::elements::grid_cell::GridCellElem;
    use std::sync::Arc;
    fn grid(x: Option<usize>, y: Option<usize>, span: Option<usize>) -> Content {
        Content::GridCell(Arc::new(GridCellElem {
            body: Content::text("grid"),
            x,
            y,
            colspan: span,
            rowspan: span,
            stroke: None,
            side_strokes: None,
            fill: None,
            align: None,
            inset: None,
            breakable: None,
        }))
    }
    #[test]
    fn v16_d_wrong_policy_cells_are_raw_unit_origins() {
        let wrong_grid = grid(Some(usize::MAX), Some(usize::MAX), Some(usize::MAX));
        let wrong_table = Content::table_cell(
            Content::text("table"),
            Some(usize::MAX),
            Some(usize::MAX),
            Some(usize::MAX),
            Some(usize::MAX),
        );
        for (wrong, policy) in [
            (wrong_grid, PlacementPolicy::TableDocumentOrder),
            (wrong_table, PlacementPolicy::GridExplicitFirst),
        ] {
            let placed = place(&[wrong, Content::text("next")], 2, 0, policy).unwrap();
            assert_eq!(
                (placed[0].row, placed[0].col, placed[0].colspan, placed[0].rowspan),
                (0, 0, 1, 1)
            );
            assert_eq!((placed[1].row, placed[1].col), (0, 1));
            assert!(!placed[0].body.plain_text().is_empty());
        }
    }
    #[test]
    fn v16_d_policies_keep_document_order_conflict_and_explicit_first_distinct() {
        let grid_result =
            place_cells(&[Content::text("auto"), grid(Some(0), Some(0), None)], 2)
                .unwrap();
        assert_eq!(grid_result[0].body.plain_text(), "grid");
        assert_eq!((grid_result[1].row, grid_result[1].col), (0, 1));
        let explicit =
            Content::table_cell(Content::text("table"), Some(0), Some(0), None, None);
        let errors =
            place_table_cells(&[Content::text("auto"), explicit], 2, 0).unwrap_err();
        assert_eq!(errors[0].described().as_str(), "SecondCellAtPosition(0, 0)");
        assert!(!errors[0].described_hints().is_empty());
    }
    #[test]
    fn v16_d_matching_table_overflow_keeps_causal_span() {
        let id = crate::entities::file_id::FileId::from_raw(
            std::num::NonZeroU16::new(1).unwrap(),
        );
        let span = Span::from_range(id, 3..9);
        let mut cell = match Content::table_cell(
            Content::Empty,
            Some(0),
            Some(usize::MAX),
            None,
            Some(2),
        ) {
            Content::TableCell(cell) => cell.as_ref().clone(),
            _ => unreachable!("table_cell constructor"),
        };
        cell.source_span = span;
        let errors =
            place_table_cells(&[Content::TableCell(Arc::new(cell))], 1, 0).unwrap_err();
        assert_eq!(errors[0].span, span);
        assert_eq!(errors[0].described().as_str(), "CellPositionTooLarge");
    }
}

#[cfg(test)]
mod physical_page_placement_routes {
    use super::*;
    use crate::entities::elements::grid_cell::GridCellElem;
    use std::sync::Arc;

    #[test]
    fn physical_page_grid_placement_routes_follow_explicit_first_source_indices() {
        let explicit = Content::GridCell(Arc::new(GridCellElem {
            body: Content::text("explicit"),
            x: Some(0),
            y: Some(0),
            colspan: None,
            rowspan: None,
            stroke: None,
            side_strokes: None,
            fill: None,
            align: None,
            inset: None,
            breakable: None,
        }));
        let cells =
            [Content::text("first source"), explicit, Content::text("last source")];
        let placed = place_cells_indexed(&cells, 2).unwrap();
        assert_eq!(
            placed.iter().map(|(index, _)| *index).collect::<Vec<_>>(),
            vec![Some(1), Some(0), Some(2)]
        );
        assert_eq!(
            placed
                .iter()
                .map(|(_, cell)| (cell.row, cell.col))
                .collect::<Vec<_>>(),
            vec![(0, 0), (0, 1), (1, 0)]
        );
        assert_eq!(
            placed
                .iter()
                .map(|(_, cell)| cell.body.plain_text())
                .collect::<Vec<_>>(),
            vec!["explicit", "first source", "last source"]
        );
    }

    #[test]
    fn physical_page_table_holes_have_no_source_route_after_coordinate_sort() {
        let cells =
            [Content::table_cell(Content::text("source"), Some(1), Some(1), None, None)];
        let placed =
            place_indexed(&cells, 2, 2, PlacementPolicy::TableDocumentOrder, &mut [])
                .unwrap();
        assert_eq!(placed.len(), 4);
        assert_eq!(
            placed.iter().map(|(index, _)| *index).collect::<Vec<_>>(),
            vec![None, None, None, Some(0)]
        );
        assert_eq!(placed[3].1.body.plain_text(), "source");
        assert_eq!(
            placed
                .iter()
                .map(|(_, cell)| (cell.row, cell.col))
                .collect::<Vec<_>>(),
            vec![(0, 0), (0, 1), (1, 0), (1, 1)]
        );
    }
}

#[cfg(test)]
mod ordered_header_tests {
    use super::*;
    #[test]
    fn issue_8954_ranges_follow_occupied_spans_and_whole_rows() {
        let prefix =
            Content::table_cell(Content::text("prefix"), None, None, None, Some(2));
        let header = Content::table_header(
            Content::table_cell(Content::text("head"), None, None, Some(2), Some(2)),
            true,
        );
        let (cells, groups, _) =
            place_table_items(&[prefix, header, Content::text("after")], 2, 0).unwrap();
        assert_eq!((groups[0].start, groups[0].end), (2, 4));
        let after = cells.iter().find(|c| c.body.plain_text() == "after").unwrap();
        assert_eq!((after.row, after.col), (4, 0));
    }
    #[test]
    fn issue_8954_adjacent_equal_levels_retain_two_ranges() {
        let (cells, groups, _) = place_table_items(
            &[
                Content::table_header(Content::text("A"), true),
                Content::table_header(Content::text("B"), true),
                Content::text("C"),
            ],
            1,
            0,
        )
        .unwrap();
        assert_eq!(
            groups.iter().map(|g| (g.start, g.end)).collect::<Vec<_>>(),
            vec![(0, 1), (1, 2)]
        );
        assert_eq!(
            cells.iter().map(|c| c.body.plain_text()).collect::<Vec<_>>(),
            vec!["A", "B", "C"]
        );
    }
    #[test]
    fn issue_8954_body_cannot_enter_header_padding() {
        let error = place_table_items(
            &[
                Content::table_header(Content::text("A"), true),
                Content::table_cell(Content::text("B"), Some(1), Some(0), None, None),
            ],
            2,
            0,
        )
        .unwrap_err();
        assert!(error[0].described().contains("ConflictsWithHeader"));
    }
    #[test]
    fn issue_8954_positioned_header_keeps_outer_auto_cursor() {
        let (cells, groups, _) = place_table_items(
            &[
                Content::table_header(
                    Content::table_cell(Content::text("A"), Some(1), Some(2), None, None),
                    true,
                ),
                Content::text("B"),
                Content::text("C"),
            ],
            2,
            0,
        )
        .unwrap();
        assert_eq!((groups[0].start, groups[0].end), (2, 3));
        for (text, row, col) in [("A", 2, 1), ("B", 0, 0), ("C", 0, 1)] {
            let cell = cells.iter().find(|c| c.body.plain_text() == text).unwrap();
            assert_eq!((cell.row, cell.col), (row, col));
        }
    }
}

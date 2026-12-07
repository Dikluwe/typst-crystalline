//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/grid_placement.md
//! @prompt-hash 2af9c896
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
    TableDocumentOrder,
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
    if cells.iter().any(|c| {
        matches!(c.source_body(), Content::GridHeader(_) | Content::GridFooter(_))
    }) {
        place_grid_items(cells, num_cols)?;
    }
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
    place_indexed(cells, num_cols, 0, PlacementPolicy::GridDocumentOrder)
}

pub(super) fn place_table_cells_indexed(
    cells: &[Content],
    num_cols: usize,
    minimum_rows: usize,
) -> SourceResult<Vec<(Option<usize>, PlacedCell)>> {
    place_indexed(cells, num_cols, minimum_rows, PlacementPolicy::TableDocumentOrder)
}

pub(crate) fn place_table_cells(
    cells: &[Content],
    num_cols: usize,
    minimum_rows: usize,
) -> SourceResult<Vec<PlacedCell>> {
    place(cells, num_cols, minimum_rows, PlacementPolicy::TableDocumentOrder)
}

#[cfg(test)]
pub(crate) fn place_table_items(
    items: &[Content],
    columns: usize,
    minimum_rows: usize,
) -> SourceResult<(
    Vec<PlacedCell>,
    Vec<crate::entities::elements::table::TableHeaderRange>,
    usize,
)> {
    place_table_items_with_lines(items, columns, minimum_rows)
        .map(|(cells, headers, footer, _)| (cells, headers, footer))
}

/// Table children in document order with their lines at resolved positions.
pub(crate) fn place_table_items_with_lines(
    items: &[Content],
    columns: usize,
    minimum_rows: usize,
) -> SourceResult<PlacedItems> {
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
    place_grid_items_with_lines(items, columns)
        .map(|(cells, headers, footer, _)| (cells, headers, footer))
}

/// Grid children in document order with their lines at resolved positions.
pub(crate) fn place_grid_items_with_lines(
    items: &[Content],
    columns: usize,
) -> SourceResult<PlacedItems> {
    place_items(items, columns, 0, PlacementPolicy::GridDocumentOrder)
}

/// Placed cells, header ranges, first footer row and resolved lines.
pub(crate) type PlacedItems = (
    Vec<PlacedCell>,
    Vec<crate::entities::elements::table::TableHeaderRange>,
    usize,
    Vec<Content>,
);

fn is_line(content: &Content) -> bool {
    matches!(
        content,
        Content::GridHLine(_)
            | Content::GridVLine(_)
            | Content::TableHLine(_)
            | Content::TableVLine(_)
    )
}

fn resolve_line(
    line: &Content,
    auto_index: usize,
    first_available_row: usize,
    columns: usize,
) -> (Content, bool) {
    let below = auto_index.checked_sub(1).map_or(0, |last| last / columns + 1);
    let after = auto_index
        .checked_sub(1)
        .filter(|_| auto_index > first_available_row * columns)
        .map_or(0, |last| last % columns + 1);
    let top = |position: &mut ecow::EcoString| {
        if position == "auto" {
            *position = ecow::EcoString::from("top");
        }
    };
    let start = |position: &mut ecow::EcoString| {
        if position == "auto" {
            *position = ecow::EcoString::from("start");
        }
    };
    let mut line = line.clone();
    let mut auto = false;
    if let Content::GridHLine(e) = &mut line {
        let h = std::sync::Arc::make_mut(e);
        auto = h.row == usize::MAX;
        if auto {
            h.row = below;
        }
        top(&mut h.position);
    } else if let Content::TableHLine(e) = &mut line {
        let h = std::sync::Arc::make_mut(e);
        auto = h.row == usize::MAX;
        if auto {
            h.row = below;
        }
        top(&mut h.position);
    } else if let Content::GridVLine(e) = &mut line {
        let v = std::sync::Arc::make_mut(e);
        if v.col == usize::MAX {
            v.col = after;
        }
        start(&mut v.position);
    } else if let Content::TableVLine(e) = &mut line {
        let v = std::sync::Arc::make_mut(e);
        if v.col == usize::MAX {
            v.col = after;
        }
        start(&mut v.position);
    }
    (line, auto)
}

fn place_items(
    items: &[Content],
    columns: usize,
    minimum_rows: usize,
    policy: PlacementPolicy,
) -> SourceResult<PlacedItems> {
    let (cells, groups) = super::grid::row_groups::ordered_groups(items)?;
    if columns == 0 {
        return Err(vec![detached(plain(MessageKey::GridNeedsColumn))]);
    }
    let table = matches!(policy, PlacementPolicy::TableDocumentOrder);
    let mut grid = GroupedGrid {
        columns,
        slots: Vec::new(),
        header_rows: Vec::new(),
    };
    let mut placed: Vec<PlacedCell> = Vec::new();
    let mut headers: Vec<crate::entities::elements::table::TableHeaderRange> = Vec::new();
    let mut footer: Option<(usize, usize, Span)> = None;
    let mut auto_index = 0usize;
    let mut index = 0usize;
    let mut lines: Vec<(Content, bool)> = Vec::new();
    while index < cells.len() {
        let group = groups.iter().find(|g| g.first == index);
        let members = group.map_or(index..index + 1, |g| g.first..g.last);
        let first_available_row =
            if group.is_some() { grid.next_empty_row(auto_index) } else { 0 };
        let mut local_auto = if group.is_some() {
            first_available_row.checked_mul(columns).ok_or_else(too_large)?
        } else {
            auto_index
        };
        let mut range: Option<(usize, usize)> = None;
        let mut had_auto_cells = false;
        let group_lines = lines.len();
        let mut top_lines_end: Option<usize> = None;
        for cell in &cells[members.clone()] {
            if is_line(cell) {
                let line_row = if group.is_some() { first_available_row } else { 0 };
                lines.push(resolve_line(cell, local_auto, line_row, columns));
                continue;
            }
            let (x, y, cs, rs, span) = cell_fields(cell, table);
            let colspan = cs.unwrap_or(1).max(1);
            let rowspan = rs.unwrap_or(1).max(1);
            let fail = |message: Message| vec![SourceDiagnostic::error(span, message)];
            let spanned = |mut diag: SourceDiagnostic| {
                diag.span = span;
                vec![diag]
            };
            had_auto_cells |= x.is_none() && y.is_none();
            let resolved = grid
                .resolve_position(
                    (x, y, colspan, rowspan),
                    !headers.is_empty(),
                    footer.map(|(start, end, _)| (start, end)),
                    &mut local_auto,
                    first_available_row,
                    group.is_some(),
                )
                .map_err(spanned)?;
            if group.is_none() {
                auto_index = local_auto;
            }
            let col = resolved % columns;
            let row = resolved / columns;
            if colspan > columns - col {
                return Err(fail(plain(MessageKey::CellColspanExceeds))
                    .into_iter()
                    .map(|d| d.with_hint(plain(MessageKey::TryPlacingCellElsewhere)))
                    .collect());
            }
            let largest = columns
                .checked_mul(rowspan - 1)
                .and_then(|offset| resolved.checked_add(offset))
                .and_then(|last| last.checked_add(colspan - 1))
                .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?;
            if let Some(g) = group {
                range = Some(
                    grid.expand_group(
                        range,
                        g.header.is_some(),
                        first_available_row,
                        row,
                        rowspan,
                    )
                    .map_err(spanned)?,
                );
            }
            if largest >= grid.slots.len() {
                let len = largest
                    .checked_add(1)
                    .and_then(|len| len.checked_next_multiple_of(columns))
                    .ok_or_else(|| fail(plain(MessageKey::CellPositionTooLarge)))?;
                grid.slots
                    .try_reserve(len - grid.slots.len())
                    .map_err(|_| fail(plain(MessageKey::CellPositionTooLarge)))?;
                grid.slots.resize(len, false);
            }
            for r in 0..rowspan {
                for c in 0..colspan {
                    let slot = resolved + r * columns + c;
                    if grid.slots[slot] {
                        let diag = if r == 0 && c == 0 {
                            SourceDiagnostic::error(
                                span,
                                at(MessageKey::SecondCellAtPosition, col, row),
                            )
                            .with_hint(plain(MessageKey::TrySpecifyingCellOrder))
                        } else {
                            SourceDiagnostic::error(
                                span,
                                at(MessageKey::CellSpansPlacedCell, col + c, row + r),
                            )
                            .with_hint(plain(MessageKey::TrySpecifyingOrderOrSpan))
                        };
                        return Err(vec![diag]);
                    }
                    grid.slots[slot] = true;
                }
            }
            if group.is_some()
                && top_lines_end.is_none()
                && local_auto > first_available_row * columns
            {
                top_lines_end = Some(lines.len());
            }
            placed.push(PlacedCell { body: cell.clone(), row, col, colspan, rowspan });
        }
        if let (Some(_), Some((start, _))) = (group, range) {
            let end = top_lines_end.unwrap_or(lines.len());
            for (line, auto) in &mut lines[group_lines..end] {
                if !*auto {
                    continue;
                }
                if let Content::GridHLine(h) = line {
                    std::sync::Arc::make_mut(h).row = start;
                } else if let Content::TableHLine(h) = line {
                    std::sync::Arc::make_mut(h).row = start;
                }
            }
        }
        if let (Some(g), Some((start, end))) = (group, range) {
            if had_auto_cells {
                auto_index = end.checked_mul(columns).ok_or_else(too_large)?;
            }
            for row in start..end {
                for col in 0..columns {
                    let slot = row * columns + col;
                    if !grid.slots[slot] {
                        grid.slots[slot] = true;
                        placed.push(PlacedCell {
                            body: Content::Empty,
                            row,
                            col,
                            colspan: 1,
                            rowspan: 1,
                        });
                    }
                }
            }
            match g.header {
                Some((level, repeat)) => {
                    if grid.header_rows.len() < end {
                        grid.header_rows.resize(end, false);
                    }
                    grid.header_rows[start..end].fill(true);
                    headers.push(crate::entities::elements::table::TableHeaderRange {
                        start,
                        end,
                        level,
                        repeat,
                    });
                }
                None => footer = Some((start, end, g.span)),
            }
        }
        index = members.end;
    }
    let rows = (grid.slots.len() / columns).max(if table { minimum_rows } else { 0 });
    if let Some((_, end, span)) = footer {
        if end != rows {
            return Err(vec![SourceDiagnostic::error(
                span,
                plain(MessageKey::FooterMustEndAtLastRow),
            )]);
        }
    }
    if table {
        grid.slots.resize(rows * columns, false);
        for (slot, used) in grid.slots.iter().enumerate() {
            if !used {
                placed.push(PlacedCell {
                    body: Content::Empty,
                    row: slot / columns,
                    col: slot % columns,
                    colspan: 1,
                    rowspan: 1,
                });
            }
        }
        placed.sort_by_key(|c| (c.row, c.col));
    }
    headers.sort_by_key(|h| h.start);
    let footer = footer.map_or(rows, |(start, _, _)| start);
    Ok((placed, headers, footer, lines.into_iter().map(|(line, _)| line).collect()))
}

fn too_large() -> Vec<SourceDiagnostic> {
    vec![detached(plain(MessageKey::CellPositionTooLarge))]
}

fn detached(message: Message) -> SourceDiagnostic {
    SourceDiagnostic::error(Span::detached(), message)
}

/// Occupied positions of a grid whose row groups are resolved in document
/// order, row-major with `columns` slots per row.
struct GroupedGrid {
    columns: usize,
    slots: Vec<bool>,
    header_rows: Vec<bool>,
}

impl GroupedGrid {
    fn taken(&self, index: usize) -> bool {
        self.slots.get(index).copied().unwrap_or(false)
    }

    fn is_header_row(&self, row: usize) -> bool {
        self.header_rows.get(row).copied().unwrap_or(false)
    }

    fn row_has_cells(&self, row: usize) -> bool {
        (0..self.columns).any(|col| self.taken(row * self.columns + col))
    }

    fn next_empty_row(&self, auto_index: usize) -> usize {
        let mut row = auto_index.div_ceil(self.columns);
        while (row + 1) * self.columns <= self.slots.len() && self.row_has_cells(row) {
            row += 1;
        }
        row
    }

    fn next_available(
        &self,
        footer: Option<(usize, usize)>,
        initial: usize,
        skip_rows: bool,
    ) -> Result<usize, SourceDiagnostic> {
        let columns = self.columns;
        let mut index = initial;
        loop {
            if self.taken(index) {
                index = index
                    .checked_add(if skip_rows { columns } else { 1 })
                    .ok_or_else(|| detached(plain(MessageKey::CellPositionTooLarge)))?;
            } else if self.is_header_row(index / columns) {
                index = if skip_rows {
                    index + columns
                } else {
                    (index + 1).next_multiple_of(columns)
                };
            } else if let Some((_, end)) = footer
                .filter(|(start, end)| index >= start * columns && index < end * columns)
            {
                index = end * columns + if skip_rows { initial % columns } else { 0 };
            } else {
                return Ok(index);
            }
        }
    }

    fn check_conflicting_row(
        &self,
        has_headers: bool,
        footer: Option<(usize, usize)>,
        y: usize,
        rowspan: usize,
    ) -> Result<(), SourceDiagnostic> {
        if has_headers {
            if let Some(row) = (y..y + rowspan).find(|&row| self.is_header_row(row)) {
                return Err(header_conflict_diag(Span::detached(), row));
            }
        }
        if let Some((start, end)) =
            footer.filter(|(start, end)| y < *end && y + rowspan > *start)
        {
            let row =
                (y..y + rowspan).find(|row| (start..end).contains(row)).unwrap_or(y);
            return Err(detached(Message::new(
                MessageKey::CellConflictsWithFooter,
                vec![MessageArg::Int(row as i64)],
            ))
            .with_hint(plain(MessageKey::TryReducingRowspanOrMovingFooter)));
        }
        Ok(())
    }

    fn resolve_position(
        &self,
        (x, y, colspan, rowspan): (Option<usize>, Option<usize>, usize, usize),
        has_headers: bool,
        footer: Option<(usize, usize)>,
        auto_index: &mut usize,
        first_available_row: usize,
        in_group: bool,
    ) -> Result<usize, SourceDiagnostic> {
        let columns = self.columns;
        let index = |x: usize, y: usize| {
            y.checked_mul(columns)
                .and_then(|row| row.checked_add(x))
                .ok_or_else(|| detached(plain(MessageKey::CellPositionTooLarge)))
        };
        match (x, y) {
            (None, None) => {
                let resolved = self.next_available(footer, *auto_index, false)?;
                *auto_index = if colspan == columns {
                    resolved + colspan * rowspan
                } else {
                    resolved + colspan
                };
                Ok(resolved)
            }
            (Some(x), y) => {
                if x >= columns {
                    return Err(detached(Message::new(
                        MessageKey::CellInvalidColumn,
                        vec![MessageArg::Int(x as i64)],
                    )));
                }
                match y {
                    Some(y) => {
                        if !in_group {
                            self.check_conflicting_row(has_headers, footer, y, rowspan)?;
                        }
                        index(x, y)
                    }
                    None => {
                        self.next_available(footer, index(x, first_available_row)?, true)
                    }
                }
            }
            (None, Some(y)) => {
                if !in_group {
                    self.check_conflicting_row(has_headers, footer, y, rowspan)?;
                }
                let first = index(0, y)?;
                (first..first + columns).find(|&i| !self.taken(i)).ok_or_else(|| {
                    detached(Message::new(
                        MessageKey::CellRowFull,
                        vec![MessageArg::Int(y as i64)],
                    ))
                    .with_hint(plain(MessageKey::TrySpecifyingCellOrder))
                })
            }
        }
    }

    fn expand_group(
        &self,
        range: Option<(usize, usize)>,
        header: bool,
        first_available_row: usize,
        y: usize,
        rowspan: usize,
    ) -> Result<(usize, usize), SourceDiagnostic> {
        let (start, end) =
            range.map_or((y, y + rowspan), |(s, e)| (s.min(y), e.max(y + rowspan)));
        let expand_error = |row: usize| {
            detached(Message::new(
                if header {
                    MessageKey::CellExpandsHeaderToNonEmptyRow
                } else {
                    MessageKey::CellExpandsFooterToNonEmptyRow
                },
                vec![MessageArg::Int(row as i64)],
            ))
            .with_hint(plain(MessageKey::TryMovingCellsToAvailableRows))
        };
        if start < first_available_row {
            return Err(expand_error(first_available_row.saturating_sub(1)));
        }
        let new_rows: Vec<usize> = match range {
            None => (start..end).collect(),
            Some((s, e)) => (start..s).chain(e..end).collect(),
        };
        for row in new_rows {
            if row * self.columns >= self.slots.len() {
                break;
            }
            if self.row_has_cells(row) {
                return Err(expand_error(row));
            }
        }
        Ok((start, end))
    }
}

fn place(
    cells: &[Content],
    num_cols: usize,
    minimum_rows: usize,
    policy: PlacementPolicy,
) -> SourceResult<Vec<PlacedCell>> {
    place_indexed(cells, num_cols, minimum_rows, policy)
        .map(|cells| cells.into_iter().map(|(_, cell)| cell).collect())
}

type CellFields = (Option<usize>, Option<usize>, Option<usize>, Option<usize>, Span);

fn cell_fields(c: &Content, table: bool) -> CellFields {
    match c {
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
    }
}

fn place_indexed(
    cells: &[Content],
    num_cols: usize,
    minimum_rows: usize,
    policy: PlacementPolicy,
) -> SourceResult<Vec<(Option<usize>, PlacedCell)>> {
    if num_cols == 0 {
        return Err(vec![SourceDiagnostic::error(
            Span::detached(),
            plain(MessageKey::GridNeedsColumn),
        )]);
    }
    let table = matches!(policy, PlacementPolicy::TableDocumentOrder);
    let mut occupied: Vec<Vec<bool>> = Vec::new();
    let mut placed = Vec::new();
    let mut cursor = 0usize;
    for (source_index, cell) in cells.iter().enumerate() {
        if is_line(cell) {
            continue;
        }
        let (x, y, cs, rs, span) = cell_fields(cell, table);
        let colspan = cs.unwrap_or(1).max(1);
        let rowspan = rs.unwrap_or(1).max(1);
        let fail = |message: Message| vec![SourceDiagnostic::error(span, message)];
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
            (Some(c), None) => {
                (find_next_free_row(&occupied, c, if table { 1 } else { colspan }), c)
            }
            (None, Some(r)) => {
                let c = (0..num_cols)
                    .find(|&c| r >= occupied.len() || !occupied[r][c])
                    .ok_or_else(|| {
                    vec![SourceDiagnostic::error(
                        span,
                        Message::new(
                            MessageKey::CellRowFull,
                            vec![MessageArg::Int(r as i64)],
                        ),
                    )
                    .with_hint(plain(MessageKey::TrySpecifyingCellOrder))]
                })?;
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
            (wrong_table, PlacementPolicy::GridDocumentOrder),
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
    fn grid_and_table_cells_resolve_in_document_order() {
        let grid_errors =
            place_cells(&[Content::text("auto"), grid(Some(0), Some(0), None)], 2)
                .unwrap_err();
        assert_eq!(grid_errors[0].described().as_str(), "SecondCellAtPosition(0, 0)");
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
    fn physical_page_grid_placement_routes_follow_document_order_source_indices() {
        let explicit = Content::GridCell(Arc::new(GridCellElem {
            body: Content::text("explicit"),
            x: Some(0),
            y: Some(1),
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
            vec![Some(0), Some(1), Some(2)]
        );
        assert_eq!(
            placed
                .iter()
                .map(|(_, cell)| (cell.row, cell.col))
                .collect::<Vec<_>>(),
            vec![(0, 0), (1, 0), (0, 1)]
        );
        assert_eq!(
            placed
                .iter()
                .map(|(_, cell)| cell.body.plain_text())
                .collect::<Vec<_>>(),
            vec!["first source", "explicit", "last source"]
        );
    }

    #[test]
    fn physical_page_table_holes_have_no_source_route_after_coordinate_sort() {
        let cells =
            [Content::table_cell(Content::text("source"), Some(1), Some(1), None, None)];
        let placed =
            place_indexed(&cells, 2, 2, PlacementPolicy::TableDocumentOrder).unwrap();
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

    fn cell(text: &str, x: Option<usize>, y: Option<usize>) -> Content {
        Content::GridCell(std::sync::Arc::new(
            crate::entities::elements::grid_cell::GridCellElem {
                body: Content::text(text),
                x,
                y,
                colspan: None,
                rowspan: None,
                stroke: None,
                side_strokes: None,
                fill: None,
                align: None,
                inset: None,
                breakable: None,
            },
        ))
    }
    fn at(cells: &[PlacedCell], text: &str) -> (usize, usize) {
        let cell = cells.iter().find(|c| c.body.plain_text() == text).unwrap();
        (cell.col, cell.row)
    }
    #[test]
    fn layout_feature_parity_unordered_headers_are_sorted_by_row() {
        let mut items = vec![
            Content::grid_header(cell("y", Some(0), Some(4)), true),
            Content::grid_header(Content::text("x"), true),
        ];
        items.extend(["a", "b", "c", "d"].map(Content::text));
        let (cells, headers, footer) = place_grid_items(&items, 1).unwrap();
        assert_eq!(
            headers.iter().map(|h| (h.start, h.end)).collect::<Vec<_>>(),
            vec![(0, 1), (4, 5)]
        );
        assert_eq!(at(&cells, "d"), (0, 5));
        assert_eq!(footer, 6);
    }
    #[test]
    fn layout_feature_parity_cells_may_follow_the_footer() {
        let items = [
            Content::grid_footer(cell("b", None, Some(2)), true),
            cell("a", None, Some(0)),
            cell("c", None, Some(1)),
        ];
        let (cells, _, footer) = place_grid_items(&items, 1).unwrap();
        assert_eq!(footer, 2);
        assert_eq!(at(&cells, "c"), (0, 1));
    }
    fn spanned(
        text: &str,
        x: Option<usize>,
        y: Option<usize>,
        rowspan: usize,
    ) -> Content {
        let Content::GridCell(mut elem) = cell(text, x, y) else { unreachable!() };
        std::sync::Arc::make_mut(&mut elem).rowspan = Some(rowspan);
        Content::GridCell(elem)
    }
    fn no_expand_prefix() -> Vec<Content> {
        vec![
            Content::text("a"),
            Content::Empty,
            Content::text("b"),
            Content::Empty,
            spanned("b", Some(1), Some(3), 4),
            spanned("a", None, Some(2), 2),
            Content::grid_footer(Content::Empty, true),
        ]
    }
    #[test]
    fn layout_feature_parity_empty_footer_does_not_expand_to_a_row_positioned_cell() {
        let mut items = no_expand_prefix();
        items.push(spanned("d", None, Some(6), 2));
        let errors = place_grid_items(&items, 2).unwrap_err();
        assert_eq!(errors[0].described().as_str(), "CellConflictsWithFooter(7)");
        let errors = place_grid_cells(&items, 2).unwrap_err();
        assert_eq!(errors[0].described().as_str(), "CellConflictsWithFooter(7)");
    }
    #[test]
    fn layout_feature_parity_empty_footer_does_not_expand_to_a_positioned_cell() {
        let mut items = no_expand_prefix();
        items.push(cell("d", Some(1), Some(7)));
        let errors = place_grid_items(&items, 2).unwrap_err();
        assert_eq!(errors[0].described().as_str(), "CellConflictsWithFooter(7)");
        let errors = place_grid_cells(&items, 2).unwrap_err();
        assert_eq!(errors[0].described().as_str(), "CellConflictsWithFooter(7)");
    }
    #[test]
    fn layout_feature_parity_footer_must_still_end_the_grid() {
        let items = [
            Content::grid_footer(cell("b", None, Some(0)), true),
            cell("a", None, Some(2)),
        ];
        let errors = place_grid_items(&items, 1).unwrap_err();
        assert_eq!(errors[0].described().as_str(), "FooterMustEndAtLastRow");
        let items = [
            Content::grid_footer(cell("f", None, Some(1)), true),
            cell("a", None, Some(1)),
        ];
        let errors = place_grid_items(&items, 1).unwrap_err();
        assert_eq!(errors[0].described().as_str(), "CellConflictsWithFooter(1)");
    }
    #[test]
    fn layout_feature_parity_header_cannot_expand_to_occupied_rows() {
        let items =
            [Content::text("a"), Content::grid_header(cell("h", None, Some(0)), true)];
        let errors = place_grid_items(&items, 2).unwrap_err();
        assert_eq!(errors[0].described().as_str(), "CellExpandsHeaderToNonEmptyRow(0)");
    }
    #[test]
    fn layout_feature_parity_row_positioned_grid_cell_takes_first_free_column() {
        let placed = place_cells(
            &[Content::text("A"), cell("B", None, Some(1)), cell("D", None, Some(1))],
            3,
        )
        .unwrap();
        assert_eq!(at(&placed, "B"), (0, 1));
        assert_eq!(at(&placed, "D"), (1, 1));
    }
    fn hline(row: usize) -> Content {
        Content::grid_hline(0, None, row, None, ecow::EcoString::from("auto"))
    }
    fn rows_of(lines: &[Content]) -> Vec<usize> {
        lines
            .iter()
            .map(|line| match line {
                Content::GridHLine(h) => h.row,
                Content::TableHLine(h) => h.row,
                other => panic!("not an hline: {other:?}"),
            })
            .collect()
    }
    #[test]
    fn layout_and_morphology_parity_lines_beside_ordered_headers_resolve_their_rows() {
        let items = [
            Content::text("x"),
            hline(usize::MAX),
            Content::grid_header(Content::text("a"), true),
            hline(usize::MAX),
            Content::text("y"),
            Content::grid_header(Content::Empty, true),
            Content::text("z"),
        ];
        let (cells, groups, _, lines) = place_grid_items_with_lines(&items, 2).unwrap();
        assert_eq!(at(&cells, "a"), (0, 1));
        assert_eq!(groups.len(), 2);
        assert_eq!(rows_of(&lines), vec![1, 2]);
        assert!(lines.iter().all(|line| match line {
            Content::GridHLine(h) => h.position == "top",
            other => panic!("not an hline: {other:?}"),
        }));
    }
    #[test]
    fn layout_and_morphology_parity_auto_lines_at_group_start_stay_above_it() {
        let items = [
            Content::text("x"),
            Content::grid_header(
                Content::sequence(vec![hline(usize::MAX), cell("h", Some(0), Some(3))]),
                true,
            ),
        ];
        let (_, _, _, lines) = place_grid_items_with_lines(&items, 1).unwrap();
        assert_eq!(rows_of(&lines), vec![3]);
    }
    #[test]
    fn layout_and_morphology_parity_lines_inside_footer_are_not_cells() {
        let table_cell = |text: &str| {
            Content::table_cell(Content::text(text), None, Some(0), None, None)
        };
        let items = [Content::table_footer(
            Content::sequence(vec![
                table_cell("a"),
                Content::table_hline(0, None, usize::MAX, None, "auto".into()),
                Content::table_hline(0, None, 1, None, "auto".into()),
                table_cell("b"),
                Content::text("c"),
            ]),
            true,
        )];
        let (cells, _, footer, lines) =
            place_table_items_with_lines(&items, 3, 0).unwrap();
        assert_eq!(
            cells
                .iter()
                .map(|c| (c.body.plain_text(), c.row, c.col))
                .collect::<Vec<_>>(),
            vec![("a".into(), 0, 0), ("b".into(), 0, 1), ("c".into(), 0, 2)]
        );
        assert_eq!(footer, 0);
        assert_eq!(rows_of(&lines), vec![0, 1]);
    }
}

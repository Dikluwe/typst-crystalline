//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/realize/grid.md
//! @prompt-hash 00eba045
//! @layer L1
//! @updated 2026-11-25
//!
//! Preparation of `grid` at its insertion point: declared `set grid`
//! properties and per-cell values given as arrays or functions.

use std::sync::Arc;

use crate::compiler::eval::EvalContext;
use crate::entities::args::Args;
use crate::entities::content::{Content, SourceContent};
use crate::entities::elements::grid::{GridChildOrder, GridElem};
use crate::entities::elements::grid_cell::GridCellElem;
use crate::entities::elements::table_cell::StrokeSides;
use crate::entities::engine::Engine;
use crate::entities::geometry::Stroke;
use crate::entities::layout_types::{Align2D, Color, Length};
use crate::entities::sides::Sides;
use crate::entities::source_result::SourceResult;
use crate::entities::value::Value;

/// Properties that may apply per cell.
const CELLED: [&str; 4] = ["fill", "stroke", "align", "inset"];

/// A grid built by the constructor whose declarations are not applied yet.
pub(super) fn needs_preparation(e: &GridElem) -> bool {
    e.spec.as_ref().is_some_and(|spec| !spec.prepared)
}

/// The value of a per-cell property for the cell at column `x`, row `y`.
pub(super) fn cell_value(
    value: &Value,
    x: usize,
    y: usize,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Value> {
    match value {
        Value::Array(items) if items.is_empty() => Ok(Value::None),
        Value::Array(items) => Ok(items[x % items.len()].clone()),
        Value::Func(func) => {
            let mut scopes = crate::compiler::scopes::Scopes::new(None);
            crate::compiler::eval::call_dispatch::apply_func(
                func.clone(),
                Args::positional(vec![Value::Int(x as i64), Value::Int(y as i64)]),
                &mut scopes,
                ctx,
                engine,
            )
        }
        other => Ok(other.clone()),
    }
}

/// Applies a per-cell value to a grid cell that does not set it itself.
fn apply(
    cell: &mut GridCellElem,
    name: &str,
    value: &Value,
    own: bool,
) -> SourceResult<()> {
    let span = crate::entities::span::Span::detached();
    let error = |expected: &[&str]| {
        vec![crate::compiler::stdlib::found_diag(span, expected, value)]
    };
    match name {
        "fill" if cell.fill.is_none() => match value {
            Value::Color(color) => cell.fill = Some(color.clone()),
            Value::None | Value::Auto => {}
            _ => return Err(error(&["color", "gradient", "tiling", "none"])),
        },
        // Grid lines package — a per-cell grid stroke is the cell grid
        // specification, so the cell keeps priority only for its own strokes.
        "stroke" if !own => {
            let sides = crate::compiler::stdlib::cell_stroke_value(value, "grid")?;
            let mut strokes = cell.side_strokes.as_deref().cloned().unwrap_or_default();
            strokes.grid = Some(sides);
            cell.side_strokes = Some(Arc::new(strokes));
        }
        "stroke" => {
            let unset = cell.stroke.is_none()
                && cell.side_strokes.as_ref().is_none_or(|s| s.own.is_none());
            if unset && !matches!(value, Value::None | Value::Auto) {
                match crate::compiler::stdlib::stroke_sides(value, "grid")? {
                    Some(sides) => {
                        let mut strokes =
                            cell.side_strokes.as_deref().cloned().unwrap_or_default();
                        strokes.own = Some(sides);
                        cell.side_strokes = Some(Arc::new(strokes));
                    }
                    None => {
                        cell.stroke = Some(crate::compiler::stdlib::extract_stroke(
                            value, "grid", "stroke",
                        )?)
                    }
                }
            }
        }
        "align" if cell.align.is_none() => match value {
            Value::Align(align) => cell.align = Some(*align),
            Value::Auto | Value::None => {}
            _ => return Err(error(&["alignment", "auto"])),
        },
        "inset" if cell.inset.is_none() => {
            let sides =
                crate::entities::elements::table_cell::TableCellProperties::style_inset(
                    value,
                )
                .ok_or_else(|| error(&["relative length", "dictionary"]))?;
            let zero = crate::entities::layout_types::Length::ZERO;
            cell.inset = Some(crate::entities::sides::Sides::new(
                sides.left.unwrap_or(zero),
                sides.top.unwrap_or(zero),
                sides.right.unwrap_or(zero),
                sides.bottom.unwrap_or(zero),
            ));
        }
        _ => {}
    }
    Ok(())
}

/// The positional children of a grid in source order, as the constructor took them.
fn children(e: &GridElem) -> Vec<Value> {
    let order = e
        .source_order
        .clone()
        .unwrap_or_else(|| (0..e.cells.len()).map(GridChildOrder::Cell).collect());
    order
        .iter()
        .filter_map(|item| match item {
            GridChildOrder::Cell(i) => e.cells.get(*i).cloned(),
            GridChildOrder::Header => e.header.clone(),
            GridChildOrder::Footer => e.footer.clone(),
            GridChildOrder::HLine(i) => {
                e.hlines.get(*i).map(|h| Content::GridHLine(Arc::new(h.clone())))
            }
            GridChildOrder::VLine(i) => {
                e.vlines.get(*i).map(|v| Content::GridVLine(Arc::new(v.clone())))
            }
        })
        .map(Value::Content)
        .collect()
}

struct Resolver {
    celled: Vec<(&'static str, Value)>,
    declared_cell: Vec<(&'static str, Value)>,
    declared_strokes: Vec<Value>,
    declared_breakable: Option<bool>,
    fill: Option<Color>,
    align: Option<Align2D>,
    inset: Sides<Length>,
    stroke: StrokeSides,
    rows: Vec<bool>,
    gutters: Vec<bool>,
}

impl Resolver {
    fn breakable(&self, y: usize, rowspan: usize) -> bool {
        let last_row = self.rows.last().copied().unwrap_or(true);
        let last_gutter = self.gutters.last().copied().unwrap_or(false);
        self.rows
            .iter()
            .copied()
            .chain(std::iter::repeat(last_row))
            .skip(y)
            .take(rowspan)
            .any(|auto| auto)
            || self
                .gutters
                .iter()
                .copied()
                .chain(std::iter::repeat(last_gutter))
                .skip(y)
                .take(rowspan.saturating_sub(1))
                .any(|auto| auto)
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve(
        &self,
        mut cell: GridCellElem,
        x: usize,
        y: usize,
        colspan: usize,
        rowspan: usize,
        ctx: &mut EvalContext,
        engine: &mut Engine<'_>,
    ) -> SourceResult<GridCellElem> {
        let has_own_stroke = cell.stroke.is_some()
            || cell.side_strokes.as_ref().is_some_and(|s| s.own.is_some());
        let fold_strokes = self.declared_strokes.len() > 1
            || (has_own_stroke && !self.declared_strokes.is_empty());
        for (name, value) in &self.declared_cell {
            if !(fold_strokes && *name == "stroke") {
                apply(&mut cell, name, value, true)?;
            }
        }
        if fold_strokes {
            fold_declared_strokes(&mut cell, &self.declared_strokes)?;
        }
        if cell.breakable.is_none() {
            cell.breakable = self.declared_breakable;
        }
        for (name, value) in &self.celled {
            let value = cell_value(value, x, y, ctx, engine)?;
            apply(&mut cell, name, &value, false)?;
        }
        cell.x = Some(x);
        cell.y = Some(y);
        cell.colspan = Some(colspan);
        cell.rowspan = Some(rowspan);
        if cell.fill.is_none() {
            cell.fill = self.fill.clone();
        }
        if let Some(grid) = self.align {
            cell.align = Some(cell.align.map_or(grid, |own| Align2D {
                h: own.h.or(grid.h),
                v: own.v.or(grid.v),
            }));
        }
        if cell.inset.is_none() {
            cell.inset = Some(self.inset);
        }
        let mut strokes = cell.side_strokes.as_deref().cloned().unwrap_or_default();
        if strokes.grid.is_none() {
            strokes.grid = Some(self.stroke.clone());
        }
        cell.side_strokes = Some(Arc::new(strokes));
        if cell.breakable.is_none() {
            cell.breakable = Some(self.breakable(y, rowspan));
        }
        Ok(cell)
    }
}

fn fold_declared_strokes(cell: &mut GridCellElem, values: &[Value]) -> SourceResult<()> {
    let mut declared: Option<StrokeSides> = None;
    for value in values {
        let sides = crate::compiler::stdlib::cell_stroke_value(value, "grid")?;
        declared = Some(match declared {
            Some(outer) => fold_sides(&sides, &outer),
            None => sides,
        });
    }
    let Some(declared) = declared else {
        return Ok(());
    };
    let own = cell
        .side_strokes
        .as_ref()
        .and_then(|strokes| strokes.own.clone())
        .or_else(|| cell.stroke.clone().map(|stroke| Sides::uniform(Some(Some(stroke)))));
    let merged = match own {
        Some(own) => fold_sides(&own, &declared),
        None => declared,
    };
    let mut strokes = cell.side_strokes.as_deref().cloned().unwrap_or_default();
    strokes.own = Some(merged);
    cell.side_strokes = Some(Arc::new(strokes));
    Ok(())
}

/// The `set grid(stroke: ..)` values and then the argument folded side by
/// side; `None` when there is a single value or one that does not fold.
fn folded_stroke(
    explicit: Option<&Value>,
    engine: &Engine<'_>,
) -> SourceResult<Option<Value>> {
    let mut values = engine.styles.declared_values("grid.stroke");
    values.extend(explicit);
    let replaces = |value: &&Value| matches!(value, Value::Array(_) | Value::Func(_));
    if let Some(last) = values.iter().rposition(replaces) {
        values.drain(..=last);
    }
    let [outer, inner @ ..] = values.as_slice() else {
        return Ok(None);
    };
    if inner.is_empty() {
        return Ok(None);
    }
    let mut folded = crate::compiler::stdlib::cell_stroke_value(outer, "grid")?;
    for value in inner {
        let sides = crate::compiler::stdlib::cell_stroke_value(value, "grid")?;
        folded = fold_sides(&sides, &folded);
    }
    Ok(Some(stroke_sides_value(&folded)))
}

/// A stroke value for resolved sides: one value when they are equal.
fn stroke_sides_value(sides: &StrokeSides) -> Value {
    let value = |side: &Option<Option<Stroke>>| match side {
        Some(Some(stroke)) => Value::Stroke(Arc::new(stroke.clone())),
        Some(None) | None => Value::None,
    };
    if sides.left == sides.top && sides.top == sides.right && sides.right == sides.bottom
    {
        return value(&sides.left);
    }
    let mut dict = indexmap::IndexMap::default();
    for (name, side) in [
        ("left", &sides.left),
        ("top", &sides.top),
        ("right", &sides.right),
        ("bottom", &sides.bottom),
    ] {
        if side.is_some() {
            dict.insert(name.into(), value(side));
        }
    }
    Value::Dict(dict)
}

fn fold_sides(inner: &StrokeSides, outer: &StrokeSides) -> StrokeSides {
    let side = |inner: &Option<Option<Stroke>>, outer: &Option<Option<Stroke>>| match (
        inner, outer,
    ) {
        (Some(Some(a)), Some(Some(b))) => Some(Some(
            crate::entities::elements::table_cell::TableCellProperties::fold_stroke(
                a,
                Some(b),
            ),
        )),
        (Some(side), _) => Some(side.clone()),
        (None, side) => side.clone(),
    };
    Sides::new(
        side(&inner.left, &outer.left),
        side(&inner.top, &outer.top),
        side(&inner.right, &outer.right),
        side(&inner.bottom, &outer.bottom),
    )
}

fn grid_stroke(value: Option<&Value>) -> SourceResult<StrokeSides> {
    let Some(value) =
        value.filter(|value| !matches!(value, Value::Array(_) | Value::Func(_)))
    else {
        return Ok(Sides::uniform(Some(None)));
    };
    crate::compiler::stdlib::cell_stroke_value(value, "grid")
}

fn auto_tracks(value: Option<&Value>) -> Vec<bool> {
    let Some(value) = value else {
        return Vec::new();
    };
    if let Value::Int(count) = value {
        return vec![true; usize::try_from(*count).unwrap_or(0)];
    }
    if let Value::Array(items) = value {
        return items.iter().map(|item| matches!(item, Value::Auto)).collect();
    }
    vec![matches!(value, Value::Auto)]
}

fn is_group(child: &Content) -> bool {
    matches!(child.source_body(), Content::GridHeader(_) | Content::GridFooter(_))
}

fn is_line(child: &Content) -> bool {
    matches!(child.source_body(), Content::GridHLine(_) | Content::GridVLine(_))
}

fn blank(body: Content) -> GridCellElem {
    GridCellElem {
        body,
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
    }
}

fn lift(child: &Content) -> Option<GridCellElem> {
    if let Content::GridCell(cell) = child {
        return Some(cell.as_ref().clone());
    }
    if let Content::Source(source) = child {
        let mut cell = lift(&source.body)?;
        cell.body = Content::Source(Arc::new(SourceContent {
            body: cell.body,
            span: source.span,
        }));
        return Some(cell);
    }
    if let Content::ShowRecipe(recipe) = child {
        let mut cell = lift(&recipe.body)?;
        let mut wrapper = recipe.as_ref().clone();
        wrapper.body = cell.body;
        cell.body = Content::ShowRecipe(Arc::new(wrapper));
        return Some(cell);
    }
    None
}

fn as_cell(child: &Content) -> GridCellElem {
    lift(child).unwrap_or_else(|| blank(child.clone()))
}

fn cell_spans(cell: &GridCellElem) -> (usize, usize) {
    (cell.colspan.unwrap_or(1).max(1), cell.rowspan.unwrap_or(1).max(1))
}

fn resolve_unordered(
    grid: &GridElem,
    resolver: &Resolver,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Vec<Content>> {
    let cells: Vec<GridCellElem> = grid.cells.iter().map(as_cell).collect();
    let items: Vec<Content> = cells
        .iter()
        .map(|cell| Content::GridCell(Arc::new(cell.clone())))
        .collect();
    let placed = crate::compiler::layout::grid_placement::place_grid_cells(
        &items,
        grid.columns.len().max(1),
    )?;
    let mut out: Vec<Content> = grid.cells.clone();
    let mut free = Vec::new();
    for (index, x, y) in placed {
        match index {
            Some(index) => {
                let cell = cells[index].clone();
                let (colspan, rowspan) = cell_spans(&cell);
                let cell = resolver.resolve(cell, x, y, colspan, rowspan, ctx, engine)?;
                out[index] = Content::GridCell(Arc::new(cell));
            }
            None => {
                let cell =
                    resolver.resolve(blank(Content::Empty), x, y, 1, 1, ctx, engine)?;
                free.push(Content::GridCell(Arc::new(cell)));
            }
        }
    }
    out.extend(free);
    Ok(out)
}

fn group_parts(body: &Content) -> Vec<Content> {
    let body = body.source_body();
    if let Content::Sequence(parts) = body {
        return parts.to_vec();
    }
    if matches!(body, Content::Empty) {
        return Vec::new();
    }
    vec![body.clone()]
}

fn group_body(group: &Content) -> Option<&Content> {
    if let Content::GridHeader(header) = group.source_body() {
        return Some(&header.body);
    }
    if let Content::GridFooter(footer) = group.source_body() {
        return Some(&footer.body);
    }
    None
}

fn with_group_parts(group: &Content, parts: Vec<Content>) -> Content {
    if let Content::Source(source) = group {
        return Content::Source(Arc::new(SourceContent {
            body: with_group_parts(&source.body, parts),
            span: source.span,
        }));
    }
    let body = Content::Sequence(parts.into());
    if let Content::GridHeader(header) = group {
        let mut header = header.as_ref().clone();
        header.body = body;
        return Content::GridHeader(Arc::new(header));
    }
    if let Content::GridFooter(footer) = group {
        let mut footer = footer.as_ref().clone();
        footer.body = body;
        return Content::GridFooter(Arc::new(footer));
    }
    group.clone()
}

fn resolve_ordered(
    grid: &GridElem,
    resolver: &Resolver,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Vec<Content>> {
    let columns = grid.columns.len().max(1);
    let normalize = |child: &Content| {
        if is_line(child) {
            child.clone()
        } else {
            Content::GridCell(Arc::new(as_cell(child)))
        }
    };
    let items: Vec<Content> = grid
        .cells
        .iter()
        .map(|item| match group_body(item) {
            Some(body) => {
                with_group_parts(item, group_parts(body).iter().map(normalize).collect())
            }
            None => normalize(item),
        })
        .collect();
    let (placed, headers, footer_start, lines) =
        crate::compiler::layout::grid_placement::place_grid_items_with_lines(
            &items, columns,
        )?;
    let rows = placed.iter().map(|p| p.row + p.rowspan).max().unwrap_or(0);
    let mut taken = vec![vec![false; columns]; rows];
    let mut positions = Vec::new();
    for p in &placed {
        if !matches!(p.body, Content::GridCell(_)) {
            continue;
        }
        positions.push((p.col, p.row, p.colspan, p.rowspan));
        for row in taken.iter_mut().take(p.row + p.rowspan).skip(p.row) {
            for slot in row.iter_mut().take((p.col + p.colspan).min(columns)).skip(p.col)
            {
                *slot = true;
            }
        }
    }
    let has_footer = items
        .iter()
        .any(|item| matches!(item.source_body(), Content::GridFooter(_)));
    let mut header_free: Vec<Vec<Content>> = vec![Vec::new(); headers.len()];
    let mut footer_free = Vec::new();
    let mut top_free = Vec::new();
    for (row, slots) in taken.iter().enumerate() {
        for (col, used) in slots.iter().enumerate() {
            if *used {
                continue;
            }
            let cell =
                resolver.resolve(blank(Content::Empty), col, row, 1, 1, ctx, engine)?;
            let cell = Content::GridCell(Arc::new(cell));
            if let Some(index) =
                headers.iter().position(|range| range.start <= row && row < range.end)
            {
                header_free[index].push(cell);
            } else if has_footer && row >= footer_start {
                footer_free.push(cell);
            } else {
                top_free.push(cell);
            }
        }
    }
    let mut expected: Vec<(usize, usize)> =
        positions.iter().map(|p| (p.0, p.1)).collect();
    for row in taken.iter().enumerate() {
        for (col, used) in row.1.iter().enumerate() {
            if !*used {
                expected.push((col, row.0));
            }
        }
    }
    expected.sort_unstable();
    let mut positions = positions.into_iter();
    let mut lines = lines.into_iter();
    let mut resolve_part = |part: &Content,
                            ctx: &mut EvalContext,
                            engine: &mut Engine<'_>|
     -> SourceResult<Content> {
        if is_line(part) {
            return Ok(lines.next().unwrap_or_else(|| part.clone()));
        }
        let Content::GridCell(cell) = part else {
            return Ok(part.clone());
        };
        let Some((x, y, colspan, rowspan)) = positions.next() else {
            return Ok(part.clone());
        };
        let cell = resolver.resolve(
            cell.as_ref().clone(),
            x,
            y,
            colspan,
            rowspan,
            ctx,
            engine,
        )?;
        Ok(Content::GridCell(Arc::new(cell)))
    };
    let mut out = Vec::with_capacity(items.len() + top_free.len());
    let mut headers_seen = 0;
    for item in &items {
        let Some(body) = group_body(item) else {
            out.push(resolve_part(item, ctx, engine)?);
            continue;
        };
        let mut parts = Vec::new();
        for part in group_parts(body) {
            parts.push(resolve_part(&part, ctx, engine)?);
        }
        if matches!(item.source_body(), Content::GridHeader(_)) {
            if let Some(free) = header_free.get_mut(headers_seen) {
                parts.append(free);
            }
            headers_seen += 1;
        } else {
            parts.append(&mut footer_free);
        }
        if !top_free.is_empty() && matches!(item.source_body(), Content::GridFooter(_)) {
            out.append(&mut top_free);
        }
        out.push(with_group_parts(item, parts));
    }
    out.append(&mut top_free);
    let replaced = crate::compiler::layout::grid_placement::place_grid_items_with_lines(
        &out, columns,
    );
    let mut found: Vec<(usize, usize)> = replaced
        .iter()
        .flat_map(|(placed, ..)| placed.iter())
        .filter(|p| matches!(p.body, Content::GridCell(_)))
        .map(|p| (p.col, p.row))
        .collect();
    found.sort_unstable();
    if replaced.is_err() || found != expected {
        return Ok(grid.cells.clone());
    }
    Ok(out)
}

pub(crate) fn is_resolved(cell: &GridCellElem) -> bool {
    cell.side_strokes
        .as_ref()
        .is_some_and(|strokes| strokes.grid.is_some())
        && cell.x.is_some()
        && cell.y.is_some()
}

fn displayed(cell: &GridCellElem) -> Content {
    let mut body = cell.body.clone();
    if let Some(inset) = cell.inset.filter(|inset| *inset != Sides::uniform(Length::ZERO))
    {
        body = Content::Pad(Arc::new(crate::entities::elements::pad::PadElem {
            body,
            sides: Sides::new(
                Some(inset.left),
                Some(inset.top),
                Some(inset.right),
                Some(inset.bottom),
            ),
        }));
    }
    if let Some(alignment) = cell.align {
        body = Content::Align(Arc::new(crate::entities::elements::align::AlignElem {
            alignment,
            body,
        }));
    }
    body
}

fn settle_cell(before: &GridCellElem, after: &Content) -> Content {
    let mut styles = Vec::new();
    let mut inner = after;
    while let Content::Styled(styled) = inner {
        styles.push(styled.styles.clone());
        inner = &styled.body;
    }
    if let Content::GridCell(cell) = inner {
        if is_resolved(cell) && cell.x == before.x && cell.y == before.y {
            if styles.is_empty() {
                return after.clone();
            }
            let mut cell = cell.as_ref().clone();
            cell.body = styles.into_iter().rev().fold(cell.body, Content::styled);
            return Content::GridCell(Arc::new(cell));
        }
    }
    let body = after
        .map_content(&mut |node| {
            if let Content::GridCell(cell) = node {
                if is_resolved(cell) {
                    return Ok(Some(displayed(cell)));
                }
            }
            Ok(None)
        })
        .unwrap_or_else(|_| after.clone());
    let mut cell = before.clone();
    cell.body = body;
    cell.inset = Some(Sides::uniform(Length::ZERO));
    cell.align = None;
    Content::GridCell(Arc::new(cell))
}

fn settle_child(before: &Content, after: &Content) -> Content {
    if let Content::GridCell(cell) = before {
        if is_resolved(cell) {
            return settle_cell(cell, after);
        }
    }
    if let (Some(old), Some(new)) = (group_body(before), group_body(after)) {
        let old = group_parts(old);
        let new = group_parts(new);
        if old.len() == new.len() {
            let parts =
                old.iter().zip(new.iter()).map(|(b, a)| settle_child(b, a)).collect();
            return with_group_parts(after, parts);
        }
    }
    after.clone()
}

pub(super) fn settle(before: &Content, after: Content) -> Content {
    let (Content::Grid(old), Content::Grid(new)) =
        (before.source_body(), after.source_body())
    else {
        return after;
    };
    if old.cells.len() != new.cells.len() {
        return after;
    }
    let mut grid = new.as_ref().clone();
    grid.cells = old
        .cells
        .iter()
        .zip(new.cells.iter())
        .map(|(b, a)| settle_child(b, a))
        .collect();
    let grid = Content::Grid(Arc::new(grid));
    if let Content::Source(source) = &after {
        return Content::Source(Arc::new(SourceContent {
            body: grid,
            span: source.span,
        }));
    }
    grid
}

/// Applies `set grid` and per-cell values at the insertion point.
pub(super) fn prepare(
    e: &GridElem,
    ctx: &mut EvalContext,
    engine: &mut Engine<'_>,
) -> SourceResult<Content> {
    let Some(spec) = &e.spec else {
        return Ok(Content::Grid(Arc::new(e.clone())));
    };
    let mut args = Args::positional(children(e));
    let mut declared = false;
    for name in crate::compiler::stdlib::GRID_PROPERTIES {
        if let Some(value) = spec.named(name) {
            args.named.insert(name.into(), value.clone());
        } else if let Some(value) = engine.styles.custom(&format!("grid.{name}")) {
            args.named.insert(name.into(), value.clone());
            declared = true;
        }
    }
    // Declared grid strokes fold with each other and with the argument.
    if let Some(stroke) = folded_stroke(spec.named("stroke"), engine)? {
        args.named.insert("stroke".into(), stroke);
        declared = true;
    }
    // `gutter` declared by `set` yields to the specific gutters given here.
    let mut grid = if declared {
        let world = engine.world;
        let file = engine.current_file;
        match crate::compiler::stdlib::native_grid(ctx, &args, world, file)? {
            Value::Content(Content::Grid(grid)) => grid.as_ref().clone(),
            _ => e.clone(),
        }
    } else {
        e.clone()
    };
    let celled: Vec<_> = CELLED
        .iter()
        .filter_map(|name| {
            args.named
                .get(*name)
                .filter(|value| {
                    matches!(value, Value::Array(_) | Value::Func(_))
                        || (*name == "stroke" && matches!(value, Value::Dict(_)))
                })
                .map(|value| (*name, value.clone()))
        })
        .collect();
    // Declared cell values apply before the grid's own per-cell values.
    let declared_cell: Vec<(&str, Value)> = CELLED
        .iter()
        .filter_map(|name| {
            engine
                .styles
                .custom(&format!("grid.cell.{name}"))
                .map(|value| (*name, value.clone()))
        })
        .collect();
    let declared_strokes: Vec<Value> = {
        let values = engine.styles.declared_values("grid.cell.stroke");
        if values.is_empty() {
            engine
                .styles
                .custom("grid.cell.stroke")
                .into_iter()
                .cloned()
                .collect()
        } else {
            values.into_iter().cloned().collect()
        }
    };
    let declared_breakable =
        if let Some(Value::Bool(value)) = engine.styles.custom("grid.cell.breakable") {
            Some(*value)
        } else {
            None
        };
    let resolver = Resolver {
        celled,
        declared_cell,
        declared_strokes,
        declared_breakable,
        fill: grid.fill.clone(),
        align: grid.align,
        inset: grid.inset,
        stroke: grid_stroke(args.named.get("stroke"))?,
        rows: auto_tracks(args.named.get("rows")),
        gutters: auto_tracks(
            args.named.get("row-gutter").or_else(|| args.named.get("gutter")),
        ),
    };
    let strict = !resolver.celled.is_empty() || !resolver.declared_cell.is_empty();
    let ordered = grid.cells.iter().any(is_group);
    let resolved = if ordered {
        resolve_ordered(&grid, &resolver, ctx, engine)
    } else {
        resolve_unordered(&grid, &resolver, ctx, engine)
    };
    match resolved {
        Ok(cells) => {
            let old = grid.cells.len();
            if let Some(order) = grid.source_order.as_mut() {
                if ordered {
                    *order = (0..cells.len()).map(GridChildOrder::Cell).collect();
                } else {
                    order.extend((old..cells.len()).map(GridChildOrder::Cell));
                }
            }
            grid.cells = cells;
        }
        Err(errors) if strict => return Err(errors),
        Err(_) => {}
    }
    let mut spec = grid.spec.as_deref().cloned().unwrap_or_default();
    spec.prepared = true;
    grid.spec = Some(Arc::new(spec));
    Ok(Content::Grid(Arc::new(grid)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrays_cycle_by_column() {
        assert_eq!(CELLED.len(), 4);
        let value = Value::Array(vec![Value::Int(1), Value::Int(2)]);
        let Value::Array(items) = &value else { unreachable!() };
        assert_eq!(items[3 % items.len()], Value::Int(2));
    }

    #[test]
    fn built_grids_need_no_preparation() {
        let grid = GridElem {
            source_order: None,
            columns: vec![],
            rows: vec![],
            cells: vec![],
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
            spec: None,
        };
        assert!(!needs_preparation(&grid));
    }

    struct TestWorld {
        library: crate::entities::world_types::Library,
        book: crate::entities::font_book::FontBook,
        source: crate::entities::source::Source,
    }

    impl crate::contracts::world::World for TestWorld {
        fn library(&self) -> &crate::entities::world_types::Library {
            &self.library
        }
        fn book(&self) -> &crate::entities::font_book::FontBook {
            &self.book
        }
        fn main(&self) -> crate::entities::file_id::FileId {
            self.source.id()
        }
        fn source(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::source::Source>
        {
            Ok(self.source.clone())
        }
        fn file(
            &self,
            _: crate::entities::file_id::FileId,
        ) -> crate::entities::world_types::FileResult<crate::entities::world_types::Bytes>
        {
            Err(crate::entities::world_types::FileError::NotFound(Default::default()))
        }
        fn font(&self, _: usize) -> Option<crate::entities::world_types::Font> {
            None
        }
        fn today(
            &self,
            _: Option<crate::entities::duration::Duration>,
        ) -> Option<crate::entities::world_types::Datetime> {
            None
        }
    }

    fn evaluate(text: &str) -> SourceResult<String> {
        use comemo::Track;
        let world = TestWorld {
            library: crate::entities::world_types::Library::new(),
            book: crate::entities::font_book::FontBook::new(),
            source: crate::entities::source::Source::new(
                crate::entities::file_id::FileId::from_raw(
                    std::num::NonZeroU16::new(1).unwrap(),
                ),
                text.into(),
            )
            .expect("valid fixture"),
        };
        let routines = crate::entities::world_types::Routines::new();
        let traced = crate::entities::world_types::Traced::default();
        let mut sink = crate::entities::world_types::Sink::new();
        let route = crate::entities::world_types::Route::root();
        let registry = crate::entities::element_registry::ElementRegistry::new();
        crate::compiler::eval::eval(
            &routines,
            &world,
            traced.track(),
            sink.track_mut(),
            route.track(),
            &world.source,
            &registry,
        )
        .map(|module| module.content().unwrap().plain_text().trim().to_string())
    }

    #[test]
    fn grid_cell_rules_receive_resolved_cells() {
        for (source, expected) in [
            (
                "#show grid.cell: it => repr((it.x, it.y, it.colspan, it.rowspan))\n#grid(columns: 2, [A], grid.cell(x: 0, y: 1)[B])",
                "(0, 0, 1, 1) (0, 1, 1, 1) (1, 0, 1, 1) (1, 1, 1, 1)",
            ),
            (
                "#show grid.cell: it => repr((it.fill, it.align, it.inset))\n#grid(fill: red, align: left, inset: 2pt, grid.cell(align: top)[A])",
                "(rgb(\"#ff4136\"), left + top, 0% + 2pt)",
            ),
            (
                "#show grid.cell: it => repr((it.fill, it.align, it.stroke))\n#grid([A])",
                "(none, auto, none)",
            ),
            (
                "#set grid.cell(stroke: (x: 4pt))\n#set grid.cell(stroke: (x: blue))\n#show grid.cell: it => repr(it.stroke)\n#grid(grid.cell(stroke: (top: 1pt))[A])",
                "(\n  left: 4pt + rgb(\"#0074d9\"),\n  top: 1pt,\n  right: 4pt + rgb(\"#0074d9\"),\n  bottom: none,\n)",
            ),
            (
                "#show grid.cell: it => repr(it.breakable)\n#grid(rows: (1pt, auto), [A], [B], grid.cell(breakable: false)[C])",
                "false true false",
            ),
        ] {
            let text = evaluate(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
            assert_eq!(text, expected, "{source}");
        }
    }

    #[test]
    fn grid_cell_rules_apply_once_per_cell() {
        let source = "#show grid.cell: it => [X(#it.body)]\n#grid(columns: 2, fill: (x, y) => none, [A], grid.cell[B], grid.hline())";
        assert_eq!(evaluate(source).unwrap(), "X(A) X(B)");
    }

    #[test]
    fn standalone_grid_cells_keep_unknown_fields() {
        let errors = evaluate("#grid.cell[A].fill").expect_err("unknown");
        assert!(errors[0].described().starts_with("FieldNotKnownYet"), "{errors:?}");
    }
}

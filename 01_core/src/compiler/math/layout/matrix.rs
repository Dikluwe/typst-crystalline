//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/math/layout/matrix.md
//! @prompt-hash bafbd392
//! @layer L1
//! @updated 2026-10-17

use std::sync::Arc;

use ecow::EcoString;

use crate::compiler::math::layout::{offset_item, GridAlign, MathBox, MathLayouter};
use crate::compiler::stdlib::{apply_math_matrix_option, MathMatrixOptions};
use crate::entities::content::Content;
use crate::entities::elements::math_matrix::{MathMatrixAugment, MathMatrixElem};
use crate::entities::geometry::{LineCap, Stroke};
use crate::entities::layout_types::{FrameItem, HAlign, Length, Point, Pt, TextStyle};
use crate::entities::paint::Paint;
use crate::entities::rel::Rel;
use crate::entities::span::Span;
use crate::entities::style_chain::StyleChain;
use crate::entities::value::Value;

impl<'a, M: crate::compiler::layout::FontMetrics> MathLayouter<'a, M> {
    #[cfg(test)]
    #[expect(
        clippy::too_many_arguments,
        reason = "C120: Compatibilidade exclusivamente cfg(test): o L0 manda conservar assinatura/corpo e defaults históricos do wrapper, enquanto produção usa layout_matrix_elem com carrier completo"
    )]
    pub(super) fn layout_matrix(
        &self,
        rows: &[Vec<Content>],
        delim: (char, char),
        row_gap: Option<Length>,
        column_gap: Option<Length>,
        gap: Option<Length>,
        augment: Option<usize>,
        style: &TextStyle,
    ) -> MathBox {
        let row_gap = row_gap.or(gap).unwrap_or_else(|| Length::em(0.2));
        let column_gap = column_gap.or(gap).unwrap_or_else(|| Length::em(0.5));
        let elem = MathMatrixElem {
            rows: rows.to_vec(),
            delim: (Some(delim.0), Some(delim.1)),
            align: HAlign::Center,
            augment: augment.map(|offset| MathMatrixAugment {
                hline: Vec::new(),
                vline: vec![offset as i64],
                stroke: None,
            }),
            row_gap: Rel { rel: 0.0, abs: row_gap },
            column_gap: Rel { rel: 0.0, abs: column_gap },
            explicit: crate::entities::elements::math_matrix::MathMatrixExplicit {
                delim: true,
                align: false,
                augment: augment.is_some(),
                row_gap: true,
                column_gap: true,
            },
        };
        self.layout_matrix_elem(&elem, style)
    }

    pub(super) fn layout_matrix_elem(
        &self,
        elem: &MathMatrixElem,
        style: &TextStyle,
    ) -> MathBox {
        let effective = self.effective_matrix_options(elem);
        let font = style.size.val();
        let col_gap = resolve_gap(effective.column_gap, font);
        let row_gap = resolve_gap(effective.row_gap, font);
        let cell_style = self.denominator_style(style);

        let mut elem = elem.clone();
        for cell in elem.rows.iter_mut().flatten() {
            *cell = without_linebreaks(cell);
        }
        let split_rows: Vec<Vec<Vec<Content>>> = elem
            .rows
            .iter()
            .map(|row| row.iter().map(split_cell_on_align_point).collect())
            .collect();
        let any_align = split_rows.iter().flatten().any(|parts| parts.len() > 1);

        let (measured, align) = if any_align {
            (
                self.compose_aligned_columns(
                    &split_rows,
                    &cell_style,
                    effective.align,
                    true,
                ),
                GridAlign::Left,
            )
        } else {
            let align = match effective.align {
                HAlign::Start | HAlign::Left => GridAlign::Left,
                HAlign::Center => GridAlign::Center,
                HAlign::Right | HAlign::End => GridAlign::Right,
            };
            let measured = elem
                .rows
                .iter()
                .map(|row| {
                    row.iter().map(|cell| self.layout_node(cell, &cell_style)).collect()
                })
                .collect::<Vec<Vec<MathBox>>>();
            (measured, align)
        };
        let geometry =
            GridGeometry::measure(self, &measured, col_gap, row_gap, &cell_style);
        let mut grid_box = self.layout_grid_boxes(
            measured,
            align,
            Pt(col_gap),
            Pt(row_gap),
            &[],
            &cell_style,
        );

        // A line on a border of the matrix opens a gap of its own there.
        let borders = effective
            .augment
            .as_ref()
            .map(|augment| geometry.borders(augment))
            .unwrap_or_default();
        if borders.left {
            grid_box.items = grid_box
                .items
                .into_iter()
                .map(|item| offset_item(item, Pt(col_gap), Pt(0.0)))
                .collect();
            grid_box.width += col_gap;
        }
        if borders.right {
            grid_box.width += col_gap;
        }
        if borders.top {
            grid_box.ascent += row_gap;
        }
        if borders.bottom {
            grid_box.descent += row_gap;
        }

        let min_height_du = self.grid_delim_target_du(&grid_box, style);
        let left_box = effective
            .delim
            .0
            .map(|delimiter| {
                self.layout_stretchy_delimiter(delimiter, min_height_du, style)
            })
            .unwrap_or_else(empty_box);
        let right_box = effective
            .delim
            .1
            .map(|delimiter| {
                self.layout_stretchy_delimiter(delimiter, min_height_du, style)
            })
            .unwrap_or_else(empty_box);
        let grid_box = self.apply_axis_offset(grid_box, style.size);

        let mut items = Vec::new();
        let mut x = Pt(0.0);
        if effective.delim.0.is_some() {
            items.extend(
                left_box
                    .items
                    .iter()
                    .cloned()
                    .map(|item| offset_item(item, x, Pt(0.0))),
            );
            x += Pt(left_box.width);
        }
        let grid_origin_x = x;
        items.extend(
            grid_box
                .items
                .iter()
                .cloned()
                .map(|item| offset_item(item, grid_origin_x, Pt(0.0))),
        );

        if let Some(augment) = effective.augment {
            let (thickness, color, cap) = augment_stroke(&augment, font, &style.fill);
            let top = -grid_box.ascent;
            for offset in augment.hline {
                if let Some(boundary) = geometry.horizontal_boundary(offset, borders) {
                    let y = Pt(top + boundary);
                    items.push(FrameItem::Line {
                        start: Point { x: grid_origin_x, y },
                        end: Point { x: grid_origin_x + Pt(grid_box.width), y },
                        thickness,
                        color: color.clone(),
                        cap,
                    });
                }
            }
            for offset in augment.vline {
                if let Some(boundary) = geometry.vertical_boundary(offset, borders) {
                    let line_x = grid_origin_x + Pt(boundary);
                    items.push(FrameItem::Line {
                        start: Point { x: line_x, y: Pt(top) },
                        end: Point { x: line_x, y: Pt(grid_box.descent) },
                        thickness,
                        color: color.clone(),
                        cap,
                    });
                }
            }
        }

        x += Pt(grid_box.width);
        if effective.delim.1.is_some() {
            items.extend(
                right_box
                    .items
                    .iter()
                    .cloned()
                    .map(|item| offset_item(item, x, Pt(0.0))),
            );
            x += Pt(right_box.width);
        }
        MathBox {
            width: x.val(),
            ascent: grid_box.ascent.max(left_box.ascent).max(right_box.ascent),
            descent: grid_box.descent.max(left_box.descent).max(right_box.descent),
            items,
        }
    }

    fn effective_matrix_options(&self, elem: &MathMatrixElem) -> MathMatrixOptions {
        let mut inherited = MathMatrixOptions {
            explicit: Default::default(),
            ..MathMatrixOptions::default()
        };
        if let Some(chain) = self.lexical_styles {
            if let Some(value) = chain.custom("math.mat.gap") {
                let _ = apply_math_matrix_option(
                    &mut inherited,
                    "gap",
                    value,
                    Span::detached(),
                    false,
                );
            }
            for name in ["delim", "align", "row-gap", "column-gap"] {
                if let Some(value) = chain.custom(&format!("math.mat.{name}")) {
                    let _ = apply_math_matrix_option(
                        &mut inherited,
                        name,
                        value,
                        Span::detached(),
                        false,
                    );
                }
            }
            inherited.augment = set_augment(chain);
        }

        let mut effective = inherited.clone();
        if elem.explicit.delim {
            effective.delim = elem.delim;
        }
        if elem.explicit.align {
            effective.align = elem.align;
        }
        if elem.explicit.row_gap {
            effective.row_gap = elem.row_gap;
        }
        if elem.explicit.column_gap {
            effective.column_gap = elem.column_gap;
        }
        if elem.explicit.augment {
            effective.augment = match (&elem.augment, &inherited.augment) {
                (None, _) => None,
                (Some(inner), Some(outer)) => Some(fold_augment(inner, outer)),
                (Some(inner), None) => Some(inner.clone()),
            };
        }
        effective.explicit = elem.explicit;
        effective
    }

    pub(super) fn compose_aligned_columns(
        &self,
        split_rows: &[Vec<Vec<Content>>],
        style: &TextStyle,
        alignment: HAlign,
        alternating: bool,
    ) -> Vec<Vec<MathBox>> {
        let split_rows: Vec<Vec<Vec<Content>>> = split_rows
            .iter()
            .map(|row| row.iter().map(|cell| promote_across_points(cell)).collect())
            .collect();
        let columns = split_rows.iter().map(Vec::len).max().unwrap_or(0);
        let mut composed: Vec<Vec<MathBox>> =
            split_rows.iter().map(|_| Vec::with_capacity(columns)).collect();
        for column in 0..columns {
            let parts: Vec<Vec<MathBox>> = split_rows
                .iter()
                .map(|row| {
                    let cell_parts = row.get(column).map(Vec::as_slice).unwrap_or(&[]);
                    let mut boxes: Vec<MathBox> = cell_parts
                        .iter()
                        .map(|part| self.layout_node(part, style))
                        .collect();
                    for index in 1..cell_parts.len() {
                        self.space_boundary(cell_parts, index, &mut boxes, style);
                    }
                    boxes
                })
                .collect();
            let count = parts.iter().map(Vec::len).max().unwrap_or(0);
            let mut sub_widths = vec![0.0_f64; count];
            for row in &parts {
                for (index, part) in row.iter().enumerate() {
                    sub_widths[index] = sub_widths[index].max(part.width);
                }
            }
            let column_width: f64 = sub_widths.iter().sum();
            for (row_index, row) in parts.into_iter().enumerate() {
                let mut items = Vec::new();
                let mut ascent = 0.0_f64;
                let mut descent = 0.0_f64;
                let mut point = 0.0_f64;
                for (index, part) in row.into_iter().enumerate() {
                    let x = if count <= 1 {
                        match alignment {
                            HAlign::Start | HAlign::Left => 0.0,
                            HAlign::Center => (column_width - part.width) / 2.0,
                            HAlign::Right | HAlign::End => column_width - part.width,
                        }
                    } else if alternating && index % 2 == 0 {
                        point + sub_widths[index] - part.width
                    } else {
                        point
                    };
                    point += sub_widths[index];
                    ascent = ascent.max(part.ascent);
                    descent = descent.max(part.descent);
                    items.extend(
                        part.items
                            .into_iter()
                            .map(|item| offset_item(item, Pt(x), Pt(0.0))),
                    );
                }
                composed[row_index].push(MathBox {
                    width: column_width,
                    ascent,
                    descent,
                    items,
                });
            }
        }
        composed
    }

    /// Puts the space of the boundary before `parts[index]` on the side of the
    /// alignment point where vanilla puts it.
    pub(super) fn space_boundary(
        &self,
        parts: &[Content],
        index: usize,
        boxes: &mut [MathBox],
        style: &TextStyle,
    ) {
        let left = left_neighbour(parts, index);
        let gap = self.align_boundary_spacing(left, &parts[index], style);
        if gap == 0.0 {
            return;
        }
        if stays_after_point(left, &parts[index], index) {
            if let Some(part) = boxes.get_mut(index) {
                part.width += gap;
                part.items = std::mem::take(&mut part.items)
                    .into_iter()
                    .map(|item| offset_item(item, Pt(gap), Pt(0.0)))
                    .collect();
            }
        } else if let Some(part) = boxes.get_mut(index - 1) {
            part.width += gap;
        }
    }

    pub(super) fn align_boundary_spacing(
        &self,
        left: &Content,
        right: &Content,
        style: &TextStyle,
    ) -> f64 {
        // A side that is empty, or that already is horizontal space, gets none.
        let (Some(left_edge), Some(right_edge)) =
            (spoken_edge(left, false), spoken_edge(right, true))
        else {
            return 0.0;
        };
        if is_spacing(left_edge) || is_spacing(right_edge) {
            return 0.0;
        }
        let (_, left_class) = super::spacing::node_math_class(left_edge);
        let (right_class, _) = super::spacing::node_math_class(right_edge);
        match super::spacing::spacing_between_class(
            left_class,
            right_class,
            style.size.val(),
        ) {
            // In script size only the space of a large operator survives.
            Some(value) => {
                use crate::entities::{
                    layout_types::MathSize, math_class::MathClass::Large,
                };
                let script = style.math_script
                    || matches!(
                        style.math_size,
                        MathSize::Script | MathSize::ScriptScript
                    );
                if script && left_class != Large && right_class != Large {
                    0.0
                } else {
                    value
                }
            }
            None => {
                let spaced = matches!(left_edge, Content::Text(_))
                    || matches!(right_edge, Content::Text(_))
                    || left_class == crate::entities::math_class::MathClass::Fence
                    || right_class == crate::entities::math_class::MathClass::Fence;
                if spaced {
                    self.metrics.advance(" ", style.size, style).val()
                } else {
                    0.0
                }
            }
        }
    }
}

fn resolve_gap(value: Rel<Length>, font: f64) -> f64 {
    value.resolve(Length::pt(font)).resolve_pt(font)
}

fn empty_box() -> MathBox {
    MathBox {
        width: 0.0,
        ascent: 0.0,
        descent: 0.0,
        items: Vec::new(),
    }
}

/// The augmentation of the nested set rules, folded from the outermost in.
fn set_augment(chain: &StyleChain) -> Option<MathMatrixAugment> {
    let values: Vec<&Value> = chain
        .raw_deltas()
        .flat_map(|delta| delta.custom.iter().rev())
        .filter(|(key, _)| key == "math.mat.augment")
        .map(|(_, value)| value)
        .collect();
    values.into_iter().rev().fold(None, |outer, value| {
        let mut options = MathMatrixOptions::default();
        let applied = apply_math_matrix_option(
            &mut options,
            "augment",
            value,
            Span::detached(),
            false,
        );
        match (applied, options.augment, outer) {
            (Ok(()), Some(inner), Some(outer)) => Some(fold_augment(&inner, &outer)),
            (Ok(()), inner, _) => inner,
            (Err(_), _, outer) => outer,
        }
    })
}

fn fold_augment(
    inner: &MathMatrixAugment,
    outer: &MathMatrixAugment,
) -> MathMatrixAugment {
    let stroke = match (&inner.stroke, &outer.stroke) {
        (None, Some(outer)) => Some(outer.clone()),
        (Some(inner), Some(outer)) => Some(fold_stroke(inner, outer)),
        (Some(inner), None) => Some(inner.clone()),
        (None, None) => None,
    };
    MathMatrixAugment {
        hline: inner.hline.clone(),
        vline: inner.vline.clone(),
        stroke,
    }
}

fn fold_stroke(inner: &Stroke, outer: &Stroke) -> Stroke {
    let mut result = inner.clone();
    let defaults = Stroke::default();
    if !inner.specified.paint && inner.paint == defaults.paint {
        result.paint = outer.paint.clone();
    }
    if !inner.specified.thickness && inner.thickness == defaults.thickness {
        result.thickness = outer.thickness;
    }
    if !inner.specified.cap {
        result.cap = outer.cap;
    }
    if !inner.specified.join {
        result.join = outer.join;
    }
    if !inner.specified.dash {
        result.dash = outer.dash.clone();
        result.dash_em = outer.dash_em.clone();
    }
    if !inner.specified.miter_limit {
        result.miter_limit = outer.miter_limit;
    }
    result
}

/// Thickness, paint and cap of the augmentation lines. Without a paint of its
/// own, a stroke takes the text fill.
fn augment_stroke(
    augment: &MathMatrixAugment,
    font: f64,
    fill: &Option<Paint>,
) -> (f64, Option<Paint>, LineCap) {
    let default_thickness = 0.05 * font;
    let Some(stroke) = &augment.stroke else {
        return (default_thickness, fill.clone(), LineCap::Square);
    };
    // Each field the stroke leaves unsaid comes from the automatic stroke.
    let defaults = Stroke::default();
    let paint = if stroke.specified.paint || stroke.paint != defaults.paint {
        Some(Paint::from(stroke.paint.to_color()))
    } else {
        fill.clone()
    };
    let thickness =
        if stroke.specified.thickness || stroke.thickness != defaults.thickness {
            stroke.thickness.resolve_pt(font)
        } else {
            default_thickness
        };
    let cap = if stroke.specified.cap || stroke.cap != defaults.cap {
        stroke.cap
    } else {
        LineCap::Square
    };
    (thickness, paint, cap)
}

/// Which borders of the matrix carry a line.
#[derive(Debug, Clone, Copy, Default)]
struct Borders {
    left: bool,
    right: bool,
    top: bool,
    bottom: bool,
}

struct GridGeometry {
    col_widths: Vec<f64>,
    row_heights: Vec<f64>,
    column_gap: f64,
    row_gap: f64,
}

impl GridGeometry {
    fn measure<M: crate::compiler::layout::FontMetrics>(
        layouter: &MathLayouter<'_, M>,
        rows: &[Vec<MathBox>],
        column_gap: f64,
        row_gap: f64,
        style: &TextStyle,
    ) -> Self {
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        let mut col_widths = vec![0.0_f64; columns];
        for row in rows {
            for (column, cell) in row.iter().enumerate() {
                col_widths[column] = col_widths[column].max(cell.width);
            }
        }
        let paren_style = TextStyle { cramped: true, ..style.clone() };
        let paren = layouter.layout_text_node(&EcoString::from("("), &paren_style);
        let row_heights = rows
            .iter()
            .map(|row| {
                let ascent =
                    row.iter().map(|cell| cell.ascent).fold(paren.ascent, f64::max);
                let descent =
                    row.iter().map(|cell| cell.descent).fold(paren.descent, f64::max);
                ascent + descent
            })
            .collect();
        Self { col_widths, row_heights, column_gap, row_gap }
    }

    fn normalize(offset: i64, dimension: usize) -> Option<usize> {
        let normalized = if offset < 0 { dimension as i64 + offset } else { offset };
        (0..=dimension as i64)
            .contains(&normalized)
            .then_some(normalized as usize)
    }

    fn borders(&self, augment: &MathMatrixAugment) -> Borders {
        let has = |offsets: &[i64], dimension: usize, index: usize| {
            offsets
                .iter()
                .any(|offset| Self::normalize(*offset, dimension) == Some(index))
        };
        let (columns, rows) = (self.col_widths.len(), self.row_heights.len());
        Borders {
            left: has(&augment.vline, columns, 0),
            right: has(&augment.vline, columns, columns),
            top: has(&augment.hline, rows, 0),
            bottom: has(&augment.hline, rows, rows),
        }
    }

    /// Distance of a vertical line from the left edge of the grid: the middle
    /// of the gap that follows the column.
    fn vertical_boundary(&self, offset: i64, borders: Borders) -> Option<f64> {
        let index = Self::normalize(offset, self.col_widths.len())?;
        if index == 0 {
            return Some(self.column_gap / 2.0);
        }
        let lead = if borders.left { self.column_gap } else { 0.0 };
        Some(
            lead + self.col_widths[..index].iter().sum::<f64>()
                + (index - 1) as f64 * self.column_gap
                + self.column_gap / 2.0,
        )
    }

    /// Distance of a horizontal line from the top edge of the grid. The top
    /// line lies a whole gap down, as in the language.
    fn horizontal_boundary(&self, offset: i64, borders: Borders) -> Option<f64> {
        let index = Self::normalize(offset, self.row_heights.len())?;
        if index == 0 {
            return Some(self.row_gap);
        }
        let lead = if borders.top { self.row_gap } else { 0.0 };
        Some(
            lead + self.row_heights[..index].iter().sum::<f64>()
                + (index - 1) as f64 * self.row_gap
                + self.row_gap / 2.0,
        )
    }
}

/// The first or last node of a cell part, past any spaces. `None` for a part
/// with nothing in it.
fn spoken_edge(part: &Content, first: bool) -> Option<&Content> {
    let part = part.source_body();
    if let Content::MathSequence(items) = part {
        let is_space = |node: &&Content| {
            if let Content::Space | Content::SpaceFromNewline = node.source_body() {
                return true;
            }
            false
        };
        return if first {
            items.iter().find(|node| !is_space(node))
        } else {
            items.iter().rev().find(|node| !is_space(node))
        };
    }
    if let Content::Empty = part {
        return None;
    }
    Some(part)
}

/// The part a part spaces itself against: the last one before it with
/// something in it, since empty columns do not separate neighbours.
pub(super) fn left_neighbour(parts: &[Content], index: usize) -> &Content {
    parts[..index]
        .iter()
        .rev()
        .find(|part| spoken_edge(part, false).is_some())
        .unwrap_or(&parts[index - 1])
}

/// Whether the boundary space belongs to the right side and stays there. The
/// space a relation or binary operator asks for moves before the point when
/// the operator opens a left-aligned column (odd `index`); any other space the
/// right side asks for stays with it.
fn stays_after_point(left: &Content, right: &Content, index: usize) -> bool {
    use crate::entities::math_class::MathClass::*;
    let (Some(left), Some(right)) = (spoken_edge(left, false), spoken_edge(right, true))
    else {
        return false;
    };
    let (_, left) = super::spacing::node_math_class(left);
    let (right, _) = super::spacing::node_math_class(right);
    if matches!(left, Punctuation | Opening | Relation) {
        return false;
    }
    match right {
        Relation => index.is_multiple_of(2),
        Binary => left != Binary && index.is_multiple_of(2),
        Large => !matches!(left, Binary | Large),
        _ => false,
    }
}

/// The parts of one row or table cell with each variable operator at the edge of a part made
/// binary when what precedes it, across the alignment point, asks for it.
/// Operators inside a part are already classed by its own sequence.
pub(super) fn promote_across_points(parts: &[Content]) -> Vec<Content> {
    use crate::entities::math_class::MathClass;
    let mut previous: Option<MathClass> = None;
    parts
        .iter()
        .map(|part| {
            let mut nodes: Vec<Content> =
                if let Content::MathSequence(items) = part.source_body() {
                    items.to_vec()
                } else {
                    vec![part.clone()]
                };
            let spoken: Vec<usize> = (0..nodes.len())
                .filter(|&i| {
                    !matches!(
                        nodes[i].source_body(),
                        Content::Space | Content::SpaceFromNewline | Content::Empty
                    )
                })
                .collect();
            let mut changed = false;
            for &i in &spoken {
                if is_spacing(&nodes[i]) {
                    previous = None;
                    continue;
                }
                let (left, right) = super::spacing::node_math_class(&nodes[i]);
                let promoted = super::spacing::promote_vary(left, previous);
                let at_edge = Some(&i) == spoken.first() || Some(&i) == spoken.last();
                if promoted != left && at_edge {
                    nodes[i] = Content::math_class_override(promoted, nodes[i].clone());
                    changed = true;
                }
                previous = Some(if promoted != left { promoted } else { right });
            }
            if changed {
                Content::MathSequence(std::sync::Arc::from(nodes))
            } else {
                part.clone()
            }
        })
        .collect()
}

fn is_spacing(node: &Content) -> bool {
    let node = node.source_body();
    if let Content::HSpace(_) = node {
        return true;
    }
    if let Content::Symbol(text) | Content::MathIdent(text) | Content::MathText(text) =
        node
    {
        return !text.is_empty() && text.chars().all(char::is_whitespace);
    }
    false
}

/// A cell has no lines of its own: its line breaks are ignored.
pub(super) fn without_linebreaks(cell: &Content) -> Content {
    if let Content::Linebreak(_) = cell.source_body() {
        return Content::Empty;
    }
    if let Content::MathSequence(nodes) = cell.source_body() {
        let kept: Vec<Content> = nodes
            .iter()
            .filter(|node| {
                if let Content::Linebreak(_) = node.source_body() {
                    return false;
                }
                true
            })
            .cloned()
            .collect();
        if kept.len() < nodes.len() {
            return Content::MathSequence(kept.into());
        }
    }
    cell.clone()
}

pub(super) fn split_cell_on_align_point(cell: &Content) -> Vec<Content> {
    // A cell written as an equation aligns on the points of its body.
    if let Content::Equation(_) = cell.source_body() {
        let parts = split_cell_on_align_point(&super::attach::unwrap_equation_base(cell));
        if parts.len() > 1 {
            return parts;
        }
    }
    let parts = match cell.source_body() {
        Content::MathSequence(sequence) => {
            let mut parts = Vec::new();
            let mut current = Vec::new();
            for item in sequence.iter() {
                if matches!(item.source_body(), Content::MathAlignPoint(_)) {
                    parts.push(std::mem::take(&mut current));
                } else {
                    current.push(item.clone());
                }
            }
            parts.push(current);
            parts
                .into_iter()
                .map(|part| match part.len() {
                    0 => Content::MathSequence(Arc::from(Vec::new())),
                    1 => part.into_iter().next().unwrap(),
                    _ => Content::MathSequence(Arc::from(part)),
                })
                .collect()
        }
        Content::MathAlignPoint(_) => vec![
            Content::MathSequence(Arc::from(Vec::new())),
            Content::MathSequence(Arc::from(Vec::new())),
        ],
        Content::Source(_)
        | Content::ShowRecipe(_)
        | Content::Realized(_)
        | Content::Located(_)
        | Content::Empty
        | Content::Text(_)
        | Content::Space
        | Content::SpaceFromNewline
        | Content::Parbreak
        | Content::Sequence(_)
        | Content::HtmlElem(_)
        | Content::HtmlFrame(_)
        | Content::Par { .. }
        | Content::Heading(_)
        | Content::Title(_)
        | Content::Strong(_)
        | Content::Emph(_)
        | Content::Raw(_)
        | Content::ListItem(_)
        | Content::EnumItem(_)
        | Content::Link(_)
        | Content::Equation(_)
        | Content::Symbol(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::MathFrac(_)
        | Content::MathAttach(_)
        | Content::MathPrimes(_)
        | Content::MathRoot(_)
        | Content::MathStretch(_)
        | Content::MathDelimited(_)
        | Content::MathLr(_)
        | Content::MathMid(_)
        | Content::MathOverbrace(_)
        | Content::MathUnderbrace(_)
        | Content::MathUnderbracket(_)
        | Content::MathUnderparen(_)
        | Content::MathUndershell(_)
        | Content::MathOverbracket(_)
        | Content::MathOverparen(_)
        | Content::MathOvershell(_)
        | Content::Linebreak(_)
        | Content::MathMatrix(_)
        | Content::MathCases(_)
        | Content::MathAccent(_)
        | Content::MathCancel(_)
        | Content::MathUnderline(_)
        | Content::MathOverline(_)
        | Content::MathVec(_)
        | Content::MathClassOverride(_)
        | Content::MathLimitsOverride(_)
        | Content::MathUnderover(_)
        | Content::MathOp(_)
        | Content::MathStyled(_)
        | Content::Label(_)
        | Content::Ref(_)
        | Content::CounterDisplay(_)
        | Content::CounterUpdate(_)
        | Content::Outline(_)
        | Content::OutlineEntry(_)
        | Content::Figure(_)
        | Content::FigureCaption(_)
        | Content::Image(_)
        | Content::Shape(_)
        | Content::Curve(_)
        | Content::Transform(_)
        | Content::Grid(_)
        | Content::GridHeader(_)
        | Content::GridFooter(_)
        | Content::GridCell(_)
        | Content::SetPage(_)
        | Content::PageRun(_)
        | Content::Align(_)
        | Content::Place(_)
        | Content::Flush(_)
        | Content::Styled(_)
        | Content::Divider(_)
        | Content::Terms(_)
        | Content::TermItem(_)
        | Content::Quote(_)
        | Content::Document { .. }
        | Content::Asset { .. }
        | Content::SmartQuote(_)
        | Content::PdfAttach(_)
        | Content::PdfArtifact(_)
        | Content::Underline(_)
        | Content::Strike(_)
        | Content::Overline(_)
        | Content::SmallCaps { .. }
        | Content::Pad(_)
        | Content::Hide(_)
        | Content::HSpace(_)
        | Content::VSpace(_)
        | Content::Pagebreak(_)
        | Content::Colbreak(_)
        | Content::Stack(_)
        | Content::Boxed(_)
        | Content::Block(_)
        | Content::TableCell(_)
        | Content::Bibliography(_)
        | Content::Cite(_)
        | Content::Footnote(_)
        | Content::FootnoteEntry(_)
        | Content::TableHeader(_)
        | Content::TableFooter(_)
        | Content::GridHLine(_)
        | Content::GridVLine(_)
        | Content::TableHLine(_)
        | Content::TableVLine(_)
        | Content::Table(_)
        | Content::Repeat(_)
        | Content::Columns(_)
        | Content::Metadata(_)
        | Content::State(_)
        | Content::StateUpdate(_)
        | Content::StateDisplay(_)
        | Content::CounterDisplayCallback(_)
        | Content::ContextBlock(_)
        | Content::Dynamic(_) => vec![cell.clone()],
    };
    parts
        .into_iter()
        .map(|part| part.with_source_span(cell.source_span()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::layout::FixedMetrics;
    use crate::entities::elements::math_matrix::MathMatrixExplicit;

    #[test]
    fn matrix_cells_preserve_rows_columns_and_gap_changes() {
        let style = TextStyle::regular(Pt(12.0));
        let layouter = MathLayouter::new(&FixedMetrics, false, &style);
        let mut elem = MathMatrixElem {
            rows: vec![
                vec![Content::MathText("a".into()), Content::MathText("bb".into())],
                vec![Content::MathText("ccc".into()), Content::MathText("d".into())],
            ],
            delim: (None, None),
            align: HAlign::Left,
            augment: None,
            row_gap: Rel { rel: 0.0, abs: Length::pt(12.0) },
            column_gap: Rel { rel: 0.0, abs: Length::pt(8.0) },
            explicit: MathMatrixExplicit {
                delim: true,
                align: true,
                augment: true,
                row_gap: true,
                column_gap: true,
            },
        };
        let cells = |frame: &MathBox| {
            frame
                .items
                .iter()
                .map(|item| match item {
                    FrameItem::Text { text, pos, .. } => {
                        (text.to_string(), pos.x.val(), pos.y.val())
                    }
                    item => panic!("unexpected cell item: {item:?}"),
                })
                .collect::<Vec<_>>()
        };
        let initial = layouter.layout_matrix_elem(&elem, &style);
        let positions = cells(&initial);
        assert_eq!(
            positions.iter().map(|cell| cell.0.as_str()).collect::<Vec<_>>(),
            ["a", "bb", "ccc", "d"]
        );
        assert_eq!(positions[0].2, positions[1].2);
        assert_eq!(positions[2].2, positions[3].2);
        assert!(positions[2].2 > positions[0].2);
        assert_eq!(positions[0].1, positions[2].1);
        assert_eq!(positions[1].1, positions[3].1);
        assert!(positions[1].1 > positions[0].1);

        elem.column_gap.abs = Length::pt(15.0);
        let wider = layouter.layout_matrix_elem(&elem, &style);
        let wider_cells = cells(&wider);
        assert!((wider.width - initial.width - 7.0).abs() < 1e-9);
        assert!((wider_cells[1].1 - positions[1].1 - 7.0).abs() < 1e-9);
        assert_eq!(wider_cells[0].1, positions[0].1);

        elem.row_gap.abs = Length::pt(23.0);
        let taller = layouter.layout_matrix_elem(&elem, &style);
        let taller_cells = cells(&taller);
        let before = positions[2].2 - positions[0].2;
        let after = taller_cells[2].2 - taller_cells[0].2;
        assert!((after - before - 11.0).abs() < 1e-9);
        assert!((taller.width - wider.width).abs() < 1e-9);
    }
}

#[cfg(test)]
mod cell_linebreak_layout_tests {
    use super::super::MathLayouter;
    use crate::compiler::layout::FixedMetrics;
    use crate::entities::{
        content::Content,
        layout_types::{FrameItem, Pt, TextStyle},
    };

    fn heights(content: &Content) -> Vec<f64> {
        fn collect(items: &[FrameItem], found: &mut Vec<f64>) {
            for item in items {
                if let FrameItem::Text { pos, text, .. } = item {
                    if text.as_str() == "x" || text.as_str() == "y" {
                        found.push(pos.y.val());
                    }
                }
                if let FrameItem::TextReplacement { items, .. } = item {
                    collect(items, found);
                }
            }
        }
        let style = TextStyle::regular(Pt(10.0));
        let laid =
            MathLayouter::new(&FixedMetrics, false, &style).layout_node(content, &style);
        let mut found = Vec::new();
        collect(&laid.items, &mut found);
        found
    }

    fn broken() -> Content {
        Content::MathSequence(
            vec![
                Content::MathText("x".into()),
                Content::linebreak(),
                Content::MathText("y".into()),
            ]
            .into(),
        )
    }

    #[test]
    fn a_line_break_in_a_matrix_vector_or_branch_cell_is_ignored() {
        for content in [
            Content::math_matrix(vec![vec![broken()]], ('(', ')')),
            Content::math_vec_full(
                vec![broken()],
                ('(', ')'),
                crate::entities::layout_types::HAlign::Center,
                Default::default(),
                Default::default(),
            ),
            Content::math_cases(vec![vec![broken()]], ('{', '}'), false, None),
        ] {
            let found = heights(&content);
            assert_eq!(found.len(), 2, "{content:?}");
            assert_eq!(found[0], found[1], "{content:?}");
        }
    }
}

#[cfg(test)]
mod boundary_operator_tests {
    use super::super::MathLayouter;
    use super::*;
    use crate::compiler::layout::FixedMetrics;
    use crate::entities::layout_types::TextStyle;

    fn ident(name: &str) -> Content {
        Content::MathIdent(name.into())
    }

    fn text(value: &str) -> Content {
        Content::MathText(value.into())
    }

    fn seq(items: Vec<Content>) -> Content {
        Content::MathSequence(std::sync::Arc::from(items))
    }

    fn twelve_points() -> TextStyle {
        TextStyle { size: Pt(12.0), ..TextStyle::default() }
    }

    /// Width of the single composed column of one row.
    fn width(parts: Vec<Content>) -> f64 {
        let style = twelve_points();
        let layouter = MathLayouter::new(&FixedMetrics, true, &style);
        let rows = vec![vec![parts]];
        layouter.compose_aligned_columns(&rows, &style, HAlign::Center, true)[0][0].width
    }

    #[test]
    fn an_operator_does_not_look_into_the_previous_cell() {
        let style = twelve_points();
        let layouter = MathLayouter::new(&FixedMetrics, true, &style);
        let rows = vec![vec![vec![ident("a")], vec![text("+"), ident("b")]]];
        let composed =
            layouter.compose_aligned_columns(&rows, &style, HAlign::Center, true);
        let alone = width(vec![text("+"), ident("b")]);
        assert!((composed[0][1].width - alone).abs() < 0.01);
    }

    #[test]
    fn a_boundary_in_script_size_takes_no_operator_space() {
        let style = TextStyle { math_script: true, ..twelve_points() };
        let layouter = MathLayouter::new(&FixedMetrics, true, &style);
        for operator in ["+", "="] {
            let gap =
                layouter.align_boundary_spacing(&ident("a"), &text(operator), &style);
            assert!(gap.abs() < 0.01, "{operator}: {gap}");
        }
    }

    #[test]
    fn an_operator_after_the_point_is_binary() {
        let split = width(vec![ident("a"), seq(vec![text("+"), ident("b")])]);
        let joined = width(vec![seq(vec![ident("a"), text("+"), ident("b")])]);
        assert!((split - joined).abs() < 0.01, "{split} != {joined}");
    }

    #[test]
    fn an_operator_before_the_point_is_binary() {
        let split = width(vec![seq(vec![ident("a"), text("+")]), ident("b")]);
        let joined = width(vec![seq(vec![ident("a"), text("+"), ident("b")])]);
        assert!((split - joined).abs() < 0.01, "{split} != {joined}");
    }

    #[test]
    fn the_left_space_of_a_large_operator_stays_after_the_point() {
        let style = twelve_points();
        let layouter = MathLayouter::new(&FixedMetrics, true, &style);
        let rows =
            vec![vec![vec![ident("a"), text("∑")]], vec![vec![ident("a"), ident("x")]]];
        let composed =
            layouter.compose_aligned_columns(&rows, &style, HAlign::Center, true);
        let left = layouter.layout_node(&ident("a"), &style).width;
        let second = composed[1][0]
            .items
            .iter()
            .filter_map(|item| {
                if let FrameItem::Text { pos, .. } | FrameItem::Glyph { pos, .. } = item {
                    Some(pos.x.val())
                } else {
                    None
                }
            })
            .fold(0.0_f64, f64::max);
        assert!((second - left).abs() < 0.01, "{second} != {left}");
    }
}

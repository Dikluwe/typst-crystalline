//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/math/layout/vec.md
//! @prompt-hash d46885bc
//! @layer L1
//! @updated 2026-09-01
//!
//! Layout de `MathVec`: linhas em estilo denominador e gap relativo à região.

use crate::compiler::layout::FontMetrics;
use crate::compiler::stdlib::{apply_math_vec_option, MathVecOptions};
use crate::entities::elements::math_vec::MathVecElem;
use crate::entities::layout_types::{FrameItem, HAlign, Pt, TextStyle};
use crate::entities::span::Span;

use super::{offset_item, GridAlign, MathBox, MathLayouter};

pub(super) fn layout<M: FontMetrics>(
    layouter: &MathLayouter<'_, M>,
    elem: &MathVecElem,
    style: &TextStyle,
) -> MathBox {
    // O vetor vazio conserva identidade no conteúdo, mas não materializa
    // delimitadores nem caixa geométrica.
    if elem.children.is_empty() {
        return MathBox {
            width: 0.0,
            ascent: 0.0,
            descent: 0.0,
            items: vec![],
        };
    }

    // A vector built by code takes the set rules here; in math syntax the
    // call already carries them.
    let mut options = MathVecOptions {
        delim: elem.delim,
        align: elem.align,
        gap: elem.gap,
        explicit: elem.explicit,
    };
    let given = [
        ("delim", elem.explicit.delim),
        ("align", elem.explicit.align),
        ("gap", elem.explicit.gap),
    ];
    if let Some(chain) = layouter.lexical_styles {
        for (name, _) in given.into_iter().filter(|(_, explicit)| !explicit) {
            if let Some(value) = chain.custom(&format!("math.vec.{name}")) {
                let _ = apply_math_vec_option(
                    &mut options,
                    name,
                    value,
                    Span::detached(),
                    false,
                );
            }
        }
    }

    let cell_style = layouter.denominator_style(style);
    let align = match options.align {
        HAlign::Left | HAlign::Start => GridAlign::Left,
        HAlign::Center => GridAlign::Center,
        HAlign::Right | HAlign::End => GridAlign::Right,
    };
    let cells: Vec<_> =
        elem.children.iter().map(super::matrix::without_linebreaks).collect();
    let split: Vec<Vec<Vec<_>>> = cells
        .iter()
        .map(|cell| vec![super::matrix::split_cell_on_align_point(cell)])
        .collect();
    // Elements with alignment points align them down the vector.
    let (rows, align) = if split.iter().flatten().any(|parts| parts.len() > 1) {
        (
            layouter.compose_aligned_columns(&split, &cell_style, options.align, true),
            GridAlign::Left,
        )
    } else {
        let rows = cells
            .iter()
            .map(|cell| vec![layouter.layout_node(cell, &cell_style)])
            .collect();
        (rows, align)
    };
    let relative = if layouter.region_height.val().is_finite() {
        options.gap.rel * layouter.region_height.val()
    } else {
        0.0
    };
    let row_gap = relative + options.gap.abs.resolve_pt(style.size.val());
    let grid =
        layouter.layout_grid_boxes(rows, align, Pt(0.0), Pt(row_gap), &[], &cell_style);

    let target = layouter.grid_delim_target_du(&grid, style);
    let empty = || MathBox {
        width: 0.0,
        ascent: 0.0,
        descent: 0.0,
        items: vec![],
    };
    let left = if options.delim.0 == '\0' {
        empty()
    } else {
        layouter.layout_stretchy_delimiter(options.delim.0, target, style)
    };
    let right = if options.delim.1 == '\0' {
        empty()
    } else {
        layouter.layout_stretchy_delimiter(options.delim.1, target, style)
    };
    let grid = layouter.apply_axis_offset(grid, style.size);

    let mut items: Vec<FrameItem> = Vec::new();
    let mut x = Pt(0.0);
    for item in &left.items {
        items.push(offset_item(item.clone(), x, Pt(0.0)));
    }
    x += Pt(left.width);
    for item in &grid.items {
        items.push(offset_item(item.clone(), x, Pt(0.0)));
    }
    x += Pt(grid.width);
    for item in &right.items {
        items.push(offset_item(item.clone(), x, Pt(0.0)));
    }
    x += Pt(right.width);

    MathBox {
        width: x.val(),
        ascent: grid.ascent.max(left.ascent).max(right.ascent),
        descent: grid.descent.max(left.descent).max(right.descent),
        items,
    }
}

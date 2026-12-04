//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/export/stream/draw/group.md
//! @prompt-hash 9ac610ce
//! @layer L3
//! @updated 2026-12-04

use super::super::{emit_shape_path_local, group_bbox_from_fields, PageContext};
use typst_core::entities::layout_types::{FrameItem, Rect};

/// Paints a Group at page coordinates and returns its pending restores.
pub(super) fn top_group(
    ops: &mut String,
    item: &FrameItem,
    page_height: f64,
    ctx: &PageContext,
    inside_replacement: bool,
    defer_restore: bool,
) -> usize {
    let FrameItem::Group {
        paint_root,
        pos,
        matrix,
        clip_mask,
        inner_width,
        inner_height,
        items,
    } = item
    else {
        unreachable!()
    };
    let outer_root = ctx.text_root.get();
    if *paint_root {
        ctx.text_root.set(item as *const FrameItem as usize);
    }
    let pdf_y = page_height - pos.y.val();

    ops.push_str("q\n");
    ops.push_str(&format!(
        "{:.6} {:.6} {:.6} {:.6} {:.5} {:.5} cm\n",
        matrix.a,
        -matrix.b,
        matrix.c,
        -matrix.d,
        pos.x.val() + matrix.tx,
        pdf_y - matrix.ty,
    ));

    if let Some(mask) = clip_mask {
        emit_shape_path_local(ops, mask, *inner_width, *inner_height);
        ops.push_str("W n\n");
    }

    let group_bbox = group_bbox_from_fields(*pos, *inner_width, *inner_height);
    let child_restores = super::draw_children_local(
        ops,
        items,
        Some(group_bbox),
        ctx,
        inside_replacement,
        defer_restore,
    );
    ctx.text_root.set(outer_root);
    if defer_restore {
        child_restores + 1
    } else {
        ops.push_str("Q\n");
        0
    }
}

/// Paints Link children through the page-coordinate dispatch.
pub(super) fn top_link(
    ops: String,
    items: &[FrameItem],
    page_height: f64,
    ctx: &PageContext,
    inside_replacement: bool,
    defer_restore: bool,
) -> (String, usize) {
    super::draw_children_top(
        ops,
        items,
        page_height,
        ctx,
        inside_replacement,
        defer_restore,
    )
}

/// Paints a Group in group-local space and returns its pending restores.
pub(super) fn local_group(
    ops: &mut String,
    item: &FrameItem,
    ctx: &PageContext,
    inside_replacement: bool,
    defer_restore: bool,
) -> usize {
    let FrameItem::Group {
        paint_root,
        pos,
        matrix,
        clip_mask,
        inner_width,
        inner_height,
        items,
    } = item
    else {
        unreachable!()
    };
    let outer_root = ctx.text_root.get();
    if *paint_root {
        ctx.text_root.set(item as *const FrameItem as usize);
    }
    ops.push_str("q\n");
    ops.push_str(&format!(
        "{:.6} {:.6} {:.6} {:.6} {:.5} {:.5} cm\n",
        matrix.a,
        matrix.b,
        matrix.c,
        matrix.d,
        pos.x.0 + matrix.tx,
        pos.y.0 + matrix.ty,
    ));
    if let Some(mask) = clip_mask {
        emit_shape_path_local(ops, mask, *inner_width, *inner_height);
        ops.push_str("W n\n");
    }
    let group_bbox = group_bbox_from_fields(*pos, *inner_width, *inner_height);
    let child_restores = super::draw_children_local(
        ops,
        items,
        Some(group_bbox),
        ctx,
        inside_replacement,
        defer_restore,
    );
    ctx.text_root.set(outer_root);
    if defer_restore {
        child_restores + 1
    } else {
        ops.push_str("Q\n");
        0
    }
}

/// Paints Link children in the current group-local space.
pub(super) fn local_link(
    ops: &mut String,
    items: &[FrameItem],
    parent_bbox_override: Option<Rect>,
    ctx: &PageContext,
    inside_replacement: bool,
    defer_restore: bool,
) -> usize {
    super::draw_children_local(
        ops,
        items,
        parent_bbox_override,
        ctx,
        inside_replacement,
        defer_restore,
    )
}

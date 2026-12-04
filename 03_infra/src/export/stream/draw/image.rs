//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/export/stream/draw/image.md
//! @prompt-hash 7bd4bfe9
//! @layer L3
//! @updated 2026-12-04

use super::super::PageContext;
use std::sync::Arc;
use typst_core::entities::layout_types::{FrameItem, Point, Pt, Rect, TransformMatrix};

fn image_clip_needed(clip: &Rect, pos: &Point, width: Pt, height: Pt) -> bool {
    clip.x.0 > pos.x.0
        || clip.y.0 > pos.y.0
        || clip.x.0 + clip.w.0 < pos.x.0 + width.0
        || clip.y.0 + clip.h.0 < pos.y.0 + height.0
}

/// Composes the EXIF orientation (1-8) with the layout size and position into
/// the image `cm` matrix; `width`/`height` are the final layout dimensions.
fn image_exif_matrix(
    orientation: u32,
    width: f64,
    height: f64,
    pos_x: f64,
    pdf_y: f64,
) -> TransformMatrix {
    let (a, b, c, d, tx, ty) = match orientation {
        2 => (-width, 0.0, 0.0, height, width, 0.0),
        3 => (-width, 0.0, 0.0, -height, width, height),
        4 => (width, 0.0, 0.0, -height, 0.0, height),
        5 => (0.0, -height, -width, 0.0, width, height),
        6 => (0.0, -height, width, 0.0, 0.0, height),
        7 => (0.0, height, width, 0.0, 0.0, 0.0),
        8 => (0.0, height, -width, 0.0, width, 0.0),
        _ => (width, 0.0, 0.0, height, 0.0, 0.0),
    };

    TransformMatrix { a, b, c, d, tx: tx + pos_x, ty: ty + pdf_y }
}

/// Paints an Image item at page coordinates.
pub(super) fn top(
    ops: &mut String,
    item: &FrameItem,
    page_height: f64,
    ctx: &PageContext,
) {
    let FrameItem::Image {
        pos, data, width, height, clip_rect, orientation, ..
    } = item
    else {
        unreachable!()
    };
    let ptr = Arc::as_ptr(data) as usize;
    if let Some(&idx) = ctx.ptr_to_idx.get(&ptr) {
        let pdf_y = page_height - pos.y.val() - height.val();
        let matrix = image_exif_matrix(
            *orientation,
            width.val(),
            height.val(),
            pos.x.val(),
            pdf_y,
        );
        ops.push_str("q\n");
        if let Some(clip) =
            clip_rect.filter(|clip| image_clip_needed(clip, pos, *width, *height))
        {
            let clip_pdf_y = page_height - clip.y.val() - clip.h.val();
            ops.push_str(&format!(
                "{:.3} {:.3} {:.3} {:.3} re W n\n",
                clip.x.val(),
                clip_pdf_y,
                clip.w.val(),
                clip.h.val()
            ));
        }
        ops.push_str(&format!(
            "{:.5} {:.5} {:.5} {:.5} {:.5} {:.5} cm\n/{} Do\nQ\n",
            matrix.a,
            matrix.b,
            matrix.c,
            matrix.d,
            matrix.tx,
            matrix.ty,
            ctx.img_refs[idx].name
        ));
    }
}

/// Paints an Image item in group-local space.
pub(super) fn local(ops: &mut String, item: &FrameItem, ctx: &PageContext) {
    let FrameItem::Image {
        pos, data, width, height, clip_rect, orientation, ..
    } = item
    else {
        unreachable!()
    };
    let ptr = std::sync::Arc::as_ptr(data) as usize;
    if let Some(&idx) = ctx.ptr_to_idx.get(&ptr) {
        let matrix =
            image_exif_matrix(*orientation, width.val(), height.val(), pos.x.0, pos.y.0);
        ops.push_str("q\n");
        if let Some(clip) =
            clip_rect.filter(|clip| image_clip_needed(clip, pos, *width, *height))
        {
            ops.push_str(&format!(
                "{:.3} {:.3} {:.3} {:.3} re W n\n",
                clip.x.val(),
                clip.y.val(),
                clip.w.val(),
                clip.h.val()
            ));
        }
        ops.push_str(&format!(
            "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} cm\n/{} Do\nQ\n",
            matrix.a,
            matrix.b,
            matrix.c,
            matrix.d,
            matrix.tx,
            matrix.ty,
            ctx.img_refs[idx].name
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{ImageRef, StreamMode};
    use super::super::{draw_item_local, draw_item_top};
    use super::*;

    #[test]
    fn image_clip_is_emitted_only_for_real_crop_in_top_and_local_streams() {
        use typst_core::entities::layout_types::{Point, Pt, Rect};
        let data = Arc::new(vec![1]);
        let mut images = std::collections::HashMap::new();
        images.insert(Arc::as_ptr(&data) as usize, 0);
        let refs = [ImageRef { main_obj_id: 1, name: "Im1".into() }];
        let patterns = std::collections::HashMap::new();
        let ctx = PageContext::type1(&images, &refs, &patterns, &[], StreamMode::Verbose);
        let item = |clip_rect| FrameItem::Image {
            format: None,
            pos: Point { x: Pt(8.0), y: Pt(8.0) },
            data: Arc::clone(&data),
            width: Pt(80.0),
            height: Pt(80.0),
            intrinsic_width: 1,
            intrinsic_height: 1,
            clip_rect,
            orientation: 1,
            alt: None,
        };
        let same = item(Some(Rect { x: Pt(8.0), y: Pt(8.0), w: Pt(80.0), h: Pt(80.0) }));
        let crop = item(Some(Rect { x: Pt(8.0), y: Pt(8.0), w: Pt(60.0), h: Pt(80.0) }));
        assert!(!draw_item_top(String::new(), &same, 128.0, &ctx).contains(" re W n"));
        assert!(draw_item_top(String::new(), &crop, 128.0, &ctx).contains(" re W n"));
        let mut local = String::new();
        draw_item_local(&mut local, &same, None, &ctx);
        assert!(!local.contains(" re W n"));
        local.clear();
        draw_item_local(&mut local, &crop, None, &ctx);
        assert!(local.contains(" re W n"));
    }

    #[test]
    fn exif_rotation_preserves_image_origin() {
        let matrix = image_exif_matrix(6, 30.0, 20.0, 7.0, 11.0);
        assert_eq!((matrix.a, matrix.b, matrix.c, matrix.d), (0.0, -20.0, 30.0, 0.0));
        assert_eq!((matrix.tx, matrix.ty), (7.0, 31.0));
    }
}

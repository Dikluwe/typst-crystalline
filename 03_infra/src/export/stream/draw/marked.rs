//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/export/stream/draw/marked.md
//! @prompt-hash e56ac734
//! @layer L3
//! @updated 2026-12-04

use super::super::{
    emit_glyph_pdf_marked, emit_glyph_pdf_verbose_marked, opacity_operator,
    solid_opacity, text_paint_prefix, PageContext, PdfTags, StreamMode,
};
use super::text::{group_text_flip_close, group_text_flip_open};
use typst_core::entities::elements::pdf_artifact::ArtifactKind;
use typst_core::entities::layout_types::{FrameItem, Rect, SemanticKind};

fn semantic_opening(
    item: &FrameItem,
    kind: SemanticKind,
    ctx: &PageContext,
) -> Option<String> {
    if ctx.tags != PdfTags::Enabled {
        return None;
    }
    match kind {
        SemanticKind::Formula => {
            let key = item as *const FrameItem as usize;
            ctx.semantic_mcids
                .get(&key)
                .map(|mcid| format!("/Formula << /MCID {mcid} >> BDC\n"))
        }
        SemanticKind::Label => ctx
            .semantic_mcids
            .get(&(item as *const FrameItem as usize))
            .map(|mcid| format!("/Lbl << /MCID {mcid} >> BDC\n")),
        SemanticKind::Artifact(ArtifactKind::Header) => Some(
            "/Artifact << /Attached [/Top] /Subtype /Header /Type /Pagination >> BDC\n"
                .into(),
        ),
        SemanticKind::Artifact(ArtifactKind::Background) => {
            Some("/Artifact << /Type /Background >> BDC\n".into())
        }
        SemanticKind::Artifact(_) => Some("/Artifact BMC\n".into()),
        SemanticKind::TableHeaderCell { .. } => ctx
            .semantic_mcids
            .get(&(item as *const FrameItem as usize))
            .map(|mcid| format!("/TH << /MCID {mcid} >> BDC\n")),
        SemanticKind::TableDataCell { .. } => ctx
            .semantic_mcids
            .get(&(item as *const FrameItem as usize))
            .map(|mcid| format!("/TD << /MCID {mcid} >> BDC\n")),
        SemanticKind::Table { .. }
        | SemanticKind::TableHead { .. }
        | SemanticKind::TableBody { .. }
        | SemanticKind::TableRow { .. }
        | SemanticKind::ExplicitLinebreakBoundary
        | SemanticKind::ParbreakBoundary => None,
    }
}

/// The Large-operator envelope supplies one causal text for already-positioned
/// glyph parts. A leaf MCID would interleave with this spanning ActualText,
/// so retain the generic path whenever one is present.
fn glyph_replacement_can_mark(items: &[FrameItem], ctx: &PageContext) -> bool {
    !items.is_empty()
        && !matches!(&ctx.font_scenario, super::super::FontScenario::Type1)
        && items.iter().all(|item| matches!(item, FrameItem::Glyph { .. }))
        && items.iter().all(|item| super::ua1_leaf_opening(item, ctx).is_none())
}

/// Under UA1, paragraph and line boundaries paint nothing.
pub(super) fn is_ua1_boundary(kind: SemanticKind, ctx: &PageContext) -> bool {
    ctx.ua1
        && matches!(
            kind,
            SemanticKind::ParbreakBoundary | SemanticKind::ExplicitLinebreakBoundary
        )
}

/// Paints an authored TextReplacement at page coordinates.
pub(super) fn top_replacement(
    mut ops: String,
    text: &str,
    items: &[FrameItem],
    page_height: f64,
    ctx: &PageContext,
) -> String {
    if glyph_replacement_can_mark(items, ctx) {
        for (index, child) in items.iter().enumerate() {
            let FrameItem::Glyph { pos, glyph_id, size, style, .. } = child else {
                unreachable!()
            };
            let open = (index == 0).then_some(text);
            let close = index + 1 == items.len();
            let (f, s) = solid_opacity(child);
            let glyph_opacity = opacity_operator(f, s) + &text_paint_prefix(child, ctx);
            if !glyph_opacity.is_empty() {
                ops.push_str("q\n");
                ops.push_str(&glyph_opacity);
            }
            match ctx.mode {
                StreamMode::Compact => emit_glyph_pdf_marked(
                    &mut ops,
                    pos.x.val(),
                    page_height - pos.y.val(),
                    *glyph_id,
                    *size,
                    style,
                    &ctx.font_scenario,
                    open,
                    close,
                ),
                StreamMode::Verbose => emit_glyph_pdf_verbose_marked(
                    &mut ops,
                    pos.x.val(),
                    page_height - pos.y.val(),
                    *glyph_id,
                    *size,
                    style,
                    &ctx.font_scenario,
                    open,
                    close,
                ),
            }
            if !glyph_opacity.is_empty() {
                ops.push_str("Q\n");
            }
        }
    } else {
        super::super::text_replacement::opening(&mut ops, text);
        let mut tail = 0;
        for (index, child) in items.iter().enumerate() {
            let result = super::draw_item_top_inner(
                ops,
                child,
                page_height,
                ctx,
                index + 1 == items.len(),
                true,
                None,
            );
            ops = result.0;
            tail = result.1;
        }
        super::super::text_replacement::closing(&mut ops);
        for _ in 0..tail {
            ops.push_str("Q\n");
        }
    }
    ops
}

/// Paints a Semantic container at page coordinates inside its marked-content
/// scope and returns its pending restores.
pub(super) fn top_semantic(
    mut ops: String,
    item: &FrameItem,
    page_height: f64,
    ctx: &PageContext,
    inside_replacement: bool,
    defer_restore: bool,
) -> (String, usize) {
    let FrameItem::Semantic { kind, items, .. } = item else { unreachable!() };
    let opening = semantic_opening(item, *kind, ctx);
    if let Some(ref opening) = opening {
        ops.push_str(opening);
    }
    let container_restores;
    (ops, container_restores) = super::draw_children_top(
        ops,
        items,
        page_height,
        ctx,
        inside_replacement,
        defer_restore,
    );
    if opening.is_some() {
        ops.push_str("EMC\n");
    }
    (ops, container_restores)
}

/// Paints an authored TextReplacement in group-local space.
pub(super) fn local_replacement(
    ops: &mut String,
    text: &str,
    items: &[FrameItem],
    parent_bbox_override: Option<Rect>,
    ctx: &PageContext,
) {
    if glyph_replacement_can_mark(items, ctx) {
        for (index, child) in items.iter().enumerate() {
            let FrameItem::Glyph { pos, glyph_id, size, style, .. } = child else {
                unreachable!()
            };
            let open = (index == 0).then_some(text);
            let close = index + 1 == items.len();
            let (f, s) = solid_opacity(child);
            let glyph_opacity = opacity_operator(f, s) + &text_paint_prefix(child, ctx);
            if !glyph_opacity.is_empty() {
                ops.push_str("q\n");
                ops.push_str(&glyph_opacity);
            }
            let y_eff = group_text_flip_open(ops, pos.y.val());
            match ctx.mode {
                StreamMode::Compact => emit_glyph_pdf_marked(
                    ops,
                    pos.x.val(),
                    y_eff,
                    *glyph_id,
                    *size,
                    style,
                    &ctx.font_scenario,
                    open,
                    close,
                ),
                StreamMode::Verbose => emit_glyph_pdf_verbose_marked(
                    ops,
                    pos.x.val(),
                    y_eff,
                    *glyph_id,
                    *size,
                    style,
                    &ctx.font_scenario,
                    open,
                    close,
                ),
            }
            group_text_flip_close(ops);
            if !glyph_opacity.is_empty() {
                ops.push_str("Q\n");
            }
        }
    } else {
        super::super::text_replacement::opening(ops, text);
        let mut tails = 0;
        for (index, child) in items.iter().enumerate() {
            tails = super::draw_item_local_inner(
                ops,
                child,
                parent_bbox_override,
                ctx,
                index + 1 == items.len(),
                true,
                None,
            );
        }
        super::super::text_replacement::closing(ops);
        for _ in 0..tails {
            ops.push_str("Q\n");
        }
    }
}

/// Paints a Semantic container in group-local space inside its marked-content
/// scope and returns its pending restores.
pub(super) fn local_semantic(
    ops: &mut String,
    item: &FrameItem,
    parent_bbox_override: Option<Rect>,
    ctx: &PageContext,
    inside_replacement: bool,
    defer_restore: bool,
) -> usize {
    let FrameItem::Semantic { kind, items, .. } = item else { unreachable!() };
    let opening = semantic_opening(item, *kind, ctx);
    if let Some(ref opening) = opening {
        ops.push_str(opening);
    }
    let restores = super::draw_children_local(
        ops,
        items,
        parent_bbox_override,
        ctx,
        inside_replacement,
        defer_restore,
    );
    if opening.is_some() {
        ops.push_str("EMC\n");
    }
    restores
}

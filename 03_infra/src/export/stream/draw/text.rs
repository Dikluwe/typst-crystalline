//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/export/stream/draw/text.md
//! @prompt-hash 0d9499ad
//! @layer L3
//! @updated 2026-12-04

use super::super::{
    emit_glyph_pdf, emit_glyph_pdf_verbose, emit_shaped_pdf, emit_shaped_pdf_deferred,
    emit_shaped_pdf_verbose, emit_shaped_pdf_verbose_deferred, emit_text_pdf,
    emit_text_pdf_deferred, emit_text_pdf_verbose, emit_text_pdf_verbose_deferred,
    PageContext, StreamMode,
};
use typst_core::entities::layout_types::{FrameItem, Point, Pt, TextStyle};

/// Opens the reflection envelope that restores the text helpers' Y-up
/// precondition inside a Group and returns the reflected baseline.
pub(super) fn group_text_flip_open(ops: &mut String, pos_y: f64) -> f64 {
    ops.push_str("q\n1 0 0 -1 0 0 cm\n");
    -pos_y
}

/// Closes the envelope opened by `group_text_flip_open`.
pub(super) fn group_text_flip_close(ops: &mut String) {
    ops.push_str("Q\n");
}

/// Paints fallback text at page coordinates and leaves its graphics tail open.
pub(super) fn top_text_deferred(
    ops: &mut String,
    pos: &Point,
    text: &str,
    style: &TextStyle,
    page_height: f64,
    ctx: &PageContext,
) -> bool {
    match ctx.mode {
        StreamMode::Compact => emit_text_pdf_deferred(
            ops,
            pos.x.0,
            page_height - pos.y.0,
            text,
            style,
            &ctx.font_scenario,
        ),
        StreamMode::Verbose => emit_text_pdf_verbose_deferred(
            ops,
            pos.x.0,
            page_height - pos.y.0,
            text,
            style,
            &ctx.font_scenario,
        ),
    }
}

/// Paints a shaped run at page coordinates and leaves its graphics tail open.
pub(super) fn top_shaped_deferred(
    ops: &mut String,
    item: &FrameItem,
    page_height: f64,
    ctx: &PageContext,
    occurrence: Option<&str>,
    inside_replacement: bool,
) -> bool {
    let FrameItem::TextShaped { pos, glyphs, style, text, units_per_em, font, .. } = item
    else {
        unreachable!()
    };
    if let Some(actual) = occurrence {
        super::super::text::emit_shaped_occurrence(
            ops,
            (pos.x.0, page_height - pos.y.0),
            item,
            ctx,
            actual,
            false,
        )
    } else if inside_replacement {
        let emit = match ctx.mode {
            StreamMode::Compact => super::super::text::emit_shaped_pdf_inner,
            StreamMode::Verbose => super::super::text::emit_shaped_pdf_verbose_inner,
        };
        emit(
            ops,
            pos.x.0,
            page_height - pos.y.0,
            glyphs,
            text,
            style,
            &ctx.font_scenario,
            *units_per_em,
            false,
            font.as_ref(),
            false,
        )
    } else {
        match ctx.mode {
            StreamMode::Compact => emit_shaped_pdf_deferred(
                ops,
                pos.x.0,
                page_height - pos.y.0,
                glyphs,
                text,
                style,
                &ctx.font_scenario,
                *units_per_em,
                font.as_ref(),
            ),
            StreamMode::Verbose => emit_shaped_pdf_verbose_deferred(
                ops,
                pos.x.0,
                page_height - pos.y.0,
                glyphs,
                text,
                style,
                &ctx.font_scenario,
                *units_per_em,
                font.as_ref(),
            ),
        }
    }
}

/// Delegates a causal separator to the separator owner at page coordinates.
pub(super) fn top_separator(
    ops: &mut String,
    item: &FrameItem,
    page_height: f64,
    ctx: &PageContext,
    occurrence: Option<&str>,
) {
    let FrameItem::TextSeparator { pos, style, origin, bidi, .. } = item else {
        unreachable!()
    };
    if let Some(actual) = occurrence {
        super::super::separator::emit_marked(
            ops,
            pos.x.0,
            page_height - pos.y.0,
            style,
            actual,
            ctx,
        );
    } else {
        super::super::separator::emit(
            ops,
            pos.x.val(),
            page_height - pos.y.val(),
            style,
            *origin,
            bidi.as_ref(),
            ctx,
        );
    }
}

/// Paints a shaped run at page coordinates.
pub(super) fn top_shaped(
    ops: &mut String,
    item: &FrameItem,
    page_height: f64,
    ctx: &PageContext,
    occurrence: Option<&str>,
    inside_replacement: bool,
) {
    let FrameItem::TextShaped { pos, glyphs, style, text, units_per_em, font, .. } = item
    else {
        unreachable!()
    };
    let pdf_y = page_height - pos.y.val();
    if let Some(actual) = occurrence {
        let _ = super::super::text::emit_shaped_occurrence(
            ops,
            (pos.x.0, pdf_y),
            item,
            ctx,
            actual,
            true,
        );
    } else if inside_replacement {
        let _ = {
            let emit = match ctx.mode {
                StreamMode::Compact => super::super::text::emit_shaped_pdf_inner,
                StreamMode::Verbose => super::super::text::emit_shaped_pdf_verbose_inner,
            };
            emit(
                ops,
                pos.x.val(),
                pdf_y,
                glyphs,
                text,
                style,
                &ctx.font_scenario,
                *units_per_em,
                true,
                font.as_ref(),
                false,
            )
        };
    } else {
        match ctx.mode {
            StreamMode::Compact => emit_shaped_pdf(
                ops,
                pos.x.val(),
                pdf_y,
                glyphs,
                text.as_str(),
                style,
                &ctx.font_scenario,
                *units_per_em,
                font.as_ref(),
            ),
            StreamMode::Verbose => emit_shaped_pdf_verbose(
                ops,
                pos.x.val(),
                pdf_y,
                glyphs,
                text.as_str(),
                style,
                &ctx.font_scenario,
                *units_per_em,
                font.as_ref(),
            ),
        }
    }
}

/// Paints fallback text at page coordinates.
pub(super) fn top_text(
    ops: &mut String,
    pos: &Point,
    text: &str,
    style: &TextStyle,
    page_height: f64,
    ctx: &PageContext,
) {
    let pdf_y = page_height - pos.y.val();
    match ctx.mode {
        StreamMode::Compact => {
            emit_text_pdf(ops, pos.x.val(), pdf_y, text, style, &ctx.font_scenario)
        }
        StreamMode::Verbose => emit_text_pdf_verbose(
            ops,
            pos.x.val(),
            pdf_y,
            text,
            style,
            &ctx.font_scenario,
        ),
    }
}

/// Paints one positioned glyph at page coordinates.
pub(super) fn top_glyph(
    ops: &mut String,
    pos: &Point,
    glyph_id: u16,
    size: Pt,
    style: &TextStyle,
    page_height: f64,
    ctx: &PageContext,
) {
    let pdf_y = page_height - pos.y.val();
    match ctx.mode {
        StreamMode::Compact => emit_glyph_pdf(
            ops,
            pos.x.val(),
            pdf_y,
            glyph_id,
            size,
            style,
            &ctx.font_scenario,
        ),
        StreamMode::Verbose => emit_glyph_pdf_verbose(
            ops,
            pos.x.val(),
            pdf_y,
            glyph_id,
            size,
            style,
            &ctx.font_scenario,
        ),
    }
}

/// Paints fallback text in group-local space and returns the pending restores.
pub(super) fn local_text_deferred(
    ops: &mut String,
    pos: &Point,
    text: &str,
    style: &TextStyle,
    ctx: &PageContext,
) -> usize {
    let mut restores = 0;
    ops.push_str("q\n1 0 0 -1 0 0 cm\n");
    match ctx.mode {
        StreamMode::Compact => {
            let tail = emit_text_pdf_deferred(
                ops,
                pos.x.0,
                -pos.y.0,
                text,
                style,
                &ctx.font_scenario,
            );
            if tail {
                restores += 1;
            }
        }
        StreamMode::Verbose => {
            let tail = emit_text_pdf_verbose_deferred(
                ops,
                pos.x.0,
                -pos.y.0,
                text,
                style,
                &ctx.font_scenario,
            );
            if tail {
                restores += 1;
            }
        }
    }
    restores += 1;
    restores
}

/// Paints a shaped run in group-local space and returns the pending restores.
pub(super) fn local_shaped_deferred(
    ops: &mut String,
    item: &FrameItem,
    ctx: &PageContext,
    occurrence: Option<&str>,
    inside_replacement: bool,
) -> usize {
    let FrameItem::TextShaped { pos, glyphs, style, text, units_per_em, font, .. } = item
    else {
        unreachable!()
    };
    let mut restores = 0;
    ops.push_str("q\n1 0 0 -1 0 0 cm\n");
    if let Some(actual) = occurrence {
        restores += usize::from(super::super::text::emit_shaped_occurrence(
            ops,
            (pos.x.0, -pos.y.0),
            item,
            ctx,
            actual,
            false,
        ));
    } else if inside_replacement {
        let tail = {
            let emit = match ctx.mode {
                StreamMode::Compact => super::super::text::emit_shaped_pdf_inner,
                StreamMode::Verbose => super::super::text::emit_shaped_pdf_verbose_inner,
            };
            emit(
                ops,
                pos.x.0,
                -pos.y.0,
                glyphs,
                text,
                style,
                &ctx.font_scenario,
                *units_per_em,
                false,
                font.as_ref(),
                false,
            )
        };
        restores += usize::from(tail);
    } else {
        match ctx.mode {
            StreamMode::Compact => {
                let tail = emit_shaped_pdf_deferred(
                    ops,
                    pos.x.0,
                    -pos.y.0,
                    glyphs,
                    text,
                    style,
                    &ctx.font_scenario,
                    *units_per_em,
                    font.as_ref(),
                );
                if tail {
                    restores += 1;
                }
            }
            StreamMode::Verbose => {
                let tail = emit_shaped_pdf_verbose_deferred(
                    ops,
                    pos.x.0,
                    -pos.y.0,
                    glyphs,
                    text,
                    style,
                    &ctx.font_scenario,
                    *units_per_em,
                    font.as_ref(),
                );
                if tail {
                    restores += 1;
                }
            }
        }
    }
    restores += 1;
    restores
}

/// Delegates a causal separator to the separator owner in group-local space.
pub(super) fn local_separator(
    ops: &mut String,
    item: &FrameItem,
    ctx: &PageContext,
    occurrence: Option<&str>,
) {
    let FrameItem::TextSeparator { pos, style, origin, bidi, .. } = item else {
        unreachable!()
    };
    let y_eff = group_text_flip_open(ops, pos.y.0);
    if let Some(actual) = occurrence {
        super::super::separator::emit_marked(ops, pos.x.0, y_eff, style, actual, ctx);
    } else {
        super::super::separator::emit(
            ops,
            pos.x.0,
            y_eff,
            style,
            *origin,
            bidi.as_ref(),
            ctx,
        );
    }
    group_text_flip_close(ops);
}

/// Paints a shaped run in group-local space.
pub(super) fn local_shaped(
    ops: &mut String,
    item: &FrameItem,
    ctx: &PageContext,
    occurrence: Option<&str>,
    inside_replacement: bool,
) {
    let FrameItem::TextShaped { pos, glyphs, style, text, units_per_em, font, .. } = item
    else {
        unreachable!()
    };
    let y_eff = group_text_flip_open(ops, pos.y.0);
    if let Some(actual) = occurrence {
        let _ = super::super::text::emit_shaped_occurrence(
            ops,
            (pos.x.0, y_eff),
            item,
            ctx,
            actual,
            true,
        );
    } else if inside_replacement {
        let _ = {
            let emit = match ctx.mode {
                StreamMode::Compact => super::super::text::emit_shaped_pdf_inner,
                StreamMode::Verbose => super::super::text::emit_shaped_pdf_verbose_inner,
            };
            emit(
                ops,
                pos.x.0,
                y_eff,
                glyphs,
                text,
                style,
                &ctx.font_scenario,
                *units_per_em,
                true,
                font.as_ref(),
                false,
            )
        };
    } else {
        match ctx.mode {
            StreamMode::Compact => emit_shaped_pdf(
                ops,
                pos.x.0,
                y_eff,
                glyphs,
                text.as_str(),
                style,
                &ctx.font_scenario,
                *units_per_em,
                font.as_ref(),
            ),
            StreamMode::Verbose => emit_shaped_pdf_verbose(
                ops,
                pos.x.0,
                y_eff,
                glyphs,
                text.as_str(),
                style,
                &ctx.font_scenario,
                *units_per_em,
                font.as_ref(),
            ),
        }
    }
    group_text_flip_close(ops);
}

/// Paints fallback text in group-local space.
pub(super) fn local_text(
    ops: &mut String,
    pos: &Point,
    text: &str,
    style: &TextStyle,
    ctx: &PageContext,
) {
    let y_eff = group_text_flip_open(ops, pos.y.0);
    match ctx.mode {
        StreamMode::Compact => {
            emit_text_pdf(ops, pos.x.0, y_eff, text, style, &ctx.font_scenario)
        }
        StreamMode::Verbose => {
            emit_text_pdf_verbose(ops, pos.x.0, y_eff, text, style, &ctx.font_scenario)
        }
    }
    group_text_flip_close(ops);
}

/// Paints one positioned glyph in group-local space.
pub(super) fn local_glyph(
    ops: &mut String,
    pos: &Point,
    glyph_id: u16,
    size: Pt,
    style: &TextStyle,
    ctx: &PageContext,
) {
    let y_eff = group_text_flip_open(ops, pos.y.0);
    match ctx.mode {
        StreamMode::Compact => {
            emit_glyph_pdf(ops, pos.x.0, y_eff, glyph_id, size, style, &ctx.font_scenario)
        }
        StreamMode::Verbose => emit_glyph_pdf_verbose(
            ops,
            pos.x.0,
            y_eff,
            glyph_id,
            size,
            style,
            &ctx.font_scenario,
        ),
    }
    group_text_flip_close(ops);
}

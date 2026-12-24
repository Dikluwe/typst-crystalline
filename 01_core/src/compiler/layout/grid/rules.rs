//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/grid/rules.md
//! @prompt-hash 6f99381f
//! @layer L1
//! @updated 2026-09-30

use super::*;
use crate::entities::source_result::{Message, MessageArg, MessageKey};

/// A vline is drawn after its column for `end`, and for `right`/`left` in
/// left-to-right/right-to-left text.
fn drawn_after(position: &str, rtl: bool) -> bool {
    match position {
        "end" => true,
        "right" => !rtl,
        "left" => rtl,
        _ => false,
    }
}

/// The explicit lines by the boundary each one is drawn at.
pub(super) fn explicit_lines<H: LayoutHLine, V: LayoutVLine>(
    hlines: &[H],
    vlines: &[V],
    num_rows: usize,
    num_cols: usize,
    rtl: bool,
) -> GridLines {
    let horizontal = hlines
        .iter()
        .map(|line| ExplicitLine {
            at: (line.row() + usize::from(line.position() == "bottom")).min(num_rows),
            after: line.position() == "bottom",
            start: line.start(),
            end: line.end().unwrap_or(usize::MAX),
            stroke: line.stroke().cloned(),
        })
        .collect();
    let vertical = vlines
        .iter()
        .map(|line| ExplicitLine {
            at: (line.col() + usize::from(drawn_after(line.position(), rtl)))
                .min(num_cols),
            after: drawn_after(line.position(), rtl),
            start: line.start(),
            end: line.end().unwrap_or(usize::MAX),
            stroke: line.stroke().cloned(),
        })
        .collect();
    GridLines { horizontal, vertical }
}

/// Reports the first explicit line outside the laid-out grid.
pub(super) fn check_explicit_rules<
    M: FontMetrics,
    S: ImageSizer,
    H: LayoutHLine,
    V: LayoutVLine,
>(
    hlines: &[H],
    vlines: &[V],
    num_rows_produced_final: usize,
    num_cols: usize,
    layouter: &mut super::super::Layouter<M, S>,
) {
    let rtl = super::super::paragraph::chain_direction(&layouter.chain)
        == crate::entities::dir::Dir::RTL;
    let after = |position: &str| drawn_after(position, rtl);
    // Grid lines package — lines are checked against the laid-out grid,
    // like the language (`typst-library/src/layout/grid/resolve.rs:1726-1779`).
    for h in hlines {
        let y = h.row();
        let message = if y > num_rows_produced_final {
            Some((
                Message::new(
                    MessageKey::HLineInvalidRow,
                    vec![MessageArg::Int(y as i64)],
                ),
                None,
            ))
        } else if y == num_rows_produced_final && h.position() == "bottom" {
            Some((
                Message::new(
                    MessageKey::HLineBottomBorder,
                    vec![MessageArg::Int(y as i64)],
                ),
                Some(Message::new(MessageKey::TryHLinePosition, vec![])),
            ))
        } else {
            None
        };
        if let Some((message, hint)) = message {
            let mut error = crate::entities::source_result::SourceDiagnostic::error(
                layouter.current_source_span,
                message,
            );
            if let Some(hint) = hint {
                error = error.with_hint(hint);
            }
            layouter.layout_errors.push(error);
            return;
        }
    }
    for v in vlines {
        let x = v.col();
        let message = if x > num_cols {
            Some((
                Message::new(
                    MessageKey::VLineInvalidColumn,
                    vec![MessageArg::Int(x as i64)],
                ),
                None,
            ))
        } else if x == num_cols && after(v.position()) {
            Some((
                Message::new(MessageKey::VLineEndBorder, vec![MessageArg::Int(x as i64)]),
                Some(Message::new(MessageKey::TryVLinePosition, vec![])),
            ))
        } else {
            None
        };
        if let Some((message, hint)) = message {
            let mut error = crate::entities::source_result::SourceDiagnostic::error(
                layouter.current_source_span,
                message,
            );
            if let Some(hint) = hint {
                error = error.with_hint(hint);
            }
            layouter.layout_errors.push(error);
            return;
        }
    }
}

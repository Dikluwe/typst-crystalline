//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/colbreak.md
//! @prompt-hash 1c5df1e4
//! @layer L1
//! @updated 2026-06-19
//!
//! Atomização (ADR-0109, P380): o layout de `Colbreak` movido do monólito
//! `layout_content` para o arquivo da feature (forma B). Content-preserving.

use crate::entities::elements::colbreak::ColbreakElem;

use super::{FontMetrics, ImageSizer, Layouter};

/// Layout de `colbreak(...)`: downgrade a pagebreak literal (Opção β graded —
/// salto entre colunas reais é P-Layout-Fase4). `_e` ignorado (`weak` diferido).
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    _e: &ColbreakElem,
) {
    super::pagebreak::close_region_tail(layouter);
    layouter.new_page();
}

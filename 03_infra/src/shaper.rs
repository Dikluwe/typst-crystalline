//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/shaper.md
//! @prompt-hash 4a18dfd2
//! @layer L3
//! @updated 2026-10-03
//! Post-layout shaping facade. Implementation remains in private L3 descendants.

#![allow(deprecated)]

mod bidi;
mod cache;
mod complete_session;
mod font_selection;
mod reconciliation;
mod shaping;
mod text_identity;
pub(crate) mod tracking;
mod traversal;

#[cfg(test)]
mod tests;

#[allow(unused_imports)] // Preserve the existing crate-visible path.
pub(crate) use cache::CachedFace;
pub(crate) use cache::FaceCache;
pub(crate) use font_selection::is_p1404_format_control;
pub use reconciliation::fix_line_positions;
pub(crate) use reconciliation::fix_line_positions_with_metrics;
pub(crate) use shaping::{
    glyph_overhang_in_face, shaped_trailing_overhang, shaped_width, terminal_in_face,
};
pub use traversal::shape_document;

pub(crate) use traversal::shape_document_with_context;

pub(crate) use traversal::shape_document_with_raw_cache;

pub use complete_session::ShapeSession;

pub(crate) use traversal::shape_document_with_products;

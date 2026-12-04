//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/shell/cli/semantic/content/table.md
//! @prompt-hash 943421c7
//! @layer L2
//! @updated 2026-12-03
//!
//! The table cell family of the content projection (ADR-0109 atomization of `shell/cli/semantic/content.md`).

use typst_core::entities::content::Content;

use super::{value_to_semantic, Fields};

pub(super) fn cell(content: &Content, fields: &mut Fields) {
    for name in [
        "body",
        "x",
        "y",
        "colspan",
        "rowspan",
        "inset",
        "align",
        "fill",
        "stroke",
        "breakable",
    ] {
        if let Some(value) = content.get_field(name) {
            fields.push((name.into(), value_to_semantic(&value)));
        }
    }
}

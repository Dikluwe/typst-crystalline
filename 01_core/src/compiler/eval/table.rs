//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/eval/table.md
//! @prompt-hash 0bb4083b
//! @layer L1

use crate::compiler::stdlib::found_diags;
use crate::entities::content::Content;
use crate::entities::elements::table_cell::{TableCellElem, TableCellKind};
use crate::entities::source_result::SourceResult;
use crate::entities::span::Span;
use crate::entities::value::Value;

/// Normaliza o cast de acessibilidade `content-or-table.cell` sem perder os
/// campos visuais e geométricos de uma célula já construída.
pub(crate) fn normalize_table_cell(value: &Value) -> SourceResult<TableCellElem> {
    match value {
        Value::Content(Content::TableCell(cell)) => Ok((**cell).clone()),
        Value::Content(body) => Ok(TableCellElem {
            source_span: crate::entities::span::Span::detached(),
            resolved: None,
            standalone: None,
            presence: Default::default(),
            body: body.clone(),
            x: None,
            y: None,
            colspan: None,
            rowspan: None,
            stroke: None,
            side_strokes: None,
            fill: None,
            align: None,
            inset: None,
            breakable: None,
            kind: TableCellKind::Auto,
        }),
        other => Err(found_diags(Span::detached(), &["content"], other)),
    }
}

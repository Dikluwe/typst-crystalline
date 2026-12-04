//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/export/builder/tag_structure/objects.md
//! @prompt-hash 066a47c8
//! @layer L3
//! @updated 2026-12-04

use super::super::serialization::{
    escape_pdf_literal, insert_pdf_dict_entry, utf16be_hex_string,
};
use super::super::PdfBuilder;
use super::{TagAttrs, TagNode};
use typst_core::entities::elements::table_cell::TableHeaderScope;
use typst_core::entities::layout_types::PagedDocument;

#[derive(Clone)]
pub(super) struct HeaderInfo {
    object_id: usize,
    table_id: u64,
    row: u32,
    column: u32,
    level: u32,
    scope: TableHeaderScope,
    id: String,
}

/// Assigns object IDs to the tag tree in depth-first order.
pub(super) fn assign_ids(nodes: &mut [TagNode], next: &mut usize) {
    for node in nodes {
        node.object_id = *next;
        *next += 1;
        assign_ids(&mut node.children, next);
    }
}

/// Link nodes follow the per-page annotation order prepared by navigation;
/// each pairs its annotation object with its ParentTree key.
fn collect_link_refs(
    nodes: &[TagNode],
    annots: &[Vec<(usize, usize)>],
    counts: &mut [usize],
    out: &mut Vec<(usize, usize, usize, usize)>,
) {
    for node in nodes {
        if node.role == "Link" {
            if let Some(page) = node.page_index {
                if let Some(&(annot, key)) =
                    annots.get(page).and_then(|items| items.get(counts[page]))
                {
                    out.push((node.object_id, annot, key, page));
                    counts[page] += 1;
                }
            }
        }
        collect_link_refs(&node.children, annots, counts, out);
    }
}

/// Returns `(node, annotation, ParentTree key, page)` for every tagged link.
pub(super) fn link_refs(
    tags: &[TagNode],
    annots: &[Vec<(usize, usize)>],
    pages: usize,
) -> Vec<(usize, usize, usize, usize)> {
    let mut link_refs = Vec::new();
    let mut link_counts = vec![0; pages];
    collect_link_refs(tags, annots, &mut link_counts, &mut link_refs);
    link_refs
}

fn gather_headers(nodes: &[TagNode], out: &mut Vec<HeaderInfo>) {
    for node in nodes {
        if let TagAttrs::Header { table_id, row, column, level, scope, .. } = node.attrs {
            out.push(HeaderInfo {
                object_id: node.object_id,
                table_id,
                row,
                column,
                level,
                scope,
                id: format!("U1x{column}y{row}"),
            });
        }
        gather_headers(&node.children, out);
    }
}

/// Returns every TH node with its structure ID.
pub(super) fn headers(tags: &[TagNode]) -> Vec<HeaderInfo> {
    let mut headers = Vec::new();
    gather_headers(tags, &mut headers);
    headers
}

fn header_refs(
    headers: &[HeaderInfo],
    table_id: u64,
    row: u32,
    column: u32,
    level: Option<u32>,
) -> Vec<String> {
    let candidates = headers
        .iter()
        .filter(|header| {
            if header.table_id != table_id {
                return false;
            }
            if let Some(current) = level {
                return header.level < current
                    && header.column == column
                    && matches!(
                        header.scope,
                        TableHeaderScope::Column | TableHeaderScope::Both
                    );
            }
            (header.column == column
                && matches!(
                    header.scope,
                    TableHeaderScope::Column | TableHeaderScope::Both
                ))
                || (header.row == row
                    && matches!(
                        header.scope,
                        TableHeaderScope::Row | TableHeaderScope::Both
                    ))
        })
        .collect::<Vec<_>>();
    let max_level = candidates.iter().map(|header| header.level).max();
    candidates
        .into_iter()
        .filter(|header| Some(header.level) == max_level)
        .map(|header| header.id.clone())
        .collect()
}

/// Writes one StructElem and, recursively, its children.
pub(super) fn emit_node(
    builder: &mut PdfBuilder,
    node: &TagNode,
    parent_id: usize,
    headers: &[HeaderInfo],
    link_refs: &[(usize, usize, usize, usize)],
) {
    let mut children = node
        .children
        .iter()
        .map(|child| format!("{} 0 R", child.object_id))
        .collect::<Vec<_>>()
        .join(" ");
    if let Some(&(_, annot, _, page)) =
        link_refs.iter().find(|(node_id, _, _, _)| *node_id == node.object_id)
    {
        if !children.is_empty() {
            children.push(' ');
        }
        children.push_str(&format!(
            "<< /Type /OBJR /Obj {annot} 0 R /Pg {} 0 R >>",
            3 + page
        ));
    }
    let mut value = format!("<< /Type /StructElem /S /{} /P {parent_id} 0 R", node.role);
    if !children.is_empty() {
        value.push_str(&format!(" /K [{children}]"));
    } else if let (Some(page), Some(mcid)) = (node.page_index, node.mcid) {
        value.push_str(&format!(" /Pg {} 0 R /K {mcid}", 3 + page));
    }
    if let Some(alt) = &node.alt {
        value.push_str(&format!(" /Alt {}", utf16be_hex_string(alt)));
    }
    if let Some(lang) = &node.lang {
        value.push_str(&format!(" /Lang ({lang})"));
    }
    match node.attrs {
        TagAttrs::None => {
            if node.role == "Table" {
                if let Some(summary) = &node.summary {
                    value.push_str(&format!(
                        " /A [<< /O /Table /Summary {} >> << /O /Layout /Placement /Block >>]",
                        escape_pdf_literal(summary)
                    ));
                } else {
                    value.push_str(" /A << /O /Layout /Placement /Block >>");
                }
            }
        }
        TagAttrs::Header {
            table_id,
            row,
            column,
            level,
            scope,
            rowspan,
            colspan,
        } => {
            let id = format!("U1x{column}y{row}");
            let scope = match scope {
                TableHeaderScope::Both => "Both",
                TableHeaderScope::Column => "Column",
                TableHeaderScope::Row => "Row",
            };
            let refs = header_refs(headers, table_id, row, column, Some(level))
                .into_iter()
                .map(|id| format!("({id})"))
                .collect::<Vec<_>>()
                .join(" ");
            value.push_str(&format!(
                " /ID ({id}) /A << /O /Table /Scope /{scope} /Headers [{refs}]"
            ));
            if colspan > 1 {
                value.push_str(&format!(" /ColSpan {colspan}"));
            }
            if rowspan > 1 {
                value.push_str(&format!(" /RowSpan {rowspan}"));
            }
            value.push_str(" >>");
        }
        TagAttrs::Data { table_id, row, column, rowspan, colspan } => {
            let refs = header_refs(headers, table_id, row, column, None)
                .into_iter()
                .map(|id| format!("({id})"))
                .collect::<Vec<_>>()
                .join(" ");
            value.push_str(&format!(" /A << /O /Table /Headers [{refs}]"));
            if colspan > 1 {
                value.push_str(&format!(" /ColSpan {colspan}"));
            }
            if rowspan > 1 {
                value.push_str(&format!(" /RowSpan {rowspan}"));
            }
            value.push_str(" >>");
        }
    }
    value.push_str(" >>");
    builder.add(node.object_id, value);
    for child in &node.children {
        emit_node(builder, child, node.object_id, headers, link_refs);
    }
}

/// Writes the StructTreeRoot, with its IDTree and RoleMap, and the Document
/// element. `ids` holds the root, document and ParentTree object IDs.
pub(super) fn emit_roots(
    builder: &mut PdfBuilder,
    doc: &PagedDocument,
    tags: &[TagNode],
    headers: &[HeaderInfo],
    ids: [usize; 3],
    ua1: bool,
) {
    let [root_id, document_id, parent_tree_id] = ids;
    let document_k = tags
        .iter()
        .map(|node| format!("{} 0 R", node.object_id))
        .collect::<Vec<_>>()
        .join(" ");
    let id_names = headers
        .iter()
        .map(|header| format!("({}) {} 0 R", header.id, header.object_id))
        .collect::<Vec<_>>()
        .join(" ");
    let role_map = if ua1 { " /RoleMap << /Strong /Span /Em /Span >>" } else { "" };
    let parent_tree_next_key =
        doc.pages.len() + builder.ua1_link_annots.iter().map(Vec::len).sum::<usize>();
    builder.add(
        root_id,
        format!(
            "<< /Type /StructTreeRoot /K {document_id} 0 R /ParentTree {parent_tree_id} 0 R /ParentTreeNextKey {parent_tree_next_key} /IDTree << /Names [{id_names}] >>{role_map} >>",
        ),
    );
    builder.add(
        document_id,
        format!(
            "<< /Type /StructElem /S /Document /P {root_id} 0 R /K [{document_k}] >>"
        ),
    );
}

fn collect_parent_refs(nodes: &[TagNode], out: &mut Vec<(usize, usize, usize)>) {
    for node in nodes {
        if let (Some(page), Some(mcid)) = (node.page_index, node.mcid) {
            out.push((page, mcid, node.object_id));
        }
        collect_parent_refs(&node.children, out);
    }
}

/// Writes the ParentTree: one MCID-ordered array per page, keyed by page
/// index, then one entry per link annotation. Marks each page with its
/// StructParents key.
pub(super) fn emit_parent_tree(
    builder: &mut PdfBuilder,
    doc: &PagedDocument,
    tags: &[TagNode],
    link_refs: &[(usize, usize, usize, usize)],
    parent_tree_id: usize,
) {
    let mut parent_refs = Vec::new();
    collect_parent_refs(tags, &mut parent_refs);
    let mut nums = Vec::new();
    for page_index in 0..doc.pages.len() {
        let mut page_entries = parent_refs
            .iter()
            .filter(|(page, _, _)| *page == page_index)
            .copied()
            .collect::<Vec<_>>();
        page_entries.sort_by_key(|(_, mcid, _)| *mcid);
        let page_refs = page_entries
            .iter()
            .map(|(_, _, id)| format!("{id} 0 R"))
            .collect::<Vec<_>>()
            .join(" ");
        nums.push(format!("{page_index} [{page_refs}]"));
        if let Some((_, content)) =
            builder.objects.iter_mut().find(|(id, _)| *id == 3 + page_index)
        {
            insert_pdf_dict_entry(content, &format!(" /StructParents {page_index}"));
        }
    }
    for &(node_id, _, key, _) in link_refs {
        nums.push(format!("{key} {node_id} 0 R"));
    }
    builder.add(parent_tree_id, format!("<< /Nums [{}] >>", nums.join(" ")));
}

/// Links the StructTreeRoot and MarkInfo from the catalog.
pub(super) fn mark_catalog(builder: &mut PdfBuilder, root_id: usize) {
    if let Some((_, content)) = builder.objects.iter_mut().find(|(id, _)| *id == 1) {
        insert_pdf_dict_entry(
            content,
            &format!(" /StructTreeRoot {root_id} 0 R /MarkInfo << /Marked true /Suspects false >>"),
        );
    }
}

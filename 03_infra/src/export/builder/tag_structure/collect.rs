//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/export/builder/tag_structure/collect.md
//! @prompt-hash 7c057e36
//! @layer L3
//! @updated 2026-12-04

use super::{TagAttrs, TagNode};
use typst_core::entities::layout_types::{FrameItem, PagedDocument, SemanticKind};

fn semantic_node(
    item: &FrameItem,
    page_index: usize,
    next: &mut usize,
) -> Option<TagNode> {
    let FrameItem::Semantic { kind, alt, items, .. } = item else {
        return None;
    };
    let mut container = |role: &'static str, table_id: Option<u64>| TagNode {
        role,
        object_id: 0,
        table_id,
        page_index: None,
        mcid: None,
        alt: None,
        lang: None,
        summary: None,
        attrs: TagAttrs::None,
        children: items
            .iter()
            .filter_map(|child| semantic_node(child, page_index, next))
            .collect(),
    };
    match *kind {
        SemanticKind::Formula => {
            let mcid = *next;
            *next += 1;
            Some(TagNode {
                role: "Formula",
                object_id: 0,
                table_id: None,
                page_index: Some(page_index),
                mcid: Some(mcid),
                alt: alt.as_ref().map(ToString::to_string),
                lang: None,
                summary: None,
                attrs: TagAttrs::None,
                children: vec![],
            })
        }
        SemanticKind::Label => {
            let mcid = *next;
            *next += 1;
            Some(TagNode {
                role: "Lbl",
                object_id: 0,
                table_id: None,
                page_index: Some(page_index),
                mcid: Some(mcid),
                alt: None,
                lang: None,
                summary: None,
                attrs: TagAttrs::None,
                children: vec![],
            })
        }
        SemanticKind::Table { id } => {
            let mut node = container("Table", Some(id));
            node.summary = alt.as_ref().map(ToString::to_string);
            Some(node)
        }
        SemanticKind::TableHead { table_id } => Some(container("THead", Some(table_id))),
        SemanticKind::TableBody { table_id } => Some(container("TBody", Some(table_id))),
        SemanticKind::TableRow { table_id, .. } => Some(container("TR", Some(table_id))),
        SemanticKind::TableHeaderCell {
            table_id,
            row,
            column,
            level,
            scope,
            rowspan,
            colspan,
        } => {
            let mcid = *next;
            *next += 1;
            Some(TagNode {
                role: "TH",
                object_id: 0,
                table_id: Some(table_id),
                page_index: Some(page_index),
                mcid: Some(mcid),
                alt: None,
                lang: None,
                summary: None,
                attrs: TagAttrs::Header {
                    table_id,
                    row,
                    column,
                    level,
                    scope,
                    rowspan,
                    colspan,
                },
                children: vec![],
            })
        }
        SemanticKind::TableDataCell { table_id, row, column, rowspan, colspan } => {
            let mcid = *next;
            *next += 1;
            Some(TagNode {
                role: "TD",
                object_id: 0,
                table_id: Some(table_id),
                page_index: Some(page_index),
                mcid: Some(mcid),
                alt: None,
                lang: None,
                summary: None,
                attrs: TagAttrs::Data { table_id, row, column, rowspan, colspan },
                children: vec![],
            })
        }
        SemanticKind::Artifact(_)
        | SemanticKind::ExplicitLinebreakBoundary
        | SemanticKind::ParbreakBoundary => None,
    }
}

fn ua1_leaf_node(
    item: &FrameItem,
    page_index: usize,
    next: &mut usize,
) -> Option<TagNode> {
    let (role, alt, lang) = match item {
        FrameItem::TextSeparator { style, .. }
        | FrameItem::Text { style, .. }
        | FrameItem::TextShaped { style, .. }
        | FrameItem::Glyph { style, .. } => {
            let role = match style.heading_level {
                Some(1) => "H1",
                Some(2) => "H2",
                Some(3) => "H3",
                Some(4) => "H4",
                Some(5) => "H5",
                Some(_) => "H6",
                None if style.semantic_strong => "Strong",
                None if style.semantic_emph => "Em",
                None => "P",
            };
            (
                role,
                None,
                Some(
                    style
                        .lang
                        .unwrap_or(typst_core::entities::lang::Lang::ENGLISH)
                        .as_str()
                        .to_owned(),
                ),
            )
        }
        FrameItem::Image { alt, .. } => {
            ("Figure", alt.as_ref().map(ToString::to_string), None)
        }
        FrameItem::TextReplacement { .. }
        | FrameItem::Semantic { .. }
        | FrameItem::Line { .. }
        | FrameItem::Shape { .. }
        | FrameItem::Group { .. }
        | FrameItem::Link { .. } => return None,
    };
    let mcid = *next;
    *next += 1;
    Some(TagNode {
        role,
        object_id: 0,
        table_id: None,
        page_index: Some(page_index),
        mcid: Some(mcid),
        alt,
        lang,
        summary: None,
        attrs: TagAttrs::None,
        children: vec![],
    })
}

fn collect_top(
    item: &FrameItem,
    page_index: usize,
    next: &mut usize,
    out: &mut Vec<TagNode>,
    inside_artifact: bool,
    ua1: bool,
) {
    match item {
        FrameItem::Semantic { kind, items, .. } => {
            if ua1 && !inside_artifact {
                match kind {
                    SemanticKind::ParbreakBoundary => {
                        out.push(TagNode {
                            role: "Boundary",
                            object_id: 0,
                            table_id: None,
                            page_index: Some(page_index),
                            mcid: None,
                            alt: None,
                            lang: None,
                            summary: None,
                            attrs: TagAttrs::None,
                            children: vec![],
                        });
                        return;
                    }
                    SemanticKind::ExplicitLinebreakBoundary => return,
                    SemanticKind::Formula
                    | SemanticKind::Label
                    | SemanticKind::Artifact(_)
                    | SemanticKind::Table { .. }
                    | SemanticKind::TableHead { .. }
                    | SemanticKind::TableBody { .. }
                    | SemanticKind::TableRow { .. }
                    | SemanticKind::TableHeaderCell { .. }
                    | SemanticKind::TableDataCell { .. } => {}
                }
            }
            let artifact = matches!(kind, SemanticKind::Artifact(_));
            if !inside_artifact {
                if let Some(node) = semantic_node(item, page_index, next) {
                    out.push(node);
                    return;
                }
            }
            for child in items {
                collect_top(
                    child,
                    page_index,
                    next,
                    out,
                    inside_artifact || artifact,
                    ua1,
                );
            }
        }
        FrameItem::Link { items, .. } => {
            if ua1 && !inside_artifact {
                let mut children = Vec::new();
                for child in items {
                    collect_top(child, page_index, next, &mut children, false, ua1);
                }
                if !children.is_empty() {
                    out.push(TagNode {
                        role: "Link",
                        object_id: 0,
                        table_id: None,
                        page_index: Some(page_index),
                        mcid: None,
                        alt: None,
                        lang: None,
                        summary: None,
                        attrs: TagAttrs::None,
                        children,
                    });
                }
            } else {
                for child in items {
                    collect_top(child, page_index, next, out, inside_artifact, ua1);
                }
            }
        }
        FrameItem::TextReplacement { items, .. } | FrameItem::Group { items, .. } => {
            for child in items {
                collect_top(child, page_index, next, out, inside_artifact, ua1);
            }
        }
        FrameItem::TextSeparator { .. }
        | FrameItem::Text { .. }
        | FrameItem::TextShaped { .. }
        | FrameItem::Line { .. }
        | FrameItem::Glyph { .. }
        | FrameItem::Image { .. }
        | FrameItem::Shape { .. } => {
            if ua1 && !inside_artifact {
                if let Some(node) = ua1_leaf_node(item, page_index, next) {
                    out.push(node);
                }
            }
        }
    }
}

fn merge_table(existing: &mut TagNode, mut continuation: TagNode) {
    if existing.summary.is_none() {
        existing.summary = continuation.summary.take();
    }
    for child in continuation.children {
        if child.role == "THead" {
            if let Some(group) =
                existing.children.iter_mut().find(|node| node.role == "THead")
            {
                group.children.extend(child.children);
            } else {
                existing.children.push(child);
            }
        } else if child.role == "TBody" {
            if let Some(group) =
                existing.children.iter_mut().find(|node| node.role == "TBody")
            {
                group.children.extend(child.children);
            } else {
                existing.children.push(child);
            }
        } else {
            existing.children.push(child);
        }
    }
}

/// Collects the tag tree of every page with page-local MCID numbering and
/// merges table continuations by logical table id.
pub(super) fn page_tags(doc: &PagedDocument, ua1: bool) -> Vec<TagNode> {
    let mut tags: Vec<TagNode> = Vec::new();
    for (page_index, page) in doc.pages.iter().enumerate() {
        let mut next = 0;
        for item in &page.items {
            let mut found = Vec::new();
            collect_top(item, page_index, &mut next, &mut found, false, ua1);
            for node in found {
                if node.role == "Table" {
                    if let Some(existing) = tags.iter_mut().find(|candidate| {
                        candidate.role == "Table" && candidate.table_id == node.table_id
                    }) {
                        merge_table(existing, node);
                    } else {
                        tags.push(node);
                    }
                } else {
                    tags.push(node);
                }
            }
        }
    }
    tags
}

fn as_span(node: &mut TagNode) {
    if matches!(node.role, "P" | "H1" | "H2" | "H3" | "H4" | "H5" | "H6") {
        node.role = "Span";
    }
    for child in &mut node.children {
        as_span(child);
    }
}

fn flush(
    out: &mut Vec<TagNode>,
    role: &mut Option<&'static str>,
    page: &mut Option<usize>,
    children: &mut Vec<TagNode>,
) {
    if let Some(role) = role.take() {
        out.push(TagNode {
            role,
            object_id: 0,
            table_id: None,
            page_index: None,
            mcid: None,
            alt: None,
            lang: None,
            summary: None,
            attrs: TagAttrs::None,
            children: std::mem::take(children),
        });
    }
    *page = None;
}

/// Groups consecutive UA1 leaves into one heading or paragraph block per
/// language unit, delimited by paragraph boundaries.
pub(super) fn group_ua1_blocks(nodes: Vec<TagNode>) -> Vec<TagNode> {
    let mut out = Vec::new();
    let mut role = None;
    let mut page = None;
    let mut children = Vec::new();
    for mut node in nodes {
        if node.role == "Boundary" {
            flush(&mut out, &mut role, &mut page, &mut children);
            continue;
        }
        let desired = if matches!(node.role, "H1" | "H2" | "H3" | "H4" | "H5" | "H6") {
            Some(node.role)
        } else if matches!(node.role, "P" | "Strong" | "Em" | "Link") {
            Some("P")
        } else {
            None
        };
        if desired.is_none() || desired != role || node.page_index != page {
            flush(&mut out, &mut role, &mut page, &mut children);
        }
        if let Some(block_role) = desired {
            role = Some(block_role);
            page = node.page_index;
            as_span(&mut node);
            children.push(node);
        } else {
            out.push(node);
        }
    }
    flush(&mut out, &mut role, &mut page, &mut children);
    out
}

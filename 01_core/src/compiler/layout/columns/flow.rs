//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/columns/flow.md
//! @prompt-hash 1a6d5b96
//! @layer L1
//! @updated 2026-10-24

use super::*;

pub(super) fn flow_block_spacing<M: FontMetrics, S: ImageSizer>(
    layouter: &Layouter<M, S>,
) -> (f64, f64) {
    let font = layouter.style.size.val();
    let spacing = match layouter.chain.custom("par.spacing") {
        Some(Value::Length(length)) => length.resolve_pt(font),
        _ => font * super::super::vanilla_defaults::PAR_SPACING,
    };
    let leading = match layouter.chain.custom("par.leading") {
        Some(Value::Length(length)) => length.resolve_pt(font),
        _ => layouter
            .style
            .leading
            .map(|length| length.resolve_pt(font))
            .unwrap_or(font * super::super::vanilla_defaults::PAR_LEADING),
    };
    (spacing, leading)
}

/// P1377 — `ColumnsElem` é realizado como Block no flow vanila. Entra no
/// protocolo sem criar margem no topo da região e sem duplicar o leading que
/// `flush_line` já incluiu para uma linha inline anterior.
pub(super) fn enter_flow_block<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
) {
    let had_inline_line = super::super::html_frame::items_have_material(
        &layouter.regions.current.current_line,
    );
    if had_inline_line {
        layouter.flush_line();
    }

    let (spacing, _) = flow_block_spacing(layouter);
    if had_inline_line {
        // Representar a fronteira como topo pendente do próximo Block, não
        // como baseline já fixada. Isto é observavelmente equivalente a
        // `spacing - leading` para texto simples, mas permite que preflights
        // regionais vejam a mesma origem que uma cadeia Parbreak→Block.
        layouter.regions.current.cursor_y = Pt(layouter.prev_line_baseline
            + layouter.prev_block_equation_descent
            + spacing);
        layouter.initial_baseline_pending = true;
    } else if layouter.block_chain_active {
        let gap = layouter.prev_block_below_pending.max(spacing);
        layouter.regions.current.cursor_y =
            Pt(layouter.prev_line_baseline + layouter.prev_block_equation_descent + gap);
        layouter.initial_baseline_pending = true;
    }

    layouter.prev_block_below_pending = 0.0;
    layouter.prev_margin_is_parbreak = false;
}

/// P1377 — deixa a margem inferior como estado colapsável. O avanço extra é
/// conservado no cursor para um próximo elemento estrutural; texto posterior
/// resolve sua baseline a partir de `prev_line_baseline` pela cadeia normal.
pub(super) fn leave_flow_block<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
) {
    let (spacing, leading) = flow_block_spacing(layouter);
    layouter.regions.current.cursor_y += Pt((spacing - leading).max(0.0));
    layouter.prev_block_below_pending = spacing;
    layouter.block_chain_active = true;
    layouter.prev_margin_is_parbreak = false;
}

/// Divide uma sequência de content pelos `Content::Colbreak`.
/// Garante pelo menos `count` segmentos — se houver menos colbreaks do que
/// `count - 1`, os segmentos em falta ficam vazios.
/// Retorna também um booleano que indica se houve pelo menos um `colbreak`
/// real no body (usado por P538c para escolher entre modo segmentado e
/// modo fluxo contínuo).
/// Modo fluxo contínuo (P538c): o body é renderizado numa sequência de
/// colunas. Quando uma coluna enche, avança para a seguinte na mesma
/// página; só cria nova página física quando todas as colunas estão cheias.
pub(super) fn layout_flow<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    body: &Content,
    count: usize,
    column_x_offsets: &[f64],
    column_region_width: f64,
    margin: f64,
    page_column_notes: bool,
) {
    let note_flow = layouter.column_flow_end.is_some();
    let saved_note_scope = layouter.page_column_notes;
    layouter.page_column_notes = page_column_notes;
    let saved_defer_par_line_patterns = layouter.defer_segmented_par_line_patterns;
    let saved_page_number_style = layouter.page_par_line_pattern_style.take();
    let saved_page_column_start = layouter.page_par_line_pattern_column_start;
    layouter.defer_segmented_par_line_patterns = true;
    layouter.page_par_line_pattern_style = None;
    layouter.page_par_line_pattern_column_start =
        layouter.pending_segmented_par_line_patterns.len();

    // Configurar estado de colunas no Layouter.
    layouter.page_columns = Some(count);
    layouter.current_column = 0;
    layouter.column_x_offsets = column_x_offsets.to_vec();
    // Largura total da mini-página (inclui margens internas) para que
    // flush_pending_footnote_bodies e start_column usem a largura útil
    // correcta (P553).
    layouter.column_width = column_region_width;
    layouter.column_mode = true;
    layouter.column_origin_x = column_x_offsets[0];

    // Configurar region para a primeira coluna (mini-página P553). O
    // cursor_y actual já é a baseline da primeira linha (o Layouter
    // inicializa com ascender); não se adiciona ascender novamente.
    layouter.regions.current.width = column_region_width;
    layouter.regions.current.cursor_x = Pt(margin);
    layouter.regions.current.line_start_x = Pt(margin);

    // Renderizar o body contínuo.
    layouter.layout_planned_child(
        crate::compiler::introspect::page_running::PlanEdge::ColumnsBody,
        body,
    );
    let had_carrier = super::super::html_frame::items_have_causal_line(
        &layouter.regions.current.current_line,
    ) || layouter.terminal_paragraph_line;
    layouter.flush_line();
    if page_column_notes
        && layouter
            .pending_footnote_frames
            .first()
            .and_then(Option::as_ref)
            .is_some_and(|frame| frame.source_lines)
    {
        if had_carrier {
            layouter.regions.current.cursor_y = Pt(layouter.prev_line_baseline);
            if layouter.last_block_descent_y.is_none() {
                layouter.last_block_descent_y = Some(layouter.prev_line_baseline);
            }
        }
        layouter.flush_pending_footnote_bodies(None);
        layouter.drain_pending_footnotes(None, true);
    }

    // Fechar colunas, fundir items e restaurar estado de página normal.
    layouter.finish_columns();
    layouter.page_column_notes = saved_note_scope;
    layouter.defer_segmented_par_line_patterns = saved_defer_par_line_patterns;
    layouter.page_par_line_pattern_style = saved_page_number_style;
    layouter.page_par_line_pattern_column_start = saved_page_column_start;

    // O cursor principal avança para o fundo da coluna mais baixa da
    // última página. Como `finish_columns` reposiciona o cursor no topo
    // da coluna, usamos a altura da página actual para estimar o fundo
    // do bloco columns. Em modo fluxo contínuo as colunas preenchem a
    // altura útil da página, excepto a última página que pode ser parcial.
    // Simplificação segura: avançar para `height - margin` quando houve
    // pelo menos uma página física criada; caso contrário manter o cursor.
    if !note_flow && !layouter.pages.is_empty() {
        // O Layouter acabou de fechar uma página? Não — finish_columns não
        // cria página. Se new_page() foi chamado, a(s) página(s) anterior(es)
        // já estão em `pages`; a última página ainda está em current_items.
        // O cursor_y após finish_columns é o topo da coluna. Para evitar
        // sobreposição com conteúdo seguinte, avançamos para o fundo da
        // área útil actual.
        layouter.regions.current.cursor_y =
            Pt(layouter.page_config.height - layouter.page_config.margin.bottom);
    }
}

pub(super) struct BalancedColumns<'s> {
    pub(super) items_start: usize,
    pub(super) column_x_offsets: &'s [f64],
    pub(super) column_width: f64,
    pub(super) gutter: f64,
    pub(super) separator: Option<&'s Content>,
}

const BALANCE_EPS: f64 = 1e-4;

fn item_extent<M: FontMetrics, S: ImageSizer>(
    layouter: &Layouter<M, S>,
    item: &FrameItem,
) -> Option<(f64, f64)> {
    if super::super::html_frame::is_context_marker(item) {
        return None;
    }
    let text = |y: f64, style: &TextStyle| {
        let (top, bottom) = layouter.metrics.text_edges(style.size, style);
        Some((y - top.0, y - bottom.0))
    };
    let union = |items: &[FrameItem]| {
        items.iter().filter_map(|child| item_extent(layouter, child)).reduce(
            |(top, bottom), (child_top, child_bottom)| {
                (top.min(child_top), bottom.max(child_bottom))
            },
        )
    };
    match item {
        FrameItem::TextSeparator { .. } => None,
        FrameItem::Text { pos, style, .. }
        | FrameItem::TextShaped { pos, style, .. }
        | FrameItem::Glyph { pos, style, .. } => text(pos.y.0, style),
        FrameItem::Line { start, end, .. } => {
            Some((start.y.0.min(end.y.0), start.y.0.max(end.y.0)))
        }
        FrameItem::Image { pos, height, .. } => Some((pos.y.0, pos.y.0 + height.0)),
        FrameItem::Shape { pos, height, .. } => Some((pos.y.0, pos.y.0 + *height)),
        FrameItem::Group { pos, inner_height, .. } => {
            Some((pos.y.0, pos.y.0 + *inner_height))
        }
        FrameItem::Link { items, .. }
        | FrameItem::TextReplacement { items, .. }
        | FrameItem::Semantic { items, .. } => union(items),
    }
}

pub(super) fn balance_rows(
    extents: &[Option<(f64, f64)>],
) -> (Vec<(f64, f64)>, Vec<usize>) {
    let mut order: Vec<usize> =
        (0..extents.len()).filter(|&i| extents[i].is_some()).collect();
    order.sort_by(|&a, &b| {
        let (a, b) = (extents[a].unwrap_or_default(), extents[b].unwrap_or_default());
        a.0.total_cmp(&b.0)
    });
    let mut rows: Vec<(f64, f64)> = Vec::new();
    let mut row_of = vec![usize::MAX; extents.len()];
    for index in order {
        let (top, bottom) = extents[index].unwrap_or_default();
        match rows.last_mut() {
            Some(row) if top < row.1 - BALANCE_EPS => row.1 = row.1.max(bottom),
            Some(_) | None => rows.push((top, bottom)),
        }
        row_of[index] = rows.len() - 1;
    }
    let mut next = rows.len().saturating_sub(1);
    for slot in row_of.iter_mut().rev() {
        if *slot == usize::MAX {
            *slot = next;
        } else {
            next = *slot;
        }
    }
    (rows, row_of)
}

pub(super) fn distribute_rows(
    rows: &[(f64, f64)],
    count: usize,
    limit: f64,
    target: Option<f64>,
) -> Option<(Vec<usize>, Vec<f64>)> {
    let mut starts = Vec::with_capacity(count);
    let mut used = Vec::with_capacity(count);
    let mut next = 0;
    for column in 0..count {
        starts.push(next);
        let Some(&(column_top, _)) = rows.get(next) else {
            used.push(0.0);
            continue;
        };
        let mut bottom = column_top;
        while let Some(&(top, row_bottom)) = rows.get(next) {
            let fits_region = row_bottom - column_top <= limit + BALANCE_EPS;
            let below_target = column + 1 == count
                || target.is_none_or(|target| top - column_top <= target + BALANCE_EPS);
            if next > starts[column] && !(fits_region && below_target) {
                break;
            }
            bottom = row_bottom;
            next += 1;
        }
        used.push(bottom - column_top);
    }
    (next == rows.len()).then_some((starts, used))
}

pub(super) fn balanced_rows(
    rows: &[(f64, f64)],
    count: usize,
    limit: f64,
) -> Option<(Vec<usize>, Vec<f64>)> {
    let mut layout = distribute_rows(rows, count, limit, None)?;
    let mut height: Option<f64> = None;
    for _ in 0..=rows.len() {
        let candidate = layout.1.iter().sum::<f64>() / count as f64;
        if height.is_some_and(|height| height >= candidate) {
            break;
        }
        height = Some(candidate);
        match distribute_rows(rows, count, limit, height) {
            Some(next) => layout = next,
            None => break,
        }
    }
    Some(layout)
}

fn separator_items<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    separator: &Content,
    mid: f64,
    top: f64,
    gutter: f64,
    height: f64,
) -> Vec<FrameItem> {
    use crate::entities::elements::shape::ShapeOrigin;
    use crate::entities::geometry::ShapeKind;
    if let Content::Shape(shape) = separator.source_body() {
        if matches!(shape.origin, ShapeOrigin::Line) {
            let stroke =
                match shape.extra.named.as_ref().and_then(|named| named.get("stroke")) {
                    Some(Value::None) => None,
                    Some(_) | None => match &shape.stroke {
                        Some(stroke) => {
                            super::super::tiling::resolve_stroke(layouter, Some(stroke))
                        }
                        None => {
                            Some(crate::entities::frame_paint::FrameStroke::default())
                        }
                    },
                };
            return vec![FrameItem::Shape {
                pos: Point { x: Pt(mid), y: Pt(top) },
                kind: ShapeKind::Line { dx: 0.0, dy: height },
                width: 0.0,
                height,
                fill: None,
                stroke,
                fill_rule: Default::default(),
                parent_bbox_at_emit: None,
            }];
        }
    }
    let (frame_height, mut items, _, _, _) = layouter.layout_sub_frame(
        separator,
        super::super::sub_frame::SubLayoutRegion {
            origin_x: 0.0,
            width: gutter,
            height: Some(height),
            align_rtl: false,
            unconstrained_height: false,
        },
    );
    let width = super::super::helpers::line_content_right(&items, &layouter.metrics);
    let dx = mid - width / 2.0;
    let dy = top + (height - frame_height) / 2.0;
    for item in &mut items {
        super::super::helpers::offset_frame_item(item, dx, dy);
    }
    items
}

pub(super) fn balance_columns<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    spec: BalancedColumns<'_>,
) -> bool {
    let count = spec.column_x_offsets.len();
    let items = layouter.regions.current.current_items.split_off(spec.items_start);
    let extents: Vec<_> = items.iter().map(|item| item_extent(layouter, item)).collect();
    let (rows, row_of) = balance_rows(&extents);
    let Some(&(top, _)) = rows.first() else {
        layouter.regions.current.current_items.extend(items);
        return true;
    };
    let limit = layouter.page_bottom_limit() - top;
    let Some((starts, used)) = balanced_rows(&rows, count, limit) else {
        layouter.regions.current.current_items.extend(items);
        return false;
    };
    let column_of_row =
        |row: usize| starts.iter().rposition(|&start| start <= row).unwrap_or(0);
    let shift = |column: usize| {
        let column_top = rows.get(starts[column]).map_or(top, |row| row.0);
        (spec.column_x_offsets[column] - spec.column_x_offsets[0], top - column_top)
    };
    let mut placed = items;
    for (item, &row) in placed.iter_mut().zip(&row_of) {
        let (dx, dy) = shift(column_of_row(row));
        super::super::helpers::offset_frame_item(item, dx, dy);
    }
    if let Some(separator) = spec.separator {
        for column in 1..count {
            let (previous, current) = (used[column - 1], used[column]);
            if previous.min(current) <= 0.0 {
                continue;
            }
            let left =
                spec.column_x_offsets[column - 1].min(spec.column_x_offsets[column]);
            let right =
                spec.column_x_offsets[column - 1].max(spec.column_x_offsets[column]);
            let mid = (left + spec.column_width + right) / 2.0;
            let separator = separator_items(
                layouter,
                separator,
                mid,
                top,
                spec.gutter,
                previous.max(current),
            );
            placed.splice(0..0, separator);
        }
    }
    layouter.regions.current.current_items.extend(placed);

    let end = top + used.iter().copied().fold(0.0, f64::max);
    let (spacing, _) = flow_block_spacing(layouter);
    layouter.regions.current.cursor_x = layouter.regions.current.line_start_x;
    layouter.regions.current.cursor_y = Pt(end);
    layouter.prev_line_baseline = end;
    layouter.prev_block_equation_descent = 0.0;
    layouter.last_block_descent_y = Some(end);
    layouter.prev_block_below_pending = spacing;
    layouter.prev_margin_is_parbreak = false;
    layouter.block_chain_active = true;
    layouter.initial_baseline_pending = false;
    layouter.last_flush_advance = 0.0;
    layouter.record_flow_placement_end(end);
    true
}

#[cfg(test)]
mod smoke {
    #[test]
    fn modulo_compila_e_carrega() {}
}

#[cfg(test)]
mod footnote_columns_tests {

    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        content::Content,
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{PageMarginSpec, PageMargins, Pt},
    };
    use comemo::Track;
    fn make(intr: &TagIntrospector) -> Layouter<'_, FixedMetrics, NullImageSizer> {
        let mut l = Layouter::new(
            FixedMetrics,
            NullImageSizer,
            10.0,
            (intr as &dyn Introspector).track(),
        );
        l.page_config.width = 200.0;
        l.page_config.height = 150.0;
        l.page_config.margin = PageMargins::uniform(10.0);
        l.page_config.margin_spec = PageMarginSpec::uniform(10.0);
        l.regions.current.width = 200.0;
        l.regions.current.height = 150.0;
        l.regions.current.cursor_x = Pt(10.0);
        l.regions.current.line_start_x = Pt(10.0);
        l.regions.current.cursor_y = Pt(10.0);
        l.initial_baseline_pending = true;
        l
    }

    #[test]
    fn footnote_columns_container_leaves_page_owned_entry_pending() {
        let intr = TagIntrospector::empty();
        let mut l = make(&intr);
        let cols = crate::entities::elements::columns::ColumnsElem {
            count: 2,
            gutter: None,
            page_columns: false,
            balanced: false,
            separator: None,
            body: Content::sequence(vec![
                Content::text("A"),
                Content::footnote(Content::text("NOTE")),
            ]),
        };
        super::super::layout(&mut l, &cols);
        assert_eq!(
            l.pending_footnote_bodies.len(),
            1,
            "page-owned body must survive sibling composition"
        );
    }
}

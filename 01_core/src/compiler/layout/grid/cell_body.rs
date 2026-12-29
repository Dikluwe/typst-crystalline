//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/grid/cell_body.md
//! @prompt-hash aee6dcea
//! @layer L1
//! @updated 2026-10-07
//!
//! Composição e emissão de uma célula de grid.

use super::*;

/// A default Cell is emitted only when its prepared snapshot survives show.
pub(super) fn prepared_default(
    cell: &Content,
) -> Option<&crate::entities::elements::table_cell::TableCellResolved> {
    fn snapshot(
        c: &Content,
    ) -> Option<&crate::entities::elements::table_cell::TableCellResolved> {
        match c.source_body() {
            Content::TableCell(c) => c.resolved.as_deref(),
            Content::Styled(s) => snapshot(&s.body),
            Content::Located(s) => snapshot(&s.body),
            Content::Realized(s) => snapshot(&s.visual),
            Content::Sequence(parts) => {
                fn zero(c: &Content) -> bool {
                    match c.source_body() {
                        Content::Empty | Content::Metadata(_) => true,
                        Content::Located(c) => zero(&c.body),
                        Content::Realized(c) => zero(&c.visual),
                        _ => false,
                    }
                }
                let mut material = parts.iter().filter(|c| !zero(c));
                let r = snapshot(material.next()?)?;
                material.next().is_none().then_some(r)
            }
            _ => None,
        }
    }
    let Content::TableCell(c) = cell else {
        return None;
    };
    snapshot(&c.resolved.as_ref()?.visual)
}

pub(super) struct CellBodyInput<'b> {
    pub(super) measured_cells: &'b mut measurement_cache::MeasuredCells,
    pub(super) placed: &'b PlacedCell,
    pub(super) row_start_y: f64,
    pub(super) local_start_y: f64,
    pub(super) col_starts: &'b [f64],
    pub(super) resolved_widths: &'b [f64],
    pub(super) row_heights: &'b [f64],
    pub(super) row_tracks: &'b [TrackSizing],
    pub(super) inset: Sides<Length>,
    pub(super) stroke: Option<&'b Stroke>,
    pub(super) fill: Option<&'b Color>,
    pub(super) cursor: Option<super::super::page_running_requests::Cursor>,
    pub(super) mirror: Option<f64>,
}

impl<'a, M: FontMetrics, S: ImageSizer> super::super::Layouter<'a, M, S> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_grid_cell_body(
        &mut self,
        measured_cells: &mut measurement_cache::MeasuredCells,
        placed: &PlacedCell,
        row_start_y: f64,
        local_start_y: f64,
        col_starts: &[f64],
        resolved_widths: &[f64],
        row_heights: &[f64],
        row_tracks: &[TrackSizing],
        inset: Sides<Length>,
        stroke: Option<&Stroke>,
        fill: Option<&Color>,
        mirror: Option<f64>,
    ) {
        self.emit_grid_cell_body_planned(CellBodyInput {
            measured_cells,
            placed,
            row_start_y,
            local_start_y,
            col_starts,
            resolved_widths,
            row_heights,
            row_tracks,
            inset,
            stroke,
            fill,
            cursor: None,
            mirror,
        });
    }

    pub(super) fn emit_grid_cell_body_planned(&mut self, input: CellBodyInput<'_>) {
        let CellBodyInput {
            measured_cells,
            placed,
            row_start_y,
            local_start_y,
            col_starts,
            resolved_widths,
            row_heights,
            row_tracks,
            inset,
            stroke,
            fill,
            cursor,
            mirror,
        } = input;
        let cell = &placed.body;

        // P234 — bounds reais usando placed.col/colspan ×
        // resolved_widths + placed.row/rowspan × row_heights.
        let (cell_x, cell_y, cell_w, cell_h) = cell_bounds(
            placed,
            col_starts,
            resolved_widths,
            row_heights,
            row_start_y,
            mirror,
        );
        // A row span covers the gutters between its rows.
        let cell_h = cell_h
            + (placed.row..placed.row + placed.rowspan.max(1) - 1)
                .map(|row| self.grid_row_gaps.get(row).copied().unwrap_or(0.0))
                .sum::<f64>();

        // P230 + P235 — extrair per-cell 5 fields (stroke + fill
        // cosméticos P230; align + inset + breakable algorítmicos
        // P235). Match em `placed.body` preserva GridCell wrapper
        // P234.
        let (cell_stroke, cell_fill, cell_align, cell_inset, _cell_breakable) = match cell
        {
            // Modelo D (Lote 12 P327): arm `|`-combinado GridCell+TableCell
            // dividido — TableCell já é `Arc<…Elem>`, GridCell ainda struct
            // (migra a seguir). Bindings com tipos distintos não partilham
            // or-pattern; split permanente.
            Content::TableCell(e) if e.resolved.is_some() => {
                let plan = e.resolved.as_ref().unwrap();
                let defaults = prepared_default(cell);
                (
                    plan.stroke.as_ref(),
                    plan.fill.as_ref(),
                    defaults.and_then(|r| r.align),
                    defaults.map(|r| &r.inset),
                    Some(plan.breakable),
                )
            }
            Content::TableCell(e) => (
                e.stroke.as_ref(),
                e.fill.as_ref(),
                e.align.as_ref().copied(),
                e.inset.as_ref(),
                e.breakable.as_ref().copied(),
            ),
            Content::GridCell(e) => (
                e.stroke.as_ref(),
                e.fill.as_ref(),
                e.align.as_ref().copied(),
                e.inset.as_ref(),
                e.breakable.as_ref().copied(),
            ),
            Content::Source(..)
            | Content::ShowRecipe(..)
            | Content::Realized(..)
            | Content::Located(..)
            | Content::Empty
            | Content::Text(..)
            | Content::Space
            | Content::SpaceFromNewline
            | Content::Parbreak
            | Content::Sequence(..)
            | Content::HtmlElem(..)
            | Content::HtmlFrame(..)
            | Content::Par { .. }
            | Content::Heading(..)
            | Content::Title(..)
            | Content::Strong(..)
            | Content::Emph(..)
            | Content::Raw(..)
            | Content::ListItem(..)
            | Content::EnumItem(..)
            | Content::Link(..)
            | Content::Equation(..)
            | Content::MathSequence(..)
            | Content::Symbol(..)
            | Content::MathIdent(..)
            | Content::MathText(..)
            | Content::MathFrac(..)
            | Content::MathAttach(..)
            | Content::MathPrimes(..)
            | Content::MathRoot(..)
            | Content::MathStretch(..)
            | Content::MathDelimited(..)
            | Content::MathLr(..)
            | Content::MathMid(..)
            | Content::MathOverbrace(..)
            | Content::MathUnderbrace(..)
            | Content::MathUnderbracket(..)
            | Content::MathUnderparen(..)
            | Content::MathUndershell(..)
            | Content::MathOverbracket(..)
            | Content::MathOverparen(..)
            | Content::MathOvershell(..)
            | Content::MathAlignPoint(..)
            | Content::Linebreak(..)
            | Content::MathMatrix(..)
            | Content::MathCases(..)
            | Content::MathAccent(..)
            | Content::MathCancel(..)
            | Content::MathUnderline(..)
            | Content::MathOverline(..)
            | Content::MathVec(..)
            | Content::MathClassOverride(..)
            | Content::MathLimitsOverride(..)
            | Content::MathUnderover(..)
            | Content::MathOp(..)
            | Content::MathStyled(..)
            | Content::Label(..)
            | Content::Ref(..)
            | Content::CounterDisplay(..)
            | Content::CounterUpdate(..)
            | Content::Outline(..)
            | Content::OutlineEntry(..)
            | Content::Figure(..)
            | Content::FigureCaption(..)
            | Content::Image(..)
            | Content::Shape(..)
            | Content::Curve(..)
            | Content::Transform(..)
            | Content::Grid(..)
            | Content::GridHeader(..)
            | Content::GridFooter(..)
            | Content::SetPage(..)
            | Content::PageRun(..)
            | Content::Align(..)
            | Content::Place(..)
            | Content::Flush(..)
            | Content::Styled(..)
            | Content::Divider(..)
            | Content::Terms(..)
            | Content::TermItem(..)
            | Content::Quote(..)
            | Content::Document { .. }
            | Content::Asset { .. }
            | Content::SmartQuote(..)
            | Content::PdfAttach(..)
            | Content::PdfArtifact(..)
            | Content::Underline(..)
            | Content::Strike(..)
            | Content::Overline(..)
            | Content::SmallCaps { .. }
            | Content::Pad(..)
            | Content::Hide(..)
            | Content::HSpace(..)
            | Content::VSpace(..)
            | Content::Pagebreak(..)
            | Content::Colbreak(..)
            | Content::Stack(..)
            | Content::Boxed(..)
            | Content::Block(..)
            | Content::Bibliography(..)
            | Content::Cite(..)
            | Content::Footnote(..)
            | Content::FootnoteEntry(..)
            | Content::TableHeader(..)
            | Content::TableFooter(..)
            | Content::GridHLine(..)
            | Content::GridVLine(..)
            | Content::TableHLine(..)
            | Content::TableVLine(..)
            | Content::Table(..)
            | Content::Repeat(..)
            | Content::Columns(..)
            | Content::Metadata(..)
            | Content::State(..)
            | Content::StateUpdate(..)
            | Content::StateDisplay(..)
            | Content::CounterDisplayCallback(..)
            | Content::ContextBlock(..)
            | Content::Dynamic(..) => (None, None, None, None, None),
        };

        // Precedência `.or()` uniforme P230 + P232 + P235.
        let prepared = matches!(cell,Content::TableCell(c) if c.resolved.is_some());
        let effective_stroke: Option<&Stroke> =
            if prepared { cell_stroke } else { cell_stroke.or(stroke) };
        let effective_fill: Option<&Color> =
            if prepared { cell_fill } else { cell_fill.or(fill) };
        // P772j — fold por eixo (não `.or()` do Align2D inteiro):
        // confirmado contra o vanilla (`show_cell`/`resolve_cell` em
        // rules.rs/resolve.rs) e por medição directa
        // (`grid(align: horizon, grid.cell(align: left)[..])` — o
        // vanilla preserva o V herdado do grid quando a célula só
        // especifica H). `.or()` do Align2D inteiro descartava o
        // eixo do grid sempre que a célula especificava qualquer
        // eixo — divergência real, não só mecânica. Ver
        // 00_nucleo/prompts/core/compiler/layout/mod.md §"Alinhamento efectivo
        // per-célula".
        let effective_align = if prepared {
            cell_align
        } else {
            match (cell_align, self.cell_align) {
                (None, None) => None,
                (Some(c), None) => Some(c),
                (None, Some(g)) => Some(g),
                (Some(c), Some(g)) => Some(Align2D { h: c.h.or(g.h), v: c.v.or(g.v) }),
            }
        };
        // P235 — inset per-cell override Grid-level; default Grid inset.
        let effective_inset: Sides<Length> = cell_inset.cloned().unwrap_or_else(|| {
            if prepared {
                Sides::uniform(Length::pt(0.0))
            } else {
                inset
            }
        });
        // P235 — breakable per-cell semantic adiada graded
        // (pattern "Field armazenado semantic adiada" N=7 → 8).

        // P235 — Cell-level cell_align save/restore (extensão P232
        // per-cell granularidade). Pattern emergente N=1 inaugurado.
        let saved_cell_align_inner = self.cell_align;
        self.cell_align = effective_align;

        // P235 — Inset bounds reduction: layout body em área
        // reduzida (left/top/right/bottom). Clamp a 0 para evitar
        // bounds negativos.
        let inset_l = effective_inset.left.resolve_pt(self.style.size.0);
        let inset_t = effective_inset.top.resolve_pt(self.style.size.0);
        let inset_r = effective_inset.right.resolve_pt(self.style.size.0);
        let inset_b = effective_inset.bottom.resolve_pt(self.style.size.0);
        let body_x = cell_x + inset_l;
        let body_y = cell_y + inset_t;
        let body_w = (cell_w - inset_l - inset_r).max(0.0);
        let body_h = (cell_h - inset_t - inset_b).max(0.0);

        // Definir o contexto de altura/origem da célula para
        // Content::Align (Passo 83) e Content::Place (Passo 84.6).
        // P235 — set ao body bounds reduzidos por inset.
        // P246 — cell_available_h + cell_origin_w migrados a
        // regions.cell (entity-side); cell_origin_x/y preservados
        // como Layouter fields legacy.
        let saved_cell_ox = self.cell_origin_x;
        let saved_cell_oy = self.cell_origin_y;
        let measured_product = if cursor.is_some() {
            None
        } else {
            measured_cells.take(self, placed, body_x, body_w)
        };
        let saved_cell_region = self
            .regions
            .enter_cell(crate::entities::region::Region::new(body_w, body_h));
        self.cell_origin_x = Some(body_x);
        self.cell_origin_y = Some(body_y);

        // P273.9 — save/restore parent_bbox paralelo a cell_origin_*
        // (Decisão 2α: bbox exacto cell body). Defaults rigorosos:
        // popular apenas se body_w/h > 0. Pattern DEBT-37 reused N=4.
        let saved_parent_bbox_p273_9 = self.parent_bbox;
        if body_w > 0.0 && body_h > 0.0 {
            self.parent_bbox = Some(crate::entities::layout_types::Rect {
                x: Pt(body_x),
                y: Pt(body_y),
                w: Pt(body_w),
                h: Pt(body_h),
            });
        }

        // P772j — alinhamento efectivo aplicado envolvendo o corpo
        // em `Content::Align` (nunca `Content::Place` — mecanismo
        // confirmado contra o vanilla, `show_cell` em
        // typst-layout/src/engine.rs, que faz `body.aligned(align)`
        // quando `align` é `Smart::Custom`, nunca `body.placed(..)`).
        // Reutiliza a disciplina de "consumidor absoluto" de P772g:
        // `layout_align`, invocado a partir daqui, lê
        // `self.regions.current.line_start_x` (=body_x, já definido
        // pela chamada de `layout_sub_frame` abaixo) e
        // `self.regions.cell` (Some, já definido por `enter_cell`
        // acima) — nenhuma alteração adicional a `placement.rs`.
        let cell_to_layout: Content = match effective_align {
            Some(alignment) => Content::Align(std::sync::Arc::new(
                crate::entities::elements::align::AlignElem {
                    alignment,
                    body: cell.clone(),
                },
            )),
            None => cell.clone(),
        };

        let source_cursor = cursor.map(|cursor| {
            if effective_align.is_some() {
                cursor.through_generated(&[
                    crate::compiler::introspect::page_running::PlanEdge::AlignBody,
                ])
            } else {
                cursor
            }
        });

        // Use the measured product only under the cache owner's proof;
        // otherwise retain the existing cell-region layout.
        // P235 — layout em body_x/body_w reduzidos por inset.
        let saved_cursor_x = self.regions.current.cursor_x;
        let saved_cursor_y = self.regions.current.cursor_y;
        let saved_cell_bidi_allowed = self.cell_bidi_allowed;
        self.cell_bidi_allowed = col_starts.len() == 1 && body_w.is_finite();
        let geometric_origin = effective_align.is_some();
        let (cell_h_measured, cell_items, cell_deco, orphaned_align_x, orphaned_align_y) =
            measured_product.unwrap_or_else(|| {
                self.cell_frame_request = true;
                self.layout_sub_frame_planned(
                    &cell_to_layout,
                    super::super::sub_frame::SubLayoutRegion {
                        origin_x: body_x,
                        width: body_w,
                        height: None,
                        align_rtl: true,
                        unconstrained_height: true,
                    },
                    geometric_origin,
                    source_cursor,
                )
            });
        self.cell_bidi_allowed = saved_cell_bidi_allowed;
        self.regions.current.cursor_x = saved_cursor_x;
        self.regions.current.cursor_y = saved_cursor_y;
        // **P772x** — traduzir segmentos de decoração da célula com a
        // MESMA translação aplicada a `cell_items` abaixo (x já
        // absoluto — `origin_x: body_x` — só y é rebaseado) e
        // reinserir no collector ambiente, se activo.
        if let Some(coll) = self.decoration_lines_collector.as_mut() {
            for seg in &cell_deco {
                coll.push(super::super::DecoSegment {
                    start_x: seg.start_x,
                    end_x: seg.end_x,
                    baseline_y: Pt(body_y + seg.baseline_y.val()),
                    piece_line: seg.piece_line,
                });
            }
        }

        // P273.9 — restore parent_bbox (LIFO).
        self.parent_bbox = saved_parent_bbox_p273_9;

        // P246 — sair célula; restaurar legacy fields.
        self.regions.exit_cell(saved_cell_region);
        self.cell_origin_x = saved_cell_ox;
        self.cell_origin_y = saved_cell_oy;
        self.cell_align = saved_cell_align_inner;

        // P248 — TableCell overflow clip implícito: se cell body
        // ultrapassa o limite da célula (`body_h` populado via
        // `regions.cell.height` P246), emite items dentro de
        // `FrameItem::Group` com `clip_mask: Rect` (paridade
        // mecanismo P242). Row break real diferido per
        // Decisão 3 (refino futuro; DEBT-34e preservado aberto).
        let cell_overflow = cell_h_measured > body_h + 1e-3;

        // P228 + P230 + P234 — Z-order step 1: fill efectivo
        // emite primeiro (atrás do conteúdo cell + stroke).
        // Bounds reais cell_w/cell_h (cobrem colspan/rowspan).
        if let Some(c) = effective_fill {
            self.regions.current.current_items.push(FrameItem::Shape {
                pos: Point { x: Pt(cell_x), y: Pt(cell_y) },
                kind: ShapeKind::Rect,
                width: cell_w,
                height: cell_h,
                fill: Some(crate::entities::frame_paint::FramePaint::Solid(c.clone())),
                stroke: None,
                fill_rule: Default::default(),
                parent_bbox_at_emit: None,
            });
        }

        // Z-order step 2: conteúdo cell (existing P82-84.6 lógica).
        // Transferir items com posições absolutas (Y rebaseado
        // a body_y reduzido por inset P235, compensando o ascender_local).
        let (top_edge, _) = self.metrics.text_edges(self.style.size, &self.style);
        let translated_items: Vec<FrameItem> = cell_items
            .into_iter()
            .map(|item| {
                let (lx, ly) = item_pos(&item);
                let is_text = match &item {
                    FrameItem::TextReplacement { items, .. } => {
                        !items.is_empty()
                            && items.iter().all(|child| {
                                matches!(
                                    child,
                                    FrameItem::Text { .. }
                                        | FrameItem::TextShaped { .. }
                                        | FrameItem::TextSeparator { .. }
                                )
                            })
                    }
                    FrameItem::Semantic {
                        kind: crate::entities::layout_types::SemanticKind::Formula,
                        ..
                    } => true,
                    other => matches!(
                        other,
                        FrameItem::Text { .. }
                            | FrameItem::TextShaped { .. }
                            | FrameItem::TextSeparator { .. }
                    ),
                };
                let abs_pos = if geometric_origin {
                    Point { x: Pt(lx), y: Pt(body_y + ly) }
                } else if is_text {
                    Point {
                        x: Pt(lx),
                        y: Pt(body_y + (ly - local_start_y) + top_edge.0),
                    }
                } else {
                    Point { x: Pt(lx), y: Pt(body_y + (ly - local_start_y)) }
                };
                translate_frame_item(item, abs_pos.x, abs_pos.y)
            })
            .collect();
        // **P908** — rebasear as entradas órfãs devolvidas pelo
        // `layout_sub_frame` da célula (`Content::Align`/
        // `Content::Place` aninhado sob `width`/`height: auto`)
        // para ficarem relativas a `translated_items` (mesma
        // ordem/contagem de `cell_items` — só a posição de cada
        // item mudou, não o índice). X já vem absoluto
        // (`origin_x: body_x` na chamada acima) — sem deslocamento
        // extra. **Distinção física vs lógica (eixo Y)** — mesma
        // nota de `layout_align`: `origin_y`/`applied_y` são
        // quantidades LÓGICAS (sem ascender embutido), ao
        // contrário dos `FrameItem`s reais (cujo `ly` já é
        // baseline, por isso a translação real usa `body_y + (ly
        // - local_start_y)`); a translação lógica usa `body_y`
        // directamente — NÃO `body_y - local_start_y`. Ver
        // `00_nucleo/prompts/core/compiler/layout/mod.md` §P908.
        let orphaned_align_y: Vec<_> = orphaned_align_y
            .into_iter()
            .map(|(path, count, align, content_h, origin_y, dy, applied_y)| {
                (path, count, align, content_h, origin_y + body_y, dy, applied_y + body_y)
            })
            .collect();
        if cell_overflow {
            // P251 — row break TableCell cell-level γ-Items
            // (slice items por body_h threshold + push tail
            // ao buffer pending_cell_tails; flush no topo da
            // próxima página via new_page).
            //
            // Preservação P248 clip implícito para rows
            // TrackSizing::Fixed (paridade vanilla "Fixed
            // rows clip overflow"); só Auto/Fraction usam
            // row break.
            let is_fixed_row = matches!(
                TrackSizing::at(row_tracks, placed.row),
                Some(TrackSizing::Fixed(_))
            );
            if is_fixed_row {
                // **P908** — família "envolvimento em `Group`":
                // `translated_items` (já absolutos) tornam-se
                // `Group.items` sem alteração adicional — só
                // `path` desce um nível (índice do `Group` na
                // lista onde vai ser inserido, capturado ANTES do
                // `push` abaixo).
                let group_idx = self.regions.current.current_items.len();
                for (mut path, count, align, content_w, origin_x, applied_x) in
                    orphaned_align_x
                {
                    path.insert(0, group_idx);
                    self.pending_align_centering
                        .push((path, count, align, content_w, origin_x, applied_x));
                }
                for (mut path, count, align, content_h, origin_y, dy, applied_y) in
                    orphaned_align_y
                {
                    path.insert(0, group_idx);
                    self.pending_align_v_centering
                        .push((path, count, align, content_h, origin_y, dy, applied_y));
                }
                // P248 preservado para Fixed rows.
                self.regions.current.current_items.push(FrameItem::Group {
                    paint_root: false,
                    pos: Point { x: Pt(body_x), y: Pt(body_y) },
                    matrix: crate::entities::layout_types::TransformMatrix::identity(),
                    clip_mask: Some(ShapeKind::Rect),
                    inner_width: body_w,
                    inner_height: body_h,
                    items: translated_items,
                });
            } else {
                // P251 — γ-Items slice por threshold = body_y + body_h
                // (em coordenadas absolutas; items já translated_).
                let threshold = body_y + body_h;
                // **P908** — família "diferido-cruzado": calcular a
                // MESMA decisão head/tail de
                // `slice_frame_items_at_height` por índice
                // ORIGINAL, antes de consumir `translated_items`,
                // para poder remapear os índices das entradas
                // órfãs para a lista compactada correspondente
                // (head OU tail — nunca as duas, cada partição tem
                // a sua própria indexação a partir de 0).
                let is_tail: Vec<bool> = translated_items
                    .iter()
                    .map(|item| super::super::slicing::item_y_start(item) >= threshold)
                    .collect();
                let compact_idx = |orig_idx: usize, want_tail: bool| -> usize {
                    is_tail[..orig_idx].iter().filter(|&&t| t == want_tail).count()
                };
                // Entrada cujo intervalo `[start, start+count)`
                // atravessa a fronteira head/tail é descartada
                // (degradação graciosa, caso raro — ver doc de
                // `DeferredCellTail::orphaned_align_x`).
                let split_orphaned = |entries: Vec<(
                    Vec<usize>,
                    usize,
                    crate::entities::layout_types::Align2D,
                    f64,
                    f64,
                    f64,
                )>| {
                    let mut to_head = Vec::new();
                    let mut to_tail = Vec::new();
                    for (mut path, count, align, dim, origin, applied) in entries {
                        let start = path[0];
                        let range = start..start + count;
                        if range.end > is_tail.len() {
                            continue;
                        }
                        let all_tail = is_tail[range.clone()].iter().all(|&t| t);
                        let all_head = is_tail[range].iter().all(|&t| !t);
                        if all_head {
                            path[0] = compact_idx(start, false);
                            to_head.push((path, count, align, dim, origin, applied));
                        } else if all_tail {
                            path[0] = compact_idx(start, true);
                            to_tail.push((
                                path,
                                count,
                                align,
                                dim,
                                origin - threshold,
                                applied - threshold,
                            ));
                        }
                        // misto: descartado.
                    }
                    (to_head, to_tail)
                };
                let (head_align_x, tail_align_x) = split_orphaned(orphaned_align_x);
                // eixo Y tem um campo extra (`dy`) — mesma lógica,
                // duplicada por causa da forma da tupla.
                let (head_align_y, tail_align_y): (
                    Vec<PendingAlignYEntry>,
                    Vec<PendingAlignYEntry>,
                ) = {
                    let mut to_head = Vec::new();
                    let mut to_tail = Vec::new();
                    for (mut path, count, align, content_h, origin_y, dy, applied_y) in
                        orphaned_align_y
                    {
                        let start = path[0];
                        let range = start..start + count;
                        if range.end > is_tail.len() {
                            continue;
                        }
                        let all_tail = is_tail[range.clone()].iter().all(|&t| t);
                        let all_head = is_tail[range].iter().all(|&t| !t);
                        if all_head {
                            path[0] = compact_idx(start, false);
                            to_head.push((
                                path, count, align, content_h, origin_y, dy, applied_y,
                            ));
                        } else if all_tail {
                            path[0] = compact_idx(start, true);
                            to_tail.push((
                                path,
                                count,
                                align,
                                content_h,
                                origin_y - threshold,
                                dy,
                                applied_y - threshold,
                            ));
                        }
                    }
                    (to_head, to_tail)
                };

                let (head_items, tail_items) =
                    crate::compiler::layout::slicing::slice_frame_items_at_height(
                        translated_items,
                        threshold,
                    );
                let insertion_base = self.regions.current.current_items.len();
                for (mut path, count, align, content_w, origin_x, applied_x) in
                    head_align_x
                {
                    path[0] += insertion_base;
                    self.pending_align_centering
                        .push((path, count, align, content_w, origin_x, applied_x));
                }
                for (mut path, count, align, content_h, origin_y, dy, applied_y) in
                    head_align_y
                {
                    path[0] += insertion_base;
                    self.pending_align_v_centering
                        .push((path, count, align, content_h, origin_y, dy, applied_y));
                }
                for item in head_items {
                    self.regions.current.current_items.push(item);
                }
                if !tail_items.is_empty() {
                    self.pending_cell_tails.push(
                        crate::compiler::layout::DeferredCellTail {
                            items: tail_items,
                            origin_x: body_x,
                            width: body_w,
                            fill: effective_fill.cloned(),
                            stroke: effective_stroke.cloned(),
                            forwarded_count: 0,
                            orphaned_align_x: tail_align_x,
                            orphaned_align_y: tail_align_y,
                        },
                    );
                }
            }
        } else {
            let insertion_base = self.regions.current.current_items.len();
            for (mut path, count, align, content_w, origin_x, applied_x) in
                orphaned_align_x
            {
                path[0] += insertion_base;
                self.pending_align_centering
                    .push((path, count, align, content_w, origin_x, applied_x));
            }
            for (mut path, count, align, content_h, origin_y, dy, applied_y) in
                orphaned_align_y
            {
                path[0] += insertion_base;
                self.pending_align_v_centering
                    .push((path, count, align, content_h, origin_y, dy, applied_y));
            }
            for item in translated_items {
                self.regions.current.current_items.push(item);
            }
        }
    }
}

#[cfg(test)]
mod smoke {
    #[test]
    fn text_and_separator_share_a_certified_cell_baseline() {
        use super::*;
        use crate::entities::{
            dir::Dir,
            image_sizer::NullImageSizer,
            introspector::{Introspector, TagIntrospector},
            layout_types::TextStyle,
            style::Styles,
            value::Value,
        };
        use comemo::Track;
        let intr = TagIntrospector::empty();
        let mut l = super::super::super::Layouter::new(
            super::super::super::FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        l.chain = l.chain.push_custom("text.dir", Value::Dir(Dir::RTL));
        l.style = TextStyle::from(&l.chain);
        let body = Content::sequence(vec![
            Content::styled(
                Content::text("ABC"),
                Styles::new().push_custom("text.dir", Value::Dir(Dir::LTR)),
            ),
            Content::Space,
            Content::text("مرحبا"),
        ]);
        let mut measured =
            measurement_cache::MeasuredCells::new(&l, std::slice::from_ref(&body), 1);
        let placed = PlacedCell { body, col: 0, row: 0, colspan: 1, rowspan: 1 };
        let local_y = l.metrics.vertical_metrics(l.style.size, &l.style).0 .0;
        l.emit_grid_cell_body(
            &mut measured,
            &placed,
            20.0,
            local_y,
            &[10.0],
            &[100.0],
            &[40.0],
            &[TrackSizing::Auto],
            Sides::uniform(Length::ZERO),
            None,
            None,
            None,
        );
        let text_y = l
            .regions
            .current
            .current_items
            .iter()
            .find_map(|it| {
                if let FrameItem::Text { pos, .. } = it {
                    Some(pos.y.0)
                } else {
                    None
                }
            })
            .unwrap();
        let space_y = l
            .regions
            .current
            .current_items
            .iter()
            .find_map(|it| {
                if let FrameItem::TextSeparator { pos, .. } = it {
                    Some(pos.y.0)
                } else {
                    None
                }
            })
            .unwrap();
        assert!((text_y - space_y).abs() < 1e-6, "text={text_y} separator={space_y}");
        assert!(l
            .regions
            .current
            .current_items
            .iter()
            .filter(|it| matches!(
                it,
                FrameItem::Text { .. } | FrameItem::TextSeparator { .. }
            ))
            .all(|it| match it {
                FrameItem::Text { bidi, .. } | FrameItem::TextSeparator { bidi, .. } =>
                    bidi.is_some(),
                _ => false,
            }));
        assert!(l.regions.cell.is_none());
    }

    #[test]
    fn d08b3c_plan_fill_survives_replaced_cell_product() {
        use super::*;
        use crate::entities::{
            elements::table_cell::{TableCellResolved, TableCellStage},
            image_sizer::NullImageSizer,
            introspector::{Introspector, TagIntrospector},
        };
        use comemo::Track;
        use std::sync::Arc;
        let intr = TagIntrospector::empty();
        let mut l = super::super::super::Layouter::new(
            super::super::super::FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        let Content::TableCell(c) =
            Content::table_cell(Content::text("OLD"), None, None, None, None)
        else {
            unreachable!()
        };
        let red = Color::rgb(255, 0, 0);
        let mut c = c.as_ref().clone();
        c.resolved = Some(Arc::new(TableCellResolved {
            x: 0,
            y: 0,
            colspan: 1,
            rowspan: 1,
            fill: Some(red.clone()),
            stroke: None,
            side_strokes: None,
            align: None,
            inset: Sides::uniform(Length::pt(5.0)),
            breakable: true,
            visual: Content::text("HIDDEN"),
            stage: TableCellStage::Complete,
            guards: vec![],
        }));
        let body = Content::TableCell(Arc::new(c));
        let mut measured =
            measurement_cache::MeasuredCells::new(&l, std::slice::from_ref(&body), 1);
        let placed = PlacedCell { body, col: 0, row: 0, colspan: 1, rowspan: 1 };
        l.emit_grid_cell_body(
            &mut measured,
            &placed,
            20.0,
            0.0,
            &[10.0],
            &[100.0],
            &[40.0],
            &[TrackSizing::Auto],
            Sides::uniform(Length::ZERO),
            None,
            None,
            None,
        );
        assert!(l.regions.current.current_items.iter().any(|it|matches!(it,FrameItem::Shape {fill:Some(crate::entities::frame_paint::FramePaint::Solid(color)),..} if color==&red)));
    }
    #[test]
    fn modulo_compila_e_carrega() {}
}

#[cfg(test)]
mod v16_d_boundaries {

    use super::*;
    use crate::compiler::layout::{FixedMetrics, Layouter};
    use crate::entities::{
        elements::table_cell::{TableCellResolved, TableCellStage},
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
    };
    use comemo::Track;
    use std::sync::Arc;
    fn prepared(visual: Content) -> Content {
        let mut cell =
            match Content::table_cell(Content::text("HIDDEN"), None, None, None, None) {
                Content::TableCell(cell) => cell.as_ref().clone(),
                _ => unreachable!("table_cell constructor"),
            };
        cell.resolved = Some(Arc::new(TableCellResolved {
            x: 0,
            y: 0,
            colspan: 1,
            rowspan: 1,
            fill: None,
            stroke: None,
            side_strokes: None,
            align: None,
            inset: Sides::uniform(Length::pt(17.0)),
            breakable: true,
            visual,
            stage: TableCellStage::Complete,
            guards: vec![],
        }));
        Content::TableCell(Arc::new(cell))
    }

    #[test]
    fn v16_d_raw_inherits_fill_inset_but_prepared_none_does_not() {
        let intr = TagIntrospector::empty();
        for (body, prepared_body) in [
            (Content::text("Visible"), false),
            (prepared(Content::text("Visible")), true),
        ] {
            let mut l = Layouter::new(
                FixedMetrics,
                NullImageSizer,
                12.0,
                (&intr as &dyn Introspector).track(),
            );
            let saved_x = l.regions.current.cursor_x;
            let saved_y = l.regions.current.cursor_y;
            let saved_style = l.style.clone();
            let saved_bbox = l.parent_bbox;
            let mut cache =
                measurement_cache::MeasuredCells::new(&l, std::slice::from_ref(&body), 1);
            let placed = PlacedCell { body, row: 0, col: 0, colspan: 1, rowspan: 1 };
            let red = Color::rgb(255, 0, 0);
            l.emit_grid_cell_body(
                &mut cache,
                &placed,
                20.0,
                0.0,
                &[10.0],
                &[200.0],
                &[100.0],
                &[TrackSizing::Auto],
                Sides::uniform(Length::pt(7.0)),
                None,
                Some(&red),
                None,
            );
            let items = &l.regions.current.current_items;
            let fills = items
                .iter()
                .filter(|item| matches!(item, FrameItem::Shape { fill: Some(_), .. }))
                .count();
            assert_eq!(fills, usize::from(!prepared_body));
            let (text, x) = items
                .iter()
                .find_map(|item| match item {
                    FrameItem::Text { text, pos, .. } => Some((text.as_str(), pos.x.0)),
                    _ => None,
                })
                .expect("the visible body must be emitted");
            assert_eq!(text, "Visible");
            assert!((x - if prepared_body { 10.0 } else { 17.0 }).abs() < 1e-8);
            assert_eq!(l.regions.current.cursor_x, saved_x);
            assert_eq!(l.regions.current.cursor_y, saved_y);
            assert_eq!(l.style, saved_style);
            assert_eq!(l.parent_bbox, saved_bbox);
            assert!(l.regions.cell.is_none());
            assert!(l.cell_origin_x.is_none());
            assert!(l.cell_origin_y.is_none());
        }
    }
}

#[cfg(test)]
mod aligned_cell_baseline_tests {
    use super::*;
    use crate::entities::elements::table::TableAlignment;
    use crate::entities::image_sizer::NullImageSizer;
    use crate::entities::introspector::{Introspector, TagIntrospector};
    use comemo::Track;

    fn baseline(alignment: Option<TableAlignment>) -> Vec<f64> {
        let intr = TagIntrospector::empty();
        let mut l = super::super::super::Layouter::new(
            super::super::super::FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        let mut table = Content::table(
            vec![TrackSizing::Fixed(100.0); 2],
            vec![TrackSizing::Fixed(40.0)],
            vec![Content::text("AA"), Content::text("BBBB")],
        );
        let Content::Table(e) = &mut table else { unreachable!() };
        std::sync::Arc::make_mut(e).align = alignment;
        l.layout_content(&table);
        let doc = l.finish();
        struct Baselines(Vec<f64>);
        impl crate::entities::layout_types::FrameVisitor for Baselines {
            fn visit_text(&mut self, item: &FrameItem) {
                if let FrameItem::Text { text, pos, .. } = item {
                    if !text.trim().is_empty() {
                        self.0.push(pos.y.0)
                    }
                }
            }
        }
        let mut visitor = Baselines(Vec::new());
        for page in &doc.pages {
            crate::entities::layout_types::FrameVisitor::visit_items(
                &mut visitor,
                &page.items,
            );
        }
        assert_eq!(visitor.0.len(), 2);
        visitor.0
    }
    #[test]
    fn table_declarative_horizontal_alignment_preserves_text_baseline() {
        let expected = baseline(None);
        for name in ["left", "right", "center", "top"] {
            let actual =
                baseline(Some(TableAlignment::Uniform(Align2D::from_string(name))));
            for (a, b) in actual.iter().zip(&expected) {
                assert!((a - b).abs() < 0.001, "{name}: {actual:?} vs {expected:?}");
            }
        }
    }
    #[test]
    fn table_declarative_columns_preserve_text_baseline() {
        let expected = baseline(None);
        let actual = baseline(Some(TableAlignment::Columns(vec![
            None,
            Some(Align2D::from_string("right")),
        ])));
        for (a, b) in actual.iter().zip(&expected) {
            assert!((a - b).abs() < 0.001, "{actual:?} vs {expected:?}");
        }
    }
}

#[cfg(test)]
mod hyphenated_cell_tests {
    use super::*;
    use crate::entities::image_sizer::NullImageSizer;
    use crate::entities::introspector::{Introspector, TagIntrospector};
    use crate::entities::style::Styles;
    use crate::entities::value::Value;
    use comemo::Track;

    #[test]
    fn a_hyphen_in_a_cell_sits_on_its_line_baseline() {
        let intr = TagIntrospector::empty();
        let mut l = super::super::super::Layouter::new(
            super::super::super::FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn Introspector).track(),
        );
        let body = Content::styled(
            Content::text("representação representação representação"),
            Styles::new()
                .push_custom("text.hyphenate", Value::Bool(true))
                .push_custom("par.justify", Value::Bool(true)),
        );
        let table = Content::table(
            vec![TrackSizing::Fixed(60.0)],
            vec![TrackSizing::Auto],
            vec![body],
        );
        l.layout_content(&table);
        let doc = l.finish();
        let mut text_ys = Vec::new();
        let mut hyphen_ys = Vec::new();
        for item in &doc.pages[0].items {
            if let FrameItem::Text { pos, text, .. } = item {
                if !text.trim().is_empty() {
                    text_ys.push(pos.y.0)
                }
            }
            if let FrameItem::TextReplacement { items, .. } = item {
                for child in items {
                    if let FrameItem::Text { pos, .. } = child {
                        hyphen_ys.push(pos.y.0)
                    }
                }
            }
        }
        assert!(!hyphen_ys.is_empty(), "the cell paragraph is hyphenated");
        for y in hyphen_ys {
            assert!(
                text_ys.iter().any(|t| (t - y).abs() < 0.001),
                "hyphen at {y} is off every line baseline {text_ys:?}"
            );
        }
    }
}

#[cfg(test)]
mod equation_cell_tests {
    use super::*;
    use crate::entities::image_sizer::NullImageSizer;
    use crate::entities::introspector::{Introspector, TagIntrospector};
    use comemo::Track;

    /// Text runs of a two-column table with automatic columns, in order.
    fn runs(cells: Vec<Content>) -> Vec<(String, f64, f64)> {
        let intr = TagIntrospector::empty();
        let mut l = super::super::super::Layouter::new(
            super::super::super::FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn Introspector).track(),
        );
        let rows = cells.len().div_ceil(2);
        let table = Content::table(
            vec![TrackSizing::Auto; 2],
            vec![TrackSizing::Auto; rows],
            cells,
        );
        l.layout_content(&table);
        let doc = l.finish();
        let mut out = Vec::new();
        for page in &doc.pages {
            collect(&page.items, 0.0, 0.0, &mut out);
        }
        out
    }

    /// Group children are relative to their group.
    fn collect(items: &[FrameItem], x: f64, y: f64, out: &mut Vec<(String, f64, f64)>) {
        for item in items {
            if let FrameItem::Text { text, pos, .. } = item {
                out.push((text.to_string(), x + pos.x.0, y + pos.y.0));
            } else if let FrameItem::Group { pos, items, .. } = item {
                collect(items, x + pos.x.0, y + pos.y.0, out);
            } else if let FrameItem::Semantic { items, .. } = item {
                collect(items, x, y, out);
            } else if let FrameItem::TextReplacement { items, .. } = item {
                collect(items, x, y, out);
            }
        }
    }

    fn find(runs: &[(String, f64, f64)], needle: &str) -> (f64, f64) {
        let run = runs.iter().find(|run| run.0.contains(needle));
        let run = run.unwrap_or_else(|| panic!("{needle}: {runs:?}"));
        (run.1, run.2)
    }

    #[test]
    fn an_inline_equation_shares_the_cell_text_baseline() {
        let out = runs(vec![
            Content::equation(Content::text("qq"), false),
            Content::text("zz"),
        ]);
        assert!((find(&out, "q").1 - find(&out, "z").1).abs() < 0.001, "{out:?}");
    }

    #[test]
    fn a_leading_block_equation_sits_inside_its_cell() {
        let out =
            runs(vec![Content::equation(Content::text("qq"), true), Content::text("zz")]);
        let inline = runs(vec![
            Content::equation(Content::text("qq"), false),
            Content::text("zz"),
        ]);
        assert!(
            (find(&out, "q").1 - find(&inline, "q").1).abs() < 0.001,
            "{out:?} {inline:?}"
        );
    }

    #[test]
    fn an_automatic_column_is_as_wide_as_its_block_equation() {
        let out = runs(vec![
            Content::equation(Content::text("qqqqqqqq"), true),
            Content::text("zz"),
        ]);
        let inline = runs(vec![
            Content::equation(Content::text("qqqqqqqq"), false),
            Content::text("zz"),
        ]);
        assert!((find(&out, "z").0 - find(&inline, "z").0).abs() < 0.001, "{out:?}");
    }

    #[test]
    fn a_row_ends_below_its_block_equation() {
        let fraction = Content::math_frac(Content::text("m"), Content::text("n"));
        let out = runs(vec![
            Content::equation(fraction, true),
            Content::text("zz"),
            Content::text("kk"),
            Content::text("ww"),
        ]);
        assert!(find(&out, "k").1 > find(&out, "n").1 + 5.0, "{out:?}");
    }
}

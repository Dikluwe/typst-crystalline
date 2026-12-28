//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/decorations.md
//! @prompt-hash 565b6d87
//! @layer L1
//! @updated 2026-06-19
//!
//! Atomização (ADR-0109, P378): o layout das decorações de texto
//! (`Underline`/`Strike`/`Overline`) movido do monólito `layout_content` para
//! o arquivo da feature (forma B). Primeiro arm AGRUPADO atomizado — a free
//! function recebe `&Content` e re-match interno. Content-preserving.

use crate::entities::content::Content;
use crate::entities::layout_types::{Color, FrameItem, Length, Point, Pt, TextStyle};
use crate::entities::paint::Paint;
use unicode_script::{Script, UnicodeScript};

use super::{DecoSegment, FontMetrics, ImageSizer, Layouter};

/// Layout de uma decoração de texto (`underline`/`strike`/`overline`):
/// colecciona os segmentos de linha do body e emite um `FrameItem::Line` por
/// segmento, ao offset vertical próprio de cada tipo. `content` é o nó
/// agrupado (`Underline`/`Strike`/`Overline`).
pub(super) fn layout<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    content: &Content,
) {
    // Modelo D (Lote 4 P319): destructure de Arc<Elem> + kind_em
    // num só match (os 3 são tipos `Arc` distintos — sem `|`).
    let (body, stroke, offset, extent, kind_em, edge) = match content {
        Content::Underline(e) => (
            &e.body,
            e.stroke.clone(),
            e.offset,
            e.extent,
            0.10_f64,
            crate::compiler::introspect::page_running::PlanEdge::UnderlineBody,
        ),
        Content::Strike(e) => (
            &e.body,
            e.stroke.clone(),
            e.offset,
            e.extent,
            -0.25,
            crate::compiler::introspect::page_running::PlanEdge::StrikeBody,
        ),
        Content::Overline(e) => (
            &e.body,
            e.stroke.clone(),
            e.offset,
            e.extent,
            -0.80,
            crate::compiler::introspect::page_running::PlanEdge::OverlineBody,
        ),
        _ => unreachable!("arm gates Underline/Strike/Overline"),
    };
    let font_pt = layouter.style.size.val();
    let offset_pt = offset.map(|l| l.resolve_pt(font_pt)).unwrap_or(kind_em * font_pt);
    let extent_pt = extent.map_or(0.0, |l| l.resolve_pt(font_pt));
    let thickness = (font_pt * 0.05).max(0.4);
    // P285 §A.3: utilizador explícito > herança do texto > default.
    let mut color = stroke
        .clone()
        .map(Paint::from)
        .or(super::text::effective_style(layouter).fill);
    let underline = matches!(content, Content::Underline(_));
    let geometry = if underline {
        RunGeometry::Underline { offset, extent }
    } else {
        RunGeometry::Fixed { offset: offset_pt, extent: extent_pt, thickness }
    };

    // P286 — snapshot inicial + activa collector.
    let initial_line_len = layouter.regions.current.current_line.len();
    let initial_committed_len = layouter.regions.current.current_items.len();
    let initial_pages = layouter.pages.len();
    let flat_body = flat_flow(layouter) && flat_text_body(body);
    let material_prefix =
        super::html_frame::items_have_material(&layouter.regions.current.current_line);
    let cursor_x_initial = layouter.regions.current.cursor_x;
    let start_x_initial = super::paragraph_indent::cursor_start(layouter);
    let baseline_y_initial = layouter.regions.current.cursor_y;
    let initial_baseline_pending = layouter.initial_baseline_pending;
    let prev_collector = layouter.decoration_lines_collector.take();
    layouter.decoration_lines_collector = Some(Vec::new());

    layouter.layout_planned_child(edge, body);

    let mut segments = layouter.decoration_lines_collector.take().unwrap_or_default();
    // Restaurar collector outer (suporta decorações aninhadas
    // hipotéticas; LIFO save/restore standard).
    layouter.decoration_lines_collector = prev_collector;

    // A settled no-flush slice has exact original append boundaries. Its
    // actual local text runs own decoration paint and can provide run bounds.
    let current = &layouter.regions.current;
    let committed = current.current_items.get(initial_committed_len..);
    let committed_prefix_survives = committed.is_some();
    let same_page = layouter.pages.len() == initial_pages;
    let no_outer_flush = same_page
        && (initial_line_len == 0 || material_prefix)
        && committed
            .is_some_and(|items| items.iter().all(super::html_frame::is_context_marker))
        && current.current_line.len() >= initial_line_len
        && current.pending_fr.is_empty()
        && layouter.pending_repeats.is_empty();
    let mut mixed = false;
    if !underline && stroke.is_none() && same_page {
        let inherited = if no_outer_flush {
            inherited_paint(current.current_line[initial_line_len..].iter())
        } else if let (false, Some(items)) = (material_prefix, committed) {
            inherited_paint(items.iter().chain(&current.current_line))
        } else {
            InheritedPaint::Empty
        };
        match inherited {
            InheritedPaint::Uniform(fill) => color = fill.cloned(),
            InheritedPaint::Mixed => mixed = true,
            InheritedPaint::Empty => {}
        }
    }
    if no_outer_flush && (underline || mixed) {
        let line = &current.current_line[initial_line_len..];
        if inline_runs_supported(line) && has_inline_text(line) {
            let paint = decoration_runs(
                &mut layouter.regions.current.current_line[initial_line_len..],
                &layouter.metrics,
                &stroke,
                geometry,
            );
            for item in paint {
                let line = super::repeat::piece_line(layouter);
                super::repeat::register_piece_paint(layouter, line);
                layouter.regions.current.current_line.push(item);
            }
            return;
        }
    }

    if flat_body
        && !no_outer_flush
        && !segments.is_empty()
        && flat_flow(layouter)
        && paint_committed_runs(
            layouter,
            initial_pages,
            initial_committed_len + initial_line_len,
            &stroke,
            geometry,
            color.as_ref(),
        )
    {
        return;
    }

    let completed_flow = underline
        && same_page
        && !material_prefix
        && layouter.block_chain_active
        && layouter.flow_placement_y().is_some()
        && layouter.regions.current.current_items.len() > initial_committed_len
        && !super::html_frame::items_have_causal_line(
            &layouter.regions.current.current_line,
        )
        && segments.iter().all(|segment| segment.piece_line.is_none());
    let uniform = if completed_flow {
        uniform_closed_frame_text(
            &layouter.regions.current.current_items[initial_committed_len..],
        )
    } else if underline && !material_prefix && same_page && committed_prefix_survives {
        uniform_multiline_text(
            layouter.regions.current.current_items[initial_committed_len..]
                .iter()
                .chain(layouter.regions.current.current_line.iter()),
        )
    } else {
        None
    };
    let settled_initial_baseline = initial_baseline_pending && uniform.is_some();
    let (offset_pt, extent_pt, thickness, color) = if let Some((style, text)) = uniform {
        let (font_offset, thickness) =
            layouter.metrics.underline_metrics(&text, style.size, &style);
        (
            offset.map_or(font_offset.0, |value| value.resolve_pt(style.size.0)),
            extent.map_or(0.0, |value| value.resolve_pt(style.size.0)),
            thickness.0,
            stroke.map(Paint::from).or(style.fill),
        )
    } else {
        (offset_pt, extent_pt, thickness, color)
    };

    // P286 — patch do primeiro segment: o `start_x` real é
    // o snapshot inicial (não line_start_x), porque o body
    // pode começar a meio de uma linha já em curso.
    if !completed_flow {
        if let Some(first) = segments.first_mut() {
            first.start_x = start_x_initial;
            if !settled_initial_baseline {
                first.baseline_y = baseline_y_initial;
            }
        }
    }
    // P286 — acrescentar segment "final não-flushed" (a linha
    // onde o body terminou sem causar wrap final).
    let final_end_x = layouter.regions.current.cursor_x;
    let final_baseline_y = layouter.regions.current.cursor_y;
    let final_start_x = if segments.is_empty() {
        start_x_initial
    } else {
        Pt(super::paragraph_indent::bounds(layouter).0)
    };
    let final_admitted = start_x_initial == cursor_x_initial
        || !segments.is_empty()
        || super::paragraph_indent::origin_applied(layouter);
    if final_admitted && final_end_x.val() > final_start_x.val() {
        segments.push(DecoSegment {
            start_x: final_start_x,
            end_x: final_end_x,
            baseline_y: final_baseline_y,
            piece_line: super::repeat::piece_line(layouter),
        });
    }

    // P286 — emite 1 `FrameItem::Line` por segment. Extent
    // aplicado simetricamente em cada linha (§A.3 opção α).
    for seg in &segments {
        let line_y = Pt(seg.baseline_y.val() + offset_pt);
        if !completed_flow {
            super::repeat::register_piece_paint(layouter, seg.piece_line);
        }
        // Cada Line vai para `current_line` da página actual.
        // Para segments do meio (já flushed), o seu baseline_y
        // pertence a uma linha já em `current_items`; ainda
        // assim push em current_line é válido — o Layouter
        // não reordena por Y, apenas concatena no flush
        // seguinte (paridade vanilla painter pós-frame).
        let paint = FrameItem::Line {
            start: Point { x: Pt(seg.start_x.val() - extent_pt), y: line_y },
            end: Point { x: Pt(seg.end_x.val() + extent_pt), y: line_y },
            thickness,
            color: color.clone(),
            cap: crate::entities::geometry::LineCap::Butt,
        };
        if completed_flow {
            append_closed_frame_paint(
                &mut layouter.regions.current.current_items,
                initial_committed_len,
                paint,
            );
        } else {
            layouter.regions.current.current_line.push(paint);
        }
    }
}

fn flat_flow<M: FontMetrics, S: ImageSizer>(layouter: &Layouter<M, S>) -> bool {
    !layouter.column_mode
        && layouter.page_columns.is_none()
        && layouter.regions.cell.is_none()
        && layouter.link_capture.active.is_empty()
        && layouter.chain.custom("par.line.numbering").is_none()
        && layouter.pending_par_line_numbering.is_empty()
        && layouter.pending_repeats.is_empty()
        && layouter.piece_alignment.is_none()
        && layouter.regions.current.pending_fr.is_empty()
        && layouter.floats_pending.is_empty()
        && layouter.pending_cell_tails.is_empty()
        && layouter.pending_footnote_bodies.is_empty()
}

fn flat_text_body(body: &Content) -> bool {
    if let Content::Source(source) = body {
        return flat_text_body(&source.body);
    }
    if let Content::Located(located) = body {
        return flat_text_body(&located.body);
    }
    if let Content::Realized(realized) = body {
        return flat_text_body(&realized.visual);
    }
    if let Content::Styled(styled) = body {
        return !styled.styles.delta().custom.iter().any(|(key, _)| {
            key.as_str().starts_with("par.line.") || key.as_str() == "par.justify"
        }) && flat_text_body(&styled.body);
    }
    if let Content::Sequence(parts) = body {
        return parts.iter().all(flat_text_body);
    }
    if let Content::Par { body, .. } = body {
        return flat_text_body(body);
    }
    matches!(
        body,
        Content::Empty
            | Content::Text(_)
            | Content::Space
            | Content::SpaceFromNewline
            | Content::Linebreak(_)
            | Content::Pagebreak(_)
            | Content::Parbreak
    )
}

fn flat_run_items(items: &[FrameItem]) -> bool {
    use crate::entities::layout_types::SemanticKind;
    items.iter().all(|item| {
        super::html_frame::is_context_marker(item)
            || match item {
                FrameItem::Text { text, style, .. } => ltr_run(text, style),
                FrameItem::TextSeparator { style, .. } => style.tracking.is_none(),
                FrameItem::Semantic {
                    kind: SemanticKind::ExplicitLinebreakBoundary,
                    items,
                    ..
                } => !has_inline_text(items),
                FrameItem::Semantic { .. }
                | FrameItem::Group { .. }
                | FrameItem::Link { .. }
                | FrameItem::TextReplacement { .. }
                | FrameItem::TextShaped { .. }
                | FrameItem::Glyph { .. }
                | FrameItem::Line { .. }
                | FrameItem::Shape { .. }
                | FrameItem::Image { .. } => false,
            }
    })
}

fn paint_committed_runs<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<M, S>,
    first_page: usize,
    first_item: usize,
    stroke: &Option<Color>,
    geometry: RunGeometry,
    fallback: Option<&Paint>,
) -> bool {
    let pages = &mut layouter.pages[first_page..];
    let current = &mut layouter.regions.current;
    let current_start = if pages.is_empty() { first_item } else { 0 };
    let Some(items) = current.current_items.get(current_start..) else { return false };
    if !flat_run_items(items)
        || !flat_run_items(&current.current_line)
        || !pages.iter().enumerate().all(|(index, page)| {
            let start = if index == 0 { first_item } else { 0 };
            page.items.get(start..).is_some_and(flat_run_items)
        })
    {
        return false;
    }
    if pages.is_empty() {
        if stroke.is_some() {
            return false;
        }
        match inherited_paint(items.iter().chain(&current.current_line)) {
            InheritedPaint::Uniform(fill) if fill != fallback => {}
            InheritedPaint::Mixed => {}
            InheritedPaint::Empty | InheritedPaint::Uniform(_) => return false,
        }
    }

    let metrics = &layouter.metrics;
    for (index, page) in pages.iter_mut().enumerate() {
        let start = if index == 0 { first_item } else { 0 };
        let paint = decoration_runs(&mut page.items[start..], metrics, stroke, geometry);
        page.items.extend(paint);
    }
    let paint = decoration_runs(
        &mut current.current_items[current_start..],
        metrics,
        stroke,
        geometry,
    );
    current.current_items.extend(paint);
    let paint = decoration_runs(&mut current.current_line, metrics, stroke, geometry);
    current.current_line.extend(paint);
    true
}

enum InheritedPaint<'a> {
    Empty,
    Uniform(Option<&'a Paint>),
    Mixed,
}

fn inherited_paint<'a>(items: impl Iterator<Item = &'a FrameItem>) -> InheritedPaint<'a> {
    use InheritedPaint::{Empty, Mixed, Uniform};

    let mut paint = Empty;
    for item in items {
        let local = match item {
            FrameItem::Text { text, style, .. } if !text.is_empty() => {
                Uniform(style.fill.as_ref())
            }
            FrameItem::TextShaped { glyphs, style, .. } if !glyphs.is_empty() => {
                Uniform(style.fill.as_ref())
            }
            FrameItem::Glyph { style, .. } => Uniform(style.fill.as_ref()),
            FrameItem::Group { items, .. }
            | FrameItem::Link { items, .. }
            | FrameItem::Semantic { items, .. }
            | FrameItem::TextReplacement { items, .. } => inherited_paint(items.iter()),
            FrameItem::Text { .. }
            | FrameItem::TextShaped { .. }
            | FrameItem::TextSeparator { .. }
            | FrameItem::Line { .. }
            | FrameItem::Shape { .. }
            | FrameItem::Image { .. } => Empty,
        };
        paint = match (paint, local) {
            (Empty, other) | (other, Empty) => other,
            (Uniform(a), Uniform(b)) if a == b => Uniform(a),
            (Mixed, _) | (_, Mixed) | (Uniform(_), Uniform(_)) => return Mixed,
        };
    }
    paint
}

fn append_closed_frame_paint(
    items: &mut Vec<FrameItem>,
    start: usize,
    mut paint: FrameItem,
) {
    let mut root = None;
    let mut single = true;
    for (index, item) in items.iter().enumerate().skip(start) {
        if super::html_frame::is_context_marker(item) {
            continue;
        }
        if root.is_some() {
            single = false;
            break;
        }
        if let FrameItem::Group { matrix, .. } = item {
            if *matrix == crate::entities::layout_types::TransformMatrix::identity() {
                root = Some(index);
                continue;
            }
        }
        single = false;
        break;
    }
    if single {
        if let Some(index) = root {
            if let FrameItem::Group { pos, items, .. } = &mut items[index] {
                super::helpers::shift_frame_item_x(&mut paint, -pos.x.0);
                super::helpers::shift_frame_item_y(&mut paint, -pos.y.0);
                items.push(paint);
                return;
            }
        }
    }
    items.push(paint);
}

fn uniform_closed_frame_text(
    items: &[FrameItem],
) -> Option<(crate::entities::layout_types::TextStyle, String)> {
    fn flatten<'a>(items: &'a [FrameItem], text: &mut Vec<&'a FrameItem>) -> bool {
        for item in items {
            if super::html_frame::is_context_marker(item) {
                continue;
            }
            match item {
                FrameItem::Text { .. } | FrameItem::TextSeparator { .. } => {
                    text.push(item)
                }
                FrameItem::Group { matrix, clip_mask, items, .. } => {
                    if *matrix
                        != crate::entities::layout_types::TransformMatrix::identity()
                        || clip_mask.is_some()
                    {
                        return false;
                    }
                    if !flatten(items, text) {
                        return false;
                    }
                }
                FrameItem::Semantic {
                    kind:
                        crate::entities::layout_types::SemanticKind::ExplicitLinebreakBoundary,
                    ..
                } => text.push(item),
                FrameItem::Semantic { items, .. }
                | FrameItem::Link { items, .. }
                | FrameItem::TextReplacement { items, .. } => {
                    if !flatten(items, text) {
                        return false;
                    }
                }
                FrameItem::Shape { .. } | FrameItem::Image { .. } => {}
                FrameItem::TextShaped { .. }
                | FrameItem::Glyph { .. }
                | FrameItem::Line { .. } => return false,
            }
        }
        true
    }
    let mut text = Vec::new();
    if !flatten(items, &mut text) {
        return None;
    }
    uniform_multiline_text(text.into_iter())
}

// Only actual flat text and its existing explicit-linebreak marker certify
// one typography for the legacy multiline collector. Nested paint is opaque.
fn uniform_multiline_text<'a>(
    items: impl Iterator<Item = &'a FrameItem>,
) -> Option<(crate::entities::layout_types::TextStyle, String)> {
    use crate::entities::layout_types::{SemanticKind, TextStyle};
    let mut actual: Option<TextStyle> = None;
    let mut sample = String::new();
    for item in items {
        if super::html_frame::is_context_marker(item) {
            continue;
        }
        let (text, style) = match item {
            FrameItem::Text { text, style, .. } => {
                if !text.is_ascii() || text.chars().any(char::is_control) {
                    return None;
                }
                (text.as_str(), style)
            }
            FrameItem::TextSeparator { style, .. } => (" ", style),
            FrameItem::Semantic {
                kind: SemanticKind::ExplicitLinebreakBoundary,
                items,
                ..
            } if items.iter().all(
                |item| matches!(item, FrameItem::Text { text, .. } if text.is_empty()),
            ) =>
            {
                continue;
            }
            FrameItem::TextShaped { .. }
            | FrameItem::Glyph { .. }
            | FrameItem::Line { .. }
            | FrameItem::Shape { .. }
            | FrameItem::Image { .. }
            | FrameItem::Group { .. }
            | FrameItem::Link { .. }
            | FrameItem::Semantic { .. }
            | FrameItem::TextReplacement { .. } => return None,
        };
        if style.tracking.is_some()
            || style.math
            || style.subscript
            || style.superscript
            || !matches!(style.dir, None | Some(crate::entities::dir::Dir::LTR))
        {
            return None;
        }
        if actual.as_ref().is_some_and(|previous| previous != style) {
            return None;
        }
        actual.get_or_insert_with(|| style.clone());
        sample.push_str(text);
    }
    if sample.is_empty() {
        return None;
    }
    Some((actual?, sample))
}

// The caller proves the enclosing line did not flush. This further positive
// classification keeps already decorated, shaped or complex-script content
// on its existing collector path.
fn inline_runs_supported(items: &[FrameItem]) -> bool {
    items.iter().all(|item| {
        if super::html_frame::is_context_marker(item) {
            return true;
        }
        match item {
            FrameItem::Text { text, style, .. } => ltr_run(text, style),
            FrameItem::Group { items, .. }
            | FrameItem::Link { items, .. }
            | FrameItem::Semantic { items, .. }
            | FrameItem::TextReplacement { items, .. } => inline_runs_supported(items),
            FrameItem::TextSeparator { style, .. } => style.tracking.is_none(),
            FrameItem::Shape { .. } | FrameItem::Image { .. } => false,
            FrameItem::TextShaped { .. }
            | FrameItem::Glyph { .. }
            | FrameItem::Line { .. } => false,
        }
    })
}

fn ltr_run(text: &str, style: &TextStyle) -> bool {
    style.tracking.is_none()
        && !style.math
        && !style.subscript
        && !style.superscript
        && matches!(style.dir, None | Some(crate::entities::dir::Dir::LTR))
        && text.chars().all(|ch| {
            !ch.is_control()
                && matches!(ch.script(), Script::Latin | Script::Common | Script::Inherited)
                && !matches!(ch, '\u{061c}' | '\u{200e}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}

struct DecorationRun {
    start: Point,
    end_x: f64,
    next_x: f64,
    style: crate::entities::layout_types::TextStyle,
    text: String,
}

#[derive(Clone, Copy)]
enum RunGeometry {
    Underline { offset: Option<Length>, extent: Option<Length> },
    Fixed { offset: f64, extent: f64, thickness: f64 },
}

fn decoration_runs<M: FontMetrics>(
    items: &mut [FrameItem],
    metrics: &M,
    stroke: &Option<Color>,
    geometry: RunGeometry,
) -> Vec<FrameItem> {
    fn close<M: FontMetrics>(
        current: &mut Option<DecorationRun>,
        out: &mut Vec<FrameItem>,
        metrics: &M,
        stroke: &Option<Color>,
        geometry: RunGeometry,
    ) {
        let Some(run) = current.take() else { return };
        if run.end_x <= run.start.x.0 {
            return;
        }
        let (offset, extent, thickness) = match geometry {
            RunGeometry::Underline { offset, extent } => {
                let size = run.style.size;
                let (font_offset, thickness) =
                    metrics.underline_metrics(&run.text, size, &run.style);
                (
                    offset.map_or(font_offset.0, |value| value.resolve_pt(size.0)),
                    extent.map_or(0.0, |value| value.resolve_pt(size.0)),
                    thickness.0,
                )
            }
            RunGeometry::Fixed { offset, extent, thickness } => {
                (offset, extent, thickness)
            }
        };
        let y = run.start.y + Pt(offset);
        out.push(FrameItem::Line {
            start: Point { x: Pt(run.start.x.0 - extent), y },
            end: Point { x: Pt(run.end_x + extent), y },
            thickness,
            color: stroke.clone().map(Paint::from).or(run.style.fill),
            cap: crate::entities::geometry::LineCap::Butt,
        });
    }
    let mut out = Vec::new();
    let mut current: Option<DecorationRun> = None;
    let mut items = items.iter_mut().peekable();
    while let Some(item) = items.next() {
        if super::html_frame::is_context_marker(item) {
            continue;
        }
        match item {
            FrameItem::Text { pos, text, style, .. } => {
                let end = pos.x.0 + super::text_measure::word(metrics, text, style).0;
                if let Some(run) = current.as_mut().filter(|run| {
                    run.style == *style && run.start.y == pos.y && run.next_x == pos.x.0
                }) {
                    run.text.push_str(text);
                    run.end_x = end;
                    run.next_x = end;
                } else {
                    close(&mut current, &mut out, metrics, stroke, geometry);
                    current = Some(DecorationRun {
                        start: *pos,
                        end_x: end,
                        next_x: end,
                        style: style.clone(),
                        text: text.to_string(),
                    });
                }
            }
            FrameItem::TextSeparator { pos, advance, style, origin, .. } => {
                if let Some(run) = current.as_mut().filter(|run| {
                    run.style == *style && run.start.y == pos.y && run.next_x == pos.x.0
                }) {
                    run.next_x += advance.0;
                    run.text.push(' ');
                    if *origin
                        == crate::entities::layout_types::TextSeparatorOrigin::Literal
                    {
                        run.end_x = run.next_x;
                    }
                } else {
                    let next_x = pos.x.0 + advance.0;
                    while items
                        .peek()
                        .is_some_and(|item| super::html_frame::is_context_marker(item))
                    {
                        items.next();
                    }
                    let separate = stroke.is_none()
                        && current.as_ref().is_some_and(|run| {
                            run.start.y == pos.y
                                && run.next_x == pos.x.0
                                && run.style.fill != style.fill
                        })
                        && items.peek().is_some_and(|item| {
                            matches!(item, FrameItem::Text { pos: next, text, .. }
                                if !text.is_empty() && next.y == pos.y && next.x.0 == next_x)
                        });
                    close(&mut current, &mut out, metrics, stroke, geometry);
                    if separate {
                        current = Some(DecorationRun {
                            start: *pos,
                            end_x: next_x,
                            next_x,
                            style: style.clone(),
                            text: String::from(" "),
                        });
                    }
                }
            }
            FrameItem::Group { items, .. }
            | FrameItem::Link { items, .. }
            | FrameItem::Semantic { items, .. }
            | FrameItem::TextReplacement { items, .. } => {
                close(&mut current, &mut out, metrics, stroke, geometry);
                let nested = decoration_runs(items, metrics, stroke, geometry);
                // The existing carrier owns the complete local frame and its
                // transform; added paint cannot escape that frame's geometry.
                items.extend(nested);
            }
            FrameItem::TextShaped { .. }
            | FrameItem::Glyph { .. }
            | FrameItem::Line { .. }
            | FrameItem::Shape { .. }
            | FrameItem::Image { .. } => {
                close(&mut current, &mut out, metrics, stroke, geometry);
            }
        }
    }
    close(&mut current, &mut out, metrics, stroke, geometry);
    out
}

fn has_inline_text(items: &[FrameItem]) -> bool {
    items.iter().any(|item| match item {
        FrameItem::Text { text, .. } => !text.is_empty(),
        FrameItem::Group { items, .. }
        | FrameItem::Link { items, .. }
        | FrameItem::Semantic { items, .. }
        | FrameItem::TextReplacement { items, .. } => has_inline_text(items),
        FrameItem::TextShaped { .. }
        | FrameItem::Glyph { .. }
        | FrameItem::Line { .. }
        | FrameItem::Shape { .. }
        | FrameItem::Image { .. }
        | FrameItem::TextSeparator { .. } => false,
    })
}

#[cfg(test)]
mod remaining_underline_tests {
    use super::*;
    use crate::entities::{
        image_sizer::NullImageSizer,
        introspector::{Introspector, TagIntrospector},
        layout_types::{Color, Length, PageMarginSpec, PageMargins, TextStyle},
    };
    use comemo::Track;

    struct RunMetrics;
    impl FontMetrics for RunMetrics {
        fn advance(&self, text: &str, size: Pt, _: &TextStyle) -> Pt {
            Pt(text.chars().count() as f64 * size.0 * 0.6)
        }
        fn vertical_metrics(&self, size: Pt, _: &TextStyle) -> (Pt, Pt) {
            (size * 0.7, size)
        }
        fn cap_height(&self, size: Pt, _: &TextStyle) -> Pt {
            size * 0.7
        }
        fn text_edges(&self, size: Pt, _: &TextStyle) -> (Pt, Pt) {
            (size * 0.7, Pt(0.0))
        }
        fn underline_metrics(&self, _: &str, size: Pt, _: &TextStyle) -> (Pt, Pt) {
            (size * 0.125, size * 0.03125)
        }
    }
    fn render(
        offset: Option<Length>,
        extent: Option<Length>,
        color: Option<Color>,
    ) -> Vec<FrameItem> {
        render_body(Content::text("LEFT RIGHT"), offset, extent, color)
    }
    fn render_body(
        body: Content,
        offset: Option<Length>,
        extent: Option<Length>,
        color: Option<Color>,
    ) -> Vec<FrameItem> {
        let intr = TagIntrospector::empty();
        let mut l = Layouter::new(
            RunMetrics,
            NullImageSizer,
            12.0,
            (&intr as &dyn Introspector).track(),
        );
        l.chain = l.chain.push_styles(&crate::entities::style::Styles::from_iter([
            crate::entities::style::Style::Size(Length::pt(12.0)),
        ]));
        l.style = TextStyle::from(&l.chain);
        l.page_config.width = 160.0;
        l.page_config.height = f64::INFINITY;
        l.page_config.margin = PageMargins::uniform(0.0);
        l.page_config.margin_spec = PageMarginSpec::uniform(0.0);
        l.regions.current.width = 160.0;
        l.regions.current.height = f64::INFINITY;
        l.regions.current.cursor_x = Pt(0.0);
        l.regions.current.line_start_x = Pt(0.0);
        l.regions.current.cursor_y = Pt(0.0);
        l.layout_content(&Content::underline(body, color, offset, extent));
        l.finish().pages.remove(0).items
    }
    fn lines(items: &[FrameItem], out: &mut Vec<(Point, Point, f64, Option<Color>)>) {
        for item in items {
            match item {
                FrameItem::Line { start, end, thickness, color, .. } => out.push((
                    *start,
                    *end,
                    *thickness,
                    color.as_ref().map(|p| p.to_color()),
                )),
                FrameItem::Group { items, .. }
                | FrameItem::Link { items, .. }
                | FrameItem::Semantic { items, .. }
                | FrameItem::TextReplacement { items, .. } => lines(items, out),
                FrameItem::Text { .. }
                | FrameItem::TextShaped { .. }
                | FrameItem::TextSeparator { .. }
                | FrameItem::Glyph { .. }
                | FrameItem::Shape { .. }
                | FrameItem::Image { .. } => {}
            }
        }
    }
    #[test]
    fn remaining_underline_uses_injected_run_metrics_and_one_real_separator_segment() {
        let mut found = Vec::new();
        lines(&render(None, None, None), &mut found);
        assert_eq!(found.len(), 1, "represented word separator joins this real text run");
        let (start, end, thickness, color) = &found[0];
        assert!((start.x.0 - 0.0).abs() < 1e-8);
        assert!((end.x.0 - 10.0 * 12.0 * 0.6).abs() < 1e-8);
        assert!((start.y.0 - (12.0 * 0.7 + 12.0 * 0.125)).abs() < 1e-8);
        assert!((*thickness - 12.0 * 0.03125).abs() < 1e-8);
        assert_eq!(*color, None);
    }
    #[test]
    fn remaining_underline_explicit_signed_offset_extent_and_color_keep_priority() {
        let red = Color::rgb(255, 0, 0);
        let mut found = Vec::new();
        lines(
            &render(Some(Length::pt(-2.0)), Some(Length::pt(3.0)), Some(red.clone())),
            &mut found,
        );
        assert_eq!(found.len(), 1);
        let (start, end, thickness, color) = &found[0];
        assert!((start.x.0 + 3.0).abs() < 1e-8);
        assert!((end.x.0 - (10.0 * 12.0 * 0.6 + 3.0)).abs() < 1e-8);
        assert!((start.y.0 - (12.0 * 0.7 - 2.0)).abs() < 1e-8);
        assert!((*thickness - 12.0 * 0.03125).abs() < 1e-8);
        assert_eq!(*color, Some(red));
    }
    #[test]
    fn remaining_underline_uniform_multiline_uses_actual_settled_baselines_and_metrics() {
        let items = render_body(
            Content::sequence(vec![
                Content::text("WIDE"),
                Content::Linebreak(std::sync::Arc::new(
                    crate::entities::elements::linebreak::LinebreakElem {
                        justify: false,
                        justify_explicit: false,
                    },
                )),
                Content::text("X"),
            ]),
            None,
            None,
            None,
        );
        let mut found = Vec::new();
        lines(&items, &mut found);
        assert_eq!(found.len(), 2);
        for (index, marker) in ["WIDE", "X"].into_iter().enumerate() {
            let baseline = items
                .iter()
                .find_map(|item| match item {
                    FrameItem::Text { text, pos, .. } if text == marker => Some(pos.y.0),
                    FrameItem::Text { .. }
                    | FrameItem::TextShaped { .. }
                    | FrameItem::TextSeparator { .. }
                    | FrameItem::Glyph { .. }
                    | FrameItem::Line { .. }
                    | FrameItem::Shape { .. }
                    | FrameItem::Image { .. }
                    | FrameItem::Group { .. }
                    | FrameItem::Link { .. }
                    | FrameItem::Semantic { .. }
                    | FrameItem::TextReplacement { .. } => None,
                })
                .expect("actual source text remains once");
            let (start, end, thickness, _) = &found[index];
            assert!((start.y.0 - baseline - 12.0 * 0.125).abs() < 1e-8);
            assert!((*thickness - 12.0 * 0.03125).abs() < 1e-8);
            assert!(
                (end.x.0 - start.x.0 - marker.len() as f64 * 12.0 * 0.6).abs() < 1e-8
            );
        }
    }
}

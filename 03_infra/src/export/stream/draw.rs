//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/export/stream/draw.md
//! @prompt-hash 5e7e871c
//! @layer L3
//! @updated 2026-12-04

mod geometry;
mod group;
mod image;
mod marked;
mod text;

use super::{opacity_operator, solid_opacity, text_paint_prefix, PageContext};
use typst_core::entities::layout_types::{FrameItem, Rect};

pub(super) struct JoinerPair<'a> {
    separator: String,
    shaped: &'a str,
}

/// Only original adjacent leaves with a proved empty leading joiner qualify.
pub(super) fn joiner_pair<'a>(
    first: &FrameItem,
    second: &'a FrameItem,
    ctx: &PageContext,
) -> Option<JoinerPair<'a>> {
    use typst_core::entities::dir::Dir;
    let FrameItem::TextSeparator {
        pos: start,
        advance,
        style: first_style,
        bidi: None,
        ..
    } = first
    else {
        return None;
    };
    let FrameItem::TextShaped { pos, glyphs, text, style, font, bidi: None, .. } = second
    else {
        return None;
    };
    if first_style != style
        || !matches!(style.dir, None | Some(Dir::LTR))
        || !advance.0.is_finite()
        || advance.0 <= 0.0
        || ![start.x.0, start.y.0, pos.x.0, pos.y.0].iter().all(|v| v.is_finite())
        || start.y != pos.y
        || start.x.0 + advance.0 != pos.x.0
    {
        return None;
    }
    let end = text.len() - text.trim_start_matches('\u{2060}').len();
    if end == 0 {
        return None;
    }
    let count = glyphs.iter().take_while(|g| (g.cluster as usize) < end).count();
    if count == 0
        || (end < text.len() && count == glyphs.len())
        || glyphs[count..].iter().any(|g| (g.cluster as usize) < end)
        || !super::text::zero_width_space_alias(
            &text[..end],
            &glyphs[..count],
            style,
            &ctx.font_scenario,
            font.as_ref(),
        )
    {
        return None;
    }
    match &ctx.font_scenario {
        super::FontScenario::Type1 => return None,
        super::FontScenario::Cidfont { .. } => {}
        super::FontScenario::Multifont { fonts, bindings, .. } => {
            let first = crate::export::font_binding::lookup(
                bindings.as_ref(),
                fonts,
                first_style,
                None,
            )?;
            let second = crate::export::font_binding::lookup(
                bindings.as_ref(),
                fonts,
                style,
                font.as_ref(),
            )?;
            if first != second {
                return None;
            }
        }
    }
    let mut separator = String::from(" ");
    separator.push_str(&text[..end]);
    Some(JoinerPair { separator, shaped: &text[end..] })
}

pub(super) fn draw_joiner_pair_top(
    ops: String,
    first: &FrameItem,
    second: &FrameItem,
    height: f64,
    ctx: &PageContext,
    pair: JoinerPair<'_>,
) -> String {
    draw_joiner_pair_top_inner(ops, first, second, height, ctx, pair, false).0
}

fn draw_joiner_pair_top_inner(
    ops: String,
    first: &FrameItem,
    second: &FrameItem,
    height: f64,
    ctx: &PageContext,
    pair: JoinerPair<'_>,
    defer_restore: bool,
) -> (String, usize) {
    let ops =
        draw_item_top_inner(ops, first, height, ctx, false, false, Some(&pair.separator))
            .0;
    draw_item_top_inner(ops, second, height, ctx, defer_restore, false, Some(pair.shaped))
}

fn draw_children_top(
    mut ops: String,
    items: &[FrameItem],
    height: f64,
    ctx: &PageContext,
    inside_replacement: bool,
    defer_restore: bool,
) -> (String, usize) {
    let mut i = 0;
    let mut tails = 0;
    while i < items.len() {
        if !inside_replacement {
            if let Some(second) = items.get(i + 1) {
                if let Some(pair) = joiner_pair(&items[i], second, ctx) {
                    (ops, tails) = draw_joiner_pair_top_inner(
                        ops,
                        &items[i],
                        second,
                        height,
                        ctx,
                        pair,
                        defer_restore && i + 2 == items.len(),
                    );
                    i += 2;
                    continue;
                }
            }
        }
        (ops, tails) = draw_item_top_inner(
            ops,
            &items[i],
            height,
            ctx,
            defer_restore && i + 1 == items.len(),
            inside_replacement,
            None,
        );
        i += 1;
    }
    (ops, tails)
}

fn draw_children_local(
    ops: &mut String,
    items: &[FrameItem],
    bbox: Option<Rect>,
    ctx: &PageContext,
    inside_replacement: bool,
    defer_restore: bool,
) -> usize {
    let mut i = 0;
    let mut tails = 0;
    while i < items.len() {
        if !inside_replacement {
            if let Some(second) = items.get(i + 1) {
                if let Some(pair) = joiner_pair(&items[i], second, ctx) {
                    let _ = draw_item_local_inner(
                        ops,
                        &items[i],
                        bbox,
                        ctx,
                        false,
                        false,
                        Some(&pair.separator),
                    );
                    tails = draw_item_local_inner(
                        ops,
                        second,
                        bbox,
                        ctx,
                        defer_restore && i + 2 == items.len(),
                        false,
                        Some(pair.shaped),
                    );
                    i += 2;
                    continue;
                }
            }
        }
        tails = draw_item_local_inner(
            ops,
            &items[i],
            bbox,
            ctx,
            defer_restore && i + 1 == items.len(),
            inside_replacement,
            None,
        );
        i += 1;
    }
    tails
}

/// P1481: o role do stream corresponde ao leaf no StructTreeRoot.
pub(super) fn ua1_leaf_opening(item: &FrameItem, ctx: &PageContext) -> Option<String> {
    if !ctx.ua1 {
        return None;
    }
    let mcid = ctx.semantic_mcids.get(&(item as *const FrameItem as usize))?;
    let role = match item {
        FrameItem::TextSeparator { .. }
        | FrameItem::Text { .. }
        | FrameItem::TextShaped { .. }
        | FrameItem::Glyph { .. } => "Span",
        FrameItem::Image { .. } => "Figure",
        FrameItem::TextReplacement { .. }
        | FrameItem::Semantic { .. }
        | FrameItem::Line { .. }
        | FrameItem::Shape { .. }
        | FrameItem::Group { .. }
        | FrameItem::Link { .. } => return None,
    };
    Some(format!("/{role} << /MCID {mcid} >> BDC\n"))
}

/// **P788** — emissão top-level (com flip Y-down→PDF: `page_height - pos.y`)
/// de UM `FrameItem`, extraída de `build_page_stream` para que filhos de
/// `FrameItem::Link` ao nível da página sigam o mesmo caminho. Antes eram
/// desenhados por `draw_item_local` (sem flip — assume matriz de Group) e
/// apareciam no fundo da página (bug medido em P786 A9 e reproduzido com
/// `#link` genérico: filho a y≈754 em vez de y≈68).
///
/// Recebe e devolve `ops` por valor para que o braço `Link` possa chamar
/// recursivamente sem conflitos de borrow.
pub(super) fn draw_item_top(
    ops: String,
    item: &FrameItem,
    page_height: f64,
    ctx: &PageContext,
) -> String {
    draw_item_top_inner(ops, item, page_height, ctx, false, false, None).0
}

fn draw_item_top_inner(
    mut ops: String,
    item: &FrameItem,
    page_height: f64,
    ctx: &PageContext,
    defer_restore: bool,
    inside_replacement: bool,
    occurrence: Option<&str>,
) -> (String, usize) {
    if inside_replacement {
        if let FrameItem::TextReplacement { items, .. } = item {
            let mut tail = 0;
            for (index, child) in items.iter().enumerate() {
                (ops, tail) = draw_item_top_inner(
                    ops,
                    child,
                    page_height,
                    ctx,
                    defer_restore && index + 1 == items.len(),
                    true,
                    None,
                );
            }
            return (ops, tail);
        }
    }
    let mut deferred = false;
    let mut container_restores = 0;
    let ua1_opening = ua1_leaf_opening(item, ctx);
    let ua1_decoration =
        ctx.ua1 && matches!(item, FrameItem::Shape { .. } | FrameItem::Line { .. });
    if let Some(opening) = &ua1_opening {
        ops.push_str(opening);
    }
    if ua1_decoration {
        ops.push_str("/Artifact << /Type /Layout >> BDC\n");
    }
    let (fill_alpha, stroke_alpha) = solid_opacity(item);
    let opacity =
        opacity_operator(fill_alpha, stroke_alpha) + &text_paint_prefix(item, ctx);
    if !opacity.is_empty() {
        ops.push_str("q\n");
        ops.push_str(&opacity);
    }
    match item {
        FrameItem::Text { pos, text, style, .. } if defer_restore => {
            deferred =
                text::top_text_deferred(&mut ops, pos, text, style, page_height, ctx);
        }
        FrameItem::TextShaped { .. } if defer_restore => {
            deferred = text::top_shaped_deferred(
                &mut ops,
                item,
                page_height,
                ctx,
                occurrence,
                inside_replacement,
            );
        }
        FrameItem::TextSeparator { .. } => {
            text::top_separator(&mut ops, item, page_height, ctx, occurrence);
        }
        FrameItem::TextShaped { .. } => {
            text::top_shaped(
                &mut ops,
                item,
                page_height,
                ctx,
                occurrence,
                inside_replacement,
            );
        }
        FrameItem::Text { pos, text, style, .. } => {
            text::top_text(&mut ops, pos, text, style, page_height, ctx);
        }
        FrameItem::Line { start, end, thickness, color, cap } => {
            geometry::top_line(
                &mut ops,
                start,
                end,
                *thickness,
                color,
                *cap,
                page_height,
            );
        }
        FrameItem::Glyph { pos, glyph_id, size, style, .. } => {
            text::top_glyph(&mut ops, pos, *glyph_id, *size, style, page_height, ctx);
        }
        FrameItem::Image { .. } => {
            image::top(&mut ops, item, page_height, ctx);
        }
        FrameItem::Shape { .. } => {
            geometry::top_shape(&mut ops, item, page_height, ctx);
        }
        FrameItem::Group { .. } => {
            container_restores = group::top_group(
                &mut ops,
                item,
                page_height,
                ctx,
                inside_replacement,
                defer_restore,
            );
        }
        FrameItem::Link { items, .. } => {
            (ops, container_restores) = group::top_link(
                ops,
                items,
                page_height,
                ctx,
                inside_replacement,
                defer_restore,
            );
        }
        FrameItem::TextReplacement { text, items } => {
            ops = marked::top_replacement(ops, text, items, page_height, ctx);
        }
        FrameItem::Semantic { kind, .. } => {
            if marked::is_ua1_boundary(*kind, ctx) {
                return (ops, 0);
            }
            (ops, container_restores) = marked::top_semantic(
                ops,
                item,
                page_height,
                ctx,
                inside_replacement,
                defer_restore,
            );
        }
    }
    if ua1_opening.is_some() || ua1_decoration {
        ops.push_str("EMC\n");
    }
    let mut restores = usize::from(deferred) + container_restores;
    if !opacity.is_empty() {
        if defer_restore {
            restores += 1;
        } else {
            ops.push_str("Q\n");
        }
    }
    (ops, restores)
}

/// Desenha um `FrameItem` em espaço LOCAL (após `cm`).
///
/// Diferença de `draw_item_global`: não subtrai `page_height` — a matriz `cm`
/// já aplicou a transformação e a inversão Y. Os filhos usam `pos.y.0` directamente.
pub(in crate::export) fn draw_item_local(
    ops: &mut String,
    item: &FrameItem,
    // P273.13 — parameter threading paralelo P273.10 scan_all_gradients.walk
    // (Decisão 1α Fase A). Inner-wins via .or().
    parent_bbox_override: Option<typst_core::entities::layout_types::Rect>,
    // P281 — substitui cascade P279 (ptr_to_idx, img_refs, pat_ptr_to_idx,
    // pat_refs) por agregador unificado `&PageContext`. Text/Glyph arm
    // dispatch via `ctx.font_scenario`.
    ctx: &PageContext,
) {
    let _ =
        draw_item_local_inner(ops, item, parent_bbox_override, ctx, false, false, None);
}

fn draw_item_local_inner(
    ops: &mut String,
    item: &FrameItem,
    parent_bbox_override: Option<typst_core::entities::layout_types::Rect>,
    ctx: &PageContext,
    defer_restore: bool,
    inside_replacement: bool,
    occurrence: Option<&str>,
) -> usize {
    if inside_replacement {
        if let FrameItem::TextReplacement { items, .. } = item {
            let mut tails = 0;
            for (index, child) in items.iter().enumerate() {
                tails = draw_item_local_inner(
                    ops,
                    child,
                    parent_bbox_override,
                    ctx,
                    defer_restore && index + 1 == items.len(),
                    true,
                    None,
                );
            }
            return tails;
        }
    }
    let mut restores = 0usize;
    use typst_core::entities::layout_types::FrameItem;
    let ua1_opening = ua1_leaf_opening(item, ctx);
    let ua1_decoration =
        ctx.ua1 && matches!(item, FrameItem::Shape { .. } | FrameItem::Line { .. });
    if let Some(opening) = &ua1_opening {
        ops.push_str(opening);
    }
    if ua1_decoration {
        ops.push_str("/Artifact << /Type /Layout >> BDC\n");
    }
    let (fill_alpha, stroke_alpha) = solid_opacity(item);
    let opacity =
        opacity_operator(fill_alpha, stroke_alpha) + &text_paint_prefix(item, ctx);
    if !opacity.is_empty() {
        ops.push_str("q\n");
        ops.push_str(&opacity);
    }
    match item {
        FrameItem::Text { pos, text, style, .. } if defer_restore => {
            restores += text::local_text_deferred(ops, pos, text, style, ctx);
        }
        FrameItem::TextShaped { .. } if defer_restore => {
            restores += text::local_shaped_deferred(
                ops,
                item,
                ctx,
                occurrence,
                inside_replacement,
            );
        }
        FrameItem::TextSeparator { .. } => {
            text::local_separator(ops, item, ctx, occurrence);
        }
        FrameItem::Shape { .. } => {
            geometry::local_shape(ops, item, parent_bbox_override, ctx);
        }
        FrameItem::Group { .. } => {
            restores +=
                group::local_group(ops, item, ctx, inside_replacement, defer_restore);
        }
        FrameItem::Image { .. } => {
            image::local(ops, item, ctx);
        }
        FrameItem::TextShaped { .. } => {
            text::local_shaped(ops, item, ctx, occurrence, inside_replacement);
        }
        FrameItem::Text { pos, text, style, .. } => {
            text::local_text(ops, pos, text, style, ctx);
        }
        FrameItem::Glyph { pos, glyph_id, size, style, .. } => {
            text::local_glyph(ops, pos, *glyph_id, *size, style, ctx);
        }
        FrameItem::Line { start, end, thickness, color, cap } => {
            geometry::local_line(ops, start, end, *thickness, color, *cap);
        }
        FrameItem::Link { items, .. } => {
            restores += group::local_link(
                ops,
                items,
                parent_bbox_override,
                ctx,
                inside_replacement,
                defer_restore,
            );
        }
        FrameItem::TextReplacement { text, items } => {
            marked::local_replacement(ops, text, items, parent_bbox_override, ctx);
        }
        FrameItem::Semantic { kind, .. } => {
            if marked::is_ua1_boundary(*kind, ctx) {
                return 0;
            }
            restores += marked::local_semantic(
                ops,
                item,
                parent_bbox_override,
                ctx,
                inside_replacement,
                defer_restore,
            );
        }
    }
    if ua1_opening.is_some() || ua1_decoration {
        ops.push_str("EMC\n");
    }
    if !opacity.is_empty() {
        if defer_restore {
            restores += 1;
        } else {
            ops.push_str("Q\n");
        }
    }
    restores
}

#[cfg(test)]
mod tests {
    use super::super::{PdfTags, StreamMode};
    use super::*;
    use std::sync::Arc;
    use typst_core::entities::layout_types::{Point, Pt, TransformMatrix};

    #[test]
    fn readiness_unicode_joiner_prefix_requires_original_causal_leaves() {
        use std::collections::HashMap;
        use typst_core::entities::{
            bidi_context::{BidiSpan, ParagraphBidiInput, ParagraphBidiSegment},
            dir::Dir,
            layout_types::{ShapedGlyph, TextSeparatorOrigin, TextStyle},
            world_types::Font,
        };
        let bytes = include_bytes!("../../../fixtures/fonts/DejaVuSans.ttf");
        let face = ttf_parser::Face::parse(bytes, 0).unwrap();
        let space_gid = face.glyph_index(' ').unwrap();
        assert!(face.glyph_bounding_box(space_gid).is_none());
        let gap = f64::from(face.glyph_hor_advance(space_gid).unwrap()) * 12.0
            / f64::from(face.units_per_em());
        let style = TextStyle::regular(Pt(12.0));
        let separator = FrameItem::TextSeparator {
            pos: Point { x: Pt(10.0), y: Pt(20.0) },
            advance: Pt(gap),
            style: style.clone(),
            origin: TextSeparatorOrigin::Literal,
            bidi: None,
        };
        let word = FrameItem::TextShaped {
            pos: Point { x: Pt(10.0 + gap), y: Pt(20.0) },
            text: "\u{2060}1".into(),
            style,
            glyphs: vec![
                ShapedGlyph {
                    glyph_id: space_gid.0,
                    x_advance: 0,
                    x_offset: 0,
                    y_offset: 0,
                    cluster: 0,
                    char_code: '\u{2060}',
                },
                ShapedGlyph {
                    glyph_id: face.glyph_index('1').unwrap().0,
                    x_advance: i32::from(
                        face.glyph_hor_advance(face.glyph_index('1').unwrap()).unwrap(),
                    ),
                    x_offset: 0,
                    y_offset: 0,
                    cluster: 3,
                    char_code: '1',
                },
            ]
            .into(),
            units_per_em: face.units_per_em(),
            bidi: None,
            font: Some(Font::from_data(bytes.to_vec())),
        };
        let images = HashMap::new();
        let patterns = HashMap::new();
        let chars = HashMap::new();
        let mapping = HashMap::new();
        let nominal = HashMap::new();
        let scenario = || super::super::FontScenario::Cidfont {
            char_to_gid: &chars,
            glyph_mapping: &mapping,
            glyph_to_nominal: &nominal,
            bitmap: None,
        };
        let mut ctx =
            PageContext::type1(&images, &[], &patterns, &[], StreamMode::Compact);
        ctx.font_scenario = scenario();
        let pair =
            joiner_pair(&separator, &word, &ctx).expect("original adjacent prefix");
        assert_eq!(pair.separator, " \u{2060}");
        assert_eq!(pair.shaped, "1");
        drop(pair);
        for case in [
            "zero-space",
            "infinite-space",
            "advance",
            "x-offset",
            "y-offset",
            "ink",
            "no-face",
            "invalid-face",
            "x",
            "y",
            "text",
            "style",
            "rtl",
            "bidi",
        ] {
            let mut first = separator.clone();
            let mut second = word.clone();
            let FrameItem::TextSeparator { advance, style: first_style, .. } = &mut first
            else {
                unreachable!()
            };
            let FrameItem::TextShaped { pos, glyphs, font, text, style, bidi, .. } =
                &mut second
            else {
                unreachable!()
            };
            let mut mutable_glyphs = glyphs.to_vec();
            match case {
                "zero-space" => *advance = Pt(0.0),
                "infinite-space" => *advance = Pt(f64::INFINITY),
                "advance" => mutable_glyphs[0].x_advance = 1,
                "x-offset" => mutable_glyphs[0].x_offset = 1,
                "y-offset" => mutable_glyphs[0].y_offset = 1,
                "ink" => mutable_glyphs[0].glyph_id = face.glyph_index('A').unwrap().0,
                "no-face" => *font = None,
                "invalid-face" => *font = Some(Font::from_data(vec![0])),
                "x" => pos.x += Pt(1.0),
                "y" => pos.y += Pt(1.0),
                "text" => *text = "1\u{2060}".into(),
                "style" => style.bold = !first_style.bold,
                "rtl" => {
                    style.dir = Some(Dir::RTL);
                    first_style.dir = Some(Dir::RTL);
                }
                "bidi" => {
                    let input = Arc::new(
                        ParagraphBidiInput::new(
                            Dir::LTR,
                            vec![ParagraphBidiSegment::Text {
                                text: "\u{2060}1".into(),
                                dir: Dir::LTR,
                            }],
                        )
                        .unwrap(),
                    );
                    *bidi = Some(BidiSpan::new(input, 0, 0..4).unwrap());
                }
                _ => unreachable!("closed eligibility cases"),
            }
            *glyphs = mutable_glyphs.into();
            assert!(joiner_pair(&first, &second, &ctx).is_none(), "unproved {case}");
        }
        let items = [separator, word];
        ctx.ua1 = true;
        ctx.tags = PdfTags::Enabled;
        ctx.semantic_mcids.insert(&items[0] as *const FrameItem as usize, 7);
        ctx.semantic_mcids.insert(&items[1] as *const FrameItem as usize, 8);
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            ctx.mode = mode;
            let top =
                draw_children_top(String::new(), &items, 100.0, &ctx, false, false).0;
            let mut local = String::new();
            let _ = draw_children_local(&mut local, &items, None, &ctx, false, false);
            for ops in [top, local] {
                assert_eq!(ops.matches("/MCID 7 ").count(), 1, "{ops}");
                assert_eq!(ops.matches("/MCID 8 ").count(), 1, "{ops}");
                assert_eq!(ops.matches("/ActualText").count(), 2, "{ops}");
                assert_eq!(
                    ops.lines().filter(|l| *l == "q").count(),
                    ops.lines().filter(|l| *l == "Q").count(),
                    "{ops}"
                );
            }
        }
        let bitmap = HashMap::new();
        ctx.font_scenario = super::super::FontScenario::Cidfont {
            char_to_gid: &chars,
            glyph_mapping: &mapping,
            glyph_to_nominal: &nominal,
            bitmap: Some(&bitmap),
        };
        assert!(joiner_pair(&items[0], &items[1], &ctx).is_none());
        ctx.font_scenario = super::super::FontScenario::Type1;
        assert!(joiner_pair(&items[0], &items[1], &ctx).is_none());
        ctx.font_scenario = super::super::FontScenario::Multifont {
            fonts: &[],
            per_font_char_to_gid: &[],
            per_font_glyph_mapping: &[],
            per_font_glyph_to_nominal: &[],
            per_font_glyph_reverse: &[],
            per_font_bitmap: &[],
            bindings: None,
        };
        assert!(joiner_pair(&items[0], &items[1], &ctx).is_none());
    }

    #[test]
    fn readiness_unicode_outer_replacement_owns_nested_text() {
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            let images = std::collections::HashMap::new();
            let patterns = std::collections::HashMap::new();
            let ctx = PageContext::type1(&images, &[], &patterns, &[], mode);
            let inner = FrameItem::TextReplacement {
                text: "INNER".into(),
                items: vec![FrameItem::Text {
                    pos: Point { x: Pt(10.0), y: Pt(20.0) },
                    text: "paint".into(),
                    style: Default::default(),
                    bidi: None,
                }],
            };
            let outer =
                FrameItem::TextReplacement { text: "OUTER".into(), items: vec![inner] };
            for local in [false, true] {
                let stream = if local {
                    let mut ops = String::new();
                    draw_item_local(&mut ops, &outer, None, &ctx);
                    ops
                } else {
                    draw_item_top(String::new(), &outer, 100.0, &ctx)
                };
                assert_eq!(stream.matches("/ActualText").count(), 1, "{stream}");
                assert!(stream.contains("(paint)"), "{stream}");
            }
        }
    }

    #[test]
    fn r5_local_path_remains_inside_its_transformed_clip() {
        use typst_core::entities::geometry::{PathItem, ShapeKind};
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            let images = std::collections::HashMap::new();
            let patterns = std::collections::HashMap::new();
            let ctx = PageContext::type1(&images, &[], &patterns, &[], mode);
            let line = FrameItem::Shape {
                pos: Point { x: Pt(10.0), y: Pt(10.0) },
                kind: ShapeKind::Path(vec![
                    PathItem::MoveTo(Point { x: Pt(0.0), y: Pt(0.0) }),
                    PathItem::LineTo(Point { x: Pt(60.0), y: Pt(30.0) }),
                ]),
                width: 60.0,
                height: 30.0,
                fill: None,
                stroke: None,
                fill_rule: Default::default(),
                parent_bbox_at_emit: None,
            };
            let group = FrameItem::Group {
                paint_root: false,
                pos: Point { x: Pt(20.0), y: Pt(20.0) },
                matrix: TransformMatrix::identity(),
                clip_mask: Some(ShapeKind::Rect),
                inner_width: 100.0,
                inner_height: 100.0,
                items: vec![line],
            };
            let stream = draw_item_top(String::new(), &group, 160.0, &ctx);
            let observed = observed_geometry(&stream);
            assert_eq!(
                observed.points,
                vec![([30.0, 130.0], true), ([90.0, 100.0], true)],
                "{stream}"
            );
            assert_eq!(
                observed.rectangles,
                vec![[[20.0, 140.0], [120.0, 140.0], [120.0, 40.0], [20.0, 40.0]]]
            );
        }
    }
    // Interpret only the geometric operators emitted by these line/group fixtures.
    // Expected coordinates below are independent of TransformMatrix::concat/apply.
    pub(super) struct ObservedGeometry {
        pub(super) points: Vec<([f64; 2], bool)>,
        pub(super) rectangles: Vec<[[f64; 2]; 4]>,
    }

    pub(super) fn observed_geometry(stream: &str) -> ObservedGeometry {
        let mut matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
        let mut clipped = false;
        let mut stack = Vec::new();
        let mut args = Vec::<f64>::new();
        let mut points = Vec::new();
        let mut rectangles = Vec::new();
        let map = |m: [f64; 6], x: f64, y: f64| {
            [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]]
        };
        for token in stream.split_whitespace() {
            if let Ok(number) = token.parse::<f64>() {
                args.push(number);
                continue;
            }
            match token {
                "q" => stack.push((matrix, clipped)),
                "Q" => (matrix, clipped) = stack.pop().expect("balanced graphics state"),
                "cm" => {
                    assert_eq!(args.len(), 6);
                    let origin = map(matrix, args[4], args[5]);
                    matrix = [
                        matrix[0] * args[0] + matrix[2] * args[1],
                        matrix[1] * args[0] + matrix[3] * args[1],
                        matrix[0] * args[2] + matrix[2] * args[3],
                        matrix[1] * args[2] + matrix[3] * args[3],
                        origin[0],
                        origin[1],
                    ];
                }
                "m" | "l" => {
                    assert_eq!(args.len(), 2);
                    points.push((map(matrix, args[0], args[1]), clipped));
                }
                "re" => {
                    assert_eq!(args.len(), 4);
                    rectangles.push([
                        map(matrix, args[0], args[1]),
                        map(matrix, args[0] + args[2], args[1]),
                        map(matrix, args[0] + args[2], args[1] + args[3]),
                        map(matrix, args[0], args[1] + args[3]),
                    ]);
                }
                "W" => clipped = true,
                "w" | "S" | "n" => {}
                other => panic!("unexpected operator in geometry fixture: {other}"),
            }
            args.clear();
        }
        assert!(args.is_empty() && stack.is_empty());
        ObservedGeometry { points, rectangles }
    }

    fn geometry_line() -> FrameItem {
        FrameItem::Line {
            start: Point { x: Pt(1.0), y: Pt(2.0) },
            end: Point { x: Pt(4.0), y: Pt(6.0) },
            thickness: 1.0,
            color: None,
            cap: typst_core::entities::geometry::LineCap::Butt,
        }
    }

    #[test]
    fn nested_group_composes_position_and_affine_matrix_and_restores_siblings() {
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            let images = std::collections::HashMap::new();
            let patterns = std::collections::HashMap::new();
            let ctx = PageContext::type1(&images, &[], &patterns, &[], mode);
            let nested = FrameItem::Group {
                paint_root: false,
                pos: Point { x: Pt(7.0), y: Pt(11.0) },
                matrix: TransformMatrix {
                    a: 0.0,
                    b: 1.0,
                    c: -1.0,
                    d: 0.0,
                    tx: 3.0,
                    ty: 5.0,
                },
                clip_mask: None,
                inner_width: 40.0,
                inner_height: 30.0,
                items: vec![geometry_line()],
            };
            let outer = FrameItem::Group {
                paint_root: false,
                pos: Point { x: Pt(10.0), y: Pt(20.0) },
                matrix: TransformMatrix {
                    a: 2.0,
                    b: 0.0,
                    c: 0.0,
                    d: 3.0,
                    tx: 1.0,
                    ty: 2.0,
                },
                clip_mask: None,
                inner_width: 80.0,
                inner_height: 60.0,
                items: vec![nested, geometry_line()],
            };
            let stream = draw_item_top(String::new(), &outer, 200.0, &ctx);
            let stream = draw_item_top(stream, &geometry_line(), 200.0, &ctx);
            let ObservedGeometry { points, .. } = observed_geometry(&stream);
            assert_eq!(
                points,
                vec![
                    ([27.0, 127.0], false),
                    ([19.0, 118.0], false),
                    ([13.0, 172.0], false),
                    ([19.0, 160.0], false),
                    ([1.0, 198.0], false),
                    ([4.0, 194.0], false),
                ],
                "{stream}"
            );
        }
    }

    #[test]
    fn nested_group_clip_has_transformed_bounds_and_does_not_leak() {
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            let images = std::collections::HashMap::new();
            let patterns = std::collections::HashMap::new();
            let ctx = PageContext::type1(&images, &[], &patterns, &[], mode);
            let nested = FrameItem::Group {
                paint_root: false,
                pos: Point { x: Pt(7.0), y: Pt(11.0) },
                matrix: TransformMatrix::identity(),
                clip_mask: Some(typst_core::entities::geometry::ShapeKind::Rect),
                inner_width: 10.0,
                inner_height: 8.0,
                items: vec![geometry_line()],
            };
            let outer = FrameItem::Group {
                paint_root: false,
                pos: Point { x: Pt(10.0), y: Pt(20.0) },
                matrix: TransformMatrix::identity(),
                clip_mask: None,
                inner_width: 80.0,
                inner_height: 60.0,
                items: vec![nested, geometry_line()],
            };
            let stream = draw_item_top(String::new(), &outer, 200.0, &ctx);
            let ObservedGeometry { points, rectangles } = observed_geometry(&stream);
            assert_eq!(
                rectangles,
                vec![[[17.0, 169.0], [27.0, 169.0], [27.0, 161.0], [17.0, 161.0]]],
                "{stream}"
            );
            assert_eq!(
                points,
                vec![
                    ([18.0, 167.0], true),
                    ([21.0, 163.0], true),
                    ([11.0, 178.0], false),
                    ([14.0, 174.0], false),
                ],
                "{stream}"
            );
        }
    }
    // A PDF path is consumed by painting or n. Graphics state q/Q does not
    // consume it. Observe painted/clip geometry independently of the emitter.
    #[derive(Default)]
    struct ObservedRectPaths {
        painted: Vec<Vec<[f64; 4]>>,
        clipped: Vec<Vec<[f64; 4]>>,
    }

    fn observe_rect_paths(stream: &str) -> ObservedRectPaths {
        let mut observed = ObservedRectPaths::default();
        let mut path = Vec::new();
        let mut numbers = Vec::new();
        for token in stream.split_whitespace() {
            if let Ok(value) = token.parse::<f64>() {
                numbers.push(value);
                continue;
            }
            match token {
                "re" => path.push(numbers.as_slice().try_into().expect("rectangle")),
                "f" | "S" | "B" => observed.painted.push(std::mem::take(&mut path)),
                "W" => observed.clipped.push(path.clone()),
                "n" => path.clear(),
                "q" | "Q" | "cm" | "rg" | "RG" | "w" => {}
                other => panic!("unexpected rectangle-fixture operator: {other}"),
            }
            numbers.clear();
        }
        assert!(numbers.is_empty());
        observed
    }

    fn rectangle_fixture(x: f64, y: f64, painted: bool, stroked: bool) -> FrameItem {
        use typst_core::entities::{
            frame_paint::{FramePaint as Paint, FrameStroke as Stroke},
            geometry::ShapeKind,
            layout_types::Color,
        };
        FrameItem::Shape {
            pos: Point { x: Pt(x), y: Pt(y) },
            kind: ShapeKind::Rect,
            width: 12.0,
            height: 8.0,
            fill: painted.then_some(Paint::Solid(Color::rgb(0, 0, 255))),
            stroke: stroked.then(Stroke::default),
            parent_bbox_at_emit: None,
            fill_rule: Default::default(),
        }
    }

    fn assert_unpainted_path_isolation(local: bool, grouped: bool) {
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            for (filled, stroked) in [(true, false), (false, true), (true, true)] {
                let images = std::collections::HashMap::new();
                let patterns = std::collections::HashMap::new();
                let ctx = PageContext::type1(&images, &[], &patterns, &[], mode);
                let mut invisible = rectangle_fixture(10.0, 20.0, false, false);
                if grouped {
                    invisible = FrameItem::Group {
                        paint_root: false,
                        pos: Point { x: Pt(3.0), y: Pt(4.0) },
                        matrix: TransformMatrix::identity(),
                        clip_mask: None,
                        inner_width: 50.0,
                        inner_height: 40.0,
                        items: vec![invisible],
                    };
                }
                let visible = rectangle_fixture(60.0, 50.0, filled, stroked);
                let stream = if local {
                    let mut stream = String::new();
                    draw_item_local(&mut stream, &invisible, None, &ctx);
                    draw_item_local(&mut stream, &visible, None, &ctx);
                    stream
                } else {
                    let stream = draw_item_top(String::new(), &invisible, 100.0, &ctx);
                    draw_item_top(stream, &visible, 100.0, &ctx)
                };
                let observed = observe_rect_paths(&stream);
                assert_eq!(
                    observed.painted,
                    vec![vec![[60.0, if local { 50.0 } else { 42.0 }, 12.0, 8.0]]],
                    "invisible geometry entered later painting: {stream}"
                );
                assert!(observed.clipped.is_empty());
            }
        }
    }

    #[test]
    fn unpainted_path_does_not_join_later_top_level_paint() {
        assert_unpainted_path_isolation(false, false);
    }

    #[test]
    fn unpainted_path_does_not_join_later_local_paint() {
        assert_unpainted_path_isolation(true, false);
    }

    #[test]
    fn unpainted_path_does_not_escape_its_group_into_sibling_paint() {
        assert_unpainted_path_isolation(false, true);
        assert_unpainted_path_isolation(true, true);
    }

    fn assert_unpainted_path_does_not_expand_clip(local: bool) {
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            let images = std::collections::HashMap::new();
            let patterns = std::collections::HashMap::new();
            let ctx = PageContext::type1(&images, &[], &patterns, &[], mode);
            let invisible = rectangle_fixture(30.0, 40.0, false, false);
            let group = FrameItem::Group {
                paint_root: false,
                pos: Point { x: Pt(3.0), y: Pt(4.0) },
                matrix: TransformMatrix::identity(),
                clip_mask: Some(typst_core::entities::geometry::ShapeKind::Rect),
                inner_width: 6.0,
                inner_height: 5.0,
                items: vec![rectangle_fixture(0.0, 0.0, true, false)],
            };
            let stream = if local {
                let mut stream = String::new();
                draw_item_local(&mut stream, &invisible, None, &ctx);
                draw_item_local(&mut stream, &group, None, &ctx);
                stream
            } else {
                let stream = draw_item_top(String::new(), &invisible, 100.0, &ctx);
                draw_item_top(stream, &group, 100.0, &ctx)
            };
            let observed = observe_rect_paths(&stream);
            assert_eq!(
                observed.clipped,
                vec![vec![[0.0, 0.0, 6.0, 5.0]]],
                "invisible geometry expanded the next clip: {stream}"
            );
            assert_eq!(observed.painted, vec![vec![[0.0, 0.0, 12.0, 8.0]]]);
        }
    }

    #[test]
    fn unpainted_path_does_not_expand_next_top_level_clip() {
        assert_unpainted_path_does_not_expand_clip(false);
    }

    #[test]
    fn unpainted_path_does_not_expand_next_local_clip() {
        assert_unpainted_path_does_not_expand_clip(true);
    }
    #[test]
    fn solid_alpha_is_scoped_across_text_replacement_and_next_leaf() {
        use typst_core::entities::layout_types::{Color, TextStyle};
        let map = std::collections::HashMap::new();
        for mode in [StreamMode::Compact, StreamMode::Verbose] {
            let patterns_map = std::collections::HashMap::new();
            let ctx = PageContext::type1(&map, &[], &patterns_map, &[], mode);
            let translucent = FrameItem::Line {
                start: Point::ZERO,
                end: Point { x: Pt(10.0), y: Pt(0.0) },
                thickness: 1.0,
                color: Some(Color::srgb_f32(1.0, 0.0, 0.0, 0.5).into()),
                cap: typst_core::entities::geometry::LineCap::Butt,
            };
            let text = FrameItem::Text {
                pos: Point { x: Pt(3.0), y: Pt(12.0) },
                text: "A".into(),
                style: TextStyle {
                    fill: Some(Color::srgb_f32(0.0, 0.0, 1.0, 0.25).into()),
                    ..Default::default()
                },
                bidi: None,
            };
            let replacement =
                FrameItem::TextReplacement { text: "A".into(), items: vec![text] };
            let mut opaque = translucent.clone();
            if let FrameItem::Line { color, .. } = &mut opaque {
                *color = None;
            }
            for local in [false, true] {
                let mut stream = String::new();
                for item in [&translucent, &replacement, &opaque] {
                    if local {
                        draw_item_local(&mut stream, item, None, &ctx);
                    } else {
                        stream = draw_item_top(stream, item, 40.0, &ctx);
                    }
                }
                assert!(stream.contains(" gs"), "alpha must be emitted");
                let mut state = (1.0f32, 1.0f32);
                let mut stack = Vec::new();
                let mut last = "";
                let mut strokes = Vec::new();
                let mut texts = Vec::new();
                for token in stream.split_whitespace() {
                    match token {
                        "q" => stack.push(state),
                        "Q" => state = stack.pop().expect("balanced graphics state"),
                        "gs" => {
                            let hex = last.strip_prefix("/A").unwrap();
                            state = (
                                f32::from_bits(
                                    u32::from_str_radix(&hex[..8], 16).unwrap(),
                                ),
                                f32::from_bits(
                                    u32::from_str_radix(&hex[8..], 16).unwrap(),
                                ),
                            );
                        }
                        "S" => strokes.push(state.1),
                        "Tj" => texts.push(state.0),
                        _ => {}
                    }
                    last = token;
                }
                assert!(
                    stack.is_empty(),
                    "alpha and ActualText scopes balanced: {stream}"
                );
                assert_eq!(state, (1.0, 1.0));
                assert_eq!(
                    strokes,
                    vec![0.5, 1.0],
                    "transparent stroke must not affect following leaf"
                );
                assert_eq!(texts, vec![0.25]);
                assert!(stream.rfind("EMC").unwrap() < stream.rfind("Q").unwrap());
            }
        }
    }
}

//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/infra/font_metrics/fallback.md
//! @prompt-hash 6f03c5b6
//! @layer L3
//! @updated 2026-10-24

use super::basic::{edge_offset_pt, typo_metrics};
use super::math::{
    extract_assembly, extract_assembly_horizontal, extract_variants,
    extract_variants_horizontal, is_variation_selector, math_constants_from_face,
    math_kern_from_face, ssty_eligible_text, ssty_level_of, ssty_substitute,
};
use super::FallbackFontMetrics;
use crate::font_variant::{axis_variations_for_text_style, text_style_to_font_variant};
use crate::shaper::is_p1404_format_control;
use std::sync::Arc;
use ttf_parser::Face;
use typst_core::compiler::layout::{FixedMetrics, FontMetrics};
use typst_core::entities::{
    font_book::FontVariant,
    font_list::FontList,
    glyph_variants::{GlyphAssembly, GlyphVariants, MathGlyphKern},
    layout_types::{Pt, TextStyle},
    math_constants::MathConstants,
};

pub(super) struct DefaultTextEdges {
    epoch: Arc<()>,
    font: Option<FontList>,
    variant: FontVariant,
    size: u64,
    edges: (Pt, Pt),
}

/// Kerning entre dois glifos numa face, consultando as tabelas legacy
/// `kern` e `kerx`. GPOS kerning não é suportado nesta iteração.
fn face_kerning(
    face: &Face<'_>,
    left: ttf_parser::GlyphId,
    right: ttf_parser::GlyphId,
) -> i16 {
    if let Some(kern) = face.tables().kern {
        for subtable in kern.subtables {
            if let Some(v) = subtable.glyphs_kerning(left, right) {
                return v;
            }
        }
    }
    if let Some(kerx) = face.tables().kerx {
        for subtable in kerx.subtables {
            if let Some(v) = subtable.glyphs_kerning(left, right) {
                return v;
            }
        }
    }
    0
}

impl FallbackFontMetrics<'_> {
    // Keep the allocation and face lock off the certified hit path.
    #[inline(never)]
    fn shaped_width_with_face_cache(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
    ) -> Option<Pt> {
        let effective_style;
        let style = if size.0.to_bits() == style.size.0.to_bits() {
            style
        } else {
            effective_style = TextStyle { size, ..style.clone() };
            &effective_style
        };
        // **P1104** — Usar o shaper (rustybuzz com GPOS kerning) para medição precisa de extensão de texto
        let world = self.world;
        let mut face_cache = self.shaper_face_cache.lock().unwrap();
        self.cached_shaped_width(text, style, || {
            crate::shaper::shaped_width(world, text, style, &mut face_cache)
        })
    }
}

impl FontMetrics for FallbackFontMetrics<'_> {
    fn physical_epoch(&self) -> Option<typst_core::compiler::layout::MetricEpoch> {
        Some(typst_core::compiler::layout::MetricEpoch::new(
            self.physical_owner.clone(),
            self.world.font_query_epoch()?,
        ))
    }

    fn paragraph_session(
        &self,
    ) -> Option<typst_core::compiler::layout::paragraph_session::ParagraphSession> {
        self.paragraph_products.clone()
    }
    fn paragraph_identity(
        &self,
        text: &str,
        style: &TextStyle,
    ) -> Option<typst_core::compiler::layout::paragraph_session::MetricIdentity> {
        self.paragraph_products.as_ref()?;
        if style.math
            || style.subscript
            || style.superscript
            || text.is_empty()
            || !matches!(
                style.dir,
                None | Some(typst_core::entities::dir::Dir::LTR)
                    | Some(typst_core::entities::dir::Dir::RTL)
            )
        {
            return None;
        }
        let candidate = self.first_primary(style)?;
        let font = self.world.font(candidate.slot_idx)?;
        let cached = self.cached_face(candidate.slot_idx)?;
        if !cached.retained_font_matches(&font) {
            return None;
        }
        let face = cached.face();
        if !text.chars().all(|c| face.glyph_index(c).is_some_and(|g| g.0 != 0)) {
            return None;
        }
        Some(typst_core::compiler::layout::paragraph_session::MetricIdentity::for_font(
            "fallback-primary-width-v1",
            font,
        ))
    }

    fn text_trailing_overhang(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
        ratios: &[(char, f64)],
    ) -> Option<(Pt, usize)> {
        if style
            .dir
            .is_some_and(|dir| dir != typst_core::entities::dir::Dir::LTR)
        {
            return None;
        }
        let mut style = TextStyle { size, ..style.clone() };
        if style.font.is_none() {
            let candidate = self.first_primary(&style)?;
            let info = self.world.font_info(candidate.slot_idx)?;
            style.font = Some(typst_core::entities::font_list::FontList::single(
                info.family.clone().into(),
            ));
        }
        let mut cache = self.shaper_face_cache.lock().unwrap();
        crate::shaper::shaped_trailing_overhang(
            self.world, text, &style, ratios, &mut cache,
        )
    }
    fn glyph_overhang(
        &self,
        font: &typst_core::entities::world_types::Font,
        glyph_id: u16,
        advance: Pt,
        ratios: &[(char, f64)],
    ) -> Option<Pt> {
        let face = Face::parse(font.as_slice(), 0).ok()?;
        crate::shaper::glyph_overhang_in_face(&face, glyph_id, advance, ratios)
    }

    fn text_superscript_runs(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
    ) -> Vec<(std::ops::Range<usize>, TextStyle, Pt)> {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary(style);
        let mut ranges =
            Vec::<(std::ops::Range<usize>, super::resolution::FontCandidate)>::new();
        for (start, c) in text.char_indices() {
            let previous = ranges.last().map(|(_, candidate)| *candidate);
            let candidate = if c.is_control() || c.is_whitespace() {
                previous.or_else(|| primary.first().copied())
            } else {
                let covering = if style.math {
                    self.covering(c, &primary, &variant)
                } else {
                    self.covering_text(c, &primary, &variant)
                };
                covering.or(previous)
            };
            let Some(candidate) = candidate else {
                return Vec::new();
            };
            if let Some((range, last)) = ranges.last_mut() {
                if last.slot_idx == candidate.slot_idx {
                    range.end = start + c.len_utf8();
                    continue;
                }
            }
            ranges.push((start..start + c.len_utf8(), candidate));
        }
        if text.is_empty() {
            let Some(candidate) = primary.first() else {
                return Vec::new();
            };
            ranges.push((0..0, *candidate));
        }
        let mut result = Vec::with_capacity(ranges.len());
        for (index, (range, candidate)) in ranges.into_iter().enumerate() {
            let Some(cached) = self.cached_face(candidate.slot_idx) else {
                return Vec::new();
            };
            let mut face = cached.face().clone();
            for variation in axis_variations_for_text_style(style) {
                face.set_variation(variation.tag, variation.value);
            }
            let causal = if index == 0 { text } else { &text[range.clone()] };
            let (mut actual, x) =
                super::basic::resolved_superscript_style(&face, causal, size, style);
            let Some(info) = self.world.font_info(candidate.slot_idx) else {
                return Vec::new();
            };
            actual.font = Some(typst_core::entities::font_list::FontList::single(
                info.family.clone().into(),
            ));
            result.push((range, actual, x));
        }
        result
    }

    fn text_superscript_metrics(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
    ) -> (Pt, Pt, Pt, bool) {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary(style);
        let candidate = text
            .chars()
            .find(|c| !c.is_control() && !c.is_whitespace())
            .and_then(|c| self.covering(c, &primary, &variant))
            .or_else(|| primary.first().copied());
        if let Some(cached) = candidate.and_then(|c| self.cached_face(c.slot_idx)) {
            let mut face = cached.face().clone();
            for variation in axis_variations_for_text_style(style) {
                face.set_variation(variation.tag, variation.value);
            }
            return super::basic::superscript_in_face(&face, text, size);
        }
        (size * 0.6, Pt(0.0), size * -0.5, false)
    }

    fn underline_metrics(&self, text: &str, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let candidate = text
            .chars()
            .find(|c| !c.is_control() && !c.is_whitespace())
            .and_then(|c| self.covering(c, &primary, &variant))
            .or_else(|| primary.first().copied());
        if let Some(cached) =
            candidate.and_then(|candidate| self.cached_face(candidate.slot_idx))
        {
            let mut face = cached.face().clone();
            for variation in axis_variations_for_text_style(style) {
                face.set_variation(variation.tag, variation.value);
            }
            return super::basic::underline_in_face(&face, size);
        }
        (size * 0.2, size * 0.06)
    }
    fn advance(&self, text: &str, size: Pt, style: &TextStyle) -> Pt {
        if style.superscript
            && style.superscript_native != Some(false)
            && !style.subscript
            && self.text_superscript_metrics(text, size, style).3
        {
            let actual = TextStyle { size, ..style.clone() };
            if let Some(width) = self.advance_shaped(text, size, &actual) {
                return width;
            }
        }

        // **P677** — cache de `advance` por (texto, estilo). Evita re-medir
        // palavras e espaços repetidos no layout de documentos extensos.
        self.cached_advance_width(text, size, style, || {
            let variant = text_style_to_font_variant(style);
            // P890 — injecção de fallback matemático (P784) via helper
            // partilhado com `text_ink_bounds`. Antes deste passo, `advance`
            // chamava `resolve_primary` puro (sem a cadeia math) e, por
            // correr primeiro em `layout_equation_measured`
            // (`math/layout/mod.rs`), era sempre quem primeiro tentava
            // cobrir um glifo matemático (letra itálica de variável, letra
            // grega) — sem `New Computer Modern Math` em `primary`, caía no
            // scan caro de `World::candidates_for_char` (computa cobertura
            // de TODO o FontBook na primeira chamada) mesmo quando a fonte
            // certa já estava na cadeia dedicada, só não tinha sido
            // consultada (`typst-passo-890-relatorio.md`).
            let primary = self.primary_for_text_advance(text, style);
            // **P772o** — mesmas coordenadas de eixo que já diferenciam a
            // chave de cache (P659, `advance_width_key`) e que o shaper usa
            // para desenhar os glifos (`shaper.rs::shape`,
            // `rb_face.set_variations`). Antes desta correcção, nunca eram
            // aplicadas à face usada para *medir* — `glyph_hor_advance`
            // lia sempre a instância por omissão da fonte variável (ex.:
            // `wght=400`), independentemente do peso pedido. Causa
            // confirmada (instrumentação + comparação com `fontTools`,
            // P772o) do colapso de espaço entre palavras em fontes
            // variáveis de peso alto: o layout posicionava cada palavra
            // usando a largura da instância por omissão (mais estreita),
            // mas o shaper desenhava os glifos já na instância pedida
            // (mais larga) — o erro acumulado ao longo da palavra excedia
            // a largura do espaço.
            let axis_vars = axis_variations_for_text_style(style);
            // **P977** — variante ssty para glifos math de script.
            // **P1129** — só para texto ssty-elegível (1 carácter ou
            // número puro — `ssty_eligible_text`).
            let ssty_level = ssty_level_of(style, ssty_eligible_text(text));
            let mut total = 0.0;
            let mut prev: Option<(usize, u16)> = None;
            let mut last_base: Option<(usize, u16)> = None;

            for c in text.chars().filter(|c| !is_variation_selector(*c)) {
                let cand = if style.math {
                    self.covering(c, &primary, &variant)
                } else {
                    self.covering_text(c, &primary, &variant)
                };
                let mut slot = None;
                let mut gid = 0u16;

                let char_pt = cand
                    .and_then(|cand| {
                        let cached = self.cached_face(cand.slot_idx)?;
                        let mut face = cached.face().clone();
                        for v in &axis_vars {
                            face.set_variation(v.tag, v.value);
                        }
                        let mut g = face.glyph_index(c)?;
                        if let Some(level) = ssty_level {
                            if let Some(sub) = ssty_substitute(&face, g, level) {
                                g = sub;
                            }
                        }
                        let adv = face.glyph_hor_advance(g)?;
                        slot = Some(cand.slot_idx);
                        gid = g.0;
                        Some(adv as f64 * size.val() / cand.units_per_em as f64)
                    })
                    .unwrap_or(size.val() * 0.6);

                if let (Some(slot_idx), Some((prev_slot, prev_gid))) = (slot, prev) {
                    if prev_slot == slot_idx {
                        if let Some(cached) = self.cached_face(slot_idx) {
                            let face = cached.face();
                            let kern = face_kerning(
                                face,
                                ttf_parser::GlyphId(prev_gid),
                                ttf_parser::GlyphId(gid),
                            );
                            let upem = face.units_per_em().max(1) as f64;
                            total += kern as f64 * size.val() / upem;
                        }
                    }
                }

                total += char_pt;
                prev = slot.map(|s| (s, gid));
                if !is_variation_selector(c) {
                    last_base = slot.map(|s| (s, gid));
                }
            }

            // **P975** — vanilla `update_glyph`
            // (`lab/typst-original/crates/typst-layout/src/math/fragment/
            // glyph.rs:204-211`): para glifos math singulares não-esticados,
            // `x_advance += italics_correction`. Só `style.math` e só 1
            // carácter (texto math multi-carácter é run, sem o termo).
            // `infra/font_metrics.md` §P975.
            let is_math_glyph = style.math && !style.math_text_item;
            let mut base_chars = text.chars().filter(|c| !is_variation_selector(*c));
            let is_single_base =
                base_chars.next().is_some() && base_chars.next().is_none();
            if is_math_glyph && is_single_base {
                if let Some((slot_idx, gid)) = last_base {
                    if let Some(cached) = self.cached_face(slot_idx) {
                        let face = cached.face();
                        if let Some(value) = face
                            .tables()
                            .math
                            .and_then(|m| m.glyph_info)
                            .filter(|gi| {
                                gi.extended_shapes.is_none_or(|c| {
                                    c.get(ttf_parser::GlyphId(gid)).is_none()
                                })
                            })
                            .and_then(|gi| gi.italic_corrections)
                            .and_then(|ic| ic.get(ttf_parser::GlyphId(gid)))
                        {
                            let upem = face.units_per_em().max(1) as f64;
                            total += value.value as f64 * size.val() / upem;
                        }
                    }
                }
            }

            Pt(total)
        })
    }

    /// **P591** — para scripts contextuais (árabe, síriaco, etc.), usa o
    /// shaper para obter a largura real com formas ligadas. Para os restantes
    /// scripts, mantém o caminho rápido `advance`.
    fn advance_shaped(&self, text: &str, size: Pt, style: &TextStyle) -> Option<Pt> {
        self.certified_shaped_width(text, size, style, || {
            self.shaped_width_with_face_cache(text, size, style)
        })
    }

    fn vertical_metrics(&self, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        // **P760** — usa a mesma face que o estilo resolve (primárias + fallback),
        // em vez da primeira fonte arbitrária do FontBook. Isto alinha o
        // line_height com a fonte efectivamente usada para renderizar.
        // As métricas tipográficas do OS/2 são preferidas, como no Typst vanilla.
        let primary = self.first_primary(style);
        if let Some(cand) = primary.as_ref() {
            if let Some(cached) = self.cached_face(cand.slot_idx) {
                let face = cached.face();
                let upem = cand.units_per_em as f64;
                let (ascender, descender, line_gap) = typo_metrics(face);
                return (
                    size * (ascender / upem),
                    size * ((ascender + descender + line_gap) / upem),
                );
            }
        }

        // Fallback final: primeira fonte do book (comportamento anterior).
        let book_len = self.world.book().len();
        for slot_idx in 0..book_len {
            let Some(cached) = self.cached_face(slot_idx) else {
                continue;
            };
            let face = cached.face();
            let upem = face.units_per_em().max(1) as f64;
            let (ascender, descender, line_gap) = typo_metrics(face);
            return (
                size * (ascender / upem),
                size * ((ascender + descender + line_gap) / upem),
            );
        }
        // Fallback último: proporções fixas se não houver nenhuma fonte.
        (size * 0.8, size * 1.2)
    }

    /// **P750/P752/P761** — cap-height da fonte resolvida para o estilo activo,
    /// com fallback para o ascender tipográfico (`sTypoAscender` do OS/2) e,
    /// em último caso, para o ascender da tabela `hhea`. Isto alinha-se com o
    /// vanilla, que usa `typographic_ascender().unwrap_or(ascender())` como
    /// fallback de `capital_height()`.
    ///
    /// Usa `resolve_primary(style)` para escolher a mesma face que o shaper
    /// usará, em vez da primeira fonte arbitrária do FontBook.
    fn cap_height(&self, size: Pt, style: &TextStyle) -> Pt {
        let primary = self.first_primary(style);

        // Se o estilo declarou uma fonte primária, usar a primeira que
        // resolveu. Caso contrário, `resolve_primary` já aplicou a lista de
        // fallback do shaper.
        if let Some(cand) = primary.as_ref() {
            if let Some(cached) = self.cached_face(cand.slot_idx) {
                let face = cached.face();
                let upem = cand.units_per_em as f64;
                let ascender = face
                    .typographic_ascender()
                    .filter(|&h| h > 0)
                    .map(|h| h as f64)
                    .unwrap_or_else(|| face.ascender() as f64);
                let cap = face
                    .capital_height()
                    .filter(|&h| h > 0)
                    .map(|h| h as f64)
                    .unwrap_or(ascender);
                return size * (cap / upem);
            }
        }

        // Fallback final: primeira fonte do book (comportamento anterior).
        let book_len = self.world.book().len();
        for slot_idx in 0..book_len {
            let Some(cached) = self.cached_face(slot_idx) else {
                continue;
            };
            let face = cached.face();
            let upem = face.units_per_em().max(1) as f64;
            let ascender = face
                .typographic_ascender()
                .filter(|&h| h > 0)
                .map(|h| h as f64)
                .unwrap_or_else(|| face.ascender() as f64);
            let cap = face
                .capital_height()
                .filter(|&h| h > 0)
                .map(|h| h as f64)
                .unwrap_or(ascender);
            return size * (cap / upem);
        }
        // Fallback último: mesma aproximação de FixedMetrics.
        size * 0.7
    }

    fn text_edges_for(&self, text: &str, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        let drawn = || {
            text.chars().filter(|&c| {
                !c.is_control() && !c.is_whitespace() && !is_p1404_format_control(c)
            })
        };
        let first_covers_all = || {
            self.first_primary(style).is_some_and(|first| {
                self.cached_face(first.slot_idx).is_some_and(|cached| {
                    drawn().all(|c| cached.face().glyph_index(c).is_some())
                })
            })
        };
        if style.no_fallback || drawn().next().is_none() || first_covers_all() {
            return self.text_edges(size, style);
        }
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let mut slots = Vec::new();
        let mut edges: Option<(Pt, Pt)> = None;
        for c in drawn() {
            let Some(candidate) = self.covering_text(c, &primary, &variant) else {
                continue;
            };
            if slots.contains(&candidate.slot_idx) {
                continue;
            }
            slots.push(candidate.slot_idx);
            let Some(cached) = self.cached_face(candidate.slot_idx) else {
                continue;
            };
            let face = cached.face();
            let upem = candidate.units_per_em as f64;
            let top = edge_offset_pt(face, upem, size, style.top_edge.as_ref(), true);
            let bottom =
                edge_offset_pt(face, upem, size, style.bottom_edge.as_ref(), false);
            edges = Some(edges.map_or((top, bottom), |(t, b)| {
                (Pt(t.0.max(top.0)), Pt(b.0.min(bottom.0)))
            }));
        }
        edges.unwrap_or_else(|| self.text_edges(size, style))
    }

    fn text_edges(&self, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        let key = if style.top_edge.is_none()
            && style.bottom_edge.is_none()
            && size.0.is_finite()
        {
            self.world
                .font_query_epoch()
                .map(|epoch| (epoch, text_style_to_font_variant(style)))
        } else {
            None
        };
        if let Some((epoch, variant)) = &key {
            let cache = self.default_text_edges.lock().unwrap();
            if let Some(entry) = cache.as_ref().filter(|entry| {
                Arc::ptr_eq(&entry.epoch, epoch)
                    && entry.font == style.font
                    && entry.variant == *variant
                    && entry.size == size.0.to_bits()
            }) {
                return entry.edges;
            }
        }
        let primary = self.first_primary(style);

        if let Some(cand) = primary.as_ref() {
            if let Some(cached) = self.cached_face(cand.slot_idx) {
                let face = cached.face();
                let upem = cand.units_per_em as f64;
                let top = edge_offset_pt(face, upem, size, style.top_edge.as_ref(), true);
                let bottom =
                    edge_offset_pt(face, upem, size, style.bottom_edge.as_ref(), false);
                if let Some((epoch, variant)) = key.filter(|(epoch, _)| {
                    self.world
                        .font_query_epoch()
                        .is_some_and(|now| Arc::ptr_eq(epoch, &now))
                }) {
                    *self.default_text_edges.lock().unwrap() = Some(DefaultTextEdges {
                        epoch,
                        font: style.font.clone(),
                        variant,
                        size: size.0.to_bits(),
                        edges: (top, bottom),
                    });
                }
                return (top, bottom);
            }
        }

        // Fallback final: primeira fonte do book.
        let book_len = self.world.book().len();
        for slot_idx in 0..book_len {
            let Some(cached) = self.cached_face(slot_idx) else {
                continue;
            };
            let face = cached.face();
            let upem = face.units_per_em().max(1) as f64;
            let top = edge_offset_pt(face, upem, size, style.top_edge.as_ref(), true);
            let bottom =
                edge_offset_pt(face, upem, size, style.bottom_edge.as_ref(), false);
            return (top, bottom);
        }

        // Fallback último: métricas fixas.
        FixedMetrics.text_edges(size, style)
    }

    /// **P813** — limites de tinta do texto: união das bounding boxes
    /// reais dos glyphs, resolvendo cada char pela mesma cadeia de
    /// cobertura do shaping (`resolve_primary` + cadeia math P784 +
    /// `covering`) — a tinta de um char math vem da fonte math de
    /// fallback (ex.: NewCMMath), tal como no render. Paridade vanilla
    /// (frame math usa bboxes dos glyphs).
    fn text_ink_bounds(&self, text: &str, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        let variant = text_style_to_font_variant(style);
        // P890 — injecção de fallback matemático (P784) via helper
        // partilhado com `advance` (era duplicada aqui antes deste passo).
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let mut ascent = 0.0_f64;
        let mut descent = 0.0_f64;
        let ssty_eligible = ssty_eligible_text(text);
        for c in text.chars() {
            let Some(cand) = self.covering(c, &primary, &variant) else {
                continue;
            };
            let Some(cached) = self.cached_face(cand.slot_idx) else {
                continue;
            };
            let face = cached.face();
            let Some(mut gid) = face.glyph_index(c) else {
                continue;
            };
            // **P977** — variante ssty (a tinta medida é a do glifo que
            // vai ser desenhado). **P1129** — texto ssty-elegível (1
            // carácter ou número puro), não só glifo atómico.
            if let Some(level) = ssty_level_of(style, ssty_eligible) {
                if let Some(sub) = ssty_substitute(face, gid, level) {
                    gid = sub;
                }
            }
            let Some(bbox) = face.glyph_bounding_box(gid) else {
                continue;
            };
            let upem = cand.units_per_em as f64;
            ascent = ascent.max(size.val() * (bbox.y_max as f64 / upem));
            descent = descent.max(size.val() * (-(bbox.y_min as f64)) / upem);
        }
        (Pt(ascent), Pt(descent))
    }

    /// **P952b** — limites de tinta de um glifo por `glyph_id`, resolvendo a
    /// face MATH activa da cadeia de fallback (a mesma que fornece as
    /// variantes — `math_constants`, P893), e lendo a bounding box real.
    fn glyph_ink_bounds(&self, glyph_id: u16, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        for cand in &primary {
            let Some(cached) = self.cached_face(cand.slot_idx) else {
                continue;
            };
            let face = cached.face();
            if face.tables().math.is_none() {
                continue;
            }
            let Some(bbox) = face.glyph_bounding_box(ttf_parser::GlyphId(glyph_id))
            else {
                continue;
            };
            let upem = cand.units_per_em as f64;
            return (
                Pt(size.val() * (bbox.y_max as f64 / upem)),
                Pt(size.val() * (-(bbox.y_min as f64)) / upem),
            );
        }
        (self.cap_height(size, style), Pt(0.0))
    }

    /// **P971** — italics correction por `glyph_id`, resolvendo a face MATH
    /// activa da cadeia de fallback (a mesma que fornece as variantes —
    /// P893). Sem entrada na coverage ⇒ `Pt(0.0)` (default do trait).
    fn italics_correction(&self, glyph_id: u16, size: Pt, style: &TextStyle) -> Pt {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        for cand in &primary {
            let Some(cached) = self.cached_face(cand.slot_idx) else {
                continue;
            };
            let face = cached.face();
            let Some(value) = face
                .tables()
                .math
                .and_then(|m| m.glyph_info)
                .and_then(|gi| gi.italic_corrections)
                .and_then(|ic| ic.get(ttf_parser::GlyphId(glyph_id)))
            else {
                continue;
            };
            let upem = cand.units_per_em as f64;
            return Pt(size.val() * (value.value as f64 / upem));
        }
        Pt(0.0)
    }

    fn char_italics_correction(&self, c: char, size: Pt, style: &TextStyle) -> Pt {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let Some(cand) = self.covering(c, &primary, &variant) else {
            return Pt(0.0);
        };
        let Some(cached) = self.cached_face(cand.slot_idx) else {
            return Pt(0.0);
        };
        let face = cached.face();
        let Some(mut gid) = face.glyph_index(c) else {
            return Pt(0.0);
        };
        if let Some(level) = ssty_level_of(style, true) {
            if let Some(sub) = ssty_substitute(face, gid, level) {
                gid = sub;
            }
        }
        let Some(value) = face
            .tables()
            .math
            .and_then(|m| m.glyph_info)
            .and_then(|gi| gi.italic_corrections)
            .and_then(|ic| ic.get(gid))
        else {
            return Pt(0.0);
        };
        let upem = cand.units_per_em as f64;
        Pt(size.val() * (value.value as f64 / upem))
    }

    /// **P988-B** — `TopAccentAttachment` com a mesma resolução de face de
    /// `text_ink_bounds` (`resolve_primary_with_math_fallback` +
    /// `covering`). Na cobertura ⇒ tabela; fora ⇒ fallback do vanilla
    /// `(advance + IC)/2`; char sem glifo em nenhuma face ⇒ `None`.
    /// **P977** — variante ssty aplicada como em `text_ink_bounds`.
    fn top_accent_attach(&self, c: char, size: Pt, style: &TextStyle) -> Option<Pt> {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let cand = self.covering(c, &primary, &variant)?;
        let cached = self.cached_face(cand.slot_idx)?;
        let face = cached.face();
        let mut gid = face.glyph_index(c)?;
        if let Some(level) = ssty_level_of(style, true) {
            if let Some(sub) = ssty_substitute(face, gid, level) {
                gid = sub;
            }
        }
        let upem = cand.units_per_em as f64;
        let attach = face
            .tables()
            .math
            .and_then(|m| m.glyph_info)
            .and_then(|gi| gi.top_accent_attachments)
            .and_then(|ta| ta.get(gid))
            .map(|v| v.value as f64);
        let value = match attach {
            Some(v) => v,
            None => {
                let advance = face.glyph_hor_advance(gid)? as f64;
                let ic = face
                    .tables()
                    .math
                    .and_then(|m| m.glyph_info)
                    .and_then(|gi| gi.italic_corrections)
                    .and_then(|ic| ic.get(gid))
                    .map(|v| v.value as f64)
                    .unwrap_or(0.0);
                (advance + ic) / 2.0
            }
        };
        Some(Pt(size.val() * (value / upem)))
    }

    /// **P922** — limites de tinta com sinal, com a mesma resolução de face
    /// (`resolve_primary_with_math_fallback` + `covering`) de `text_ink_bounds`.
    /// Devolve `(top, bottom)` em pontos, sem forçar `max(0.0, ...)`.
    fn text_ink_bounds_signed(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
    ) -> (Pt, Pt) {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let mut top = f64::NEG_INFINITY;
        let mut bottom = f64::NEG_INFINITY;
        let ssty_eligible = ssty_eligible_text(text);
        for c in text.chars() {
            let Some(cand) = self.covering(c, &primary, &variant) else {
                continue;
            };
            let Some(cached) = self.cached_face(cand.slot_idx) else {
                continue;
            };
            let face = cached.face();
            let Some(mut gid) = face.glyph_index(c) else {
                continue;
            };
            // **P977** — variante ssty (ver `text_ink_bounds`). **P1129**
            // — texto ssty-elegível (1 carácter ou número puro).
            if let Some(level) = ssty_level_of(style, ssty_eligible) {
                if let Some(sub) = ssty_substitute(face, gid, level) {
                    gid = sub;
                }
            }
            let Some(bbox) = face.glyph_bounding_box(gid) else {
                continue;
            };
            let upem = cand.units_per_em as f64;
            top = top.max(size.val() * (bbox.y_max as f64 / upem));
            // **P989** — `bottom` positivo para baixo (`−y_min/upem`),
            // convenção do trait — era `+y_min` (sinal invertido). Ver
            // `infra/font_metrics.md` §P989.
            bottom = bottom.max(size.val() * (-(bbox.y_min as f64)) / upem);
        }
        if top == f64::NEG_INFINITY {
            top = self.cap_height(size, style).val();
        }
        if bottom == f64::NEG_INFINITY {
            bottom = 0.0;
        }
        (Pt(top), Pt(bottom))
    }

    /// **P891** — resolve a face que cobre `c` (mesmo mecanismo de
    /// `text_ink_bounds`: `resolve_primary_with_math_fallback` + `covering`)
    /// e lê o kern matemático real dessa face via `math_kern_from_face`.
    /// Antes deste passo, `FallbackFontMetrics` não sobrepunha este método —
    /// herdava o default do trait (kern zero incondicional), causa
    /// confirmada do gap indevido antes de expoentes (`i^2` → `i  ²`,
    /// achado de P889/P891).
    /// **P893** — `math_constants` não recebe `char` (propriedade por-fonte,
    /// não por-glifo, ao contrário de `math_kern` acima) — em vez de
    /// `covering(c, ...)`, resolve a PRIMEIRA face de `primary` com tabela
    /// MATH presente (`face.tables().math.is_some()`). `primary.first()`
    /// sozinho seria errado: no caso comum (sem `#set text(font:)`
    /// explícito), a primeira candidata é a fonte de corpo genérica
    /// (`Libertinus Serif`, sem tabela MATH) — só a partir daí é que a
    /// cadeia `math_fallback_font_list()` (P890) acrescenta `New Computer
    /// Modern Math`. Sem candidato com tabela MATH: `MathConstants::
    /// fallback()` (mesmo comportamento de antes deste passo). Antes deste
    /// passo, `FallbackFontMetrics` — a ÚNICA implementação usada no
    /// pipeline real — não sobrepunha este método: herdava o default do
    /// trait (`MathConstants::fallback()`, valores de STIX Two Math)
    /// incondicionalmente, mesmo com uma fonte MATH real disponível —
    /// achado de P893, medido contra `NewCMMath-Regular.otf`:
    /// `axis_height` errado por 2× (500 vs 250 real), `subscript_shift_down`
    /// +90% (130 vs 247), `upper_limit_gap_min` +100% (100 vs 200). Ver
    /// `infra/font_metrics.md` §P893.
    fn math_family(
        &self,
        family: &typst_core::entities::font_list::FontNamePattern,
        style: &TextStyle,
    ) -> Option<(ecow::EcoString, bool)> {
        if self.world.book().infos().is_empty() {
            return Some((family.as_str().unwrap_or_default().into(), true));
        }
        let variant = text_style_to_font_variant(style);
        let index = self.world.select_font(family, &variant)?;
        let name = self.world.font_info(index)?.family.as_str().into();
        let cached = self.cached_face(index)?;
        Some((name, cached.face().tables().math.is_some()))
    }

    fn math_constants(&self, style: &TextStyle) -> MathConstants {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        for cand in &primary {
            let Some(cached) = self.cached_face(cand.slot_idx) else {
                continue;
            };
            let face = cached.face();
            if face.tables().math.and_then(|m| m.constants).is_some() {
                return math_constants_from_face(face, cand.units_per_em as f64);
            }
        }
        MathConstants::fallback()
    }

    fn math_kern(&self, c: char, style: &TextStyle) -> MathGlyphKern {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let Some(cand) = self.covering(c, &primary, &variant) else {
            return MathGlyphKern::default();
        };
        let Some(cached) = self.cached_face(cand.slot_idx) else {
            return MathGlyphKern::default();
        };
        math_kern_from_face(cached.face(), c)
    }

    /// **P906** — mesmo mecanismo de `math_kern` acima (resolve a face que
    /// cobre `c` via `resolve_primary_with_math_fallback` + `covering`, lê a
    /// tabela MATH dessa face). Antes deste passo, `FallbackFontMetrics` não
    /// sobrepunha `vertical_glyph_variants`/`vertical_glyph_assembly` —
    /// herdava o default do trait (vazio incondicional), gap já confirmado e
    /// deliberadamente adiado em P891/P893 (`infra/font_metrics.md`, nota
    /// "fora de âmbito"). Corrigido agora porque bloqueava a confirmação
    /// visual do próprio P906: como `FallbackFontMetrics` é a ÚNICA
    /// implementação usada no pipeline real (`03_infra/src/pipeline.rs:126`),
    /// TODO o esticamento de glifo (parênteses, chaves, sqrt — não só o
    /// mecanismo horizontal novo) estava silenciosamente inactivo em PDFs
    /// reais, apesar de os testes unitários (que instanciam `FontBookMetrics`
    /// ou stubs directamente) sempre terem passado. Ver
    /// `infra/font_metrics.md` §P906.
    fn vertical_glyph_variants(&self, c: char, style: &TextStyle) -> GlyphVariants {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let Some(cand) = self.covering(c, &primary, &variant) else {
            return GlyphVariants::default();
        };
        let Some(cached) = self.cached_face(cand.slot_idx) else {
            return GlyphVariants::default();
        };
        extract_variants(cached.face(), c)
    }

    /// **P906** — ver `vertical_glyph_variants` acima.
    fn vertical_glyph_assembly(&self, c: char, style: &TextStyle) -> GlyphAssembly {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let Some(cand) = self.covering(c, &primary, &variant) else {
            return GlyphAssembly::default();
        };
        let Some(cached) = self.cached_face(cand.slot_idx) else {
            return GlyphAssembly::default();
        };
        extract_assembly(cached.face(), c)
    }

    /// **P906** — variantes horizontais, mesmo mecanismo. Ver
    /// `infra/font_metrics.md` §P906.
    fn horizontal_glyph_variants(&self, c: char, style: &TextStyle) -> GlyphVariants {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let Some(cand) = self.covering(c, &primary, &variant) else {
            return GlyphVariants::default();
        };
        let Some(cached) = self.cached_face(cand.slot_idx) else {
            return GlyphVariants::default();
        };
        extract_variants_horizontal(cached.face(), c)
    }

    /// **P906** — assembly horizontal, mesmo mecanismo.
    fn horizontal_glyph_assembly(&self, c: char, style: &TextStyle) -> GlyphAssembly {
        let variant = text_style_to_font_variant(style);
        let primary = self.resolve_primary_with_math_fallback(style, &variant);
        let Some(cand) = self.covering(c, &primary, &variant) else {
            return GlyphAssembly::default();
        };
        let Some(cached) = self.cached_face(cand.slot_idx) else {
            return GlyphAssembly::default();
        };
        extract_assembly_horizontal(cached.face(), c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font_metrics::FallbackFontMetrics;
    use typst_core::compiler::layout::FontMetrics;
    use typst_core::entities::layout_types::{Pt, TextStyle};

    /// **P891** — `FallbackFontMetrics::math_kern` deve ler a tabela MATH
    /// real da face que cobre `c` (via `resolve_primary_with_math_fallback`
    /// e `covering`), não devolver sempre o default do trait (kern zero
    /// incondicional — o bug confirmado em `typst-passo-891-relatorio.md`
    /// para `i^2`, onde a base `𝑖` nunca aproximava o expoente).
    ///
    /// Usa a fonte `NewCMMath` real embutida via `typst_assets::fonts()`
    /// (a mesma usada em produção pela cadeia `DEFAULT_FALLBACK_FONTS_MATH`)
    /// — localizada por cobertura (tem tabela MATH + kern não-trivial para
    /// `𝐷`, U+1D437), não por nome (as 3 variantes embutidas Regular/Bold/
    /// Book não expõem nome PostScript decodificável nas plataformas que
    /// `ttf_parser` lê por omissão). O valor esperado é calculado
    /// directamente via `ttf_parser` no próprio teste — não hardcoded —
    /// para não ficar frágil a uma actualização do asset.
    #[test]
    fn p891_fallback_font_metrics_math_kern_le_tabela_math_real() {
        use std::num::NonZeroU16;
        use typst_core::contracts::world::World;
        use typst_core::entities::file_id::FileId;
        use typst_core::entities::font_book::{
            Coverage, FontBook, FontFlags, FontInfo, FontStretch, FontStyle, FontVariant,
            FontWeight,
        };
        use typst_core::entities::source::Source;
        use typst_core::entities::world_types::{
            Bytes, Datetime, FileError, FileResult, Font, Library,
        };

        let c = '\u{1D437}'; // 𝐷 — D itálico matemático (mesma classe de 𝑖).

        let math_font_data = typst_assets::fonts()
            .find(|data| {
                let Ok(face) = ttf_parser::Face::parse(data, 0) else {
                    return false;
                };
                let Some(gid) = face.glyph_index(c) else {
                    return false;
                };
                let Some(math) = face.tables().math else {
                    return false;
                };
                let Some(gi) = math.glyph_info else {
                    return false;
                };
                let Some(kerns) = gi.kern_infos else {
                    return false;
                };
                let Some(rec) = kerns.get(gid) else {
                    return false;
                };
                rec.bottom_right
                    .as_ref()
                    .and_then(|k| k.kern(k.count()))
                    .is_some_and(|v| v.value != 0)
            })
            .expect(
                "fonte embutida NewCMMath com kern não-zero para U+1D437 tem de existir",
            );

        // Ground truth via ttf_parser directo, independente da implementação
        // sob teste.
        let expected_bottom_right = {
            let face = ttf_parser::Face::parse(math_font_data, 0).unwrap();
            let gid = face.glyph_index(c).unwrap();
            let rec = face
                .tables()
                .math
                .unwrap()
                .glyph_info
                .unwrap()
                .kern_infos
                .unwrap()
                .get(gid)
                .unwrap();
            rec.bottom_right
                .as_ref()
                .and_then(|k| k.kern(k.count()))
                .map(|v| v.value as f64)
                .unwrap()
        };
        assert_ne!(expected_bottom_right, 0.0);

        struct StubWorld {
            library: Library,
            book: FontBook,
            fonts: Vec<Option<Font>>,
        }
        impl World for StubWorld {
            fn library(&self) -> &Library {
                &self.library
            }
            fn book(&self) -> &FontBook {
                &self.book
            }
            fn main(&self) -> FileId {
                FileId::from_raw(NonZeroU16::new(1).unwrap())
            }
            fn source(&self, _: FileId) -> FileResult<Source> {
                Err(FileError::NotFound(Default::default()))
            }
            fn file(&self, _: FileId) -> FileResult<Bytes> {
                Err(FileError::NotFound(Default::default()))
            }
            fn font(&self, idx: usize) -> Option<Font> {
                self.fonts.get(idx).cloned().flatten()
            }
            fn today(
                &self,
                _: Option<typst_core::entities::duration::Duration>,
            ) -> Option<Datetime> {
                None
            }
            fn candidates_for_char(&self, _: char) -> Vec<usize> {
                vec![]
            }
        }

        let mut book = FontBook::new();
        book.push(FontInfo {
            family: "New Computer Modern Math".into(),
            variant: FontVariant {
                style: FontStyle::Normal,
                weight: FontWeight::REGULAR,
                stretch: FontStretch::NORMAL,
            },
            flags: FontFlags::default(),
            coverage: Coverage::default(),
        });
        let world = StubWorld {
            library: Library::new(),
            book,
            fonts: vec![Some(Font::from_data(math_font_data.to_vec()))],
        };

        let metrics = FallbackFontMetrics::new(&world);
        let style = TextStyle {
            math: true, // engata DEFAULT_FALLBACK_FONTS_MATH (P890).
            ..TextStyle::default()
        };

        let kern = metrics.math_kern(c, &style);
        assert_eq!(
            kern.bottom_right.records.last().map(|r| r.kern_value),
            Some(expected_bottom_right),
            "bottom_right kern de 'D' deve bater com a tabela MATH real da fonte"
        );
    }

    /// **P912/P917** — `FallbackFontMetrics::vertical_glyph_variants` deve
    /// ler a tabela MATH real da face que cobre `c` (mesmo mecanismo de
    /// `math_kern`, P891) — gap de cobertura explicitamente pedido pelo L0
    /// de P912 ("testes com métricas reais, não `FixedMetrics`") mas nunca
    /// entregue: confirmado ausente durante o diagnóstico de P917 (só um
    /// teste de fonte real existia em todo o crate, `p891_...math_kern...`
    /// acima). Sem este teste, o desvio `advance` (eixo de esticamento) vs
    /// `hor_advance` (avanço nativo) encontrado por P917 teria continuado
    /// indetectável pela suíte automática — só foi encontrado por
    /// instrumentação manual (`eprintln!`, revertida). Ground truth
    /// calculado directamente via `ttf_parser` no próprio teste, não
    /// hardcoded (mesma disciplina de P891).
    #[test]
    fn p912_fallback_font_metrics_vertical_glyph_variants_le_tabela_math_real() {
        use std::num::NonZeroU16;
        use typst_core::contracts::world::World;
        use typst_core::entities::file_id::FileId;
        use typst_core::entities::font_book::{
            Coverage, FontBook, FontFlags, FontInfo, FontStretch, FontStyle, FontVariant,
            FontWeight,
        };
        use typst_core::entities::source::Source;
        use typst_core::entities::world_types::{
            Bytes, Datetime, FileError, FileResult, Font, Library,
        };

        let c = '(';

        let math_font_data = typst_assets::fonts()
            .find(|data| {
                let Ok(face) = ttf_parser::Face::parse(data, 0) else {
                    return false;
                };
                let Some(gid) = face.glyph_index(c) else {
                    return false;
                };
                let Some(math) = face.tables().math else {
                    return false;
                };
                let Some(variants) = math.variants else {
                    return false;
                };
                variants
                    .vertical_constructions
                    .get(gid)
                    .is_some_and(|c| !c.variants.is_empty())
            })
            .expect("fonte embutida com variantes verticais de '(' tem de existir");

        // Ground truth via ttf_parser directo, independente da implementação
        // sob teste — inclui `hor_advance` (hmtx), o campo que P917 provou
        // estar a ser confundido com `advance` (eixo de esticamento).
        let face = ttf_parser::Face::parse(math_font_data, 0).unwrap();
        let gid = face.glyph_index(c).unwrap();
        let construction = face
            .tables()
            .math
            .unwrap()
            .variants
            .unwrap()
            .vertical_constructions
            .get(gid)
            .unwrap();
        let expected: Vec<(u16, f64, f64)> = construction
            .variants
            .into_iter()
            .map(|v| {
                let hor = face.glyph_hor_advance(v.variant_glyph).unwrap_or(0) as f64;
                (v.variant_glyph.0, v.advance_measurement as f64, hor)
            })
            .collect();
        assert!(!expected.is_empty());
        // P917 — a fixture só serve de prova da distinção advance/hor_advance
        // se pelo menos uma variante divergir claramente entre os dois eixos.
        assert!(
            expected
                .iter()
                .any(|(_, adv, hor)| (adv - hor).abs() > adv * 0.1),
            "fixture não prova a distinção P917: precisa de pelo menos uma variante onde \
             advance e hor_advance divirjam claramente; expected={:?}",
            expected
        );

        struct StubWorld {
            library: Library,
            book: FontBook,
            fonts: Vec<Option<Font>>,
        }
        impl World for StubWorld {
            fn library(&self) -> &Library {
                &self.library
            }
            fn book(&self) -> &FontBook {
                &self.book
            }
            fn main(&self) -> FileId {
                FileId::from_raw(NonZeroU16::new(1).unwrap())
            }
            fn source(&self, _: FileId) -> FileResult<Source> {
                Err(FileError::NotFound(Default::default()))
            }
            fn file(&self, _: FileId) -> FileResult<Bytes> {
                Err(FileError::NotFound(Default::default()))
            }
            fn font(&self, idx: usize) -> Option<Font> {
                self.fonts.get(idx).cloned().flatten()
            }
            fn today(
                &self,
                _: Option<typst_core::entities::duration::Duration>,
            ) -> Option<Datetime> {
                None
            }
            fn candidates_for_char(&self, _: char) -> Vec<usize> {
                vec![]
            }
        }

        let mut book = FontBook::new();
        book.push(FontInfo {
            family: "New Computer Modern Math".into(),
            variant: FontVariant {
                style: FontStyle::Normal,
                weight: FontWeight::REGULAR,
                stretch: FontStretch::NORMAL,
            },
            flags: FontFlags::default(),
            coverage: Coverage::default(),
        });
        let world = StubWorld {
            library: Library::new(),
            book,
            fonts: vec![Some(Font::from_data(math_font_data.to_vec()))],
        };

        let metrics = FallbackFontMetrics::new(&world);
        let style = TextStyle {
            math: true, // engata DEFAULT_FALLBACK_FONTS_MATH (P890).
            ..TextStyle::default()
        };

        let variants = metrics.vertical_glyph_variants(c, &style);
        let actual: Vec<(u16, f64, f64)> = variants
            .variants
            .iter()
            .map(|v| (v.glyph_id, v.advance, v.hor_advance))
            .collect();
        assert_eq!(
            actual, expected,
            "variantes verticais de '(' devem bater byte-a-byte com a tabela MATH real \
             (glyph_id, advance E hor_advance)"
        );
    }

    /// **P913/P917** — mesma disciplina do teste acima
    /// (`p912_..._vertical_glyph_variants_...`), para
    /// `vertical_glyph_assembly`: gap de cobertura de fonte real nunca
    /// fechado para o mecanismo de montagem por partes, confirmado ausente
    /// durante P917. Prova que `hor_advance` de cada `GlyphPart` (usado
    /// para `x_advance`/largura em `layout_assembly`, P917) bate com o
    /// avanço nativo real do glifo da peça, não com `full_advance` (eixo de
    /// empilhamento).
    #[test]
    fn p913_fallback_font_metrics_vertical_glyph_assembly_le_tabela_math_real() {
        use std::num::NonZeroU16;
        use typst_core::contracts::world::World;
        use typst_core::entities::file_id::FileId;
        use typst_core::entities::font_book::{
            Coverage, FontBook, FontFlags, FontInfo, FontStretch, FontStyle, FontVariant,
            FontWeight,
        };
        use typst_core::entities::source::Source;
        use typst_core::entities::world_types::{
            Bytes, Datetime, FileError, FileResult, Font, Library,
        };

        let c = '(';

        let math_font_data = typst_assets::fonts()
            .find(|data| {
                let Ok(face) = ttf_parser::Face::parse(data, 0) else {
                    return false;
                };
                let Some(gid) = face.glyph_index(c) else {
                    return false;
                };
                let Some(math) = face.tables().math else {
                    return false;
                };
                let Some(variants) = math.variants else {
                    return false;
                };
                variants
                    .vertical_constructions
                    .get(gid)
                    .and_then(|c| c.assembly)
                    .is_some_and(|a| !a.parts.is_empty())
            })
            .expect("fonte embutida com assembly vertical de '(' tem de existir");

        let face = ttf_parser::Face::parse(math_font_data, 0).unwrap();
        let gid = face.glyph_index(c).unwrap();
        let ttf_assembly = face
            .tables()
            .math
            .unwrap()
            .variants
            .unwrap()
            .vertical_constructions
            .get(gid)
            .unwrap()
            .assembly
            .unwrap();
        let expected: Vec<(u16, u16, u16, u16, bool, f64)> = ttf_assembly
            .parts
            .into_iter()
            .map(|p| {
                let hor = face.glyph_hor_advance(p.glyph_id).unwrap_or(0) as f64;
                (
                    p.glyph_id.0,
                    p.start_connector_length,
                    p.end_connector_length,
                    p.full_advance,
                    p.part_flags.extender(),
                    hor,
                )
            })
            .collect();
        assert!(!expected.is_empty());
        assert!(
            expected
                .iter()
                .any(|(_, _, _, full, _, hor)| (*full as f64 - hor).abs() > 1.0),
            "fixture não prova a distinção P917 para assembly: precisa de pelo menos uma peça \
             onde full_advance e hor_advance divirjam; expected={:?}",
            expected
        );

        struct StubWorld {
            library: Library,
            book: FontBook,
            fonts: Vec<Option<Font>>,
        }
        impl World for StubWorld {
            fn library(&self) -> &Library {
                &self.library
            }
            fn book(&self) -> &FontBook {
                &self.book
            }
            fn main(&self) -> FileId {
                FileId::from_raw(NonZeroU16::new(1).unwrap())
            }
            fn source(&self, _: FileId) -> FileResult<Source> {
                Err(FileError::NotFound(Default::default()))
            }
            fn file(&self, _: FileId) -> FileResult<Bytes> {
                Err(FileError::NotFound(Default::default()))
            }
            fn font(&self, idx: usize) -> Option<Font> {
                self.fonts.get(idx).cloned().flatten()
            }
            fn today(
                &self,
                _: Option<typst_core::entities::duration::Duration>,
            ) -> Option<Datetime> {
                None
            }
            fn candidates_for_char(&self, _: char) -> Vec<usize> {
                vec![]
            }
        }

        let mut book = FontBook::new();
        book.push(FontInfo {
            family: "New Computer Modern Math".into(),
            variant: FontVariant {
                style: FontStyle::Normal,
                weight: FontWeight::REGULAR,
                stretch: FontStretch::NORMAL,
            },
            flags: FontFlags::default(),
            coverage: Coverage::default(),
        });
        let world = StubWorld {
            library: Library::new(),
            book,
            fonts: vec![Some(Font::from_data(math_font_data.to_vec()))],
        };

        let metrics = FallbackFontMetrics::new(&world);
        let style = TextStyle { math: true, ..TextStyle::default() };

        let assembly = metrics.vertical_glyph_assembly(c, &style);
        let actual: Vec<(u16, u16, u16, u16, bool, f64)> = assembly
            .parts
            .iter()
            .map(|p| {
                (
                    p.glyph_id,
                    p.start_connector,
                    p.end_connector,
                    p.full_advance,
                    p.is_extender,
                    p.hor_advance,
                )
            })
            .collect();
        assert_eq!(
            actual, expected,
            "peças do assembly vertical de '(' devem bater byte-a-byte com a tabela MATH real"
        );
    }

    /// **P914/P917** — `FallbackFontMetrics::math_constants` deve ler as
    /// constantes reais da tabela MATH (usadas por `compute_script_shifts`/
    /// `attach.rs` — `superscript_shift_up`, `subscript_shift_down`, etc.)
    /// — gap de cobertura de fonte real nunca fechado para este método,
    /// confirmado ausente durante P917 (nenhum teste, em todo o crate,
    /// chamava `math_constants()` numa face real antes deste). P916 já
    /// tinha revisto `attach.rs` cepticamente sem achados (lógica correcta
    /// para o que `StubHorizontalMetrics` consegue exercitar) — este teste
    /// fecha a lacuna que essa revisão não cobria: se os valores chegam
    /// certos a partir da fonte real, não só se a fórmula está certa dado
    /// um valor sintético qualquer.
    #[test]
    fn p914_fallback_font_metrics_math_constants_le_tabela_math_real() {
        use std::num::NonZeroU16;
        use typst_core::contracts::world::World;
        use typst_core::entities::file_id::FileId;
        use typst_core::entities::font_book::{
            Coverage, FontBook, FontFlags, FontInfo, FontStretch, FontStyle, FontVariant,
            FontWeight,
        };
        use typst_core::entities::source::Source;
        use typst_core::entities::world_types::{
            Bytes, Datetime, FileError, FileResult, Font, Library,
        };

        let math_font_data = typst_assets::fonts()
            .find(|data| {
                let Ok(face) = ttf_parser::Face::parse(data, 0) else {
                    return false;
                };
                face.tables().math.and_then(|m| m.constants).is_some()
            })
            .expect("fonte embutida com tabela MATH constants tem de existir");

        let face = ttf_parser::Face::parse(math_font_data, 0).unwrap();
        let ttf_constants = face.tables().math.unwrap().constants.unwrap();
        let expected_sup_shift_up = ttf_constants.superscript_shift_up().value as f64;
        let expected_sup_shift_up_cramped =
            ttf_constants.superscript_shift_up_cramped().value as f64;
        let expected_sub_shift_down = ttf_constants.subscript_shift_down().value as f64;
        let expected_axis_height = ttf_constants.axis_height().value as f64;
        assert_ne!(expected_sup_shift_up, 0.0);
        assert_ne!(expected_sub_shift_down, 0.0);

        struct StubWorld {
            library: Library,
            book: FontBook,
            fonts: Vec<Option<Font>>,
        }
        impl World for StubWorld {
            fn library(&self) -> &Library {
                &self.library
            }
            fn book(&self) -> &FontBook {
                &self.book
            }
            fn main(&self) -> FileId {
                FileId::from_raw(NonZeroU16::new(1).unwrap())
            }
            fn source(&self, _: FileId) -> FileResult<Source> {
                Err(FileError::NotFound(Default::default()))
            }
            fn file(&self, _: FileId) -> FileResult<Bytes> {
                Err(FileError::NotFound(Default::default()))
            }
            fn font(&self, idx: usize) -> Option<Font> {
                self.fonts.get(idx).cloned().flatten()
            }
            fn today(
                &self,
                _: Option<typst_core::entities::duration::Duration>,
            ) -> Option<Datetime> {
                None
            }
            fn candidates_for_char(&self, _: char) -> Vec<usize> {
                vec![]
            }
        }

        let mut book = FontBook::new();
        book.push(FontInfo {
            family: "New Computer Modern Math".into(),
            variant: FontVariant {
                style: FontStyle::Normal,
                weight: FontWeight::REGULAR,
                stretch: FontStretch::NORMAL,
            },
            flags: FontFlags::default(),
            coverage: Coverage::default(),
        });
        let world = StubWorld {
            library: Library::new(),
            book,
            fonts: vec![Some(Font::from_data(math_font_data.to_vec()))],
        };

        let metrics = FallbackFontMetrics::new(&world);
        let style = TextStyle { math: true, ..TextStyle::default() };
        let variant = text_style_to_font_variant(&style);
        let primary = metrics.resolve_primary_with_math_fallback(&style, &variant);
        let cand = metrics
            .covering('(', &primary, &variant)
            .expect("covering deve resolver a face MATH para '(' em contexto matemático");
        let cached = metrics
            .cached_face(cand.slot_idx)
            .expect("face resolvida deve estar em cache");
        let constants = cached.face().tables().math.unwrap().constants;
        assert!(
            constants.is_some(),
            "face resolvida por covering() deve ter tabela MATH constants"
        );

        // Chama o método sob teste via o mesmo mecanismo que `attach.rs`
        // usa (`self.metrics.math_constants(style)` em `MathLayouter::new`,
        // P893 — sem `char`, só `style`).
        let actual = metrics.math_constants(&style);
        assert_eq!(
            actual.superscript_shift_up, expected_sup_shift_up,
            "superscript_shift_up deve bater com a tabela MATH real"
        );
        // **P915** — mesmo teste, campo novo: fecha o gap de cobertura de
        // fonte real para superscript_shift_up_cramped, confirmado ausente
        // durante o diagnóstico de P915 (nenhum teste, em todo o crate,
        // lia este campo específico antes deste).
        assert_eq!(
            actual.superscript_shift_up_cramped, expected_sup_shift_up_cramped,
            "superscript_shift_up_cramped deve bater com a tabela MATH real"
        );
        assert_eq!(
            actual.subscript_shift_down, expected_sub_shift_down,
            "subscript_shift_down deve bater com a tabela MATH real"
        );
        assert_eq!(
            actual.axis_height, expected_axis_height,
            "axis_height deve bater com a tabela MATH real"
        );
    }

    #[test]
    fn p548_kerning_aplicado_em_dejavu_sans() {
        use crate::world::SystemWorld;
        use typst_core::contracts::world::World;

        let dir = std::env::temp_dir().join(format!(
            "typst-fontmetrics-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.typ"), "text").unwrap();
        let Ok(world) = SystemWorld::new(&dir, "main.typ").map(|w| w.with_system_fonts())
        else {
            return;
        };
        if world.book().is_empty() {
            return;
        }

        let metrics = FallbackFontMetrics::new(&world);
        let style = TextStyle {
            font: Some(typst_core::entities::font_list::FontList::single(
                ecow::EcoString::from("DejaVu Sans"),
            )),
            size: Pt(12.0),
            ..TextStyle::default()
        };

        let text = metrics.advance("Texto", Pt(12.0), &style);
        let t = metrics.advance("T", Pt(12.0), &style);
        let exto = metrics.advance("exto", Pt(12.0), &style);
        assert!(
            text.val() < t.val() + exto.val(),
            "kerning deve reduzir a largura de 'Texto'"
        );
    }

    #[test]
    fn p591_advance_shaped_arabico_reduz_largura() {
        use crate::world::SystemWorld;
        use typst_core::contracts::world::World;

        let dir = std::env::temp_dir().join(format!(
            "typst-fontmetrics-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.typ"), "text").unwrap();
        let Ok(world) = SystemWorld::new(&dir, "main.typ").map(|w| w.with_system_fonts())
        else {
            return;
        };
        if world.book().is_empty() {
            return;
        }

        let metrics = FallbackFontMetrics::new(&world);
        let style = TextStyle {
            font: Some(typst_core::entities::font_list::FontList::single(
                ecow::EcoString::from("DejaVu Sans"),
            )),
            size: Pt(40.0),
            lang: Some("ar".parse().unwrap()),
            dir: Some(typst_core::entities::dir::Dir::RTL),
            ..TextStyle::default()
        };

        // Para palavras árabes, a largura com shaping deve ser menor que a
        // soma das letras isoladas.
        let plain = metrics.advance("الكتاب", Pt(40.0), &style);
        let shaped = metrics.advance_shaped("الكتاب", Pt(40.0), &style);
        assert!(shaped.is_some(), "advance_shaped deve retornar Some para arabe");
        assert!(
            shaped.unwrap().val() < plain.val() - 10.0,
            "shaped width de 'الكتاب' deve ser significativamente menor que non-shaped; plain={:.4}, shaped={:.4}",
            plain.val(),
            shaped.unwrap().val()
        );

        // Dígitos latinos não precisam de shaping.
        let digits_plain = metrics.advance("42", Pt(40.0), &style);
        let digits_shaped = metrics.advance_shaped("42", Pt(40.0), &style);
        assert!(
            digits_shaped.is_none()
                || (digits_shaped.unwrap().val() - digits_plain.val()).abs() < 0.1,
            "'42' nao deve sofrer shaping contextual"
        );
    }

    // P772o — `advance()` deve aplicar as coordenadas de eixo (wght) à face
    // antes de medir, não só à chave de cache (P659). Sem a correcção,
    // `advance("W", ..., weight: 800)` devolvia sempre o valor da instância
    // por omissão (wght=400) da fonte variável — causa confirmada do colapso
    // de espaço entre palavras em peso alto (P772m/P772o).
    #[test]
    fn p772o_advance_aplica_variacao_wght_em_fonte_variavel() {
        use crate::world::SystemWorld;

        let dir = std::env::temp_dir().join(format!(
            "typst-fontmetrics-test-p772o-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.typ"), "text").unwrap();
        let font_dir = std::path::PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fixtures/fonts"
        ));
        let Ok(world) = SystemWorld::new(&dir, "main.typ")
            .map(|w| w.with_fonts_and_system(&[font_dir]))
        else {
            return;
        };

        let metrics = FallbackFontMetrics::new(&world);
        let style_400 = TextStyle {
            font: Some(typst_core::entities::font_list::FontList::single(
                ecow::EcoString::from("Ubuntu Sans"),
            )),
            size: Pt(11.0),
            weight: Some(400),
            ..TextStyle::default()
        };

        let mut style_800 = style_400.clone();
        style_800.weight = Some(800);

        let adv_400 = metrics.advance("Weight", Pt(11.0), &style_400);
        let adv_800 = metrics.advance("Weight", Pt(11.0), &style_800);

        // Medido (P772o, via fontTools.varLib.instancer): a soma dos avanços
        // de "Weight" cresce de 3258 para 3448 unidades (upem 1000) entre
        // wght=400 e wght=800 — ~2.09pt a mais em 11pt. Sem a correcção,
        // os dois valores eram idênticos (sempre a instância por omissão).
        assert!(
            adv_800.val() > adv_400.val() + 1.5,
            "advance('Weight', wght=800) deve ser visivelmente maior que \
             wght=400 (fonte variável Ubuntu Sans alarga com o peso); \
             400={:.3}pt 800={:.3}pt",
            adv_400.val(),
            adv_800.val()
        );
    }
}

#[cfg(test)]
mod remaining_underline_tests {
    use super::*;
    use std::num::NonZeroU16;
    use typst_core::{
        contracts::world::World,
        entities::{
            duration::Duration,
            file_id::FileId,
            font_book::FontBook,
            font_list::FontList,
            source::Source,
            world_types::{Bytes, Datetime, FileError, FileResult, Font, Library},
        },
    };
    struct FontWorld {
        library: Library,
        book: FontBook,
        fonts: Vec<Font>,
    }
    impl World for FontWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            FileId::from_raw(NonZeroU16::new(1).unwrap())
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Err(FileError::NotFound(Default::default()))
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, index: usize) -> Option<Font> {
            self.fonts.get(index).cloned()
        }
        fn today(&self, _: Option<Duration>) -> Option<Datetime> {
            None
        }
        fn candidates_for_char(&self, _: char) -> Vec<usize> {
            (0..self.fonts.len()).collect()
        }
    }
    #[test]
    fn r3_geometry_fallback_selectors_have_no_scalar_advance() {
        let data = include_bytes!("../../fixtures/fonts/NewCMMath-Book.otf");
        let mut book = FontBook::new();
        book.push(crate::fonts::font_info_from_bytes(data, 0).unwrap());
        let world = FontWorld {
            library: Library::new(),
            book,
            fonts: vec![Font::from_data(data.to_vec())],
        };
        let metrics = FallbackFontMetrics::new(&world);
        let size = Pt(12.0);
        let style = TextStyle {
            math: true,
            font: Some(FontList::single("New Computer Modern Math".into())),
            ..TextStyle::regular(size)
        };
        let base = metrics.advance("𝑥", size, &style);
        for selector in ['\u{fe00}', '\u{fe0f}', '\u{e0100}', '\u{e01ef}'] {
            assert_eq!(metrics.advance(&format!("𝑥{selector}"), size, &style), base);
            assert_eq!(metrics.advance(&selector.to_string(), size, &style), Pt(0.0));
        }
    }

    #[test]
    fn remaining_underline_resolved_family_and_empty_text_use_the_injected_actual_face() {
        let faces = [
            include_bytes!("../../fixtures/fonts/DejaVuSans.ttf").as_slice(),
            include_bytes!("../../fixtures/fonts/NimbusSans-Regular.otf").as_slice(),
        ];
        let mut book = FontBook::new();
        for data in faces {
            book.push(
                crate::fonts::font_info_from_bytes(data, 0)
                    .expect("portable font metadata"),
            );
        }
        let world = FontWorld {
            library: Library::new(),
            book,
            fonts: faces.into_iter().map(|data| Font::from_data(data.to_vec())).collect(),
        };
        let provider = FallbackFontMetrics::new(&world);
        for (data, family) in faces.into_iter().zip(["DejaVu Sans", "Nimbus Sans"]) {
            let face = ttf_parser::Face::parse(data, 0).expect("declared actual font");
            let table = face.underline_metrics().expect("actual table");
            let upem = f64::from(face.units_per_em());
            let style = TextStyle {
                font: Some(FontList::single(family.into())),
                size: Pt(99.0),
                ..TextStyle::default()
            };
            for size in [11.0, 17.0] {
                for text in ["LEFT RIGHT", ""] {
                    let (offset, thickness) =
                        provider.underline_metrics(text, Pt(size), &style);
                    assert!(
                        (offset.0 - (-f64::from(table.position) * size / upem)).abs()
                            < 1e-8
                    );
                    assert!(
                        (thickness.0 - (f64::from(table.thickness) * size / upem)).abs()
                            < 1e-8
                    );
                }
            }
        }
    }
    #[test]
    fn r8_superscript_resolves_actual_text_family_and_borrowed_provider() {
        let faces = [
            include_bytes!("../../fixtures/fonts/DejaVuSans.ttf").as_slice(),
            include_bytes!("../../fixtures/fonts/NimbusSans-Regular.otf").as_slice(),
        ];
        let mut book = FontBook::new();
        for data in faces {
            book.push(crate::fonts::font_info_from_bytes(data, 0).unwrap());
        }
        let world = FontWorld {
            library: Library::new(),
            book,
            fonts: faces.into_iter().map(|data| Font::from_data(data.to_vec())).collect(),
        };
        let metrics = FallbackFontMetrics::new(&world);
        let borrowed: &dyn FontMetrics = &metrics;
        for (bytes, family) in faces.into_iter().zip(["DejaVu Sans", "Nimbus Sans"]) {
            let style = TextStyle {
                font: Some(FontList::single(family.into())),
                ..TextStyle::default()
            };
            let face = Face::parse(bytes, 0).unwrap();
            for size in [11.0, 17.0] {
                for text in ["12", "12Z", ""] {
                    assert_eq!(
                        borrowed.text_superscript_metrics(text, Pt(size), &style),
                        super::super::basic::superscript_in_face(&face, text, Pt(size))
                    );
                }
            }
        }
    }
    #[test]
    fn r10_resolved_superscript_runs_keep_actual_faces_and_outer_size() {
        let data = [
            include_bytes!("../../fixtures/fonts/NimbusSans-Regular.otf").as_slice(),
            include_bytes!("../../fixtures/fonts/DejaVuSans.ttf").as_slice(),
        ];
        let mut book = FontBook::new();
        for bytes in data {
            book.push(crate::fonts::font_info_from_bytes(bytes, 0).unwrap());
        }
        let world = FontWorld {
            library: Library::new(),
            book,
            fonts: data.into_iter().map(|d| Font::from_data(d.to_vec())).collect(),
        };
        let provider = FallbackFontMetrics::new(&world);
        let style = TextStyle {
            font: FontList::new(vec![
                typst_core::entities::font_list::FontFamily::new("Nimbus Sans".into()),
                typst_core::entities::font_list::FontFamily::new("DejaVu Sans".into()),
            ]),
            superscript: true,
            ..TextStyle::default()
        };
        let face = Face::parse(data[0], 0).unwrap();
        let expected =
            f64::from(face.glyph_hor_advance(face.glyph_index(' ').unwrap()).unwrap())
                / f64::from(face.units_per_em())
                * 11.0;
        assert!(
            (provider.advance(" ", Pt(11.0), &style).0 - expected).abs() < 1e-10,
            "text separator follows the declared face, not an incidental MATH table"
        );
        for size in [11.0, 17.0] {
            let runs = provider.text_superscript_runs("123☃", Pt(size), &style);
            assert_eq!(
                runs.len(),
                2,
                "a broad fallback must not steal the declared face's numeric prefix"
            );
            assert_eq!(runs[0].0, 0..3);
            assert_eq!(runs[1].0, 3..6);
            for (i, range) in [0..3, 3..6].iter().enumerate() {
                let face = Face::parse(data[i], 0).unwrap();
                let m = face.superscript_metrics().unwrap();
                let scale = size / f64::from(face.units_per_em());
                assert_eq!(runs[i].0, *range);
                assert!((runs[i].1.size.0 - f64::from(m.y_size) * scale).abs() < 1e-10);
                assert!(
                    (runs[i].1.baseline_offset.resolve_pt(runs[i].1.size.0)
                        + f64::from(m.y_offset) * scale)
                        .abs()
                        < 1e-10
                );
                assert_eq!(runs[i].1.superscript_native, Some(false));
            }
        }
    }
    #[test]
    fn readiness_optical_fallback_real_families_sizes_and_variable_weight() {
        let faces = [
            include_bytes!("../../fixtures/fonts/DejaVuSans.ttf").as_slice(),
            include_bytes!("../../fixtures/fonts/NimbusSans-Regular.otf").as_slice(),
            include_bytes!("../../fixtures/fonts/UbuntuSans-Variable.ttf").as_slice(),
        ];
        let families = ["DejaVu Sans", "Nimbus Sans", "Ubuntu Sans"];
        let mut book = FontBook::new();
        for data in faces {
            book.push(crate::fonts::font_info_from_bytes(data, 0).unwrap());
        }
        let world = FontWorld {
            library: Library::new(),
            book,
            fonts: faces.into_iter().map(|data| Font::from_data(data.to_vec())).collect(),
        };
        let provider = FallbackFontMetrics::new(&world);
        for (data, family) in faces.into_iter().zip(families) {
            for weight in [400, 700] {
                for size in [11.0, 17.0] {
                    let style = TextStyle {
                        font: Some(FontList::single(family.into())),
                        weight: Some(weight),
                        ..TextStyle::regular(Pt(99.0))
                    };
                    let mut face = ttf_parser::Face::parse(data, 0).unwrap();
                    for axis in
                        crate::font_variant::axis_variations_for_text_style(&style)
                    {
                        face.set_variation(axis.tag, axis.value);
                    }
                    let gid = face.glyph_index('.').unwrap();
                    let expected = f64::from(face.glyph_hor_advance(gid).unwrap()) * size
                        / f64::from(face.units_per_em())
                        * 0.8;
                    let (actual, count) = provider
                        .text_trailing_overhang("A.", Pt(size), &style, &[('.', 0.8)])
                        .expect("resolved actual face");
                    assert!(
                        (actual.0 - expected).abs() < 1e-8,
                        "{family} {size} {weight}: {actual:?} vs {expected}"
                    );
                    assert_eq!(count, 2);
                    assert!(provider
                        .text_trailing_overhang("א.", Pt(size), &style, &[('.', 0.8)])
                        .is_none());
                    assert!(provider
                        .text_trailing_overhang("A.\nB.", Pt(size), &style, &[('.', 0.8)])
                        .is_none());
                    assert_eq!(
                        provider.glyph_overhang(
                            &Font::from_data(data.to_vec()),
                            gid.0,
                            Pt(3.0),
                            &[('.', 0.8)]
                        ),
                        Some(Pt(3.0 * 0.8))
                    );
                }
            }
        }
    }
    #[test]
    fn line_edges_follow_the_faces_that_draw_the_text() {
        let mut book = FontBook::new();
        let mut fonts = Vec::new();
        for data in [
            include_bytes!("../../fixtures/fonts/NimbusSans-Regular.otf").as_slice(),
            include_bytes!("../../fixtures/fonts/DejaVuSans.ttf").as_slice(),
        ] {
            book.push(crate::fonts::font_info_from_bytes(data, 0).unwrap());
            fonts.push(Font::from_data(data.to_vec()));
        }
        let primary = book.infos()[0].family.clone();
        let world = FontWorld { library: Library::new(), book, fonts };
        let provider = FallbackFontMetrics::new(&world);
        let style = TextStyle {
            font: Some(typst_core::entities::font_list::FontList::single(
                primary.as_str().into(),
            )),
            ..TextStyle::regular(Pt(10.0))
        };
        let cap = |index: usize| {
            let face = ttf_parser::Face::parse(world.fonts[index].as_slice(), 0).unwrap();
            let upem = f64::from(face.units_per_em());
            edge_offset_pt(&face, upem, Pt(10.0), None, true).0
        };
        let top = |text: &str| provider.text_edges_for(text, Pt(10.0), &style).0 .0;
        assert!((cap(1) - cap(0)).abs() > 1e-3);
        assert!((top("A") - cap(0)).abs() < 1e-8);
        assert!((top("\u{2603}") - cap(1)).abs() < 1e-8);
        assert!((top("A \u{2603}") - cap(0).max(cap(1))).abs() < 1e-8);
        assert!((top(" ") - cap(0)).abs() < 1e-8);
    }

    #[test]
    fn readiness_optical_default_face_is_resolved_and_unsupported_dirs_decline() {
        let data = include_bytes!("../../fixtures/fonts/DejaVuSans.ttf");
        let face = ttf_parser::Face::parse(data, 0).unwrap();
        let mut book = FontBook::new();
        book.push(crate::fonts::font_info_from_bytes(data, 0).unwrap());
        let world = FontWorld {
            library: Library::new(),
            book,
            fonts: vec![Font::from_data(data.to_vec())],
        };
        let provider = FallbackFontMetrics::new(&world);
        let mut style = TextStyle::regular(Pt(99.0));
        let gid = face.glyph_index('.').unwrap();
        let expected = f64::from(face.glyph_hor_advance(gid).unwrap()) * 11.0
            / f64::from(face.units_per_em())
            * 0.8;
        let (amount, count) = provider
            .text_trailing_overhang("A.", Pt(11.0), &style, &[('.', 0.8)])
            .expect("existing default font chain, no authored family");
        assert!((amount.0 - expected).abs() < 1e-8);
        assert_eq!(count, 2);
        assert!(style.font.is_none(), "query preserves the authored style");
        for dir in [
            typst_core::entities::dir::Dir::RTL,
            typst_core::entities::dir::Dir::TTB,
            typst_core::entities::dir::Dir::BTT,
        ] {
            style.dir = Some(dir);
            assert!(provider
                .text_trailing_overhang("A.", Pt(11.0), &style, &[('.', 0.8)])
                .is_none());
        }
    }
}

#[cfg(test)]
mod paragraph_owner_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use typst_core::compiler::layout::paragraph_session::ParagraphSession;
    use typst_core::{
        contracts::world::World,
        entities::{
            duration::Duration,
            file_id::FileId,
            font_book::FontBook,
            font_list::FontList,
            source::Source,
            world_types::{Bytes, Datetime, FileError, FileResult, Font, Library},
        },
    };
    struct ReplacedWorld {
        library: Library,
        book: FontBook,
        original: Font,
        replacement: Font,
        replaced: AtomicBool,
    }
    impl World for ReplacedWorld {
        fn library(&self) -> &Library {
            &self.library
        }
        fn book(&self) -> &FontBook {
            &self.book
        }
        fn main(&self) -> FileId {
            FileId::from_raw(std::num::NonZeroU16::new(1).unwrap())
        }
        fn source(&self, _: FileId) -> FileResult<Source> {
            Err(FileError::NotFound(Default::default()))
        }
        fn file(&self, _: FileId) -> FileResult<Bytes> {
            Err(FileError::NotFound(Default::default()))
        }
        fn font(&self, index: usize) -> Option<Font> {
            (index == 0).then(|| {
                if self.replaced.load(Ordering::Relaxed) {
                    self.replacement.clone()
                } else {
                    self.original.clone()
                }
            })
        }
        fn today(&self, _: Option<Duration>) -> Option<Datetime> {
            None
        }
    }
    fn check_replacement(replacement: &[u8], different_metrics: bool) {
        let bytes = include_bytes!("../../fixtures/fonts/NimbusSans-Regular.otf");
        let mut book = FontBook::new();
        book.push(crate::fonts::font_info_from_bytes(bytes, 0).unwrap());
        let world = ReplacedWorld {
            library: Library::new(),
            book,
            original: Font::from_data(bytes.to_vec()),
            replacement: Font::from_data(replacement.to_vec()),
            replaced: AtomicBool::new(false),
        };
        let session = ParagraphSession::new();
        let metrics = FallbackFontMetrics::with_paragraph_session(&world, &session);
        let style = TextStyle {
            font: Some(FontList::single("Nimbus Sans".into())),
            ..TextStyle::regular(Pt(12.0))
        };
        let old = metrics.advance(" ", style.size, &style);
        assert!(
            metrics.paragraph_identity("words -", &style).is_some(),
            "stable owner must certify"
        );
        world.replaced.store(true, Ordering::Relaxed);
        let fresh = FallbackFontMetrics::with_paragraph_session(&world, &session);
        assert!(
            fresh.paragraph_identity("words -", &style).is_some(),
            "fresh replacement must certify"
        );
        let new = fresh.advance(" ", style.size, &style);
        if different_metrics {
            assert_ne!(old, new, "real fonts must discriminate cached metric ownership");
        } else {
            assert_eq!(old, new);
        }
        assert!(
            metrics.paragraph_identity("words -", &style).is_none(),
            "old parsed metrics certified a different current font owner"
        );
    }
    #[test]
    fn paragraph_identity_refuses_replaced_metric_owner() {
        check_replacement(include_bytes!("../../fixtures/fonts/DejaVuSans.ttf"), true);
    }
    #[test]
    fn paragraph_identity_refuses_distinct_owner_with_equal_bytes() {
        check_replacement(
            include_bytes!("../../fixtures/fonts/NimbusSans-Regular.otf"),
            false,
        );
    }
}

#[cfg(test)]
mod metric_epoch_tests {
    use super::*;
    use typst_core::contracts::world::World;
    #[test]
    fn reused_line_edges_skip_face_resolution_only_in_the_current_epoch() {
        use typst_core::entities::{
            font_list::FontList,
            layout_types::{Length, TextEdge},
        };

        let world = crate::world::SystemWorld::for_eval(".").with_fonts_and_system(&[]);
        let metrics = FallbackFontMetrics::new(&world);
        let style = TextStyle {
            font: Some(FontList::single("Libertinus Serif".into())),
            ..TextStyle::regular(Pt(11.0))
        };
        let size = style.size;
        let reference = metrics.text_edges(size, &style);
        assert!(metrics.physical_epoch().is_some());
        let clear_resolution = || {
            *metrics.primary_resolution.lock().unwrap() = None;
            *metrics.first_resolution.lock().unwrap() = None;
            metrics.cache.lock().unwrap().clear();
        };
        clear_resolution();
        assert_eq!(metrics.clone().text_edges(size, &style), reference);
        assert!(metrics.cache.lock().unwrap().is_empty(), "same edges resolved a face");

        let resized = Pt(13.0);
        let mut explicit = style.clone();
        explicit.top_edge = Some(TextEdge::Length(Length::pt(19.0)));
        let cold = FallbackFontMetrics::new(&world);
        assert_ne!(metrics.text_edges(resized, &style), reference);
        assert_eq!(metrics.text_edges(resized, &style), cold.text_edges(resized, &style),);
        assert_eq!(metrics.text_edges(size, &explicit).0, Pt(19.0));
        let mut alternate_style = style.clone();
        alternate_style.italic = true;
        assert_eq!(
            metrics.text_edges(size, &alternate_style),
            cold.text_edges(size, &alternate_style),
        );
        let _ = metrics.text_edges(size, &style);

        let _ = world.book();
        clear_resolution();
        assert!(metrics.physical_epoch().is_none());
        assert_eq!(metrics.text_edges(size, &style), cold.text_edges(size, &style));
        assert!(
            !metrics.cache.lock().unwrap().is_empty(),
            "revoked epoch replayed edges"
        );
    }

    #[test]
    fn metric_epoch_real_metrics_share_only_with_clones_and_revoke() {
        let world = crate::world::SystemWorld::for_eval(".").with_fonts_and_system(&[]);
        let m = FallbackFontMetrics::new(&world);
        let clone = m.clone();
        let other = FallbackFontMetrics::new(&world);
        let first = m.physical_epoch().expect("immutable real metrics should certify");
        assert!(first.same(&clone.physical_epoch().unwrap()));
        assert!(!first.same(&other.physical_epoch().unwrap()));
        let borrowed: &dyn FontMetrics = &m;
        assert!(
            first.same(&FontMetrics::physical_epoch(&borrowed).unwrap()),
            "borrowed adapter must forward epoch"
        );
        let style = TextStyle {
            font: Some(typst_core::entities::font_list::FontList::single(
                "Libertinus Serif".into(),
            )),
            ..TextStyle::regular(Pt(11.0))
        };
        assert_eq!(
            m.advance("Alpha", Pt(11.0), &style),
            clone.advance("Alpha", Pt(11.0), &style)
        );
        assert!(first.same(&m.physical_epoch().unwrap()));
        let _ = world.book();
        assert!(m.physical_epoch().is_none());
        assert!(clone.physical_epoch().is_none());
        let default_world =
            crate::world::SystemWorld::for_eval(".").with_fonts_and_system(&[]);
        let default_metrics = FallbackFontMetrics::new(&default_world);
        assert!(default_metrics.physical_epoch().is_some());
        let _ = default_metrics.advance("Alpha", Pt(11.0), &TextStyle::regular(Pt(11.0)));
        assert!(default_metrics.physical_epoch().is_some());
    }
}

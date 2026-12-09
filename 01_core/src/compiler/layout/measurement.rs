//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/measurement.md
//! @prompt-hash 24d8660d
//! @layer L1
//! @updated 2026-10-07

use crate::entities::{
    content::Content,
    geometry::ShapeKind,
    image_sizer::{ImageSizer, NullImageSizer},
    layout_types::{FrameItem, Pt, SemanticKind, TextStyle},
    style_chain::StyleChain,
};

use super::metrics::FontMetrics;
use super::{block, curve, sub_frame, Layouter, COLUMNS_DEFAULT_GUTTER_RATIO};

/// Positive certificate for sequences whose children share an inline flow.
/// O conteúdo é só uma forma, cujo tamanho é o da sua moldura.
fn outlined(content: &Content) -> bool {
    if let Content::Block(block) = content.source_body() {
        block.shape.is_some()
    } else if let Content::Shape(shape) = content.source_body() {
        super::shape::framed(shape)
    } else if let Content::Styled(styled) = content.source_body() {
        outlined(&styled.body)
    } else if let Content::Located(located) = content.source_body() {
        outlined(&located.body)
    } else if let Content::Realized(realized) = content.source_body() {
        outlined(&realized.visual)
    } else if let Content::Sequence(parts) = content.source_body() {
        parts.len() == 1 && outlined(&parts[0])
    } else {
        false
    }
}

fn inline_flow(content: &Content) -> bool {
    if matches!(
        content,
        Content::Empty | Content::Text(_) | Content::Space | Content::SpaceFromNewline
    ) {
        return true;
    }
    if let Content::Sequence(children) = content {
        return children.iter().all(inline_flow);
    }
    if let Content::Styled(e) = content {
        return inline_flow(&e.body);
    }
    if let Content::Strong(e) = content {
        return inline_flow(&e.body);
    }
    if let Content::Emph(e) = content {
        return inline_flow(&e.body);
    }
    if let Content::Source(e) = content {
        return inline_flow(&e.body);
    }
    if let Content::Realized(e) = content {
        return inline_flow(&e.visual);
    }
    if let Content::Located(e) = content {
        return inline_flow(&e.body);
    }
    false
}

/// Positive certificate for the simple math subset measured in isolation.
/// Inspect each root directly: generic visitors may skip transport roots.
fn callback_free_math_measurement(content: &Content) -> bool {
    match content {
        Content::Empty
        | Content::Text(_)
        | Content::Symbol(_)
        | Content::MathIdent(_)
        | Content::MathText(_)
        | Content::Space
        | Content::SpaceFromNewline => true,
        Content::Source(e) => callback_free_math_measurement(&e.body),
        Content::Located(e) => callback_free_math_measurement(&e.body),
        Content::Realized(e) => callback_free_math_measurement(&e.visual),
        Content::Sequence(children) | Content::MathSequence(children) => {
            children.iter().all(callback_free_math_measurement)
        }
        Content::MathFrac(e) => {
            callback_free_math_measurement(&e.num)
                && callback_free_math_measurement(&e.den)
        }
        Content::MathRoot(e) => {
            e.index.as_ref().is_none_or(callback_free_math_measurement)
                && callback_free_math_measurement(&e.radicand)
        }
        Content::MathStyled(e) => callback_free_math_measurement(&e.body),
        Content::Styled(e) => callback_free_math_measurement(&e.body),
        Content::Strong(e) => callback_free_math_measurement(&e.body),
        Content::Emph(e) => callback_free_math_measurement(&e.body),
        // Effects, ambient-dependent content and unaudited math stay outside.
        Content::ShowRecipe(..)
        | Content::Parbreak
        | Content::HtmlElem(..)
        | Content::HtmlFrame(..)
        | Content::Par { .. }
        | Content::Heading(..)
        | Content::Title(..)
        | Content::Raw(..)
        | Content::ListItem(..)
        | Content::EnumItem(..)
        | Content::Link(..)
        | Content::Equation(..)
        | Content::MathAttach(..)
        | Content::MathPrimes(..)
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
        | Content::GridCell(..)
        | Content::SetPage(..)
        | Content::PageRun(..)
        | Content::Align(..)
        | Content::Place(..)
        | Content::Flush(..)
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
        | Content::TableCell(..)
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
        | Content::Dynamic(..) => false,
    }
}

impl<'a, M: FontMetrics, S: ImageSizer> Layouter<'a, M, S> {
    // ── Auxiliares de Grid (Passo 80) ─────────────────────────────────────

    /// P273.11 — Mede um Stack (children + dir + spacing) com `max_w`.
    /// Helper extraído da replicação inline P273.9 §2.2 (cleanup §9 P273.9).
    /// Decisão 1β Fase A: método em Layouter (reutiliza
    /// `measure_content_constrained` via `&self`).
    pub(super) fn measure_stack(
        &mut self,
        children: &[Content],
        dir: crate::entities::dir::Dir,
        spacing: Option<crate::entities::layout_types::Length>,
        max_w: f64,
    ) -> (f64, f64) {
        let n = children.len();
        if n == 0 {
            return (0.0, 0.0);
        }
        let space_pt = spacing.map_or(0.0, |l| l.resolve_pt(self.style.size.val()));
        if dir.is_vertical() {
            let mut max_child_w = 0.0_f64;
            let mut sum_h = 0.0_f64;
            for child in children.iter() {
                let (w, h) = self.measure_content_constrained(child, max_w);
                max_child_w = max_child_w.max(w);
                sum_h += h;
            }
            (max_child_w, sum_h + ((n - 1) as f64) * space_pt)
        } else {
            let mut sum_w = 0.0_f64;
            let mut max_child_h = 0.0_f64;
            for child in children.iter() {
                let (w, h) = self.measure_content_constrained(child, max_w);
                sum_w += w;
                max_child_h = max_child_h.max(h);
            }
            (sum_w + ((n - 1) as f64) * space_pt, max_child_h)
        }
    }

    /// Measure an inline flow in a separate domain instance, never the emitter.
    fn measure_inline_flow(&self, content: &Content, width: f64) -> (f64, f64) {
        use comemo::Track;
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let metrics: &dyn FontMetrics = &self.metrics;
        let mut isolated = Layouter::new(
            metrics,
            NullImageSizer,
            self.style.size.0,
            (&intr as &dyn crate::entities::introspector::Introspector).track(),
        );
        isolated.chain = self.chain.clone();
        isolated.style = self.style.clone();
        isolated.explicit_line_alignment =
            Some(crate::entities::layout_types::HAlign::Left);
        let (height, items, _, _, _) = isolated.layout_sub_frame(
            content,
            sub_frame::SubLayoutRegion {
                origin_x: 0.0,
                width,
                height: None,
                align_rtl: false,
                unconstrained_height: true,
            },
        );
        let refs: Vec<_> = items.iter().collect();
        let visual_right = self.metrics.line_content_right(&refs);
        let literal_right = items
            .iter()
            .filter_map(|item| match item {
                FrameItem::TextSeparator {
                    pos,
                    advance,
                    origin: crate::entities::layout_types::TextSeparatorOrigin::Literal,
                    ..
                } => Some(pos.x.0 + advance.0),
                _ => None,
            })
            .fold(0.0_f64, f64::max);
        (visual_right.max(literal_right).min(width), height)
    }

    /// Mede conteúdo com restrição de largura máxima.
    ///
    /// Usado pelo algoritmo de grid para determinar a largura das colunas Auto.
    /// Retorna `(width, height)` em pontos.
    pub(super) fn measure_content_constrained(
        &mut self,
        content: &Content,
        max_width: f64,
    ) -> (f64, f64) {
        match content {
            Content::Realized(e) => {
                self.measure_content_constrained(&e.visual, max_width)
            }
            Content::Located(e) => self.measure_content_constrained(&e.body, max_width),
            Content::Source(e) => self.measure_content_constrained(&e.body, max_width),
            Content::ShowRecipe(e) => {
                self.measure_content_constrained(&e.body, max_width)
            }
            Content::Image(e) => {
                let dims = super::image::calculate_dimensions(
                    &e.data.0,
                    e.width.as_deref(),
                    e.height.as_deref(),
                    &e.fit,
                    &self.sizer,
                );
                (
                    dims.target_width.unwrap_or(dims.width_pt),
                    dims.target_height.unwrap_or(dims.height_pt),
                )
            }
            Content::Equation(e) => {
                if !e.block
                    && max_width.is_finite()
                    && max_width > 0.0
                    && callback_free_math_measurement(&e.body)
                {
                    self.measure_inline_flow(content, max_width)
                } else {
                    // Contextual/block math requires ambient identity or callbacks.
                    (0.0, 0.0)
                }
            }
            Content::Figure(e) => {
                if e.caption.is_none() {
                    self.measure_content_constrained(&e.body, max_width)
                } else {
                    // Caption prefixes require a prepared Location snapshot; synthetic data uses compatibility progress.
                    (0.0, 0.0)
                }
            }
            Content::Text(text) => {
                let mut max_line_w = 0.0_f64;
                let mut current_w = 0.0_f64;
                let mut line_count = 1usize;
                // **P624** — usa `text_width` (P593) para herdar shaping em
                // scripts contextuais, em vez de `advance` directo.
                let space_w =
                    self.metrics.text_width(" ", self.style.size, &self.style).0;

                for word in text.split_whitespace() {
                    let word_w =
                        self.metrics.text_width(word, self.style.size, &self.style).0;
                    let next_w = if current_w > 0.0 {
                        current_w + space_w + word_w
                    } else {
                        word_w
                    };
                    if next_w > max_width && current_w > 0.0 {
                        max_line_w = max_line_w.max(current_w);
                        line_count += 1;
                        current_w = word_w;
                    } else {
                        current_w = next_w;
                    }
                }
                max_line_w = max_line_w.max(current_w);
                let (_, line_height) =
                    self.metrics.vertical_metrics(self.style.size, &self.style);
                (max_line_w.min(max_width), line_height.0 * line_count as f64)
            }

            Content::Sequence(children) => {
                if max_width.is_finite() && max_width > 0.0 && inline_flow(content) {
                    return self.measure_inline_flow(content, max_width);
                }
                let mut total_h = 0.0_f64;
                let mut max_w = 0.0_f64;
                for child in children.iter() {
                    let (w, h) = self.measure_content_constrained(child, max_width);
                    total_h += h;
                    max_w = max_w.max(w);
                }
                (max_w, total_h)
            }

            // Insets belong to track allocation, not to the measured body.
            Content::GridCell(e) => self.measure_content_constrained(&e.body, max_width),

            Content::Shape(e) if super::shape::framed(e) => {
                super::shape::measure(self, e, None, max_width)
            }
            Content::Shape(e) => {
                let declared =
                    crate::compiler::stdlib::shape_frame::declared_shape(e, &self.chain);
                let e = declared.as_ref().unwrap_or(e);
                let relative_height = self
                    .block_place_region
                    .filter(|region| region.h.0.is_finite())
                    .map(|region| region.h.0)
                    .or(self.relative_region_size.map(|size| size.1))
                    .unwrap_or_else(|| self.available_height());
                if let Some(line) = e.relative_line {
                    let width =
                        self.block_place_region.map_or(max_width, |region| region.w.0);

                    let (_, width, height) = super::shape::resolve_relative_line(
                        line,
                        width,
                        relative_height,
                        self.style.size.0,
                    );
                    return (width.min(max_width), height);
                }
                if let Some(vertices) = e.extra.vertices.as_ref() {
                    let width =
                        self.block_place_region.map_or(max_width, |region| region.w.0);
                    let (_, width, height) = super::shape::resolve_relative_polygon(
                        vertices,
                        width,
                        relative_height,
                        self.style.size.0,
                    );
                    return (width.min(max_width), height);
                }
                let (kind, width, height) = (&e.kind, &e.width, &e.height);
                match kind {
                    // P242 — RoundedRect partilha dimensões com Rect.
                    ShapeKind::Rect
                    | ShapeKind::RoundedRect { .. }
                    | ShapeKind::Ellipse
                    | ShapeKind::Path(_) => {
                        let font = self.style.size.0;
                        let (default_w, default_h) = super::shape::intrinsic_defaults(
                            kind,
                            width.as_deref(),
                            height.as_deref(),
                            max_width,
                            relative_height,
                        );
                        let w = super::shape::resolve_dimension(
                            width.as_deref(),
                            max_width,
                            font,
                            default_w.unwrap_or(max_width),
                        )
                        .min(max_width);
                        let h = super::shape::resolve_dimension(
                            height.as_deref(),
                            relative_height,
                            font,
                            default_h.unwrap_or(0.0),
                        );
                        (w, h)
                    }
                    ShapeKind::Line { dx, dy } => (dx.abs().min(max_width), dy.abs()),
                }
            }

            // Passo 513 — medição de `Content::Curve` via bbox do path.
            Content::Curve(e) => {
                let items =
                    curve::path_items_from_curve(&e.segments, self.style.size.val());
                let (min_x, min_y, max_x, max_y) =
                    crate::entities::geometry::path_bbox(&items);
                let w = (max_x - min_x).max(0.0).min(max_width);
                let h = (max_y - min_y).max(0.0);
                (w, h)
            }

            // Passo 156C / 156L: Pad / Hide para grid measurement.
            // P156L: cada side é Option<Length>; None ↔ zero.
            Content::Pad(e) => {
                let sides = &e.sides;
                let font = self.style.size.val();
                let left = sides.left.map_or(0.0, |l| l.resolve_pt(font));
                let right = sides.right.map_or(0.0, |l| l.resolve_pt(font));
                let top = sides.top.map_or(0.0, |l| l.resolve_pt(font));
                let bottom = sides.bottom.map_or(0.0, |l| l.resolve_pt(font));
                let constrained = (max_width - left - right).max(0.0);
                let (w, h) = self.measure_content_constrained(&e.body, constrained);
                (w + left + right, h + top + bottom)
            }
            Content::Hide(e) => self.measure_content_constrained(&e.body, max_width),

            // P408: smallcaps — stub transparente em medição (paridade layout).
            Content::SmallCaps { body, .. } => {
                self.measure_content_constrained(body, max_width)
            }

            // Passo 156D: HSpace/VSpace dimensões para grid measurement.
            // **P842 (#38)** — `Fractional` mede 0 em contexto de medição
            // (o fr só expande contra o espaço restante de uma linha real;
            // numa medição isolada não há restante definido).
            Content::HSpace(e) => (
                match e.amount {
                    crate::entities::elements::h_space::Spacing::Absolute(l) => {
                        l.resolve_pt(self.style.size.val())
                    }
                    crate::entities::elements::h_space::Spacing::Fractional(_) => 0.0,
                },
                0.0,
            ),
            Content::VSpace(e) => (0.0, e.amount.resolve_pt(self.style.size.val())),

            // Passo 156E/220: Pagebreak/Colbreak — events sem dimensões em cell.
            Content::Pagebreak(_) => (0.0, 0.0),
            Content::Colbreak(_) => (0.0, 0.0),

            // Passo 156I: Stack dimensões para grid measurement.
            // TTB/BTT: max widths; sum heights + (n-1) * spacing.
            // LTR/RTL: sum widths + (n-1) * spacing; max heights.
            // P273.11 — delega ao helper Layouter::measure_stack (substitui
            // replicação inline ~25 LOC; bit-exact preserved).
            Content::Stack(e) => {
                let declared = crate::compiler::stdlib::effective_layout(
                    content,
                    &self.chain,
                    self.style.size.val(),
                );
                let e = match &declared {
                    Some(Content::Stack(declared)) => declared,
                    _ => e,
                };
                self.measure_stack(&e.children, e.dir, e.spacing, max_width)
            }

            // Passo 156H: Boxed (Box inline) dimensões para grid
            // measurement. Análogo a Block (mesma lógica width/height/
            // inset; baseline ignorado em medição).
            Content::Boxed(e) => {
                let declared = super::boxed::effective(
                    self,
                    e,
                    (max_width, super::shape::relative_height(self)),
                );
                let e = declared.as_ref().unwrap_or(e);
                let (body, width, height, inset) =
                    (&e.body, &e.width, &e.height, &e.inset);
                let font = self.style.size.val();
                let inset_l = inset.left.resolve_pt(font);
                let inset_r = inset.right.resolve_pt(font);
                let inset_t = inset.top.resolve_pt(font);
                let inset_b = inset.bottom.resolve_pt(font);
                let body_max = if e.width_fraction.is_none() {
                    (width.map_or(max_width, |w| w.resolve_pt(font)) - inset_l - inset_r)
                        .max(0.0)
                } else {
                    (max_width - inset_l - inset_r).max(0.0)
                };
                let (bw, bh) = self.measure_content_constrained(body, body_max);
                let (natural_w, natural_h) = match e.extra.inset {
                    Some(sides) => {
                        let grow = |inner: f64, abs: f64, rel: f64| {
                            let share = 1.0 - rel;
                            if share > 0.0 {
                                (inner + abs) / share
                            } else {
                                0.0
                            }
                        };
                        (
                            grow(
                                bw,
                                sides.left.abs.resolve_pt(font)
                                    + sides.right.abs.resolve_pt(font),
                                sides.left.rel + sides.right.rel,
                            ),
                            grow(
                                bh,
                                sides.top.abs.resolve_pt(font)
                                    + sides.bottom.abs.resolve_pt(font),
                                sides.top.rel + sides.bottom.rel,
                            ),
                        )
                    }
                    None => (bw + inset_l + inset_r, bh + inset_t + inset_b),
                };
                let (total_w, total_h) = if e.width_fraction.is_none() {
                    (
                        width.map_or(natural_w, |w| w.resolve_pt(font).max(0.0)),
                        height.map_or(natural_h, |h| h.resolve_pt(font).max(0.0)),
                    )
                } else {
                    (
                        natural_w,
                        height.map_or(natural_h, |h| h.resolve_pt(font).max(natural_h)),
                    )
                };
                (total_w, total_h)
            }

            // Passo 156J: Repeat dimensões para grid measurement.
            // Single-render do body (consistente with layout_content
            // arm). Algoritmo dinâmico de quantidade defere per
            // ADR-0054 graded.
            Content::Repeat(e) => self.measure_content_constrained(&e.body, max_width),

            // P219 (DEBT-56 sub-fase b 3/4): Columns dimensões para grid
            // measurement. Consumer real graded — calcula column_width
            // (paralelo a layout_content arm); medir body com width
            // reduzida; retorna full_width (columns ocupa width inteira)
            // + body_h (single-render graded).
            Content::Columns(e) => {
                let count_f = if e.count == 0 { 1.0 } else { e.count as f64 };
                let gutter_pt = match e.gutter {
                    Some(g) => g.resolve_pt(self.style.size.0),
                    None => max_width * COLUMNS_DEFAULT_GUTTER_RATIO,
                };
                let column_width = if count_f >= 1.0 {
                    (max_width - (count_f - 1.0) * gutter_pt) / count_f
                } else {
                    max_width
                };
                let (_body_w, body_h) =
                    self.measure_content_constrained(&e.body, column_width);
                (max_width, body_h)
            }

            // Passo 156G: Block dimensões para grid measurement.
            // Inset adiciona aos lados; height: Some(h) força mínimo;
            // width: Some(w) prefere essa largura mas constrained por max.
            Content::Block(e) if e.shape.is_some() => {
                let shape = e.shape.as_ref().expect("outlined block");
                super::shape::measure(self, shape, Some(&e.body), max_width)
            }
            Content::Block(e) => {
                let (body, width, height, inset) =
                    (&e.body, &e.width, &e.height, &e.inset);
                let font = self.style.size.val();
                let inset_l = inset.left.resolve_pt(font);
                let inset_r = inset.right.resolve_pt(font);
                let inset_t = inset.top.resolve_pt(font);
                let inset_b = inset.bottom.resolve_pt(font);
                let body_max = match width {
                    Some(w) => block::resolve_width_pt(*w, font, max_width)
                        .unwrap_or(max_width)
                        .min(max_width - inset_l - inset_r),
                    None => (max_width - inset_l - inset_r).max(0.0),
                };
                let (bw, bh) = self.measure_content_constrained(body, body_max);
                // P772f — largura explícita do bloco é a largura reportada
                // (o corpo mede-se dentro dela, mas não a substitui). Antes
                // usava sempre `bw`, colapsando a 0 quando o corpo era um
                // `Content::Align`/`Content::Place` sem braço próprio (ex:
                // `block(width: 3cm, align(top, place(..)))` numa coluna
                // auto de grid) — a coluna auto-dimensionava para 0pt.
                let total_w = match width {
                    Some(w) => block::resolve_width_pt(*w, font, max_width)
                        .unwrap_or(bw + inset_l + inset_r)
                        .min(max_width),
                    None => bw + inset_l + inset_r,
                };
                let body_h_with_inset = bh + inset_t + inset_b;
                let total_h = match height {
                    Some(crate::entities::elements::block::BlockHeight::Relative(h)) => {
                        block::resolve_height_pt(*h, font, self.available_height())
                            .unwrap_or(body_h_with_inset)
                            .max(body_h_with_inset)
                    }
                    Some(crate::entities::elements::block::BlockHeight::Fractional(
                        _,
                    )) => self
                        .fractional_block_height
                        .unwrap_or(body_h_with_inset)
                        .max(body_h_with_inset),
                    Option::None => body_h_with_inset,
                };
                (total_w, total_h)
            }

            // P772f — `align` não tem tamanho intrínseco próprio: reporta o
            // tamanho do corpo (o wrapper só reposiciona dentro do espaço
            // disponível, não o redimensiona). Braço em falta colapsava a
            // 0 e fazia colunas auto de grid com células `align(...)`
            // colidirem na mesma posição x (ambas medidas a largura 0).
            Content::Align(e) => self.measure_content_constrained(&e.body, max_width),

            Content::Styled(styled) => {
                let body = &styled.body;
                let styles = &styled.styles;
                let prev_chain = self.chain.clone();
                let prev_style = self.style.clone();
                self.chain = self.chain.push_styles(styles);
                self.style = TextStyle::from(&self.chain);
                let res = self.measure_content_constrained(body, max_width);
                self.chain = prev_chain;
                self.style = prev_style;
                res
            }

            Content::Strong(e) => {
                use crate::entities::style::{Style, Styles};
                let prev_chain = self.chain.clone();
                let prev_style = self.style.clone();
                self.chain =
                    self.chain.push_styles(&Styles::from_iter([Style::strong()]));
                self.style = TextStyle::from(&self.chain);
                let res = self.measure_content_constrained(&e.body, max_width);
                self.chain = prev_chain;
                self.style = prev_style;
                res
            }

            Content::Emph(e) => {
                use crate::entities::style::{Style, Styles};
                let prev_chain = self.chain.clone();
                let prev_style = self.style.clone();
                self.chain = self.chain.push_styles(&Styles::from_iter([Style::emph()]));
                self.style = TextStyle::from(&self.chain);
                let res = self.measure_content_constrained(&e.body, max_width);
                self.chain = prev_chain;
                self.style = prev_style;
                res
            }

            Content::Empty | Content::Metadata(..) => (0.0, 0.0),
            // Unsupported approximations retain their value, not a zero-size promise.
            Content::Space
            | Content::SpaceFromNewline
            | Content::Parbreak
            | Content::HtmlElem(..)
            | Content::HtmlFrame(..)
            | Content::Par { .. }
            | Content::Heading(..)
            | Content::Title(..)
            | Content::Raw(..)
            | Content::ListItem(..)
            | Content::EnumItem(..)
            | Content::Link(..)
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
            | Content::FigureCaption(..)
            | Content::Transform(..)
            | Content::Grid(..)
            | Content::GridHeader(..)
            | Content::GridFooter(..)
            | Content::SetPage(..)
            | Content::PageRun(..)
            | Content::Place(..)
            | Content::Flush(..)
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
            | Content::TableCell(..)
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
            | Content::State(..)
            | Content::StateUpdate(..)
            | Content::StateDisplay(..)
            | Content::CounterDisplayCallback(..)
            | Content::ContextBlock(..)
            | Content::Dynamic(..) => (0.0, 0.0),
        }
    }
}

/// **P712/P858** — layout real e isolado de conteúdo para `measure()` (stdlib).
///
/// Constrói um `Layouter` isolado com `chain` = `chain` do chamador (o
/// tamanho medido depende do `#set text(size:)` activo, paridade com o
/// vanilla `measure()`, que usa `context.styles()`) e corre
/// `layout_sub_frame` (Passo 629 — o mesmo mecanismo já reutilizado por
/// `Content::Place`/`Content::Transform` e por `grid.rs` para medir
/// células) numa região efectivamente sem limites (`width:
/// f64::INFINITY`, `height: None`) — paridade com o vanilla
/// `Region::new(.., Abs::inf())` para a `measure()` sem `width`/`height`
/// explícitos. Devolve `(width, height)` em pontos, a partir dos itens
/// realmente emitidos pelo layout — não uma aproximação manual por tipo
/// de `Content` (ao contrário do antigo `measure_content` em
/// `layout/helpers.rs`, que continua a servir os seus próprios
/// consumers internos — `Content::Transform`/`Content::Place` —,
/// inalterado por este passo).
///
/// **P858** — recebe `metrics` do chamador (via `Engine::font_metrics`).
/// Durante a expansão de `#context`, a métrica real (`FallbackFontMetrics`,
/// L3) é injetada; noutros contextos, usa-se `FixedMetrics` como fallback
/// heurístico. A paridade com o vanilla é agora ao nível da língua
/// (medidas reais de fonte), não apenas proporcional.
pub fn measure_content_real(
    content: &Content,
    chain: &StyleChain,
    metrics: &dyn FontMetrics,
) -> (f64, f64) {
    let (width, height, _) = measure_content_real_with_baseline(content, chain, metrics);
    (width, height)
}

/// **P1491** — variante interna de `measure_content_real` que preserva a
/// baseline causal do frame medido. O helper público histórico mantém a
/// assinatura `(width, height)`; só o dispatch de `measure()` consome a
/// terceira coordenada.
pub(in crate::compiler) fn measure_content_real_with_baseline(
    content: &Content,
    chain: &StyleChain,
    metrics: &dyn FontMetrics,
) -> (f64, f64, f64) {
    measure_content_in_area(content, chain, metrics, None, None)
}

/// `measure()` within the given available width and height; `None` is
/// unbounded.
pub(in crate::compiler) fn measure_content_in_area(
    content: &Content,
    chain: &StyleChain,
    metrics: &dyn FontMetrics,
    width: Option<f64>,
    height: Option<f64>,
) -> (f64, f64, f64) {
    use comemo::Track;

    let font_size = chain.size();
    let intr = crate::entities::introspector::TagIntrospector::empty();
    let intr_dyn: &dyn crate::entities::introspector::Introspector = &intr;
    let mut layouter =
        Layouter::new(metrics, NullImageSizer, font_size, intr_dyn.track());
    layouter.chain = chain.clone();
    layouter.style = TextStyle::from(chain);

    // P772x — `layouter` é uma instância isolada e efémera (só para medir);
    // não há collector ambiente possível aqui, `_deco` é sempre vazio.
    // **P908** — instância efémera, descartada inteira após a medição; não
    // há "pai" para propagar entradas órfãs de `pending_align_*` (`_x`/`_y`
    // abaixo) — mesmo descarte já correcto de antes.
    let (height, items, _deco, _orphaned_x, _orphaned_y) = layouter.layout_sub_frame(
        content,
        sub_frame::SubLayoutRegion {
            origin_x: 0.0,
            width: width.unwrap_or(f64::INFINITY),
            height,
            align_rtl: false,
            unconstrained_height: height.is_none(),
        },
    );

    let width = if outlined(content) {
        // A moldura da forma, não a sua tinta.
        layouter.last_sub_frame_flow_width
    } else {
        let refs: Vec<&FrameItem> = items.iter().collect();
        let ink = if items.is_empty() { 0.0 } else { metrics.line_content_right(&refs) };
        let flow = layouter.last_sub_frame_flow_width;
        if flow.is_finite() {
            ink.max(flow)
        } else {
            ink
        }
    };

    // **P860** — a altura deve ser a do frame de layout do texto, não o
    // avanço de linha de `layout_sub_frame`. Os edges padrão do vanilla
    // (`top-edge: cap-height`, `bottom-edge: baseline`) definem a altura de
    // um frame de texto; `text_edges` devolve `(top, bottom)` relativos à
    // baseline, pelo que a altura total é `top - bottom`.
    // Para conteúdo sem texto plano, mantém-se o fallback do avanço de linha.
    let text = content.plain_text();
    let (text_ascent, text_descent) = if text.is_empty() {
        (0.0, 0.0)
    } else {
        let (top, bottom) = metrics.text_edges(Pt(font_size), &layouter.style);
        (top.val(), -bottom.val())
    };

    let inline_ascent = layouter.last_sub_frame_inline_extents.0.max(0.0);
    let inline_descent = layouter.last_sub_frame_inline_extents.1.max(0.0);
    let has_inline_frame = inline_ascent > 0.0 || inline_descent > 0.0;

    let (height, baseline) = if has_inline_frame {
        let (text_ascent, text_descent) = if has_direct_text(&items) {
            (text_ascent, text_descent)
        } else {
            (0.0, 0.0)
        };
        let ascent = text_ascent.max(inline_ascent);
        let descent = text_descent.max(inline_descent);
        (ascent + descent, ascent)
    } else if !text.is_empty() && !outlined(content) {
        let lines = baseline_span(&items);
        (text_ascent + lines + text_descent, text_ascent)
    } else if height > 0.0 {
        (height, height)
    } else {
        (0.0, 0.0)
    };

    (width, height, baseline)
}

/// Whether text outside an inline formula contributes a line strut.
fn has_direct_text(items: &[FrameItem]) -> bool {
    items.iter().any(|item| match item {
        FrameItem::Text { .. }
        | FrameItem::TextShaped { .. }
        | FrameItem::Glyph { .. } => true,
        FrameItem::Semantic { kind, items, .. } => {
            !matches!(kind, SemanticKind::Formula) && has_direct_text(items)
        }
        FrameItem::Link { items, .. } | FrameItem::TextReplacement { items, .. } => {
            has_direct_text(items)
        }
        FrameItem::Group { .. }
        | FrameItem::TextSeparator { .. }
        | FrameItem::Line { .. }
        | FrameItem::Image { .. }
        | FrameItem::Shape { .. } => false,
    })
}

/// Distance between the first and the last text baseline of a measured frame.
fn baseline_span(items: &[FrameItem]) -> f64 {
    fn visit(items: &[FrameItem], range: &mut Option<(f64, f64)>) {
        for item in items {
            match item {
                FrameItem::Text { pos, .. }
                | FrameItem::TextShaped { pos, .. }
                | FrameItem::Glyph { pos, .. } => {
                    let (low, high) = range.get_or_insert((pos.y.0, pos.y.0));
                    *low = low.min(pos.y.0);
                    *high = high.max(pos.y.0);
                }
                FrameItem::Link { items, .. }
                | FrameItem::Semantic { items, .. }
                | FrameItem::TextReplacement { items, .. } => visit(items, range),
                FrameItem::Group { .. }
                | FrameItem::TextSeparator { .. }
                | FrameItem::Line { .. }
                | FrameItem::Image { .. }
                | FrameItem::Shape { .. } => {}
            }
        }
    }
    let mut range = None;
    visit(items, &mut range);
    range.map_or(0.0, |(low, high)| high - low)
}

#[cfg(test)]
mod smoke {
    #[test]
    fn realization_transports_preserve_constrained_measurement() {
        use super::*;
        use crate::compiler::layout::FixedMetrics;
        use crate::entities::content::{LocatedContent, RealizedContent};
        use crate::entities::locator::Locator;
        use comemo::Track;
        use std::sync::Arc;
        let metrics = FixedMetrics;
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let intr_dyn: &dyn crate::entities::introspector::Introspector = &intr;
        let mut layouter = Layouter::new(metrics, NullImageSizer, 10.0, intr_dyn.track());
        let body = Content::text("AB");
        let expected = layouter.measure_content_constrained(&body, 1000.0);
        let realized = Content::Realized(Arc::new(RealizedContent {
            original: Content::text("A much longer consumed original"),
            visual: body.clone(),
        }));
        let located = Content::Located(Arc::new(LocatedContent {
            location: Locator::new().next(),
            body,
        }));
        assert_eq!(layouter.measure_content_constrained(&realized, 1000.0), expected);
        assert_eq!(layouter.measure_content_constrained(&located, 1000.0), expected);
    }

    #[test]
    fn module_compila_e_carrega() {
        // Cobertura funcional: `compiler::layout::tests`, inclusive os casos
        // de medida constrangida, baseline e estilos aninhados.
    }
}

#[cfg(test)]
mod inline_flow_regression {
    use super::*;
    use comemo::Track;
    #[test]
    fn inline_sequence_is_measured_as_one_flow() {
        use crate::entities::{dir::Dir, style::Styles, value::Value};
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let mut l = Layouter::new(
            super::super::FixedMetrics,
            NullImageSizer,
            11.0,
            (&intr as &dyn crate::entities::introspector::Introspector).track(),
        );
        let body = Content::sequence(vec![
            Content::styled(
                Content::text("ABC"),
                Styles::new().push_custom("text.dir", Value::Dir(Dir::LTR)),
            ),
            Content::Space,
            Content::text("DEF"),
        ]);
        let expected = l.metrics.text_width("ABC DEF", l.style.size, &l.style).0;
        let before = l.regions.current.cursor_x;
        let (width, _) = l.measure_content_constrained(&body, 1000.0);
        assert!((width - expected).abs() < 1e-6, "width={width} expected={expected}");
        assert_eq!(l.regions.current.cursor_x, before);
    }
}

#[cfg(test)]
mod v16_d_tests {
    use super::*;
    use crate::entities::{
        content::{RealizedContent, SourceContent},
        elements::{equation::EquationElem, figure::FigureElem, shape::ShapeElem},
        layout_types::Length,
        ptr_eq_arc::PtrEqArc,
        span::Span,
        value::Value,
    };
    use comemo::Track;
    use std::sync::Arc;

    fn equation(body: Content) -> Content {
        Content::Equation(Arc::new(EquationElem::new(body, false)))
    }
    fn shape() -> Content {
        Content::Shape(Arc::new(ShapeElem {
            extra: Default::default(),
            origin: crate::entities::elements::shape::ShapeOrigin::Geometry,
            rect_radius: None,
            rect_stroke: None,
            relative_line: None,
            kind: ShapeKind::Rect,
            width: Some(Box::new(Value::Length(Length::pt(40.0)))),
            height: Some(Box::new(Value::Length(Length::pt(20.0)))),
            fill: None,
            stroke: None,
            fill_rule: Default::default(),
        }))
    }
    fn image() -> Content {
        Content::image(
            "test.png",
            PtrEqArc(Arc::new(vec![])),
            Some(Box::new(Value::Length(Length::pt(40.0)))),
            Some(Box::new(Value::Length(Length::pt(20.0)))),
            "cover",
        )
    }

    #[test]
    fn v16_d_constrained_visible_measurement_preserves_emitter_state() {
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let mut l = Layouter::new(
            super::super::FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn crate::entities::introspector::Introspector).track(),
        );
        let math = equation(Content::MathIdent("x".into()));
        for cell in [
            image(),
            Content::Figure(Arc::new(FigureElem {
                placement: None,
                resolved_placement: None,
                body: shape(),
                caption: None,
                kind: None,
                resolved_kind: None,
                supplement: None,
                resolved_supplement: None,
            })),
            math,
        ] {
            let before = l.locator.checkpoint();
            let x = l.regions.current.cursor_x;
            let y = l.regions.current.cursor_y;
            let pages = l.pages.len();
            let (width, height) = l.measure_content_constrained(&cell, 200.0);
            assert!(
                width > 0.0 && height > 0.0,
                "visible cell lost its extent: {cell:?}"
            );
            assert_eq!(l.locator.checkpoint(), before);
            assert_eq!(
                (l.regions.current.cursor_x, l.regions.current.cursor_y, l.pages.len()),
                (x, y, pages)
            );
            assert!(l.figure_progress.is_empty());
            assert!(l.runtime.figure_page_numbers.is_empty());
        }
    }

    #[test]
    fn v16_d_constrained_image_keeps_target_and_source_visual_transport() {
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let mut l = Layouter::new(
            super::super::FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn crate::entities::introspector::Introspector).track(),
        );
        let body = Content::Source(Arc::new(SourceContent {
            span: Span::detached(),
            body: Content::Realized(Arc::new(RealizedContent {
                original: Content::text("consumed"),
                visual: image(),
            })),
        }));
        assert_eq!(l.measure_content_constrained(&body, 30.0), (40.0, 20.0));
        for body in [Content::Empty, Content::metadata(Value::Content(shape()))] {
            assert_eq!(l.measure_content_constrained(&body, 100.0), (0.0, 0.0));
        }
    }

    #[test]
    fn v16_d_math_measurement_rejects_hidden_callbacks_without_requests() {
        use crate::compiler::math::layout::callbacks::MathCallbackPassState;
        use crate::entities::{
            elements::{
                context_block::ContextBlockElem,
                math_cancel::{MathCancelAngle, MathCancelElem},
            },
            func::Func,
            rel::Rel,
        };
        let never =
            Func::native("never", |_, _, _, _| panic!("measurement executed callback"));
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let pass = MathCallbackPassState::new(None);
        let mut l = Layouter::new(
            super::super::FixedMetrics,
            NullImageSizer,
            10.0,
            (&intr as &dyn crate::entities::introspector::Introspector).track(),
        );
        l.math_callback_pass = Some(&pass);
        let cancel = Content::MathCancel(Arc::new(MathCancelElem {
            body: Content::MathIdent("x".into()),
            length: Rel::from_percent(100.0),
            inverted: false,
            cross: false,
            angle: MathCancelAngle::Func(never.clone()),
            stroke: None,
            background: false,
            span: Span::detached(),
            explicit: Default::default(),
        }));
        let context =
            Content::ContextBlock(Arc::new(ContextBlockElem { id: 7, closure: never }));
        let located =
            Content::Located(Arc::new(crate::entities::content::LocatedContent {
                location: crate::entities::locator::Locator::new().next(),
                body: context.clone(),
            }));
        let realized = Content::Realized(Arc::new(RealizedContent {
            original: Content::Empty,
            visual: located,
        }));
        let recipe =
            Content::ShowRecipe(Arc::new(crate::entities::content::ShowRecipeContent {
                body: context.clone(),
                textual: false,
                context_id_floor: 0,
                rules: Arc::from([]),
                styles: l.chain.clone(),
                guards: vec![],
                file: crate::entities::file_id::FileId::from_raw(
                    std::num::NonZeroU16::new(1).unwrap(),
                ),
            }));
        let reference =
            Content::Ref(Arc::new(crate::entities::elements::r#ref::RefElem {
                name: "label".into(),
                supplement: Some(context.clone()),
                form: Default::default(),
            }));
        for hidden in [
            cancel,
            context.clone(),
            Content::metadata(Value::Content(context)),
            realized,
            recipe,
            reference,
        ] {
            let body = equation(Content::MathSequence(
                vec![Content::MathIdent("x".into()), hidden].into(),
            ));
            let before = l.locator.checkpoint();
            assert_eq!(l.measure_content_constrained(&body, 100.0), (0.0, 0.0));
            assert_eq!(l.locator.checkpoint(), before);
        }
        assert_eq!(
            l.measure_content_constrained(
                &Content::Equation(Arc::new(EquationElem::new(
                    Content::MathIdent("x".into()),
                    true
                ))),
                100.0
            ),
            (0.0, 0.0)
        );
        let consumed_context = Content::ContextBlock(Arc::new(ContextBlockElem {
            id: 8,
            closure: Func::native("consumed", |_, _, _, _| {
                panic!("consumed original evaluated")
            }),
        }));
        let projected_math = equation(Content::Realized(Arc::new(RealizedContent {
            original: consumed_context,
            visual: Content::MathIdent("x".into()),
        })));
        assert!(l.measure_content_constrained(&projected_math, 100.0).0 > 0.0);
        let before = l.locator.checkpoint();
        assert!(
            l.measure_content_constrained(
                &equation(Content::MathIdent("x".into())),
                100.0
            )
            .0 > 0.0
        );
        assert_eq!(l.locator.checkpoint(), before);
        drop(l);
        assert!(pass.finish_transcript().is_ok());
    }
}

#[cfg(test)]
mod r13_measurement_tests {
    use super::*;
    use crate::entities::{
        elements::shape::RelativeLine,
        layout_types::{Length, Rect},
        rel::Rel,
    };
    use comemo::Track;
    #[test]
    fn r13_constrained_measurement_uses_relative_line_geometry() {
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let intr_dyn: &dyn crate::entities::introspector::Introspector = &intr;
        let mut l = Layouter::new(
            super::super::FixedMetrics,
            NullImageSizer,
            11.0,
            intr_dyn.track(),
        );
        l.block_place_region = Some(Rect {
            x: Pt::ZERO,
            y: Pt::ZERO,
            w: Pt(260.0),
            h: Pt(140.0),
        });
        let Content::Shape(mut e) =
            Content::shape(ShapeKind::Path(vec![]), None, None, None, None)
        else {
            panic!("shape")
        };
        std::sync::Arc::make_mut(&mut e).relative_line = Some(RelativeLine {
            start: [Rel::zero(); 2],
            end: [
                Rel { rel: 0.5, abs: Length::em(2.0) },
                Rel { rel: 0.25, abs: Length::ZERO },
            ],
        });
        assert_eq!(
            l.measure_content_constrained(&Content::Shape(e), 260.0),
            (152.0, 35.0)
        );
    }
    #[test]
    fn constrained_measurement_resolves_relative_polygon_vertices() {
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let intr_dyn: &dyn crate::entities::introspector::Introspector = &intr;
        let mut l = Layouter::new(
            super::super::FixedMetrics,
            NullImageSizer,
            11.0,
            intr_dyn.track(),
        );
        l.block_place_region = Some(Rect {
            x: Pt::ZERO,
            y: Pt::ZERO,
            w: Pt(200.0),
            h: Pt(100.0),
        });
        let Content::Shape(mut e) =
            Content::shape(ShapeKind::Path(vec![]), None, None, None, None)
        else {
            panic!("shape")
        };
        let shape = std::sync::Arc::make_mut(&mut e);
        shape.origin = crate::entities::elements::shape::ShapeOrigin::Polygon;
        shape.extra.vertices = Some(std::sync::Arc::new(vec![
            [Rel::zero(), Rel::zero()],
            [Rel { rel: 1.0, abs: Length::ZERO }, Rel { rel: 0.0, abs: Length::em(2.0) }],
        ]));
        assert_eq!(
            l.measure_content_constrained(&Content::Shape(e), 150.0),
            (150.0, 22.0)
        );
    }
}

#[cfg(test)]
mod issue_8780_tests {
    use super::*;
    use crate::entities::{
        elements::grid_cell::GridCellElem,
        layout_types::{Length, Ratio},
        rel::Rel,
        value::Value,
    };
    use comemo::Track;
    use std::sync::Arc;

    fn rect(width: Value, height: Value) -> Content {
        Content::shape(
            ShapeKind::Rect,
            Some(Box::new(width)),
            Some(Box::new(height)),
            None,
            None,
        )
    }
    fn cell(body: Content, breakable: bool) -> Content {
        Content::GridCell(Arc::new(GridCellElem {
            body,
            x: None,
            y: None,
            colspan: None,
            rowspan: None,
            stroke: None,
            side_strokes: None,
            fill: None,
            align: None,
            inset: None,
            breakable: Some(breakable),
        }))
    }
    #[test]
    fn issue_8780_grid_cell_does_not_erase_absolute_body_measurement() {
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let intr: &dyn crate::entities::introspector::Introspector = &intr;
        let mut l =
            Layouter::new(super::super::FixedMetrics, NullImageSizer, 11.0, intr.track());
        for breakable in [false, true] {
            let body = cell(
                rect(Value::Length(Length::pt(60.0)), Value::Length(Length::pt(20.0))),
                breakable,
            );
            assert_eq!(l.measure_content_constrained(&body, 100.0), (60.0, 20.0));
        }
    }
    #[test]
    fn issue_8780_shape_measurement_resolves_ratios_and_mixed_lengths() {
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let intr: &dyn crate::entities::introspector::Introspector = &intr;
        let mut l =
            Layouter::new(super::super::FixedMetrics, NullImageSizer, 11.0, intr.track());
        l.relative_region_size = Some((100.0, 100.0));
        for ratio in [0.0, 0.5, 0.8, 1.0] {
            let body = rect(Value::Ratio(Ratio(1.0)), Value::Ratio(Ratio(ratio)));
            assert_eq!(
                l.measure_content_constrained(&body, 100.0),
                (100.0, ratio * 100.0)
            );
        }
        let mixed = Value::Relative(Rel { rel: 0.5, abs: Length::em(2.0) });
        assert_eq!(
            l.measure_content_constrained(&rect(mixed.clone(), mixed.clone()), 100.0),
            (72.0, 72.0)
        );
        l.relative_region_size = Some((f64::INFINITY, f64::INFINITY));
        assert_eq!(
            l.measure_content_constrained(&rect(mixed.clone(), mixed), f64::INFINITY),
            (22.0, 22.0)
        );
    }
    #[test]
    fn issue_8780_auto_grid_emits_relative_height_once() {
        use crate::entities::{
            elements::grid::GridElem,
            layout_types::{FrameItem, TrackSizing},
            sides::Sides,
        };
        let intr = crate::entities::introspector::TagIntrospector::empty();
        let intr: &dyn crate::entities::introspector::Introspector = &intr;
        for breakable in [false, true] {
            for ratio in [0.5, 0.8, 1.0] {
                let mut l = Layouter::new(
                    super::super::FixedMetrics,
                    NullImageSizer,
                    11.0,
                    intr.track(),
                );
                l.relative_region_size = Some((100.0, 100.0));
                l.regions.current.width = 100.0;
                l.regions.current.height = 100.0;
                l.page_config.margin =
                    crate::entities::layout_types::PageMargins::uniform(0.0);
                l.regions.current.line_start_x = Pt::ZERO;
                l.regions.current.cursor_x = Pt::ZERO;
                l.regions.current.cursor_y = Pt::ZERO;
                let grid = Content::Grid(Arc::new(GridElem {
                    spec: None,
                    source_order: None,
                    columns: vec![TrackSizing::Auto],
                    rows: vec![TrackSizing::Auto],
                    cells: vec![cell(
                        rect(Value::Ratio(Ratio(1.0)), Value::Ratio(Ratio(ratio))),
                        breakable,
                    )],
                    hlines: vec![],
                    vlines: vec![],
                    gutter: None,
                    align: None,
                    inset: Sides::uniform(Length::ZERO),
                    header: None,
                    footer: None,
                    stroke: None,
                    fill: None,
                }));
                l.layout_content(&grid);
                let shapes: Vec<_> = l
                    .regions
                    .current
                    .current_items
                    .iter()
                    .filter_map(|item| {
                        if let FrameItem::Shape { width, height, .. } = item {
                            Some((*width, *height))
                        } else {
                            None
                        }
                    })
                    .collect();
                assert_eq!(
                    shapes,
                    vec![(100.0, 100.0 * ratio)],
                    "breakable={breakable} ratio={ratio}"
                );
                assert_eq!(l.relative_region_size, Some((100.0, 100.0)));
                assert!(l.regions.cell.is_none());
            }
        }
    }
}

#[cfg(test)]
mod layout_feature_parity_tests {
    use super::*;
    use crate::compiler::layout::FixedMetrics;

    #[test]
    fn a_bounded_width_wraps_and_measures_every_line() {
        let chain = StyleChain::default_chain();
        let body = Content::text("alpha beta gamma delta epsilon zeta eta theta");
        let (wide, one_line, _) =
            measure_content_in_area(&body, &chain, &FixedMetrics, None, None);
        let (narrow, lines, baseline) =
            measure_content_in_area(&body, &chain, &FixedMetrics, Some(100.0), None);
        assert!(narrow <= 100.0 + 1e-6 && narrow < wide, "narrow={narrow} wide={wide}");
        assert!(lines > 2.0 * one_line, "lines={lines} one={one_line}");
        assert!(baseline < lines);
    }

    #[test]
    fn horizontal_spacing_counts_toward_the_measured_width() {
        use crate::entities::elements::h_space::{HSpaceElem, Spacing};
        use crate::entities::layout_types::Length;
        let chain = StyleChain::default_chain();
        let space = Content::HSpace(std::sync::Arc::new(HSpaceElem {
            amount: Spacing::Absolute(Length::pt(42.0)),
            weak: false,
            weak_explicit: false,
        }));
        let (width, _, _) =
            measure_content_in_area(&space, &chain, &FixedMetrics, None, None);
        assert!((width - 42.0).abs() < 1e-6, "width={width}");
        let body = Content::sequence(vec![Content::text("a"), space]);
        let (text, _, _) = measure_content_in_area(
            &Content::text("a"),
            &chain,
            &FixedMetrics,
            None,
            None,
        );
        let (width, _, _) =
            measure_content_in_area(&body, &chain, &FixedMetrics, None, None);
        assert!((width - text - 42.0).abs() < 1e-6, "width={width} text={text}");
    }

    struct InkMetrics;
    impl FontMetrics for InkMetrics {
        fn advance(&self, t: &str, s: Pt, style: &TextStyle) -> Pt {
            FixedMetrics.advance(t, s, style)
        }
        fn vertical_metrics(&self, s: Pt, style: &TextStyle) -> (Pt, Pt) {
            FixedMetrics.vertical_metrics(s, style)
        }
        fn cap_height(&self, s: Pt, style: &TextStyle) -> Pt {
            FixedMetrics.cap_height(s, style)
        }
        fn text_edges(&self, s: Pt, style: &TextStyle) -> (Pt, Pt) {
            if style.math {
                FixedMetrics.text_edges(s, style)
            } else {
                (s * 0.9, Pt(0.0))
            }
        }
        fn text_ink_bounds(&self, _: &str, s: Pt, _: &TextStyle) -> (Pt, Pt) {
            (s * 0.44, Pt(0.0))
        }
    }

    #[test]
    fn inline_math_alone_takes_its_line_extent_from_the_equation_frame() {
        use crate::entities::{
            elements::equation::EquationElem, style::Styles, value::Value,
        };
        let chain = StyleChain::default_chain();
        let size = chain.size();
        let math = Content::Equation(std::sync::Arc::new(EquationElem::new(
            Content::MathIdent("x".into()),
            false,
        )));
        let bounded = Content::styled(
            Box::new(math.clone()),
            Styles::new().push_custom("text.top-edge", Value::Str("bounds".into())),
        );
        let (_, height, baseline) =
            measure_content_in_area(&bounded, &chain, &InkMetrics, None, None);
        assert!((height - size * 0.44).abs() < 1e-6, "height={height}");
        assert!((baseline - size * 0.44).abs() < 1e-6, "baseline={baseline}");
        let (_, height, _) =
            measure_content_in_area(&math, &chain, &InkMetrics, None, None);
        assert!((height - size * 0.7).abs() < 1e-6, "height={height}");
        let mixed = Content::sequence(vec![Content::text("a"), Content::Space, bounded]);
        let (_, height, _) =
            measure_content_in_area(&mixed, &chain, &InkMetrics, None, None);
        assert!((height - size * 0.9).abs() < 1e-6, "height={height}");
    }

    #[test]
    fn baseline_span_spans_first_to_last_text_baseline() {
        use crate::entities::layout_types::{Point, Pt, TextStyle};
        let text = |y: f64| FrameItem::Text {
            pos: Point { x: Pt(0.0), y: Pt(y) },
            text: "x".into(),
            style: TextStyle::default(),
            bidi: None,
        };
        assert_eq!(baseline_span(&[text(8.0), text(30.0), text(19.0)]), 22.0);
        assert_eq!(baseline_span(&[]), 0.0);
    }
}

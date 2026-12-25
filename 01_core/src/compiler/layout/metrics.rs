//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/metrics.md
//! @prompt-hash 21cdff3d
//! @layer L1
//! @updated 2026-10-24
//!
//! Interface `FontMetrics` e implementação `FixedMetrics` para layout.
//! Extraído de `layout/mod.rs` no Passo 96.7 conforme ADR-0037.

use crate::entities::{
    glyph_variants::{GlyphAssembly, GlyphVariants, MathGlyphKern},
    layout_types::{FrameItem, Pt, TextEdge, TextStyle},
    math_constants::MathConstants,
};
use unicode_script::{Script, UnicodeScript};

/// Owned provider and dependency identities for stable metric answers.
#[derive(Clone)]
pub struct MetricEpoch {
    provider: std::sync::Arc<()>,
    dependency: std::sync::Arc<()>,
}
impl MetricEpoch {
    pub fn new(provider: std::sync::Arc<()>, dependency: std::sync::Arc<()>) -> Self {
        Self { provider, dependency }
    }
    pub fn same(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.provider, &other.provider)
            && std::sync::Arc::ptr_eq(&self.dependency, &other.dependency)
    }
}

/// Interface de métricas de fonte para o Layouter.
///
/// Minimalista — não armazena `font_size` nem vaza `ttf-parser` para L1.
/// `font_size` é passado em cada chamada para suportar tamanhos mistos
/// (rich text futuro).
pub trait FontMetrics: Send + Sync {
    /// Same identities promise stable answers for fixed immutable arguments.
    fn physical_epoch(&self) -> Option<MetricEpoch> {
        None
    }

    /// Optional explicit session for immutable paragraph products.
    fn paragraph_session(&self) -> Option<super::paragraph_session::ParagraphSession> {
        None
    }
    /// Certify current horizontal measurements; absence keeps preparation cold.
    fn paragraph_identity(
        &self,
        _text: &str,
        _style: &TextStyle,
    ) -> Option<super::paragraph_session::MetricIdentity> {
        None
    }

    fn text_trailing_overhang(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
        ratios: &[(char, f64)],
    ) -> Option<(Pt, usize)> {
        let _ = (text, size, style, ratios);
        None
    }

    fn glyph_overhang(
        &self,
        font: &crate::entities::world_types::Font,
        glyph_id: u16,
        advance: Pt,
        ratios: &[(char, f64)],
    ) -> Option<Pt> {
        let _ = (font, glyph_id, advance, ratios);
        None
    }

    /// Avanço horizontal de uma string em pontos tipográficos.
    ///
    /// **P544** — o estilo de texto é passado para que implementações com
    /// fallback multi-script (L3) saibam quais fontes primárias resolver.
    fn advance(&self, text: &str, size: Pt, style: &TextStyle) -> Pt;

    /// Métricas verticais: `(ascender, line_height)` em pontos tipográficos.
    ///
    /// - `ascender`: distância da baseline ao topo das maiúsculas.
    /// - `line_height`: distância total entre duas baselines consecutivas.
    ///
    /// **P760** — o `style` é passado para que implementações L3 possam
    /// resolver a fonte correcta, alinhando `line_height` com a face que será
    /// efectivamente usada para renderizar o texto.
    fn vertical_metrics(&self, size: Pt, style: &TextStyle) -> (Pt, Pt);

    /// **P750/P752** — distância da baseline ao topo das maiúsculas
    /// (cap-height).
    ///
    /// Usado para posicionar a primeira baseline do texto a
    /// `margem + cap-height`, paridade com o vanilla (`text(top-edge:
    /// "cap-height")` por omissão). Implementações sem métrica real devem
    /// aproximar proporcionalmente (ex: `size * 0.7`). O `style` é passado
    /// para que implementações L3 possam resolver a fonte correcta (P752).
    fn cap_height(&self, size: Pt, style: &TextStyle) -> Pt;

    /// **P762** — offsets superior e inferior da linha em pontos
    /// tipográficos, conforme `top-edge`/`bottom-edge` do estilo.
    ///
    /// Devolve `(top, bottom)` medidos a partir da baseline. Valores
    /// positivos significam distância para cima (top) ou para baixo
    /// (bottom). `top` é sempre >= 0; `bottom` <= 0 para edges abaixo da
    /// baseline. Implementações devem suportar pelo menos `"baseline"`,
    /// `"cap-height"`, `"ascender"` e `"descender"`.
    fn text_edges(&self, size: Pt, style: &TextStyle) -> (Pt, Pt);

    /// Union of the line edges of the faces that draw `text`, with the
    /// conventions of `text_edges`. The default knows a single face.
    fn text_edges_for(&self, _text: &str, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        self.text_edges(size, style)
    }

    /// Text superscript geometry: size, horizontal offset, downward baseline offset,
    /// and whether the complete run supports native OpenType `sups`.
    fn text_superscript_metrics(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
    ) -> (Pt, Pt, Pt, bool) {
        let _ = (text, style);
        (size * 0.6, Pt(0.0), size * -0.5, false)
    }

    /// Resolve original UTF-8 script ranges with actual paint styles and X offsets.
    fn text_superscript_runs(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
    ) -> Vec<(std::ops::Range<usize>, TextStyle, Pt)> {
        let (mut paint_size, mut x, mut y, mut native) =
            self.text_superscript_metrics(text, size, style);
        if style.superscript_native == Some(false) && native {
            (paint_size, x, y, native) = (size * 0.6, Pt(0.0), size * -0.5, false);
        }
        let mut actual = style.clone();
        actual.size = if native {
            paint_size
        } else {
            style
                .superscript_size
                .map(|l| Pt(l.resolve_pt(size.0)))
                .unwrap_or(paint_size)
        };
        if size.0.is_finite() && size.0 != 0.0 {
            actual.tracking = style.tracking.map(|length| {
                crate::entities::layout_types::Length::pt(
                    length.resolve_pt(actual.size.0),
                )
            });
        }
        actual.baseline_offset = crate::entities::layout_types::Length::pt(y.0);
        actual.superscript_native = Some(native);
        let (top, bottom) = self.text_edges(size, style);
        actual.top_edge = Some(crate::entities::layout_types::TextEdge::Length(
            crate::entities::layout_types::Length::pt(top.0),
        ));
        actual.bottom_edge = Some(crate::entities::layout_types::TextEdge::Length(
            crate::entities::layout_types::Length::pt(bottom.0),
        ));
        vec![(0..text.len(), actual, x)]
    }

    /// Return the downward baseline offset and stroke thickness of an underline.
    /// Providers with font access resolve the supplied text run's actual face.
    fn underline_metrics(&self, text: &str, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        let _ = (text, style);
        (size * 0.2, size * 0.06)
    }

    /// **P813** — limites de tinta ("ink") do texto: `(ascent, descent)`
    /// em pontos, ambos >= 0, medidos da união das bounding boxes reais
    /// dos glyphs. Paridade vanilla: o ascent/descent de um frame math
    /// vem das bboxes dos glyphs, não das métricas globais da fonte.
    ///
    /// Default conservador — cap-height acima e zero abaixo — para
    /// métricas sem acesso a bboxes (`FixedMetrics`, stubs de teste); a
    /// implementação L3 com fonte real sobrescreve com `glyph_index` +
    /// `glyph_bounding_box`.
    fn text_ink_bounds(&self, text: &str, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        let _ = text;
        (self.cap_height(size, style), Pt(0.0))
    }

    /// **P922** — limites de tinta do texto com sinal: `(top, bottom)`
    /// em pontos, medidos da união das bounding boxes reais dos glyphs.
    /// `top` é a distância do topo da tinta à baseline (positivo para
    /// cima, negativo se a tinta estiver toda abaixo); `bottom` é a
    /// distância do fundo da tinta à baseline (positivo para baixo,
    /// negativo se a tinta estiver toda acima).
    ///
    /// Necessário para a geometria de acentos do vanilla, onde
    /// `accent.descent()` pode ser negativo (combining mark acima da
    /// baseline). O default para stubs sem bbox real repete a lógica
    /// conservadora de `text_ink_bounds` (`top >= 0`, `bottom <= 0`).
    fn text_ink_bounds_signed(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
    ) -> (Pt, Pt) {
        self.text_ink_bounds(text, size, style)
    }

    /// Constantes da tabela OpenType MATH, se disponível.
    ///
    /// **P893** — `style` para que `FallbackFontMetrics` resolva, entre as
    /// faces candidatas da cadeia de fallback, qual delas tem tabela MATH
    /// (propriedade por-fonte, não por-glifo — ao contrário de `math_kern`,
    /// não há `char` para decidir via `covering`). Default inalterado:
    /// `MathConstants::fallback()`, ignora o parâmetro.
    fn math_constants(&self, style: &TextStyle) -> MathConstants {
        let _ = style;
        MathConstants::fallback()
    }

    /// The font of `family` for the variant of `style`: `None` when it has
    /// none, else the font's family name and whether it has a MATH table.
    /// The default treats every family as an available math font.
    fn math_family(
        &self,
        family: &crate::entities::font_list::FontNamePattern,
        style: &TextStyle,
    ) -> Option<(ecow::EcoString, bool)> {
        let _ = style;
        Some((family.as_str().unwrap_or_default().into(), true))
    }

    /// Variantes de tamanho vertical para um glifo extensível.
    ///
    /// Retorna as variantes ordenadas por tamanho crescente (design units).
    /// Default: sem variantes — fallback para glifo base.
    ///
    /// **P906** — `style` adicionado (mesmo motivo de `math_kern`, P891):
    /// implementações com fallback multi-face (`FallbackFontMetrics`, L3)
    /// precisam de `style` para resolver qual face activa cobre `c` antes
    /// de ler a tabela MATH. Sem isto, `FallbackFontMetrics` — a ÚNICA
    /// implementação usada no pipeline real (`03_infra/src/pipeline.rs`) —
    /// não tinha como resolver a face candidata, herdava o default vazio
    /// incondicional, e TODO o esticamento vertical (parênteses, chaves,
    /// sqrt) ficava silenciosamente inactivo em PDFs reais — gap já
    /// confirmado e deliberadamente adiado em P891/P893 (ver
    /// `infra/font_metrics.md` §P891), corrigido agora por bloquear a
    /// confirmação visual do próprio P906. Ver `infra/font_metrics.md` §P906.
    fn vertical_glyph_variants(&self, c: char, style: &TextStyle) -> GlyphVariants {
        let _ = (c, style);
        GlyphVariants::default()
    }

    /// Mapeamento reverso: glyph_id → char Unicode.
    ///
    /// Necessário para emitir glifos variantes como `FrameItem::Text`.
    /// Default: None — usar glifo base.
    fn glyph_to_char(&self, glyph_id: u16) -> Option<char> {
        let _ = glyph_id;
        None
    }

    /// **P952b** — limites de tinta de um glifo por `glyph_id` (acima/abaixo
    /// da baseline, em pontos), da bounding box real do glifo. **P985** —
    /// valores COM SINAL na implementação real (L3): `up = y_max·scale`
    /// (NEGATIVO se a tinta estiver toda abaixo da baseline, ex. ⏟) e
    /// `down = −y_min·scale` (NEGATIVO se toda acima, ex. ⏞) — paridade com
    /// o fragmento do vanilla, cujo `ascent()`/`descent()` também têm sinal.
    /// Consumidores que precisam de distância não-negativa fazem
    /// `max(0, …)` no próprio site (ver `underover.md` §P985).
    /// Usado pelo caminho de variante de `layout_stretchy_delimiter` para
    /// centrar a tinta da variante no eixo matemático (a tinta das variantes
    /// é assimétrica — `parenleft.vN` de NewCMMath tem mais acima que abaixo;
    /// o vanilla usa a bbox real em `update_glyph`). Default conservador:
    /// `cap_height` acima e zero abaixo (stubs sem acesso a bboxes).
    fn glyph_ink_bounds(&self, glyph_id: u16, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        let _ = glyph_id;
        (self.cap_height(size, style), Pt(0.0))
    }

    /// **P971** — italics correction de um glifo por `glyph_id` (tabela
    /// MATH `MathItalicsCorrectionInfo`), em pt. Usada por `attach.rs` para
    /// o termo `−base.italics_correction()` do subscrito pós-fixado
    /// (vanilla `scripts.rs:222-227`). Tem de ser por glyph id (não char):
    /// a IC da variante esticada (`integral.v1`=450du) difere da do glifo
    /// base (`integral`=180du). Default `Pt(0.0)` — sem correção — que é o
    /// valor correcto para a maioria dos glifos e para métricas sintéticas
    /// (guarda de não-regressão bit-a-bit).
    fn italics_correction(&self, glyph_id: u16, size: Pt, style: &TextStyle) -> Pt {
        let _ = (glyph_id, size, style);
        Pt(0.0)
    }

    /// **P1090** — italics correction de um caractere ou glifo base para o
    /// termo `-base.italics_correction()` do subscrito pós-fixado.
    fn char_italics_correction(&self, c: char, size: Pt, style: &TextStyle) -> Pt {
        let _ = (c, size, style);
        Pt(0.0)
    }

    /// **P988-B** — ponto de ancoragem de acento superior
    /// (`TopAccentAttachment` da tabela MATH), em pt, medido da margem
    /// esquerda do glifo. Usado por `layout_accent` para a centragem
    /// horizontal do acento (`accent_x = base_attach − accent_attach`,
    /// vanilla `accent.rs:37-52` + `fragment/glyph.rs:222-224`). A
    /// implementação L3 devolve o valor da tabela se o glifo estiver na
    /// cobertura, o fallback do vanilla `(advance + italics_correction)/2`
    /// caso contrário, e `None` se o char não existir na face. Default
    /// `None` (métricas sintéticas → o caller cai na centragem simples,
    /// comportamento pré-P988).
    ///
    /// Recebe `char` (não `glyph_id`) porque o consumidor L1 trabalha com
    /// `Content::MathText` — para acentos esticados (variantes) usa-se o
    /// attach do char base, aproximação registada em `accent.md` §P988-B
    /// (o vanilla mede a variante escolhida em `update_glyph`).
    fn top_accent_attach(&self, c: char, size: Pt, style: &TextStyle) -> Option<Pt> {
        let _ = (c, size, style);
        None
    }

    /// Montagem por partes para um glifo extensível.
    ///
    /// Retorna as peças ordenadas bottom→top para montagem vertical.
    /// Default: sem assembly — fallback para variante máxima disponível.
    /// **P906** — `style` adicionado, ver `vertical_glyph_variants` acima.
    fn vertical_glyph_assembly(&self, c: char, style: &TextStyle) -> GlyphAssembly {
        let _ = (c, style);
        GlyphAssembly::default()
    }

    /// **P906** — variantes de tamanho horizontal para um glifo extensível
    /// (eixo X — `underbrace`/`overbrace`/`underbracket`/`overbracket`,
    /// acentos largos). Simétrico a `vertical_glyph_variants`, aditivo
    /// (ver `compiler/layout.md` §P906) — não substitui nem altera o eixo Y.
    /// Default: sem variantes.
    fn horizontal_glyph_variants(&self, c: char, style: &TextStyle) -> GlyphVariants {
        let _ = (c, style);
        GlyphVariants::default()
    }

    /// **P906** — montagem por partes para esticamento horizontal.
    /// Simétrico a `vertical_glyph_assembly`. Default: sem assembly.
    fn horizontal_glyph_assembly(&self, c: char, style: &TextStyle) -> GlyphAssembly {
        let _ = (c, style);
        GlyphAssembly::default()
    }

    /// Kern matemático por quadrante para um glifo.
    ///
    /// `c` é o caractere base cujos scripts vão ser posicionados.
    ///
    /// **P891** — `style` foi adicionado para que implementações com
    /// fallback multi-face (`FallbackFontMetrics`, L3) saibam resolver qual
    /// face activa cobre `c` antes de ler a tabela MATH — sem `style`, não
    /// há como decidir a face (ao contrário de `FontBookMetrics`, que tem
    /// uma única face fixa).
    ///
    /// Default: sem kern — todos os quadrantes vazios (espaçamento rectilíneo).
    fn math_kern(&self, c: char, style: &TextStyle) -> MathGlyphKern {
        let _ = (c, style);
        MathGlyphKern::default()
    }

    /// **P591** — avanço horizontal já com forma de escrita aplicada
    /// (shaping). Implementações L3 podem devolver `Some(width)` para
    /// scripts que alteram a forma dos caracteres em contexto (árabe,
    /// síriaco, etc.); `None` mantém o caminho normal `advance`.
    fn advance_shaped(&self, text: &str, size: Pt, style: &TextStyle) -> Option<Pt> {
        let _ = (text, size, style);
        None
    }

    /// **P593** — largura de uma palavra/trecho de texto, incluindo tracking.
    /// Fonte única de verdade para o nível "palavra": usa `advance_shaped`
    /// quando disponível (scripts contextuais) e cai em `advance` para os
    /// restantes, aplicando tracking de forma consistente.
    fn text_width(&self, text: &str, size: Pt, style: &TextStyle) -> Pt {
        super::text_measure::default_text_width(self, text, size, style)
    }

    /// **P593** — limite direito real de uma linha, calculado a partir das
    /// bounding boxes dos items desenhados. Fonte única de verdade para o
    /// nível "linha": usa `text_width` para texto e os campos naturais dos
    /// outros `FrameItem`s.
    fn line_content_right(&self, items: &[&FrameItem]) -> f64 {
        items
            .iter()
            .copied()
            .filter(|item| {
                !super::html_frame::is_context_marker(item)
                    && !matches!(item, FrameItem::TextSeparator { .. })
            })
            .map(|item| {
                let x = match item {
                    FrameItem::TextSeparator { pos, .. }
                    | FrameItem::Text { pos, .. }
                    | FrameItem::TextShaped { pos, .. }
                    | FrameItem::Glyph { pos, .. }
                    | FrameItem::Image { pos, .. }
                    | FrameItem::Shape { pos, .. }
                    | FrameItem::Group { pos, .. }
                    | FrameItem::Link { pos, .. } => pos.x.0,
                    FrameItem::Line { start, .. } => start.x.0,
                    FrameItem::TextReplacement { items, .. }
                    | FrameItem::Semantic { items, .. } => items
                        .first()
                        .map(|child| crate::compiler::layout::helpers::item_pos(child).0)
                        .unwrap_or(0.0),
                };
                let w = match item {
                    FrameItem::TextSeparator { .. } => 0.0,
                    FrameItem::Text { text, style, .. } => {
                        self.text_width(text.as_str(), style.size, style).0
                    }
                    FrameItem::TextShaped { glyphs, style, units_per_em, .. } => {
                        let size_pt = style.size.val();
                        let upem = *units_per_em as f64;
                        glyphs.iter().map(|g| g.x_advance as f64 / upem * size_pt).sum()
                    }
                    FrameItem::Line { start, end, .. } => (end.x.0 - start.x.0).abs(),
                    FrameItem::Glyph { x_advance, .. } => x_advance.0,
                    FrameItem::Image { width, .. } => width.0,
                    FrameItem::Shape { width, .. } => *width,
                    FrameItem::Group { inner_width, .. } => *inner_width,
                    FrameItem::Link { size, .. } => size.width.0,
                    FrameItem::TextReplacement { items, .. }
                    | FrameItem::Semantic { items, .. } => {
                        let refs: Vec<&FrameItem> = items.iter().collect();
                        let right = self.line_content_right(&refs);
                        let left = items
                            .first()
                            .map(|child| {
                                crate::compiler::layout::helpers::item_pos(child).0
                            })
                            .unwrap_or(0.0);
                        right - left
                    }
                };
                x + w
            })
            .fold(0.0, f64::max)
    }
}

/// **P591 / P623** — detecta se um trecho de texto precisa de medição com
/// shaping porque pertence a um script com formas contextuais obrigatórias
/// (ligaduras ou conjuntas que reduzem a largura total face à soma de
/// advances isolados).
pub fn needs_shaped_width(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(
            c.script(),
            Script::Arabic
                | Script::Syriac
                | Script::Mongolian
                | Script::Nko
                | Script::Mandaic
                | Script::Devanagari
        )
    })
}

/// Métricas fixas monoespaçadas — para layout sem FontBook real.
///
/// Passo 21: substituída por `FontBookMetrics` em L3 quando disponível.
/// **P544**: `Clone + Copy` para poder ser reutilizada em múltiplos
/// Layouters no fixpoint loop sem dependências externas.
#[derive(Clone, Copy)]
pub struct FixedMetrics;

impl FontMetrics for FixedMetrics {
    fn advance(&self, text: &str, size: Pt, _style: &TextStyle) -> Pt {
        // 0.6 * size por codepoint — monoespaçado
        size * (text.chars().count() as f64 * 0.6)
    }

    fn vertical_metrics(&self, size: Pt, _style: &TextStyle) -> (Pt, Pt) {
        // ascender ≈ 0.8 * size; line_height = 1.2 * size
        (size * 0.8, size * 1.2)
    }

    fn cap_height(&self, size: Pt, _style: &TextStyle) -> Pt {
        // **P750/P752** — aproximação proporcional consistente com a razão
        // típica cap-height/em; usada apenas quando não há fonte real.
        size * 0.7
    }

    fn text_edges(&self, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        // **P762** — aproximações proporcionais para métricas fixas.
        // **P837** — `Length` explícito resolve a partir da baseline no
        // font-size (paridade `FontInstance::edges` do vanilla:
        // `top = length.at(size)`; bottom negativo = abaixo da baseline).
        let top = match style.top_edge.as_ref() {
            Some(TextEdge::Length(l)) => Pt(l.resolve_pt(size.val())),
            Some(TextEdge::Metric(m)) => match m.as_str() {
                "baseline" => Pt(0.0),
                "x-height" => size * 0.5,
                "ascender" => size * 0.8,
                _ => size * 0.7, // "cap-height" e default vanilla
            },
            None => size * 0.7, // default vanilla = cap-height
        };
        let bottom = match style.bottom_edge.as_ref() {
            Some(TextEdge::Length(l)) => Pt(l.resolve_pt(size.val())),
            Some(TextEdge::Metric(m)) => match m.as_str() {
                "descender" => size * -0.2,
                _ => Pt(0.0), // "baseline" e default vanilla
            },
            None => Pt(0.0),
        };
        (top, bottom)
    }
}

/// **P858** — permite passar uma referência a um trait object `FontMetrics`
/// (ex: `&dyn FontMetrics` vindo do `Engine`) para o `Layouter`, que espera
/// um tipo genérico `M: FontMetrics`. Delega cada método obrigatório para o
/// trait object subjacente; os métodos com default usam esses quatro.
impl FontMetrics for &dyn FontMetrics {
    fn physical_epoch(&self) -> Option<MetricEpoch> {
        (*self).physical_epoch()
    }

    fn paragraph_session(&self) -> Option<super::paragraph_session::ParagraphSession> {
        (*self).paragraph_session()
    }
    fn paragraph_identity(
        &self,
        text: &str,
        style: &TextStyle,
    ) -> Option<super::paragraph_session::MetricIdentity> {
        (*self).paragraph_identity(text, style)
    }

    fn text_trailing_overhang(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
        ratios: &[(char, f64)],
    ) -> Option<(Pt, usize)> {
        (*self).text_trailing_overhang(text, size, style, ratios)
    }
    fn glyph_overhang(
        &self,
        font: &crate::entities::world_types::Font,
        glyph_id: u16,
        advance: Pt,
        ratios: &[(char, f64)],
    ) -> Option<Pt> {
        (*self).glyph_overhang(font, glyph_id, advance, ratios)
    }

    fn advance_shaped(&self, text: &str, size: Pt, style: &TextStyle) -> Option<Pt> {
        (*self).advance_shaped(text, size, style)
    }
    fn text_width(&self, text: &str, size: Pt, style: &TextStyle) -> Pt {
        (*self).text_width(text, size, style)
    }

    fn text_superscript_runs(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
    ) -> Vec<(std::ops::Range<usize>, TextStyle, Pt)> {
        (*self).text_superscript_runs(text, size, style)
    }
    fn text_superscript_metrics(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
    ) -> (Pt, Pt, Pt, bool) {
        (*self).text_superscript_metrics(text, size, style)
    }

    fn advance(&self, text: &str, size: Pt, style: &TextStyle) -> Pt {
        (*self).advance(text, size, style)
    }

    fn vertical_metrics(&self, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        (*self).vertical_metrics(size, style)
    }

    fn cap_height(&self, size: Pt, style: &TextStyle) -> Pt {
        (*self).cap_height(size, style)
    }

    fn text_edges_for(&self, text: &str, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        (*self).text_edges_for(text, size, style)
    }

    fn text_edges(&self, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        (*self).text_edges(size, style)
    }

    fn underline_metrics(&self, text: &str, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        (*self).underline_metrics(text, size, style)
    }

    // **P906** — `vertical_glyph_variants`/`vertical_glyph_assembly` nunca
    // tinham sido delegados aqui (mesmo gap de `FallbackFontMetrics`, ver
    // `infra/font_metrics.md` §P906): sem override, usavam o default vazio
    // do trait em vez de encaminhar para o `&dyn FontMetrics` subjacente.
    fn vertical_glyph_variants(&self, c: char, style: &TextStyle) -> GlyphVariants {
        (*self).vertical_glyph_variants(c, style)
    }

    fn vertical_glyph_assembly(&self, c: char, style: &TextStyle) -> GlyphAssembly {
        (*self).vertical_glyph_assembly(c, style)
    }

    fn horizontal_glyph_variants(&self, c: char, style: &TextStyle) -> GlyphVariants {
        (*self).horizontal_glyph_variants(c, style)
    }

    fn horizontal_glyph_assembly(&self, c: char, style: &TextStyle) -> GlyphAssembly {
        (*self).horizontal_glyph_assembly(c, style)
    }

    // **P971** — delegação explícita (mesma lição de P906: sem override
    // aqui, o default do trait — `Pt(0.0)` — aplicar-se-ia em vez de
    // encaminhar para o backend subjacente).
    fn italics_correction(&self, glyph_id: u16, size: Pt, style: &TextStyle) -> Pt {
        (*self).italics_correction(glyph_id, size, style)
    }
    fn char_italics_correction(&self, c: char, size: Pt, style: &TextStyle) -> Pt {
        (*self).char_italics_correction(c, size, style)
    }

    fn text_ink_bounds(&self, text: &str, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        (*self).text_ink_bounds(text, size, style)
    }

    fn text_ink_bounds_signed(
        &self,
        text: &str,
        size: Pt,
        style: &TextStyle,
    ) -> (Pt, Pt) {
        (*self).text_ink_bounds_signed(text, size, style)
    }

    fn math_constants(&self, style: &TextStyle) -> MathConstants {
        (*self).math_constants(style)
    }

    fn math_family(
        &self,
        family: &crate::entities::font_list::FontNamePattern,
        style: &TextStyle,
    ) -> Option<(ecow::EcoString, bool)> {
        (*self).math_family(family, style)
    }

    fn glyph_to_char(&self, glyph_id: u16) -> Option<char> {
        (*self).glyph_to_char(glyph_id)
    }

    fn glyph_ink_bounds(&self, glyph_id: u16, size: Pt, style: &TextStyle) -> (Pt, Pt) {
        (*self).glyph_ink_bounds(glyph_id, size, style)
    }

    fn top_accent_attach(&self, c: char, size: Pt, style: &TextStyle) -> Option<Pt> {
        (*self).top_accent_attach(c, size, style)
    }

    fn math_kern(&self, c: char, style: &TextStyle) -> MathGlyphKern {
        (*self).math_kern(c, style)
    }

    fn line_content_right(&self, items: &[&FrameItem]) -> f64 {
        (*self).line_content_right(items)
    }
}

#[cfg(test)]
mod smoke {
    use super::needs_shaped_width;

    #[test]
    fn module_compila_e_carrega() {
        // V2 smoke test — submódulo extraído no Passo 96.7 (ADR-0037).
        // A cobertura funcional vive em `layout/tests.rs`.
    }

    /// P623 — devanágari denso em conjuntas precisa de shaping na medição.
    #[test]
    fn devanagari_precisa_shaped_width() {
        assert!(needs_shaped_width("धर्मक्षेत्रे"));
        assert!(needs_shaped_width("कुरुक्षेत्रे"));
        assert!(needs_shaped_width("नमस्ते"));
    }

    /// P623 — latim continua no caminho rápido.
    #[test]
    fn latim_nao_precisa_shaped_width() {
        assert!(!needs_shaped_width("Hello world"));
    }

    /// P591 — scripts contextuais já conhecidos continuam marcados.
    #[test]
    fn arabic_precisa_shaped_width() {
        assert!(needs_shaped_width("الكتاب"));
    }
}

#[cfg(test)]
mod remaining_underline_contract_tests {
    use super::*;
    struct Override;
    impl FontMetrics for Override {
        fn advance(&self, _: &str, _: Pt, _: &TextStyle) -> Pt {
            Pt(0.0)
        }
        fn vertical_metrics(&self, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(0.0), Pt(0.0))
        }
        fn cap_height(&self, _: Pt, _: &TextStyle) -> Pt {
            Pt(0.0)
        }
        fn text_edges(&self, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(0.0), Pt(0.0))
        }
        fn underline_metrics(&self, text: &str, size: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(text.len() as f64), size * 0.03125)
        }
    }
    #[test]
    fn remaining_underline_borrowed_dynamic_provider_preserves_override_and_default_is_tableless(
    ) {
        let style = TextStyle::default();
        let provider: &dyn FontMetrics = &Override;
        assert_eq!(
            provider.underline_metrics("actual", Pt(16.0), &style),
            (Pt(6.0), Pt(0.5))
        );
        assert_eq!(
            (&provider).underline_metrics("actual", Pt(16.0), &style),
            (Pt(6.0), Pt(0.5))
        );
        assert_eq!(
            FixedMetrics.underline_metrics("actual", Pt(10.0), &style),
            (Pt(2.0), Pt(0.6))
        );
    }
}

#[cfg(test)]
mod r8_superscript_contract_tests {
    use super::*;
    #[test]
    fn r8_tableless_superscript_metrics_scale_with_requested_size() {
        for size in [11.0, 17.0] {
            assert_eq!(
                FixedMetrics.text_superscript_metrics(
                    "12",
                    Pt(size),
                    &TextStyle::default()
                ),
                (Pt(size * 0.6), Pt(0.0), Pt(size * -0.5), false)
            );
        }
    }
    struct Provider;
    impl FontMetrics for Provider {
        fn advance(&self, _: &str, _: Pt, _: &TextStyle) -> Pt {
            Pt(0.0)
        }
        fn vertical_metrics(&self, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(0.0), Pt(0.0))
        }
        fn cap_height(&self, _: Pt, _: &TextStyle) -> Pt {
            Pt(0.0)
        }
        fn text_edges(&self, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(0.0), Pt(0.0))
        }
        fn advance_shaped(&self, _: &str, _: Pt, _: &TextStyle) -> Option<Pt> {
            Some(Pt(42.0))
        }
        fn text_width(&self, _: &str, _: Pt, _: &TextStyle) -> Pt {
            Pt(314.0)
        }
        fn text_superscript_metrics(
            &self,
            text: &str,
            size: Pt,
            _: &TextStyle,
        ) -> (Pt, Pt, Pt, bool) {
            (size, Pt(text.len() as f64), Pt(-3.0), true)
        }
    }
    #[test]
    fn r8_borrowed_text_measurement_preserves_explicit_provider_overrides() {
        fn measure<T: FontMetrics>(provider: T) -> (Pt, Option<Pt>) {
            (
                provider.text_width("note", Pt(11.0), &TextStyle::default()),
                provider.advance_shaped("note", Pt(11.0), &TextStyle::default()),
            )
        }
        let provider: &dyn FontMetrics = &Provider;
        assert_eq!(measure(provider), (Pt(314.0), Some(Pt(42.0))));
    }
    #[test]
    fn r8_borrowed_dynamic_superscript_provider_preserves_override() {
        fn through_generic<T: FontMetrics>(provider: T) -> (Pt, Pt, Pt, bool) {
            provider.text_superscript_metrics("12", Pt(17.0), &TextStyle::default())
        }
        let provider: &dyn FontMetrics = &Provider;
        assert_eq!(through_generic(provider), (Pt(17.0), Pt(2.0), Pt(-3.0), true));
    }
}

#[cfg(test)]
mod r10_contract_tests {
    use super::*;
    #[test]
    fn r10_default_resolved_script_run_is_a_complete_source_partition() {
        let style = TextStyle { superscript: true, ..TextStyle::default() };
        let runs = FixedMetrics.text_superscript_runs("12☃", Pt(11.0), &style);
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].0, 0.."12☃".len());
        assert_eq!(runs[0].1.size, Pt(6.6));
        assert_eq!(runs[0].1.superscript_native, Some(false));
        assert_eq!(runs[0].1.baseline_offset.resolve_pt(6.6), -5.5);
        assert_eq!(runs[0].2, Pt(0.0));
        assert_eq!(FixedMetrics.text_superscript_runs("", Pt(11.0), &style)[0].0, 0..0);
        use crate::entities::layout_types::Length;
        let tracked = TextStyle {
            superscript_size: Some(Length::em(0.5)),
            tracking: Some(Length { em: 1.0, ..Length::pt(1.0) }),
            ..style
        };
        let runs = FixedMetrics.text_superscript_runs("AB", Pt(10.0), &tracked);
        assert_eq!(runs[0].1.tracking.unwrap().resolve_pt(runs[0].1.size.0), 6.0);
    }
    struct Supplied;
    impl FontMetrics for Supplied {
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
            FixedMetrics.text_edges(s, style)
        }
        fn text_superscript_runs(
            &self,
            t: &str,
            _: Pt,
            style: &TextStyle,
        ) -> Vec<(std::ops::Range<usize>, TextStyle, Pt)> {
            vec![(0..t.len(), TextStyle { size: Pt(4.25), ..style.clone() }, Pt(2.75))]
        }
    }
    #[test]
    fn r10_borrowed_dynamic_provider_preserves_resolved_run_override() {
        let provider: &dyn FontMetrics = &Supplied;
        fn borrowed<M: FontMetrics>(
            m: M,
        ) -> Vec<(std::ops::Range<usize>, TextStyle, Pt)> {
            m.text_superscript_runs("é", Pt(17.0), &TextStyle::default())
        }
        let runs = borrowed(provider);
        assert_eq!(runs[0].0, 0..2);
        assert_eq!(runs[0].1.size, Pt(4.25));
        assert_eq!(runs[0].2, Pt(2.75));
    }
    struct Inked;
    impl FontMetrics for Inked {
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
            FixedMetrics.text_edges(s, style)
        }
        fn text_ink_bounds(&self, _: &str, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(4.42), Pt(0.11))
        }
        fn text_ink_bounds_signed(&self, _: &str, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(-1.5), Pt(2.5))
        }
        fn math_constants(&self, _: &TextStyle) -> MathConstants {
            MathConstants { upem: 1234.0, ..MathConstants::fallback() }
        }
        fn glyph_to_char(&self, glyph_id: u16) -> Option<char> {
            (glyph_id == 7).then_some('x')
        }
        fn glyph_ink_bounds(&self, _: u16, _: Pt, _: &TextStyle) -> (Pt, Pt) {
            (Pt(7.5), Pt(2.5))
        }
        fn top_accent_attach(&self, _: char, _: Pt, _: &TextStyle) -> Option<Pt> {
            Some(Pt(1.25))
        }
        fn math_kern(&self, _: char, _: &TextStyle) -> MathGlyphKern {
            let mut kern = MathGlyphKern::default();
            kern.top_right.records.push(
                crate::entities::glyph_variants::MathKernRecord {
                    correction_height: None,
                    kern_value: 3.0,
                },
            );
            kern
        }
        fn line_content_right(&self, _: &[&FrameItem]) -> f64 {
            99.0
        }
    }
    #[test]
    fn measure_borrowed_dynamic_provider_preserves_ink_and_math_overrides() {
        let provider: &dyn FontMetrics = &Inked;
        fn through<T: FontMetrics>(provider: T) {
            let style = TextStyle::default();
            assert_eq!(
                provider.text_ink_bounds("x", Pt(10.0), &style),
                (Pt(4.42), Pt(0.11))
            );
            assert_eq!(
                provider.text_ink_bounds_signed("x", Pt(10.0), &style),
                (Pt(-1.5), Pt(2.5))
            );
            assert_eq!(provider.math_constants(&style).upem, 1234.0);
            assert_eq!(provider.glyph_to_char(7), Some('x'));
            assert_eq!(
                provider.glyph_ink_bounds(7, Pt(10.0), &style),
                (Pt(7.5), Pt(2.5))
            );
            assert_eq!(provider.top_accent_attach('x', Pt(10.0), &style), Some(Pt(1.25)));
            assert_eq!(
                provider.math_kern('x', &style).top_right.records[0].kern_value,
                3.0
            );
            assert_eq!(provider.line_content_right(&[]), 99.0);
        }
        through(provider);
    }
}

#[cfg(test)]
mod metric_epoch_tests {
    use super::*;
    use std::sync::Arc;
    #[test]
    fn metric_epoch_default_provider_and_exact_owned_pair() {
        assert!(FixedMetrics.physical_epoch().is_none());
        let provider = Arc::new(());
        let dependency = Arc::new(());
        let a = MetricEpoch::new(provider.clone(), dependency.clone());
        assert!(a.same(&a.clone()));
        assert!(!a.same(&MetricEpoch::new(Arc::new(()), dependency)));
        assert!(!a.same(&MetricEpoch::new(provider, Arc::new(()))));
    }
}

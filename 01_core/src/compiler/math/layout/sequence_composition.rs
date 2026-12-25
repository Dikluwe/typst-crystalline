//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/math/layout/sequence_composition.md
//! @prompt-hash 5e4481b2
//! @layer L1
//! @updated 2026-10-31

use super::*;
use crate::entities::math_class::MathClass;

struct RowAtom {
    width: f64,
    gap: f64,
    ascent: f64,
    descent: f64,
    classes: (MathClass, MathClass),
}

type RowParts = (Vec<MathBox>, Vec<f64>, Vec<(MathClass, MathClass)>, Vec<Content>);

impl RowAtom {
    fn new(b: &MathBox, gap: f64, classes: (MathClass, MathClass)) -> Self {
        Self {
            width: b.width,
            gap,
            ascent: b.ascent,
            descent: b.descent,
            classes,
        }
    }
}

impl<'a, M: FontMetrics> MathLayouter<'a, M> {
    pub(super) fn layout_symbol(&self, text: &EcoString, style: &TextStyle) -> MathBox {
        use unicode_segmentation::UnicodeSegmentation;
        let glyphs: Vec<Content> = text
            .graphemes(true)
            .map(|cluster| Content::MathIdent(cluster.into()))
            .collect();
        self.layout_sequence(&glyphs, style)
    }

    pub(super) fn layout_sequence(
        &self,
        nodes: &[Content],
        style: &TextStyle,
    ) -> MathBox {
        let expanded = self.lr_multiline_nodes(nodes, style);
        let nodes = expanded.as_deref().unwrap_or(nodes);
        if grid_composition::has_linebreak(nodes) {
            self.layout_grid_on_last_edge(nodes, style).0
        } else if self.block && needs_grid_layout(nodes) {
            self.layout_grid(nodes, style)
        } else {
            let (boxes, gaps, _, _) = self.row_parts(nodes, style);
            self.hconcat_spaced(boxes, &gaps)
        }
    }

    pub(super) fn row_fragments(
        &self,
        nodes: &[Content],
        style: &TextStyle,
    ) -> Vec<super::InlineFragment> {
        let expanded = self.lr_multiline_nodes(nodes, style);
        let nodes = expanded.as_deref().unwrap_or(nodes);
        if grid_composition::has_linebreak(nodes) || self.block {
            return Vec::new();
        }
        let Some(atoms) = self.row_atoms(nodes, style) else {
            return Vec::new();
        };
        let mut fragments = Vec::new();
        let mut start = 0.0_f64;
        let mut ascent = 0.0_f64;
        let mut descent = 0.0_f64;
        let mut x = 0.0_f64;
        for (index, atom) in atoms.iter().enumerate() {
            x += atom.gap;
            ascent = ascent.max(atom.ascent);
            descent = descent.max(atom.descent);
            x += atom.width;
            let Some(next) = atoms.get(index + 1) else {
                continue;
            };
            let class = atom.classes.1;
            let cut = if class == MathClass::Binary {
                next.classes.0 != MathClass::Closing
            } else if class == MathClass::Relation {
                !matches!(next.classes.0, MathClass::Relation | MathClass::Closing)
            } else {
                false
            };
            if cut {
                fragments.push(super::InlineFragment { start, end: x, ascent, descent });
                start = x + next.gap;
                ascent = 0.0;
                descent = 0.0;
            }
        }
        if fragments.is_empty() {
            return fragments;
        }
        fragments.push(super::InlineFragment { start, end: x, ascent, descent });
        fragments
    }

    fn row_atoms(&self, nodes: &[Content], style: &TextStyle) -> Option<Vec<RowAtom>> {
        let (boxes, gaps, classes, views) = self.row_parts(nodes, style);
        if classes.len() != boxes.len() || views.len() != boxes.len() {
            return None;
        }
        let mut atoms = Vec::new();
        for (index, ((b, classes), view)) in
            boxes.iter().zip(classes).zip(views).enumerate()
        {
            let gap = index
                .checked_sub(1)
                .and_then(|previous| gaps.get(previous).copied())
                .unwrap_or(0.0);
            self.push_atoms(&view, b, gap, classes, style, &mut atoms);
        }
        Some(atoms)
    }

    fn push_atoms(
        &self,
        content: &Content,
        whole: &MathBox,
        gap: f64,
        classes: (MathClass, MathClass),
        style: &TextStyle,
        atoms: &mut Vec<RowAtom>,
    ) {
        if let Some(inner) = self.fence_atoms(content, classes, style) {
            let width: f64 = inner.iter().map(|atom| atom.gap + atom.width).sum();
            if (width - whole.width).abs() < 1e-6 {
                atoms.extend(inner.into_iter().enumerate().map(|(index, mut atom)| {
                    if index == 0 {
                        atom.gap += gap;
                    }
                    atom
                }));
                return;
            }
        }
        atoms.push(RowAtom::new(whole, gap, classes));
    }

    fn fence_atoms(
        &self,
        content: &Content,
        classes: (MathClass, MathClass),
        style: &TextStyle,
    ) -> Option<Vec<RowAtom>> {
        let (open, body, close) = self.fence_parts(content, style)?;
        let mut atoms = Vec::new();
        if let Some(open) = &open {
            atoms.push(RowAtom::new(open, 0.0, (classes.0, MathClass::Opening)));
        }
        let inner = match body.source_body() {
            Content::MathSequence(nodes)
                if !grid_composition::has_linebreak(nodes)
                    && !needs_grid_layout(nodes) =>
            {
                self.row_atoms(nodes, style)?
            }
            _ => {
                let whole = self.layout_node(&body, style);
                let mut single = Vec::new();
                let body_classes = spacing::node_math_class(&body);
                self.push_atoms(&body, &whole, 0.0, body_classes, style, &mut single);
                single
            }
        };
        atoms.extend(inner);
        if let Some(close) = &close {
            atoms.push(RowAtom::new(close, 0.0, (MathClass::Closing, classes.1)));
        }
        Some(atoms)
    }

    fn row_parts(&self, nodes: &[Content], style: &TextStyle) -> RowParts {
        {
            let mut flat = Vec::new();
            flatten_math_sequence_nodes(nodes, &mut flat);

            let mut source_space = false;
            let mut space_before: Vec<bool> = Vec::new();
            let mut filtered: Vec<Content> = Vec::new();
            for n in flat {
                if matches!(n.source_body(), Content::Space) {
                    source_space = true;
                } else if !matches!(
                    n.source_body(),
                    Content::MathAlignPoint(_) | Content::Linebreak(_)
                ) {
                    space_before.push(source_space);
                    source_space = false;
                    filtered.push(n);
                }
            }
            // **P1132m** — `HElem(..., weak:true)` colapsa nas bordas do
            // run. `dif` usa exactamente esse prefixo fino: preserva-o entre
            // dois itens, mas não cria margem em `$dif x$`.
            let is_weak_hspace =
                |n: &Content| matches!(n.source_body(), Content::HSpace(e) if e.weak);
            let first_material = filtered.iter().position(|n| !is_weak_hspace(n));
            let last_material = filtered.iter().rposition(|n| !is_weak_hspace(n));
            if let (Some(first), Some(last)) = (first_material, last_material) {
                (filtered, space_before) = filtered
                    .into_iter()
                    .zip(space_before)
                    .enumerate()
                    .filter_map(|(i, pair)| {
                        (!is_weak_hspace(&pair.0) || (i > first && i < last))
                            .then_some(pair)
                    })
                    .unzip();
            } else {
                filtered.clear();
                space_before.clear();
            }
            // P1293 — vista transitória de layout: um separador
            // pontuacional `MathText` com whitespace terminal e irmão
            // material seguinte conserva a pontuação, mas não materializa o
            // mesmo limite duas vezes (avanço textual + gap de classe). O
            // payload original permanece intocado.
            let normalized: Vec<(Content, bool)> = filtered
                .iter()
                .enumerate()
                .map(|(index, node)| {
                    let has_next_material =
                        filtered[index + 1..].iter().any(
                            |next| !match next.source_body() {
                                Content::Empty => true,
                                Content::HSpace(e) if e.weak => true,
                                Content::Source(_)
                                | Content::ShowRecipe(_)
                                | Content::Realized(_)
                                | Content::Located(_)
                                | Content::Text(_)
                                | Content::Space
                                | Content::SpaceFromNewline
                                | Content::Parbreak
                                | Content::Sequence(_)
                                | Content::HtmlElem(_)
                                | Content::HtmlFrame(_)
                                | Content::Par { .. }
                                | Content::Heading(_)
                                | Content::Title(_)
                                | Content::Strong(_)
                                | Content::Emph(_)
                                | Content::Raw(_)
                                | Content::ListItem(_)
                                | Content::EnumItem(_)
                                | Content::Link(_)
                                | Content::Equation(_)
                                | Content::MathSequence(_)
                                | Content::Symbol(_)
                                | Content::MathIdent(_)
                                | Content::MathText(_)
                                | Content::MathFrac(_)
                                | Content::MathAttach(_)
                                | Content::MathPrimes(_)
                                | Content::MathRoot(_)
                                | Content::MathStretch(_)
                                | Content::MathDelimited(_)
                                | Content::MathLr(_)
                                | Content::MathMid(_)
                                | Content::MathOverbrace(_)
                                | Content::MathUnderbrace(_)
                                | Content::MathUnderbracket(_)
                                | Content::MathUnderparen(_)
                                | Content::MathUndershell(_)
                                | Content::MathOverbracket(_)
                                | Content::MathOverparen(_)
                                | Content::MathOvershell(_)
                                | Content::MathAlignPoint(_)
                                | Content::Linebreak(_)
                                | Content::MathMatrix(_)
                                | Content::MathCases(_)
                                | Content::MathAccent(_)
                                | Content::MathCancel(_)
                                | Content::MathUnderline(_)
                                | Content::MathOverline(_)
                                | Content::MathVec(_)
                                | Content::MathClassOverride(_)
                                | Content::MathLimitsOverride(_)
                                | Content::MathUnderover(_)
                                | Content::MathOp(_)
                                | Content::MathStyled(_)
                                | Content::Label(_)
                                | Content::Ref(_)
                                | Content::CounterDisplay(_)
                                | Content::CounterUpdate(_)
                                | Content::Outline(_)
                                | Content::OutlineEntry(_)
                                | Content::Figure(_)
                                | Content::FigureCaption(_)
                                | Content::Image(_)
                                | Content::Shape(_)
                                | Content::Curve(_)
                                | Content::Transform(_)
                                | Content::Grid(_)
                                | Content::GridHeader(_)
                                | Content::GridFooter(_)
                                | Content::GridCell(_)
                                | Content::SetPage(_)
                                | Content::PageRun(_)
                                | Content::Align(_)
                                | Content::Place(_)
                                | Content::Flush(_)
                                | Content::Styled(_)
                                | Content::Divider(_)
                                | Content::Terms(_)
                                | Content::TermItem(_)
                                | Content::Quote(_)
                                | Content::Document { .. }
                                | Content::Asset { .. }
                                | Content::SmartQuote(_)
                                | Content::PdfAttach(_)
                                | Content::PdfArtifact(_)
                                | Content::Underline(_)
                                | Content::Strike(_)
                                | Content::Overline(_)
                                | Content::SmallCaps { .. }
                                | Content::Pad(_)
                                | Content::Hide(_)
                                | Content::HSpace(_)
                                | Content::VSpace(_)
                                | Content::Pagebreak(_)
                                | Content::Colbreak(_)
                                | Content::Stack(_)
                                | Content::Boxed(_)
                                | Content::Block(_)
                                | Content::TableCell(_)
                                | Content::Bibliography(_)
                                | Content::Cite(_)
                                | Content::Footnote(_)
                                | Content::FootnoteEntry(_)
                                | Content::TableHeader(_)
                                | Content::TableFooter(_)
                                | Content::GridHLine(_)
                                | Content::GridVLine(_)
                                | Content::TableHLine(_)
                                | Content::TableVLine(_)
                                | Content::Table(_)
                                | Content::Repeat(_)
                                | Content::Columns(_)
                                | Content::Metadata(_)
                                | Content::State(_)
                                | Content::StateUpdate(_)
                                | Content::StateDisplay(_)
                                | Content::CounterDisplayCallback(_)
                                | Content::ContextBlock(_)
                                | Content::Dynamic(_) => false,
                            },
                        );
                    let Content::MathText(text) = node.source_body() else {
                        return (node.clone(), false);
                    };
                    let trimmed = text.trim_end_matches(char::is_whitespace);
                    let is_punctuation = !trimmed.is_empty()
                        && trimmed.chars().all(|c| {
                            matches!(
                                crate::entities::math_class::default_math_class(c),
                                Some(crate::entities::math_class::MathClass::Punctuation)
                            )
                        });
                    if has_next_material && trimmed.len() != text.len() && is_punctuation
                    {
                        (
                            Content::MathText(trimmed.into())
                                .with_source_span(node.source_span()),
                            true,
                        )
                    } else {
                        (node.clone(), false)
                    }
                })
                .collect();
            let layout_view: Vec<Content> =
                normalized.iter().map(|(node, _)| node.clone()).collect();
            // A vista de classes impede que o fallback de item textual
            // reintroduza o whitespace que acabou de ser normalizado. A
            // caixa desenhada continua a ser a original em `layout_view`.
            let mut spacing_view = layout_view.clone();
            for (index, (_, was_normalized)) in normalized.iter().enumerate() {
                if !was_normalized {
                    continue;
                }
                if let Some(next) = spacing_view.get(index + 1) {
                    if let Content::Text(text) = next.source_body() {
                        let replacement = Content::MathText(text.clone())
                            .with_source_span(next.source_span());
                        spacing_view[index + 1] = replacement;
                    }
                }
            }
            let spacing_view: Vec<Content> = spacing_view
                .into_iter()
                .zip(space_before)
                .flat_map(|(node, space)| {
                    space.then_some(Content::Space).into_iter().chain([node])
                })
                .collect();
            let text_space_pt = self.metrics.advance(" ", style.size, style).val();
            let gaps = spacing::compute_gaps(
                &spacing_view,
                style.size.val(),
                style.math_script
                    || matches!(
                        style.math_size,
                        MathSize::Script | MathSize::ScriptScript
                    ),
                text_space_pt,
            );
            let classes = spacing::effective_classes(&spacing_view);
            let boxes: Vec<MathBox> =
                layout_view.iter().map(|n| self.layout_node(n, style)).collect();
            (boxes, gaps, classes, layout_view)
        }
    }

    /// Concatenação horizontal: posiciona MathBoxes lado a lado, sem
    /// espaçamento extra entre eles (abertura+corpo+fecho de delimitadores
    /// — a regra de classe já dá 0pt aí, ADR-0108 P772y).
    pub(super) fn hconcat(&self, boxes: Vec<MathBox>) -> MathBox {
        self.hconcat_spaced(boxes, &[])
    }

    /// Concatenação horizontal com espaçamento extra entre boxes
    /// consecutivas — `gaps[i]` é o espaço (pt) inserido entre a box `i` e
    /// a box `i + 1`. `gaps` mais curto que `boxes.len() - 1` trata os
    /// gaps em falta como 0 (P772y — tabela de espaçamento por MathClass).
    pub(super) fn hconcat_spaced(&self, boxes: Vec<MathBox>, gaps: &[f64]) -> MathBox {
        let mut x = 0.0_f64;
        let mut ascent = 0.0_f64;
        let mut descent = 0.0_f64;
        let mut items = Vec::new();

        for (i, b) in boxes.into_iter().enumerate() {
            if i > 0 {
                x += gaps.get(i - 1).copied().unwrap_or(0.0);
            }
            ascent = ascent.max(b.ascent);
            descent = descent.max(b.descent);
            for mut item in b.items {
                match item {
                    FrameItem::TextSeparator { ref mut pos, .. }
                    | FrameItem::Text { ref mut pos, .. } => {
                        pos.x = Pt(pos.x.val() + x);
                    }
                    FrameItem::TextShaped { ref mut pos, .. } => {
                        pos.x = Pt(pos.x.val() + x);
                    }
                    FrameItem::Line { ref mut start, ref mut end, .. } => {
                        start.x = Pt(start.x.val() + x);
                        end.x = Pt(end.x.val() + x);
                    }
                    FrameItem::Glyph { ref mut pos, .. } => {
                        pos.x = Pt(pos.x.val() + x);
                    }
                    FrameItem::Image { ref mut pos, ref mut clip_rect, .. } => {
                        pos.x = Pt(pos.x.val() + x);
                        if let Some(rect) = clip_rect {
                            rect.x = Pt(rect.x.val() + x);
                        }
                    }
                    // **P994** — formas OCORREM desde P994 (borda de
                    // `box()` embutido, achatada por `layout_external`);
                    // deslocar em X como as outras variantes posicionadas.
                    FrameItem::Shape { ref mut pos, .. } => {
                        pos.x = Pt(pos.x.val() + x);
                    }
                    // **P994** — grupos OCORREM desde P994 (conteúdo externo
                    // embutido via `layout_external`); deslocar em X como as
                    // outras variantes posicionadas.
                    FrameItem::Group { ref mut pos, .. } => {
                        pos.x = Pt(pos.x.val() + x);
                    }
                    FrameItem::Link { .. } => {} // links não ocorrem em contexto math
                    FrameItem::TextReplacement { ref mut items, .. }
                    | FrameItem::Semantic { ref mut items, .. } => {
                        for child in items {
                            *child = offset_item(child.clone(), Pt(x), Pt(0.0));
                        }
                    }
                }
                items.push(item);
            }
            x += b.width;
        }

        MathBox { width: x, ascent, descent, items }
    }
}

/// The equation body as math layout reads it: the space elements of each math
/// sequence carry no geometry, so the view leaves them out.
pub(super) fn without_math_spaces(body: &Content) -> Content {
    let is_space = |mut node: &Content| loop {
        match node.source_body() {
            Content::ShowRecipe(recipe) => node = &recipe.body,
            Content::Located(located) => node = &located.body,
            Content::Realized(realized) => node = &realized.visual,
            other => break matches!(other, Content::Space | Content::SpaceFromNewline),
        }
    };
    let strip = |content: &Content| -> crate::entities::source_result::SourceResult<
        Option<Content>,
    > {
        let Content::MathSequence(nodes) = content else {
            return Ok(None);
        };
        if !nodes.iter().any(is_space) {
            return Ok(None);
        }
        let material: Vec<&Content> =
            nodes.iter().filter(|node| !is_space(node)).collect();
        let mut kept: Vec<Content> = Vec::with_capacity(material.len());
        let mut index = 0;
        let mut spaced_gap = false;
        for node in nodes.iter() {
            if is_space(node) {
                spaced_gap = index > 0;
                continue;
            }
            if spaced_gap {
                let previous = material[index - 1];
                let boundary = |item: &Content| {
                    matches!(
                        item.source_body(),
                        Content::MathAlignPoint(_) | Content::Linebreak(_)
                    )
                };
                if !boundary(previous)
                    && !boundary(node)
                    && (spacing::may_be_spaced(previous) || spacing::may_be_spaced(node))
                {
                    kept.push(Content::Space);
                }
            }
            spaced_gap = false;
            kept.push(node.clone());
            index += 1;
        }
        Ok(Some(match kept.len() {
            0 => Content::Empty,
            1 => kept.remove(0),
            _ => Content::MathSequence(kept.into()),
        }))
    };
    // The body of a box or a block is laid out outside math and keeps its spaces.
    body.map_content_pre(&mut |node| {
        if matches!(node, Content::Boxed(_) | Content::Block(_)) {
            return Ok(Some(node.clone()));
        }
        let Content::MathSequence(nodes) = node else {
            return Ok(None);
        };
        let inner = Content::MathSequence(
            nodes.iter().map(without_math_spaces).collect::<Vec<_>>().into(),
        );
        Ok(Some(strip(&inner)?.unwrap_or(inner)))
    })
    .unwrap_or_else(|_| body.clone())
}

#[cfg(test)]
mod smoke {
    #[test]
    fn modulo_compila_e_carrega() {}
}

#[cfg(test)]
mod source_space_tests {
    use super::*;

    #[test]
    fn math_spaces_stay_in_the_body_of_a_box() {
        use crate::entities::corners::Corners;
        use crate::entities::elements::boxed::BoxedElem;
        use crate::entities::layout_types::Length;
        use crate::entities::sides::Sides;
        let ident = |name: &str| Content::MathIdent(name.into());
        let body =
            Content::MathSequence(vec![ident("x"), Content::Space, ident("y")].into());
        let boxed = Content::Boxed(std::sync::Arc::new(BoxedElem {
            extra: Default::default(),
            body,
            width: None,
            width_fraction: None,
            height: None,
            inset: Sides::uniform(Length::ZERO),
            baseline: Length::ZERO,
            outset: Sides::uniform(Length::ZERO),
            radius: Corners::uniform(Length::ZERO),
            clip: false,
            fill: None,
            stroke: None,
        }));
        let row = Content::MathSequence(vec![ident("a"), boxed.clone()].into());
        assert_eq!(without_math_spaces(&row), row);
    }

    #[test]
    fn math_spaces_leave_the_layout_view_only() {
        let ident = |name: &str| Content::MathIdent(name.into());
        let colon = Content::MathText(":".into());
        let spaced = Content::MathSequence(
            vec![ident("a"), Content::Space, colon.clone(), Content::Space, ident("b")]
                .into(),
        );
        let plain = Content::MathSequence(vec![ident("a"), colon, ident("b")].into());
        assert_eq!(without_math_spaces(&spaced), plain);
        let nested = Content::math_frac(
            Content::MathSequence(vec![ident("x"), Content::Space].into()),
            Content::sequence(vec![
                Content::text("p"),
                Content::Space,
                Content::text("q"),
            ]),
        );
        assert_eq!(
            without_math_spaces(&nested),
            Content::math_frac(
                ident("x"),
                Content::sequence(vec![
                    Content::text("p"),
                    Content::Space,
                    Content::text("q")
                ]),
            )
        );
        let realized_space = Content::Realized(std::sync::Arc::new(
            crate::entities::content::RealizedContent {
                original: Content::Space,
                visual: Content::Space,
            },
        ));
        let captured =
            Content::MathSequence(vec![ident("a"), realized_space, ident("b")].into());
        assert_eq!(
            without_math_spaces(&captured),
            Content::MathSequence(vec![ident("a"), ident("b")].into())
        );
    }

    #[test]
    fn a_space_stays_beside_an_item_that_may_be_spaced() {
        let ident = |name: &str| Content::MathIdent(name.into());
        let spaced = Content::MathSequence(
            vec![
                ident("a"),
                Content::Space,
                Content::text("xy"),
                Content::SpaceFromNewline,
                ident("b"),
            ]
            .into(),
        );
        assert_eq!(
            without_math_spaces(&spaced),
            Content::MathSequence(
                vec![
                    ident("a"),
                    Content::Space,
                    Content::text("xy"),
                    Content::Space,
                    ident("b")
                ]
                .into()
            )
        );
    }

    #[test]
    fn text_before_a_delimiter_keeps_its_own_width() {
        use crate::compiler::layout::FixedMetrics;
        let style = TextStyle::regular(Pt(10.0));
        let ml = MathLayouter::new(&FixedMetrics, false, &style);
        let text = Content::text("frac");
        let group = Content::math_delimited('(', Content::MathIdent("x".into()), ')');
        let row = ml.layout_sequence(&[text.clone(), group.clone()], &style);
        let parts =
            ml.layout_node(&text, &style).width + ml.layout_node(&group, &style).width;
        assert!((row.width - parts).abs() < 1e-9, "{} vs {}", row.width, parts);
    }
}

#[cfg(test)]
mod nested_linebreak_tests {
    use super::*;
    use crate::compiler::layout::FixedMetrics;

    #[test]
    fn nested_rows_sit_on_their_bottom_edge_inline_and_in_blocks() {
        let style = TextStyle::regular(Pt(10.0));
        let nodes = vec![
            Content::MathText("a".into()),
            Content::linebreak(),
            Content::MathText("b".into()),
        ];
        for block in [false, true] {
            let ml = MathLayouter::new(&FixedMetrics, block, &style);
            let row = ml.layout_node(&Content::MathText("a".into()), &style);
            let stacked = ml.layout_sequence(&nodes, &style);
            assert!(stacked.descent.abs() < 1e-9, "block {block}: {}", stacked.descent);
            assert!(
                stacked.ascent > row.ascent + row.descent,
                "block {block}: {} vs {}",
                stacked.ascent,
                row.ascent + row.descent
            );
        }
    }
}

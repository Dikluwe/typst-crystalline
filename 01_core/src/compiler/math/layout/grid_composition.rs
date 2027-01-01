//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/math/layout/grid_composition.md
//! @prompt-hash 08c90b61
//! @layer L1
//! @updated 2026-10-01

use super::*;

impl<'a, M: FontMetrics> MathLayouter<'a, M> {
    /// Grelha 2D generalizada — usada por `layout_grid` e `MathMatrix`.
    ///
    /// Duas passagens:
    ///   1. Mede todas as células → largura máxima por coluna.
    ///   2. Posiciona com essas larguras + `column_gap` entre colunas.
    #[cfg(test)]
    pub(super) fn layout_grid_rows(
        &self,
        rows: &[Vec<Content>],
        align: GridAlign,
        column_gap: Pt,
        row_gap: Pt,
        style: &TextStyle,
    ) -> MathBox {
        let n_cols = rows.iter().map(|row| row.len()).max().unwrap_or(0);
        // ── Passagem 1: medir todas as células ────────────────────────────
        let grid_boxes: Vec<Vec<MathBox>> = rows
            .iter()
            .map(|row| row.iter().map(|cell| self.layout_node(cell, style)).collect())
            .collect();
        let _ = n_cols;
        self.layout_grid_boxes(grid_boxes, align, column_gap, row_gap, &[], style)
    }

    /// **P825** — passagem 2 de `layout_grid_rows` (posicionamento de uma
    /// grelha já medida), extraída para que `matrix.rs` possa ajustar as
    /// `MathBox` medidas antes de posicionar (incorporar o espaçamento de
    /// classe do limite `&` na largura da célula par — paridade vanilla
    /// `run.rs:76-94`).
    ///
    /// `align_boundaries[r][i] == true` marca que o limite **antes** da
    /// célula `i` da linha `r` foi produzido por um `&` — esse limite não
    /// leva `column_gap` (o espaçamento já está na largura da célula à
    /// esquerda). Slice vazio = nenhum limite de alinhamento.
    pub(super) fn layout_grid_boxes(
        &self,
        grid_boxes: Vec<Vec<MathBox>>,
        align: GridAlign,
        column_gap: Pt,
        row_gap: Pt,
        align_boundaries: &[Vec<bool>],
        style: &TextStyle,
    ) -> MathBox {
        self.place_grid_boxes(
            grid_boxes,
            align,
            column_gap,
            row_gap,
            align_boundaries,
            style,
            true,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn place_grid_boxes(
        &self,
        grid_boxes: Vec<Vec<MathBox>>,
        align: GridAlign,
        column_gap: Pt,
        row_gap: Pt,
        align_boundaries: &[Vec<bool>],
        style: &TextStyle,
        parenthesis_floor: bool,
    ) -> MathBox {
        let n_cols = grid_boxes.iter().map(|row| row.len()).max().unwrap_or(0);
        if n_cols == 0 {
            return MathBox {
                width: 0.0,
                ascent: 0.0,
                descent: 0.0,
                items: vec![],
            };
        }

        let mut col_widths = vec![0.0_f64; n_cols];
        for row in &grid_boxes {
            for (col_idx, cell_box) in row.iter().enumerate() {
                col_widths[col_idx] = col_widths[col_idx].max(cell_box.width);
            }
        }

        // **P921/P923** — piso de altura por linha: cada linha fica no mínimo
        // tão alta quanto um `(` sintético em estilo de denominador (vanilla,
        // `table.rs:67-85`: "pad ascent/descent with the paren's, to ensure
        // that normal matrices are aligned with others unless they are way
        // too big"). O tamanho do `(` é o do estilo de denominador do ambiente
        // exterior. Quando `layout_grid_boxes` é chamado por matrizes/cases
        // (P923), o `style` recebido já é esse estilo de denominador
        // (**P945**: via `denominator_style` — descida por nível MathSize,
        // `_comum.md` §P945), pelo que não se aplica o factor outra vez.
        let (paren_ascent, paren_descent) = if parenthesis_floor {
            let paren_style = TextStyle { cramped: true, ..style.clone() };
            let paren_box = self.layout_text_node(&EcoString::from("("), &paren_style);
            (paren_box.ascent, paren_box.descent)
        } else {
            (0.0, 0.0)
        };

        // ── Passagem 2: posicionar células ────────────────────────────────
        let mut all_items: Vec<FrameItem> = Vec::new();
        let gap = column_gap.val();

        let total_ascent = grid_boxes
            .first()
            .map(|row| row.iter().map(|b| b.ascent).fold(0.0, f64::max).max(paren_ascent))
            .unwrap_or(0.0);
        let mut total_descent = grid_boxes
            .first()
            .map(|row| self.row_descent(row, parenthesis_floor, paren_descent))
            .unwrap_or(0.0);

        let n_rows = grid_boxes.len();
        let mut row_baselines = vec![0.0_f64; n_rows];
        let mut cur_baseline = 0.0_f64;
        for row_idx in 0..n_rows {
            row_baselines[row_idx] = cur_baseline;
            if row_idx + 1 < n_rows {
                let row_descent = self.row_descent(
                    &grid_boxes[row_idx],
                    parenthesis_floor,
                    paren_descent,
                );
                let next_row = &grid_boxes[row_idx + 1];
                let next_row_ascent = next_row
                    .iter()
                    .map(|b| b.ascent)
                    .fold(0.0, f64::max)
                    .max(paren_ascent);
                let next_row_descent =
                    self.row_descent(next_row, parenthesis_floor, paren_descent);
                let advance = row_descent + row_gap.val() + next_row_ascent;
                cur_baseline += advance;
                total_descent += row_gap.val() + next_row_ascent + next_row_descent;
            }
        }

        let mut col_offsets = vec![0.0_f64; n_cols];
        let mut cur_col_x = 0.0_f64;
        for col_idx in 0..n_cols {
            col_offsets[col_idx] = cur_col_x;
            cur_col_x += col_widths[col_idx];
            if col_idx + 1 < n_cols {
                cur_col_x += gap;
            }
        }
        let max_row_width = cur_col_x;

        if matches!(align, GridAlign::Center) {
            // **P1121**: Para matrizes matemáticas (GridAlign::Center), o vanilla emite
            // os nós por colunas (Coluna 0 inteira top-to-bottom, Coluna 1 top-to-bottom...).
            for col_idx in 0..n_cols {
                let col_w = col_widths[col_idx];
                let cursor_x = col_offsets[col_idx];
                for row_idx in 0..n_rows {
                    if let Some(cell_box) = grid_boxes[row_idx].get(col_idx) {
                        let cell_x = cursor_x + (col_w - cell_box.width) / 2.0;
                        let dy = row_baselines[row_idx];
                        for item in cell_box.items.clone() {
                            all_items.push(offset_item(item, Pt(cell_x), Pt(dy)));
                        }
                    }
                }
            }
        } else {
            let mut baseline_offset = 0.0_f64;
            for (row_idx, row) in grid_boxes.iter().enumerate() {
                let mut cursor_x = 0.0_f64;
                for (col_idx, cell_box) in row.iter().enumerate() {
                    let col_w = if col_idx < n_cols { col_widths[col_idx] } else { 0.0 };
                    let cell_x = match align {
                        GridAlign::Alternating => {
                            if col_idx % 2 == 0 {
                                cursor_x + (col_w - cell_box.width)
                            } else {
                                cursor_x
                            }
                        }
                        GridAlign::Center => cursor_x + (col_w - cell_box.width) / 2.0,
                        GridAlign::Left => cursor_x,
                        GridAlign::Right => cursor_x + (col_w - cell_box.width),
                    };
                    let dy = baseline_offset;
                    for item in cell_box.items.clone() {
                        all_items.push(offset_item(item, Pt(cell_x), Pt(dy)));
                    }
                    cursor_x += col_w;
                    if col_idx + 1 < n_cols {
                        let is_align_boundary = align_boundaries
                            .get(row_idx)
                            .and_then(|marks| marks.get(col_idx + 1))
                            .copied()
                            .unwrap_or(false);
                        if !is_align_boundary {
                            cursor_x += gap;
                        }
                    }
                }
                if row_idx + 1 < grid_boxes.len() {
                    let line_gap = row_gap.val();
                    let next_row = &grid_boxes[row_idx + 1];
                    let row_descent =
                        self.row_descent(row, parenthesis_floor, paren_descent);
                    let next_row_ascent = next_row
                        .iter()
                        .map(|b| b.ascent)
                        .fold(0.0, f64::max)
                        .max(paren_ascent);
                    let advance = row_descent + line_gap + next_row_ascent;
                    baseline_offset += advance;
                }
            }
        }

        // P825 — sem limites de alinhamento, a largura é a fórmula
        // clássica (colunas + gap fixo), preservando o comportamento
        // anterior para grelhas irregulares; com limites `&`, é a maior
        // largura de linha real (os gaps variam por limite).
        let total_width = if align_boundaries.is_empty() {
            col_widths.iter().sum::<f64>() + n_cols.saturating_sub(1) as f64 * gap
        } else {
            max_row_width
        };

        MathBox {
            width: total_width,
            ascent: total_ascent,
            descent: total_descent,
            items: all_items,
        }
    }

    /// Layout em grelha 2D para equações com `&` e/ou `\\`.
    ///
    /// **P991** — o alinhamento depende de existir algum `&` nos nós de
    /// origem (`n_cols > 1`, o mesmo valor usado para `align_boundaries`):
    /// com `&`, alinhamento alternado (colunas pares à direita, ímpares à
    /// esquerda), paridade `run.rs::stack_rows` quando `has_alignment`;
    /// sem `&` (só `\\`, ex.: `(n \\ k)`), `GridAlign::Center` em equações
    /// de bloco e o início da linha em equações inline (alinhamento usado
    /// por `stack_rows` quando `!has_alignment`). Ver `_comum.md` §P991.
    ///
    /// Sem espaço extra entre colunas (o espaçamento de limite `&`, quando
    /// aplicável, é incorporado na largura da célula esquerda — ver
    /// abaixo). **P967b** — todos os limites produzidos por
    /// `partition_grid` são limites `&` por construção: o espaçamento do
    /// limite (`align_boundary_spacing`, com o fallback de item espaçado de
    /// P903 — ex.: espaço de texto antes de uma anotação entre aspas) é
    /// incorporado na largura da célula esquerda, mesmo modelo de P825 para
    /// matrizes. Antes de P967b passava `&[]` (boundary gap = 0) e as
    /// anotações colavam ao fim da célula ("9dado"). Ver `_comum.md` §P967b.
    fn row_descent(&self, row: &[MathBox], matrix: bool, floor: f64) -> f64 {
        if matrix {
            return row.iter().map(|b| b.descent).fold(0.0, f64::max).max(floor);
        }
        row.iter()
            .filter(|b| !b.items.is_empty())
            .map(|b| self.floating_descent(b, 1).unwrap_or(b.descent))
            .reduce(f64::max)
            .unwrap_or(0.0)
    }

    pub(super) fn layout_grid(&self, nodes: &[Content], style: &TextStyle) -> MathBox {
        self.layout_grid_with_baselines(nodes, style).0
    }

    pub(super) fn layout_grid_on_last_edge(
        &self,
        nodes: &[Content],
        style: &TextStyle,
    ) -> (MathBox, Vec<f64>) {
        let (math_box, baselines) = self.layout_grid_with_baselines(nodes, style);
        let shift = math_box.descent;
        let height = math_box.ascent + math_box.descent;
        let rebased = with_ascent(math_box, height);
        (rebased, baselines.into_iter().map(|baseline| baseline - shift).collect())
    }

    pub(super) fn layout_grid_with_baselines(
        &self,
        nodes: &[Content],
        style: &TextStyle,
    ) -> (MathBox, Vec<f64>) {
        let (math_box, baselines, _) = self.layout_run_rows(nodes, style);
        (math_box, baselines)
    }

    pub(super) fn layout_run_rows(
        &self,
        nodes: &[Content],
        style: &TextStyle,
    ) -> (MathBox, Vec<f64>, Vec<super::EquationRow>) {
        let grid = partition_grid(nodes);
        let n_cols = grid.iter().map(|row| row.len()).max().unwrap_or(0);
        // Cada célula é Vec<Content> — envolver em MathSequence para layout_node.
        let rows: Vec<Vec<Content>> = grid
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|cell_nodes| Content::MathSequence(cell_nodes.into()))
                    .collect()
            })
            .collect();
        // **P1134** — o leading de math multilinha é propriedade do estilo
        // de parágrafo no vanilla (`run.rs:49-53`), não a MathConstant da
        // fonte. Em scripts, o vanilla troca para TIGHT_LEADING = 0.25em.
        // Matrizes e `cases` passam o seu próprio row_gap por caminho distinto.
        let row_gap = match style.math_size {
            MathSize::Display | MathSize::Text => Pt(style
                .leading
                .map(|leading| leading.resolve_pt(style.size.val()))
                .unwrap_or(PAR_LEADING * style.size.val())),
            // ref: lab/typst-original/crates/typst-layout/src/math/run.rs:15
            MathSize::Script | MathSize::ScriptScript => Pt(0.25 * style.size.val()),
        };

        // Medir as células e incorporar o espaçamento do limite `&` na
        // largura da célula à esquerda (paridade vanilla `run.rs:76-94`).
        let rows: Vec<Vec<Content>> = rows
            .iter()
            .map(|row| super::matrix::promote_across_points(row))
            .collect();
        let mut grid_boxes: Vec<Vec<MathBox>> = rows
            .iter()
            .map(|row| row.iter().map(|cell| self.layout_node(cell, style)).collect())
            .collect();
        for (row_idx, row) in rows.iter().enumerate() {
            for col_idx in 1..row.len() {
                self.space_boundary(row, col_idx, &mut grid_boxes[row_idx], style);
            }
        }
        // Todos os limites internos são `&` (ver doc do método).
        let align_boundaries: Vec<Vec<bool>> = rows
            .iter()
            .map(|row| (0..row.len()).map(|i| i > 0).collect())
            .collect();
        // **P991** — com `&`, alternar; sem `&`, centrar no bloco e alinhar ao início inline.
        let align = if n_cols > 1 {
            GridAlign::Alternating
        } else if self.block {
            GridAlign::Center
        } else if self.rows_start_right {
            GridAlign::Right
        } else {
            GridAlign::Left
        };
        let mut baselines = Vec::with_capacity(grid_boxes.len());
        let mut baseline = 0.0;
        for (row_idx, row) in grid_boxes.iter().enumerate() {
            baselines.push(baseline);
            if let Some(next) = grid_boxes.get(row_idx + 1) {
                let descent = self.row_descent(row, false, 0.0);
                let next_ascent = next.iter().map(|b| b.ascent).fold(0.0, f64::max);
                baseline += descent + row_gap.val() + next_ascent;
            }
        }
        let mut end = 0;
        let spans = grid_boxes
            .iter()
            .zip(&baselines)
            .map(|(row, &baseline)| {
                end += row.iter().map(|cell| cell.items.len()).sum::<usize>();
                let ascent = row.iter().map(|cell| cell.ascent).fold(0.0, f64::max);
                let descent = self.row_descent(row, false, 0.0);
                super::EquationRow {
                    end,
                    top: baseline - ascent,
                    baseline,
                    bottom: baseline + descent,
                }
            })
            .collect();
        let math_box = self.place_grid_boxes(
            grid_boxes,
            align,
            Pt(0.0),
            row_gap,
            &align_boundaries,
            style,
            false,
        );
        (math_box, baselines, spans)
    }
}

pub(super) fn with_ascent(math_box: MathBox, ascent: f64) -> MathBox {
    let shift = ascent - math_box.ascent;
    let height = math_box.ascent + math_box.descent;
    MathBox {
        width: math_box.width,
        ascent,
        descent: height - ascent,
        items: math_box
            .items
            .into_iter()
            .map(|item| offset_item(item, Pt(0.0), Pt(-shift)))
            .collect(),
    }
}

pub(super) fn has_linebreak(nodes: &[Content]) -> bool {
    nodes
        .iter()
        .any(|node| matches!(node.source_body(), Content::Linebreak(_)))
}

#[cfg(test)]
mod smoke {
    #[test]
    fn modulo_compila_e_carrega() {}
}

#[cfg(test)]
mod multiline_row_tests {
    use super::*;
    use crate::compiler::layout::FixedMetrics;

    fn rows(cells: &[&str]) -> Vec<Content> {
        let mut nodes = Vec::new();
        for (index, cell) in cells.iter().enumerate() {
            if index > 0 {
                nodes.push(Content::linebreak());
            }
            if !cell.is_empty() {
                nodes.push(Content::MathText((*cell).into()));
            }
        }
        nodes
    }

    #[test]
    fn multiline_rows_take_the_height_of_their_own_cells() {
        let style = TextStyle::regular(Pt(10.0));
        let ml = MathLayouter::new(&FixedMetrics, true, &style);
        let a = ml.layout_node(&Content::MathText("a".into()), &style);
        let b = ml.layout_node(&Content::MathText("b".into()), &style);

        let (two, two_baselines) =
            ml.layout_grid_with_baselines(&rows(&["a", "b"]), &style);
        let step = two_baselines[1] - two_baselines[0];
        let leading = step - a.descent - b.ascent;
        assert!(leading > 0.0, "leading {leading}");
        assert!((two.ascent - a.ascent).abs() < 1e-9, "{} vs {}", two.ascent, a.ascent);
        assert!(
            (two.ascent + two.descent - (a.ascent + step + b.descent)).abs() < 1e-9,
            "height {} vs {}",
            two.ascent + two.descent,
            a.ascent + step + b.descent
        );

        let (three, three_baselines) =
            ml.layout_grid_with_baselines(&rows(&["a", "", "b"]), &style);
        let empty_row = three_baselines[2] - three_baselines[0] - step;
        assert!(
            (empty_row - leading).abs() < 1e-9,
            "an empty row adds only the leading: {empty_row} vs {leading}"
        );
        let unbaselined = ml.layout_grid(&rows(&["a", "", "b"]), &style);
        assert!(
            (unbaselined.ascent + unbaselined.descent - (three.ascent + three.descent))
                .abs()
                < 1e-9
        );
        assert!(
            (three.ascent + three.descent - (a.ascent + step + leading + b.descent))
                .abs()
                < 1e-9,
            "height {}",
            three.ascent + three.descent
        );
    }

    fn text_x(items: &[FrameItem], needle: &str) -> f64 {
        items
            .iter()
            .find_map(|item| match item {
                FrameItem::Text { pos, text, .. } if text.as_str() == needle => {
                    Some(pos.x.val())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{needle:?} missing from {items:?}"))
    }

    #[test]
    fn inline_rows_start_aligned_on_the_bottom_edge() {
        let style = TextStyle::regular(Pt(10.0));
        let ml = MathLayouter::new(&FixedMetrics, false, &style);
        let body = Content::MathSequence(rows(&["1", "222"]).into());
        let (items, extent) = ml.layout_equation_measured(&body, &style);
        assert_eq!(extent.line_count, 2);
        assert!(extent.descent.abs() < 1e-9, "descent {}", extent.descent);
        assert!((text_x(&items, "1") - text_x(&items, "222")).abs() < 1e-9);
        let block = MathLayouter::new(&FixedMetrics, true, &style);
        let (items, extent) = block.layout_equation_measured(&body, &style);
        assert_eq!(extent.line_count, 2);
        assert!(text_x(&items, "1") > text_x(&items, "222"));
    }
}

pub(super) fn is_newline(c: char) -> bool {
    matches!(c, '\n' | '\x0B' | '\x0C' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

fn text_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text
        .replace("\r\n", "\n")
        .split(is_newline)
        .map(String::from)
        .collect();
    if lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

impl<'a, M: FontMetrics> MathLayouter<'a, M> {
    pub(super) fn layout_text_lines(&self, text: &str, style: &TextStyle) -> MathBox {
        let lines = text_lines(text);
        if let [line] = lines.as_slice() {
            return self.layout_text_node(&line.as_str().into(), style);
        }
        let boxes: Vec<MathBox> = lines
            .iter()
            .map(|line| self.layout_text_node(&line.as_str().into(), style))
            .collect();
        let width = boxes.iter().fold(0.0_f64, |width, line| width.max(line.width));
        let leading = match style.math_size {
            MathSize::Display | MathSize::Text => style
                .leading
                .map(|leading| leading.resolve_pt(style.size.val()))
                .unwrap_or(PAR_LEADING * style.size.val()),
            MathSize::Script | MathSize::ScriptScript => 0.25 * style.size.val(),
        };
        let mut items = Vec::new();
        let mut height = 0.0;
        for (index, line) in boxes.into_iter().enumerate() {
            if index > 0 {
                height += leading;
            }
            let (ascent, descent) = (line.ascent, line.descent);
            let left = (width - line.width) / 2.0;
            for item in line.items {
                items.push(offset_item(item, Pt(left), Pt(height + ascent)));
            }
            height += ascent + descent;
        }
        let axis = self.constants.to_pt(self.constants.axis_height, style.size).val();
        let ascent = height / 2.0 + axis;
        let items = items
            .into_iter()
            .map(|item| offset_item(item, Pt(0.0), Pt(-ascent)))
            .collect();
        MathBox { width, ascent, descent: height - ascent, items }
    }
}

#[cfg(test)]
mod text_lines_tests {
    use super::*;
    use crate::compiler::layout::FixedMetrics;

    fn text_box(text: &str) -> MathBox {
        let style = TextStyle::regular(Pt(10.0));
        let layouter = MathLayouter::new(&FixedMetrics, true, &style);
        layouter.layout_node(&Content::MathText(text.into()), &style)
    }

    fn lines(node: &MathBox) -> Vec<(String, f64, f64)> {
        node.items
            .iter()
            .filter_map(|item| {
                if let FrameItem::Text { pos, text, .. } = item {
                    return Some((text.to_string(), pos.x.0, pos.y.0));
                }
                None
            })
            .collect()
    }

    #[test]
    fn a_newline_stacks_centred_lines_around_the_axis() {
        let stacked = text_box("a\nbbb");
        let found = lines(&stacked);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].2 < found[1].2, "{found:?}");
        assert!(found[0].1 > found[1].1, "the short line is centred: {found:?}");
        assert!((stacked.width - text_box("bbb").width).abs() < 0.01);
        let height = stacked.ascent + stacked.descent;
        assert!(stacked.ascent > height / 2.0 && stacked.ascent < height, "{found:?}");
    }

    #[test]
    fn one_trailing_newline_is_dropped() {
        assert_eq!(lines(&text_box("a\n")).len(), 1);
        assert_eq!(lines(&text_box("a\r\nb\n")).len(), 2);
        let blank = text_box("a\n\n\n");
        assert!(blank.ascent + blank.descent > text_box("a\n\n").ascent);
    }
}

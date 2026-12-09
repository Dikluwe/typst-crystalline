//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/layout/sequence/fractional_preflight.md
//! @prompt-hash 9042a854
//! @layer L1
//! @updated 2026-10-07
//!
//! Pré-cálculo de blocos fracionários.

use super::inline_prefix::{
    p1380_inline_prefix, paragraph_block_boundary, InlinePrefixRuntime,
};
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FractionalRegionBasis {
    Inherited,
    CursorRemaining,
}

pub(super) fn fractional_share(remaining: f64, weight: f64, total: f64) -> Option<f64> {
    if !remaining.is_finite() || remaining < 0.0 || !weight.is_finite() || weight < 0.0 {
        return None;
    }
    if total == 0.0 {
        return (weight == 0.0).then_some(0.0);
    }
    (total.is_finite() && total > 0.0).then_some(remaining * weight / total)
}

/// Encontra um único Block fracionário através dos wrappers estruturais que
/// não introduzem siblings de flow. A descida só empresta nós existentes.
pub(super) fn fractional_block(content: &Content) -> Option<&BlockElem> {
    single_block(content)
        .filter(|block| matches!(block.height, Some(BlockHeight::Fractional(_))))
}

fn single_block(content: &Content) -> Option<&BlockElem> {
    let mut current = content;
    loop {
        current = current.source_body();
        if let Content::Block(block) = current {
            return Some(block);
        }
        if let Content::Styled(styled) = current {
            current = &styled.body;
            continue;
        }
        if let Content::Sequence(parts) = current {
            let mut substantive = parts.iter().filter(|part| {
                !matches!(
                    part.source_body(),
                    Content::Space | Content::SpaceFromNewline | Content::Empty
                )
            });
            let only = substantive.next()?;
            if substantive.next().is_some() {
                return None;
            }
            current = only;
            continue;
        }
        return None;
    }
}

/// Decisão de flow de uma parte depois do colapso de espaçamento fracionário.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Settled {
    Keep,
    Skip,
    Spacing(f64),
    Block { above: Option<f64>, below: Option<f64> },
}

#[derive(Clone, Copy, PartialEq)]
enum Slot {
    Part(usize),
    Above(usize),
    Below(usize),
}

enum Item {
    Peek,
    Frame,
    Weak(Vec<usize>),
    Fr { weight: f64, weakness: u8, block: bool, slot: Option<Slot> },
}

struct Collapse {
    items: Vec<Item>,
    skipped: Vec<usize>,
    kept: Vec<(Slot, f64)>,
}

impl Collapse {
    fn weak(&mut self, origin: usize) {
        for item in self.items.iter_mut().rev() {
            match item {
                Item::Weak(origins) => {
                    origins.push(origin);
                    return;
                }
                Item::Peek => {}
                Item::Fr { block: false, .. } => break,
                Item::Frame | Item::Fr { block: true, .. } => {
                    self.items.push(Item::Weak(vec![origin]));
                    return;
                }
            }
        }
        self.skipped.push(origin);
    }

    fn fr(&mut self, weight: f64, weakness: u8, slot: Slot) {
        if weakness > 0 && !self.keep_weak_fr(weight, weakness) {
            return;
        }
        self.trim();
        self.items
            .push(Item::Fr { weight, weakness, block: false, slot: Some(slot) });
    }

    fn keep_weak_fr(&mut self, new: f64, level: u8) -> bool {
        for item in self.items.iter_mut().rev() {
            match item {
                Item::Fr { weight, weakness, block: false, .. } if *weakness >= 1 => {
                    if level <= *weakness && (level < *weakness || new > *weight) {
                        *weight = new;
                        *weakness = level;
                    }
                    return false;
                }
                Item::Peek | Item::Weak(_) => {}
                Item::Frame | Item::Fr { .. } => return true,
            }
        }
        false
    }

    fn trim(&mut self) {
        for index in (0..self.items.len()).rev() {
            match &self.items[index] {
                Item::Weak(origins) => {
                    self.skipped.extend(origins.iter().copied());
                    self.items.remove(index);
                    break;
                }
                Item::Fr { weakness, block: false, .. } if *weakness >= 1 => {
                    self.items.remove(index);
                    break;
                }
                Item::Peek => {}
                Item::Frame | Item::Fr { .. } => break,
            }
        }
    }

    fn finish_region(&mut self) {
        self.trim();
        for item in self.items.drain(..) {
            if let Item::Fr { weight, slot: Some(slot), .. } = item {
                self.kept.push((slot, weight));
            }
        }
    }
}

/// Aplica às partes os níveis de fraqueza e o colapso do espaçamento
/// fracionário do flow. `None` quando nenhuma parte o declara.
pub(super) fn settle(
    parts: &[Content],
    region_start: bool,
    effective: impl Fn(&BlockElem) -> Option<BlockElem>,
) -> Option<Vec<Settled>> {
    let blocks: Vec<Option<BlockElem>> = parts
        .iter()
        .map(|part| match part.source_body() {
            Content::VSpace(_) => None,
            other => single_block(other)
                .map(|block| effective(block).unwrap_or_else(|| block.clone())),
        })
        .collect();
    let declares = |block: &BlockElem| {
        block.fractions.spacing.is_some()
            || block.fractions.above.is_some()
            || block.fractions.below.is_some()
    };
    if !blocks.iter().flatten().any(declares) {
        return None;
    }
    let mut collapse = Collapse {
        items: if region_start { Vec::new() } else { vec![Item::Frame] },
        skipped: Vec::new(),
        kept: Vec::new(),
    };
    for (index, part) in parts.iter().enumerate() {
        let body = part.source_body();
        if let Some(block) = &blocks[index] {
            let weight = match block.height {
                Some(BlockHeight::Fractional(weight)) => Some(weight),
                Some(BlockHeight::Relative(_)) | None => None,
            };
            if let (Some(weak), Some(weight)) = (block.fractions.spacing, weight) {
                collapse.fr(weight, u8::from(weak), Slot::Part(index));
                continue;
            }
            if let Some(above) = block.fractions.above {
                collapse.fr(above, 2, Slot::Above(index));
            }
            collapse.items.push(match weight {
                Some(weight) => Item::Fr { weight, weakness: 0, block: true, slot: None },
                None => Item::Frame,
            });
            if let Some(below) = block.fractions.below {
                collapse.fr(below, 2, Slot::Below(index));
            }
            continue;
        }
        match body {
            Content::Space
            | Content::SpaceFromNewline
            | Content::Empty
            | Content::Parbreak => {}
            Content::VSpace(space) if space.weak => collapse.weak(index),
            Content::VSpace(_)
            | Content::Place(_)
            | Content::Label(_)
            | Content::Metadata(_)
            | Content::CounterUpdate(_)
            | Content::StateUpdate(_) => collapse.items.push(Item::Peek),
            Content::Pagebreak(_) | Content::Colbreak(_) => {
                collapse.finish_region();
            }
            other => {
                let _ = other;
                collapse.items.push(Item::Frame);
            }
        }
    }
    collapse.finish_region();
    let kept = |slot: Slot| {
        collapse
            .kept
            .iter()
            .find(|(kept, _)| *kept == slot)
            .map(|(_, weight)| *weight)
    };
    Some(
        (0..parts.len())
            .map(|index| {
                if collapse.skipped.contains(&index) {
                    return Settled::Skip;
                }
                let Some(block) = &blocks[index] else { return Settled::Keep };
                if block.fractions.spacing.is_some()
                    && matches!(block.height, Some(BlockHeight::Fractional(_)))
                {
                    return kept(Slot::Part(index))
                        .map_or(Settled::Skip, Settled::Spacing);
                }
                if block.fractions.above.is_some() || block.fractions.below.is_some() {
                    return Settled::Block {
                        above: kept(Slot::Above(index)),
                        below: kept(Slot::Below(index)),
                    };
                }
                Settled::Keep
            })
            .collect(),
    )
}

/// Peso fracionário que a parte ocupa no flow já colapsado.
pub(super) fn settled_weights(
    part: &Content,
    settled: Option<Settled>,
) -> [Option<f64>; 3] {
    match settled {
        Some(Settled::Skip) => [None, None, None],
        Some(Settled::Spacing(weight)) => [None, Some(weight), None],
        Some(Settled::Block { above, below }) => [above, block_weight(part), below],
        Some(Settled::Keep) | None => [None, block_weight(part), None],
    }
}

fn block_weight(part: &Content) -> Option<f64> {
    fractional_block(part).and_then(|block| match block.height {
        Some(BlockHeight::Fractional(weight)) => Some(weight),
        Some(BlockHeight::Relative(_)) | None => None,
    })
}

fn zero_fraction(part: &Content) -> Content {
    match fractional_block(part) {
        Some(block) => Content::Block(std::sync::Arc::new(BlockElem {
            body: Content::Empty,
            height: Some(BlockHeight::Relative(crate::entities::rel::Rel {
                rel: 0.0,
                abs: crate::entities::layout_types::Length::ZERO,
            })),
            inset: crate::entities::sides::Sides::uniform(
                crate::entities::layout_types::Length::ZERO,
            ),
            outset: crate::entities::sides::Sides::uniform(
                crate::entities::layout_types::Length::ZERO,
            ),
            fill: None,
            stroke: None,
            shape: None,
            ..block.clone()
        })),
        None => part.clone(),
    }
}

/// Espaçamento fracionário sintetizado para a fronteira de um bloco.
pub(super) fn spacing_block(height: Option<BlockHeight>) -> Content {
    let mut block = BlockElem::plain(Content::Empty);
    block.height = height;
    block.above = Some(crate::entities::layout_types::Length::ZERO);
    block.below = Some(crate::entities::layout_types::Length::ZERO);
    block.fractions.spacing = Some(false);
    Content::Block(std::sync::Arc::new(block))
}

fn block_for_spacing(content: &Content) -> Option<&BlockElem> {
    if let Content::Block(block) = content {
        Some(block)
    } else {
        fractional_block(content)
    }
}

pub(super) fn fractional_region_remaining(
    available_height: f64,
    page_bottom_limit: f64,
    cursor_y: f64,
    continuous_columns: bool,
) -> f64 {
    if continuous_columns {
        // P1379 — recompor parcela + itens fixos não pode ultrapassar o
        // fundo por um ULP e paginar a cauda. A guarda acompanha a escala
        // das coordenadas e permanece muito abaixo da tolerância visual.
        let scale = page_bottom_limit
            .abs()
            .max(cursor_y.abs())
            .max(available_height.abs())
            .max(1.0);
        let roundoff_guard = 8.0 * f64::EPSILON * scale;
        (page_bottom_limit - cursor_y - roundoff_guard).max(0.0)
    } else {
        available_height
    }
}

/// Mede somente a cauda fixa da primeira fatia P1374. O helper não despacha
/// conteúdo e, portanto, não emite itens, páginas ou Locations.
pub(super) fn fractional_preflight<M: FontMetrics, S: ImageSizer>(
    layouter: &mut Layouter<'_, M, S>,
    parts: &[Content],
    basis: FractionalRegionBasis,
    settled: Option<&[Settled]>,
) -> Option<(f64, f64, Option<InlinePrefixRuntime>)> {
    if layouter.fractional_preflight_active
        || layouter.fractional_block_height.is_some()
        || !layouter.page_config.height.is_finite()
        || !layouter.regions.backlog.is_empty()
        || layouter.regions.last.is_some()
        || layouter.regions.cell.is_some()
        || (layouter.column_mode
            && layouter.page_columns.is_none()
            && basis != FractionalRegionBasis::CursorRemaining)
        || layouter.is_sub_frame
    {
        return None;
    }

    if let Some(settled) = settled {
        let weights: Vec<[Option<f64>; 3]> = parts
            .iter()
            .zip(settled)
            .map(|(part, settled)| settled_weights(part, Some(*settled)))
            .collect();
        let total = weights.iter().flatten().flatten().sum::<f64>();
        if !weights.iter().flatten().any(Option::is_some)
            || !total.is_finite()
            || total < 0.0
        {
            return None;
        }
        let fixed = settled_fixed(layouter, parts, settled)?;
        let region_remaining = fractional_region_remaining(
            layouter.available_height(),
            layouter.page_bottom_limit(),
            layouter.regions.current.cursor_y.0,
            basis == FractionalRegionBasis::CursorRemaining
                || (layouter.column_mode && layouter.page_columns.is_some()),
        );
        return Some(((region_remaining - fixed).max(0.0), total, None));
    }
    let mut has_fraction = false;
    let total_weight = parts.iter().fold(0.0, |sum, part| {
        let weight = fractional_block(part)
            .and_then(|block| match block.height {
                Some(BlockHeight::Fractional(weight)) => Some(weight),
                _ => None,
            })
            .unwrap_or(0.0);
        if fractional_block(part).is_some() {
            has_fraction = true;
        }
        sum + weight
    });
    if !has_fraction || !total_weight.is_finite() || total_weight < 0.0 {
        return None;
    }

    layouter.fractional_preflight_active = true;
    let font = layouter.style.size.val();
    let paragraph_spacing = match layouter.chain.custom("par.spacing") {
        Some(crate::entities::value::Value::Length(length)) => length.resolve_pt(font),
        _ => font * super::super::vanilla_defaults::PAR_SPACING,
    };
    let max_width = layouter.available_width();
    let mut fixed = 0.0_f64;
    let inline_prefix = if basis == FractionalRegionBasis::CursorRemaining {
        parts
            .iter()
            .position(|part| fractional_block(part).is_some())
            .and_then(|end| p1380_inline_prefix(layouter, parts, end, max_width))
    } else {
        None
    };
    let geometric_prefix = if inline_prefix.is_none() {
        parts
            .iter()
            .position(|part| fractional_block(part).is_some())
            .filter(|&end| end > 0)
            .and_then(|end| {
                let (height, spacing, multiline) =
                    super::super::paragraph::measure_segment(
                        layouter,
                        &parts[..end],
                        max_width,
                        true,
                    )
                    .map(|(h, s)| (h, s, false))
                    .or_else(|| {
                        super::super::paragraph::measure_multiline_prefix(
                            layouter,
                            &parts[..end],
                            max_width,
                        )
                        .map(|(h, s)| (h, s, true))
                    })?;
                if height == 0.0 {
                    return None;
                }
                let block = fractional_block(&parts[end])?;
                let gap = block
                    .above
                    .or(block.spacing)
                    .map(|v| v.resolve_pt(font))
                    .unwrap_or_else(|| spacing.max(paragraph_spacing));
                let prepared_top = if layouter.initial_baseline_pending {
                    0.0
                } else {
                    layouter.metrics.text_edges(layouter.style.size, &layouter.style).0 .0
                };
                Some((end, (height + gap - prepared_top).max(0.0), multiline))
            })
    } else {
        None
    };
    let text_tail = parts
        .iter()
        .rposition(|part| fractional_block(part).is_some())
        .map(|index| index + 1)
        .filter(|&start| start < parts.len())
        .and_then(|start| {
            super::super::paragraph::measure_segment(
                layouter,
                &parts[start..],
                max_width,
                false,
            )
            .map(|(height, spacing)| (start, height, spacing))
        });
    if let Some((_, height, _)) = geometric_prefix {
        fixed += height;
    }
    if let Some(prefix) = inline_prefix {
        fixed += prefix.fixed_height;
        if prefix.closes_line {
            // The prefix measured a prepared text baseline. Block consumes
            // a geometric frame origin, so this top belongs to the free
            // region shared by the fractional blocks, not to the prefix.
            fixed -=
                layouter.metrics.text_edges(layouter.style.size, &layouter.style).0 .0;
        }
    }
    let region_remaining = fractional_region_remaining(
        layouter.available_height(),
        layouter.page_bottom_limit(),
        layouter.regions.current.cursor_y.0,
        basis == FractionalRegionBasis::CursorRemaining
            || (layouter.column_mode && layouter.page_columns.is_some()),
    );
    for (index, part) in parts.iter().enumerate() {
        let part = part.source_body();
        if geometric_prefix.is_some_and(|(end, _, _)| index < end) {
            continue;
        }
        if let Some((start, height, _)) = text_tail {
            if index == start {
                let capacity = (region_remaining - fixed).max(0.0);
                let first_height = if height > capacity {
                    super::super::paragraph::measure_first_fragment(
                        layouter,
                        &parts[start..],
                        max_width,
                        capacity,
                    )
                    .unwrap_or(height)
                } else {
                    height
                };
                fixed += first_height;
            }
            if index >= start {
                continue;
            }
        }
        if inline_prefix.is_some_and(|prefix| index < prefix.end) {
            continue;
        }
        match fractional_block(part) {
            Some(block) => {
                fixed += block.inset.top.resolve_pt(font)
                    + block.inset.bottom.resolve_pt(font)
                    + block.outset.top.resolve_pt(font)
                    + block.outset.bottom.resolve_pt(font);
            }
            _ => {
                let (_, mut height) =
                    layouter.measure_content_constrained(part, max_width);
                // P1379 — texto directo antes de um `fr` fecha uma linha
                // real quando o Block estrutural entra. A medição genérica
                // subestima esse avanço; usar a métrica vertical efectiva.
                let precedes_fraction = matches!(part, Content::Text(_))
                    && parts[index + 1..]
                        .iter()
                        .any(|tail| fractional_block(tail).is_some());
                // A última linha fecha na sua bottom-edge (baseline por omissão),
                // não no avanço até à baseline hipotética seguinte.
                let only_trailing_transparent = parts[index + 1..].iter().all(|tail| {
                    matches!(
                        tail.source_body(),
                        Content::Space | Content::SpaceFromNewline | Content::Empty
                    )
                });
                if precedes_fraction {
                    let (top, bottom) =
                        layouter.metrics.text_edges(layouter.style.size, &layouter.style);
                    let leading = layouter
                        .style
                        .leading
                        .map(|length| length.resolve_pt(layouter.style.size.val()))
                        .unwrap_or_else(|| {
                            layouter.style.size.val()
                                * super::super::vanilla_defaults::PAR_LEADING
                        });
                    let initial_top =
                        if layouter.initial_baseline_pending { top.0 } else { 0.0 };
                    height = initial_top
                        + top.0
                        + (-bottom.0)
                        + leading
                        + paragraph_block_boundary(layouter);
                } else if only_trailing_transparent && matches!(part, Content::Text(_)) {
                    let (top, _) =
                        layouter.metrics.text_edges(layouter.style.size, &layouter.style);
                    let (_, line_height) = layouter
                        .metrics
                        .vertical_metrics(layouter.style.size, &layouter.style);
                    height = (height - line_height.0 + top.0).max(0.0);
                }
                fixed += height;
            }
        }

        let Some(block) = block_for_spacing(part) else { continue };
        if index + 1 >= parts.len() {
            continue;
        }
        let below = block
            .below
            .or(block.spacing)
            .map(|length| length.resolve_pt(font))
            .unwrap_or(paragraph_spacing);
        let gap = match block_for_spacing(&parts[index + 1]) {
            Some(next) => {
                let above = next
                    .above
                    .or(next.spacing)
                    .map(|length| length.resolve_pt(font))
                    .unwrap_or(paragraph_spacing);
                below.max(above)
            }
            _ => text_tail
                .filter(|(start, _, _)| *start == index + 1)
                .filter(|_| block.below.is_none() && block.spacing.is_none())
                .map_or(below, |(_, _, spacing)| below.max(spacing)),
        };
        fixed += gap;
    }
    layouter.fractional_preflight_active = false;

    // A distribuição é relativa à região útil, como o `Region` entregue ao
    // finalizador do flow vanila. O cursor pode já conter leading sintático
    // da fronteira da Sequence; descontá-lo novamente encurta todas as
    // parcelas pelo mesmo valor.
    if (inline_prefix.is_some_and(|prefix| prefix.wrap_before.is_some())
        || geometric_prefix.is_some_and(|(_, _, multiline)| multiline))
        && fixed > region_remaining
    {
        return None;
    }
    Some((
        (region_remaining - fixed).max(0.0),
        total_weight,
        inline_prefix
            .filter(|prefix| prefix.closes_line)
            .map(|prefix| InlinePrefixRuntime {
                geometric: false,
                multiline: false,
                block_index: prefix.end,
                block_boundary: prefix.block_boundary,
                wrap_before: prefix.wrap_before,
                first_fragment_overlong: prefix.first_fragment_overlong,
                second_smaller_baseline_adjustment: prefix
                    .second_smaller_baseline_adjustment,
            })
            .or_else(|| {
                geometric_prefix.map(|(end, _, multiline)| InlinePrefixRuntime {
                    geometric: true,
                    multiline,
                    block_index: end,
                    block_boundary: 0.0,
                    wrap_before: None,
                    first_fragment_overlong: false,
                    second_smaller_baseline_adjustment: 0.0,
                })
            }),
    ))
}

fn settled_fixed<M: FontMetrics, S: ImageSizer>(
    layouter: &Layouter<'_, M, S>,
    parts: &[Content],
    settled: &[Settled],
) -> Option<f64> {
    use comemo::Track;
    let width = layouter.available_width();
    if !width.is_finite() || width <= 0.0 {
        return None;
    }
    let zero = || {
        Some(BlockHeight::Relative(crate::entities::rel::Rel {
            rel: 0.0,
            abs: crate::entities::layout_types::Length::ZERO,
        }))
    };
    let end = parts
        .iter()
        .enumerate()
        .rposition(|(index, part)| {
            !matches!(
                part.source_body(),
                Content::Space
                    | Content::SpaceFromNewline
                    | Content::Empty
                    | Content::Parbreak
            ) && settled.get(index) != Some(&Settled::Skip)
        })
        .map_or(0, |index| index + 1);
    let settled: Vec<Content> = parts[..end]
        .iter()
        .enumerate()
        .flat_map(|(index, part)| {
            let decision = settled.get(index).copied();
            let (above, below) = match decision {
                Some(Settled::Skip) => return Vec::new(),
                Some(Settled::Block { above, below }) => (above, below),
                Some(Settled::Keep | Settled::Spacing(_)) | None => (None, None),
            };
            let mut out = Vec::new();
            if above.is_some() {
                out.push(spacing_block(zero()));
            }
            out.push(zero_fraction(part));
            if below.is_some() {
                out.push(spacing_block(zero()));
            }
            out
        })
        .collect();
    let intr = crate::entities::introspector::TagIntrospector::empty();
    let metrics: &dyn FontMetrics = &layouter.metrics;
    let mut isolated = Layouter::new(
        metrics,
        crate::entities::image_sizer::NullImageSizer,
        layouter.style.size.0,
        (&intr as &dyn crate::entities::introspector::Introspector).track(),
    );
    isolated.chain = layouter.chain.clone();
    isolated.style = layouter.style.clone();
    let (height, _, _, _, _) = isolated.layout_sub_frame_at_geometric_origin(
        &Content::Sequence(settled.into()),
        crate::compiler::layout::sub_frame::SubLayoutRegion {
            origin_x: 0.0,
            width,
            height: None,
            align_rtl: false,
            unconstrained_height: true,
        },
    );
    (height.is_finite() && height >= 0.0).then_some(height)
}

#[cfg(test)]
mod smoke {
    #[test]
    fn modulo_compila_e_carrega() {}
}

#[cfg(test)]
mod fractional_flow_spacing_tests {
    use super::{settle, spacing_block, BlockElem, BlockHeight, Content, Settled};
    use crate::entities::layout_types::Length;
    use std::sync::Arc;

    fn v(weight: f64, weak: bool) -> Content {
        let mut part = spacing_block(Some(BlockHeight::Fractional(weight)));
        if let Content::Block(block) = &mut part {
            Arc::make_mut(block).fractions.spacing = Some(weak);
        }
        part
    }

    fn text(value: &str) -> Content {
        Content::text(value)
    }

    fn run(parts: &[Content]) -> Vec<Settled> {
        settle(parts, true, |_| None).expect("fractional spacing declared")
    }

    #[test]
    fn weak_fraction_collapses_into_strong_and_at_region_edges() {
        let parts = [text("0"), v(1.0, true), v(1.0, false), text("1"), v(1.0, false)];
        assert_eq!(
            run(&parts),
            [
                Settled::Keep,
                Settled::Skip,
                Settled::Spacing(1.0),
                Settled::Keep,
                Settled::Spacing(1.0)
            ]
        );
        assert_eq!(run(&[v(1.0, true), text("0")])[0], Settled::Skip);
        assert_eq!(run(&[v(1.0, false), text("1"), v(1.0, true)])[2], Settled::Skip);
    }

    #[test]
    fn larger_weak_fraction_wins_and_weak_lengths_are_destroyed() {
        let parts = [text("0"), v(1.0, true), v(2.0, true), text("2")];
        assert_eq!(run(&parts)[1..3], [Settled::Spacing(2.0), Settled::Skip]);
        let weak = Content::v_space_with_weak_presence(Length::pt(10.0), true, true);
        let parts = [text("0"), v(1.0, true), weak, text("1")];
        assert_eq!(run(&parts)[1..3], [Settled::Spacing(1.0), Settled::Skip]);
        let parts = [text("0"), v(1.0, false), v(1.0, true), text("2")];
        assert_eq!(run(&parts)[1..3], [Settled::Spacing(1.0), Settled::Spacing(1.0)]);
    }

    #[test]
    fn weak_fraction_wins_against_fractional_block_spacing() {
        let mut block = BlockElem::plain(Content::Empty);
        block.fractions.above = Some(2.0);
        let parts = [text("0"), v(1.0, true), Content::Block(Arc::new(block)), text("1")];
        assert_eq!(
            run(&parts)[1..3],
            [Settled::Spacing(1.0), Settled::Block { above: None, below: None }]
        );
        let mut block = BlockElem::plain(Content::Empty);
        block.fractions.above = Some(2.0);
        let parts = [text("0"), Content::Block(Arc::new(block)), text("1")];
        assert_eq!(run(&parts)[1], Settled::Block { above: Some(2.0), below: None });
    }
}
